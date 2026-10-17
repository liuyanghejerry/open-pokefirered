#!/usr/bin/env python3
"""Extract native Quest Log scenes read-only and check BPRE command lengths.

Runs an isolated ROM copy through the existing mGBA Lua runner, loads the
supplied state read-only, and compares the native fixture without updating it.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess

SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
SIZES = [8,8,8,8,10,8,8,8,8,10,10,4,16,12,12,26,4,4,16,12,10,10,10,
         8,8,8,8,6,6,6,12,12,12,10,12,6,8,14,14,2,8,4,6]

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom",type=Path,required=True)
    parser.add_argument("--state",type=Path,required=True)
    parser.add_argument("--output",type=Path,required=True)
    parser.add_argument("--mgba",type=Path,default=Path("/tmp/mgba-headless"))
    args=parser.parse_args()
    repo=Path(__file__).resolve().parents[2]
    raw=args.rom.read_bytes()
    assert hashlib.sha1(raw).hexdigest()==SHA1,"retail BPRE rev0 required"
    pattern=bytes(SIZES)
    assert raw.count(pattern)==1 and raw.find(pattern)==0x456AA0,"native command length table"
    source=(repo/"crates/firered-data/src/quest_log.rs").read_text()
    array=re.search(r"COMMAND_SIZES: \[usize; 43\] = \[(.*?)\];",source,re.S)
    assert array and list(map(int,re.findall(r"\d+",array[1])))==SIZES,"port table differs from ROM"
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=True)
    oracle=output/"rom.gba"
    assert oracle!=args.rom.resolve(),"output must isolate supplied ROM"
    shutil.copyfile(args.rom,oracle)
    env=dict(os.environ,QL_STATE=str(args.state.resolve()),QL_OUT=str(output))
    with (output/"probe.log").open("w") as log:
        result=subprocess.run([str(args.mgba),str(oracle),str(repo/"tools/mgba/quest_log_scene_probe.lua")],
                              env=env,stdout=log,stderr=subprocess.STDOUT,timeout=30)
    assert result.returncode==0,"native scene extraction failed"
    scenes=(output/"scenes.bin").read_bytes()
    assert len(scenes)==4*0x668
    first=scenes[:0x668]
    fixture=(repo/"docs/regression-quest-log-rom/pallet_scene.bin").read_bytes()
    assert first==fixture,"retail scene differs from committed fixture"
    assert first[:4]==bytes([2,3,0,0]) and struct.unpack_from("<hh",first,4)==(6,7)
    assert all(scenes[i*0x668]==0 for i in range(1,4)),"fixture scene slots changed"
    live=(output/"live-flags-vars.bin").read_bytes()
    assert len(live)==0x120+0x200,"live flag/var block lengths"
    assert first[0x268:0x468]==live[0x120:],"256 native scene vars must match this state's live vars"
    assert struct.unpack_from("<H",first,0x268+2*0x25)[0]==500,"VAR_MASSAGE_COOLDOWN_STEP_COUNTER"
    assert struct.unpack_from("<H",first,0x268+2*0x56)[0]==1,"Pallet map scene variable"
    assert struct.unpack_from("<H",first,0x268+2*0xae)[0]==78,"VAR_QLBAK_MAP_LAYOUT"
    flag_differences=[dict(byte=i,scene=a,live=b) for i,(a,b) in
                      enumerate(zip(first[0x148:0x268],live[:0x120])) if a!=b]
    assert flag_differences==[dict(byte=257,scene=1,live=0)],"only FLAG_SYS_QL_DEPARTED changes in this state"
    backups=(output/"live-scene-backups.bin").read_bytes()
    assert len(backups)==102,"native layout and 100 rematch bytes"
    layout=struct.unpack_from("<H",backups)[0]
    assert layout==struct.unpack_from("<H",first,0x268+2*0xae)[0]==78,"map layout backup"
    rematch_words=[sum((backups[2+word*16+bit]!=0)<<bit for bit in range(16)) for word in range(4)]
    assert rematch_words==list(struct.unpack_from("<4H",first,0x268+2*0xaa)),"64 rematch status bits"
    script=first[0x568:]
    cursor=0;commands=[]
    for _ in range(32):
        if cursor+2>len(script): break
        header=struct.unpack_from("<H",script,cursor)[0]
        event=header&4095
        if event>=43: break
        count=0 if event in [0,1,2,33,39,41] else header>>12
        size=SIZES[event]+(SIZES[event]-4)*count
        if cursor+size>len(script): break
        commands.append(dict(offset=cursor,event=event,hex=script[cursor:cursor+size].hex()))
        cursor+=size
    assert (len(commands),cursor)==(32,254),"native scene scan fixture changed"
    assert commands[2]["hex"]=="230002005800", "departed home event"
    assert commands[5]["hex"]=="02007f0002000310", "NPC movement and delay"
    summary=dict(rom_sha1=SHA1,scene_sha256=hashlib.sha256(first).hexdigest(),
                 command_table="0x08456aa0",commands=commands,consumed=cursor,
                 snapshot_layout=dict(flags_offset="0x148",flags_bytes=288,
                                      vars_offset="0x268",vars_count=256,
                                      all_scene_vars_match_live=True,flag_differences=flag_differences,
                                      map_layout=layout,rematch_backup_words=rematch_words),
                 scope="Read-only retail RAM scene and ROM table; source-derived decoder scan, not native CPU playback or UI validation")
    (output/"verification.json").write_text(json.dumps(summary,indent=2)+"\n")
    print("Quest Log ROM: flag/var boundaries, scene snapshot, 43 command lengths and 32-command fixture verified")

if __name__=="__main__": main()
