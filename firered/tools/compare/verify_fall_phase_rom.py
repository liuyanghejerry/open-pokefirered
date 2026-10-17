#!/usr/bin/env python3
"""Replay controlled BPRE FallWarpEffect_3/4/5/6; not a natural task run."""
import argparse, csv, hashlib, json, os, shutil, struct, subprocess, tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1, STATE_SHA256
TRACE_SHA256 = '3bc8a8f4c26fabc162da437dab7f6e2165784422be8e1a4dd0d617f0af59a35e'

def audit(trace):
    rows = list(csv.DictReader(trace.decode().splitlines()))
    assert len(rows) == 8305, len(rows)
    wrap = lambda value: (value + 32768) % 65536 - 32768
    counts = {}
    for index, r in enumerate(rows):
        assert int(r['case']) == index
        d = list(struct.unpack('<16h', bytes.fromhex(r['data'])))
        phase = int(r['phase']); counts[phase] = counts.get(phase, 0) + 1
        y2, flags, packed = int(r['y2']), int(r['flags']), int(r['packed'])
        pan_x, pan_y, callback, ret = 0x5555, 0xAAAA, 0x08000001, 0
        if phase == 3:
            y2 = wrap(-int(r['y']) + int(r['corner']) - int(r['camera']))
            d[1], d[2] = 1, 0
            flags &= ~(1 << 13)
            d[0] = wrap(d[0] + 1)
        elif phase == 4:
            y2 = wrap(y2 + d[1])
            if d[1] < 8:
                d[2] = wrap(d[2] + d[1])
                if d[2] & 15:
                    d[1] = wrap(d[1] * 2)
            if d[3] == 0 and y2 >= -16:
                d[3] = wrap(d[3] + 1)
                flags &= ~(1 << 26)
                packed = (packed & 63) | ((d[4] << 6) & 255)
                flags |= 4
            if y2 >= 0:
                flags |= 8 | 32
                y2 = 0
                d[0] = wrap(d[0] + 1)
        elif phase == 5:
            d[0] = wrap(d[0] + 1)
            d[1], d[2], callback, ret = 4, 0, 0, 1
        elif phase == 6:
            pan_x, pan_y = 0, (32 + d[1]) & 65535
            d[1] = wrap(-d[1])
            d[2] = wrap(d[2] + 1)
            if not d[2] & 3:
                d[1] >>= 1
            if d[1] == 0:
                d[0] = wrap(d[0] + 1)
        else:
            raise AssertionError(phase)
        expected = [ret, y2, flags, int(r['priority_byte']), packed, pan_x, pan_y, callback]
        actual = [int(r[k]) for k in ['ret','out_y2','out_flags','out_priority_byte','out_packed','pan_x','pan_y','pan_callback']]
        assert actual == expected, (index, phase, expected, actual)
        assert bytes.fromhex(r['out_data']) == struct.pack('<16h', *d), (index, d)
    assert counts == {3:576,4:7680,5:4,6:45}, counts
    return counts

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True)
    p.add_argument('--output',type=Path,required=True)
    p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
    a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
    assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
    assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
    lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
    with tempfile.TemporaryDirectory(prefix='cpu-',dir=out) as tmp:
        tmp=Path(tmp);rom=tmp/'rom.gba';shutil.copyfile(a.rom,rom);binary=tmp/'probe'
        with (out/'build.log').open('w') as log:
            subprocess.run(['cc',str(repo/'tools/compare/fall_phase_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
        with (out/'probe.log').open('w') as log:
            subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/'trace.csv')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
        assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
    trace=(out/'trace.csv').read_bytes();counts=audit(trace)
    assert hashlib.sha256(trace).hexdigest()==TRACE_SHA256
    assert trace==(repo/'docs/regression-fall-phase-rom/trace.csv').read_bytes()
    assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
    assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
    result={'status':'pass','samples':sum(counts.values()),'counts':counts,'trace_sha256':TRACE_SHA256,'scope':__doc__,'runtime_integrated':False,'native_scheduler_equivalent':False}
    (out/'verification.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
if __name__=='__main__':main()
