#!/usr/bin/env python3
"""Verify retail BPRE cry track/task timing on an isolated ROM and field state.
Requires the existing mGBA Lua headless runner; never writes the supplied ROM
or original battery save. The output directory receives its own ROM copy.
"""
import argparse
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import wave

SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
FREQ = [2147483648,2275179671,2410468894,2553802834,2705659852,2866546760,
        3037000500,3217589947,3408917802,3611622603,3826380858,4053909305]
# src/sound.c PlayCryInternal: (held sequence frames, pitch).
MODES = [(140,15360),(20,15360),(140,15600),(50,15800),(25,15600),
         (140,14440),(140,15555),(10,14848),(60,15616),(15,15200),
         (100,15200),(140,15000),(20,15000)]
STATIC = [(410,"DEOXYS"),(150,"MEWTWO"),(146,"MOLTRES"),(249,"LUGIA"),
          (101,"ELECTRODE"),(145,"ZAPDOS"),(143,"SNORLAX"),(144,"ARTICUNO"),
          (97,"HYPNO"),(131,"LAPRAS"),(250,"HO_OH")]

def frequency(rate, pitch, chorus=0):
    key = ((pitch + 128) >> 8) & 127
    tune = ((pitch + 128) >> 1) & 127
    tune = (tune + chorus) & 127
    # Track pitch arithmetic borrows into the key before MidiKeyToFreq.
    pitch256 = key * 256 + (tune - 64) * 4
    key, fine = divmod(pitch256, 256)
    def coeff(k): return FREQ[k % 12] >> (14 - k // 12)
    base = coeff(key)
    interpolated = base + ((coeff(key + 1) - base) * fine >> 8)
    return ((rate << 10) * interpolated) >> 32

def verify_functions(rom):
    # Locate the command table by its two adjacent four-byte nop functions.
    candidates = []
    valid = lambda p: p & 1 and 0x08000000 <= p < 0x09000000
    for offset in range(0, len(rom)-214*4, 4):
        a,b = struct.unpack_from("<II",rom,offset)
        if not (valid(a) and valid(b) and b-a == 4): continue
        pos = (a & ~1)-0x08000000
        if rom[pos:pos+4] != bytes.fromhex("00207047"): continue
        pointers = struct.unpack_from("<214I",rom,offset)
        if all(map(valid,pointers)): candidates.append((offset,pointers))
    assert len(candidates)==1, "ambiguous script command table"
    offset,pointers = candidates[0]
    playcmd = pointers[0xA1] & ~1
    calls=[]
    for address in range(playcmd,playcmd+48,2):
        hi,lo = struct.unpack_from("<HH",rom,address-0x08000000)
        if hi & 0xF800 == 0xF000 and lo & 0xF800 == 0xF800:
            delta = ((hi & 0x7FF)<<12) | ((lo & 0x7FF)<<1)
            if delta & (1<<22): delta -= 1<<23
            calls.append(address+4+delta)
    assert calls[-1]==0x08071F24,"PlayCry_Script target differs"
    waitcmd = pointers[0xC5] & ~1
    load = struct.unpack_from("<H",rom,waitcmd-0x08000000+2)[0]
    assert load & 0xFF00 == 0x4900,"waitmoncry predicate load differs"
    literal = ((waitcmd+6)&~3) + (load & 255)*4
    assert struct.unpack_from("<I",rom,literal-0x08000000)[0]==0x080721A1
    return {"command_table":hex(offset+0x08000000),"play_cry_script":"0x08071f24",
            "is_cry_finished":"0x080721a0"}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom",type=Path,required=True)
    parser.add_argument("--state",type=Path,required=True)
    parser.add_argument("--output",type=Path,required=True)
    parser.add_argument("--mgba",type=Path,default=Path("/tmp/mgba-headless"))
    args=parser.parse_args()
    repo=Path(__file__).resolve().parents[2]
    rom=args.rom.read_bytes()
    assert hashlib.sha1(rom).hexdigest()==SHA1,"retail BPRE rev0 required"
    functions=verify_functions(rom)
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=True)
    oracle=output/"rom.gba"
    assert args.rom.resolve()!=oracle,"output must isolate supplied ROM"
    shutil.copyfile(args.rom,oracle)
    cases=[(species,name,mode) for species,name in [(1,"BULBASAUR"),(6,"CHARIZARD")] for mode in range(13)]
    cases += [(species,name,2) for species,name in STATIC]
    results=[]
    for species,name,mode in cases:
        env=dict(os.environ,CRY_STATE=str(args.state.resolve()),CRY_OUT=str(output),
                 CRY_SPECIES=str(species),CRY_MODE=str(mode),CRY_OVERLAP="0")
        log=output/f"probe-{species}-{mode}.log"
        with log.open("w") as stream:
            result=subprocess.run([str(args.mgba),str(oracle),str(repo/"tools/mgba/cry_timing_probe.lua")],
                                  env=env,stdout=stream,stderr=subprocess.STDOUT,timeout=30)
        assert result.returncode==0,f"ROM probe failed: {log}"
        rows=list(csv.DictReader((output/f"trace-{species}-{mode}.tsv").open(),delimiter="\t"))
        first=next(r for r in rows if r["linked"]=="1")
        with wave.open(str(repo/"assets/cries"/(name+".wav")),"rb") as sample:
            count=sample.getnframes();rate=sample.getframerate()
        hz=frequency(rate,MODES[mode][1])
        assert hz==int(first["frequency"]),(name,mode,"native pitch frequency")
        chorus={2:20,3:20,4:192,6:192}.get(mode,0)
        chorus_hz=frequency(rate,MODES[mode][1],chorus) if chorus else 0
        assert int(first["chorus_linked"])==int(bool(chorus))
        assert int(first["chorus_frequency"])==chorus_hz,(name,mode,"native chorus pitch")
        assert int(first["wave_frequency"])==rate<<10
        block=int(first["samples_per_vblank"]);div=int(first["div_frequency"])
        assert (block,div)==(224,627),"fixture changed sound configuration"
        # Native interpolation prefetches one sample. Channel exhaustion is
        # noticed by the track-chain cleanup on the next SoundMain invocation.
        natural=math.ceil((count-1)*(1<<23)/(hz*div*block))
        linked_end=min(natural,MODES[mode][0])+1
        task_end=next(int(r["frame"]) for r in rows if r["kind"]=="poll" and r["task"]=="0")
        finished=next(int(r["frame"]) for r in rows if r["kind"]=="poll" and r["poll"]=="1")
        assert task_end==linked_end,(name,mode,task_end,linked_end)
        assert finished==task_end+1,(name,mode,"script poll/task phase")
        success=next(r for r in rows if r["kind"]=="poll" and r["poll"]=="1")
        assert success["song_bytes"]=="0","both mutable cry songs must clear"
        after=next(r for r in rows if r["kind"]=="after")
        assert after["flags"]=="0","cleared pending sequence did not finish"
        if mode in [1,12]:
            release=next(r for r in rows if int(r["frame"])==task_end)
            assert release["linked"]=="0" and release["tail_status"]=="97"
            assert release["tail_envelope"]=="224","detached tail still sounds"
            assert success["tail_envelope"]=="196","song clearing does not stop detached tail"
        results.append(dict(species=species,name=name,mode=mode,native_frequency=hz,chorus_frequency=chorus_hz,
                            task_end=task_end,finished=finished,expected=linked_end+1))
    overlap=output/"overlap";overlap.mkdir(exist_ok=True)
    env=dict(os.environ,CRY_STATE=str(args.state.resolve()),CRY_OUT=str(overlap),
             CRY_SPECIES="6",CRY_MODE="7",CRY_OVERLAP="1")
    with (overlap/"probe.log").open("w") as stream:
        result=subprocess.run([str(args.mgba),str(oracle),str(repo/"tools/mgba/cry_timing_probe.lua")],
                              env=env,stdout=stream,stderr=subprocess.STDOUT,timeout=30)
    assert result.returncode==0,"overlapping cry probe failed"
    rows=list(csv.DictReader((overlap/"trace-6-7.tsv").open(),delimiter="\t"))
    success=next(r for r in rows if r["kind"]=="poll" and r["poll"]=="1")
    after=next(r for r in rows if r["kind"]=="after")
    assert int(success["frame"])==12 and success["song_bytes"]=="0"
    assert success["older_flags"]=="128" and success["older_linked"]=="1"
    assert after["older_flags"]=="0" and after["older_linked"]=="0"
    assert success["tail_status"]==after["tail_status"]=="97"
    assert (int(success["tail_envelope"]),int(after["tail_envelope"]))==(38,14)
    summary={"rom_sha1":SHA1,"functions":functions,"cases":results,"passed":len(results)+1,
             "overlap":{"finished":12,"older_unlinked":13,"tail_envelopes":[38,14]},
             "scope":"Controlled callback before normal field callback2; retail CPU/audio/task execution, not a playthrough or PCM waveform comparison"}
    (output/"verification.json").write_text(json.dumps(summary,indent=2)+"\n")
    print(f"ROM cry timing: {len(results)+1} passed; all native function, track, task, clear and detached-tail assertions matched")

if __name__=="__main__": main()
