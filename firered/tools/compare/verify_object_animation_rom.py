#!/usr/bin/env python3
"""Replay controlled sprite.c calls in the original BPRE CPU; never update fixtures."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

ROM_SHA1 = '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
STATE_SHA256 = 'c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b'
FIELDS = ['number','command','delay','loop_counter','beginning','ended','paused','image','h_flip','v_flip','sprite_h_flip','sprite_v_flip','affine']

def pack_cases(cases):
    result = bytearray(b'OA01') + struct.pack('<I',len(cases))
    for case in cases:
        name=case['name'].encode();assert len(name)<32
        result.extend(name.ljust(32,b'\0'));result.extend(struct.pack('<I',len(case['program'])))
        for image,value in case['program']:result.extend(struct.pack('<hH',image,value))
        values={field:0 for field in FIELDS};values['beginning']=1;values.update(case['initial'])
        result.extend(struct.pack('<13I',*[int(values[field]) for field in FIELDS]))
        result.extend(struct.pack('<I',len(case['operations'])))
        for op,value in case['operations']:result.extend(struct.pack('<II',op,value))
    return result

def execute(args):
    repo=Path(__file__).resolve().parents[2]
    fixtures=repo/'docs/regression-object-animation-rom'
    before=(hashlib.sha1(args.rom.read_bytes()).hexdigest(),hashlib.sha256(args.state.read_bytes()).hexdigest())
    assert before==(ROM_SHA1,STATE_SHA256)
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=True)
    cases=json.loads((fixtures/'cases.json').read_text());packed=output/'cases.bin';packed.write_bytes(pack_cases(cases))
    lib=args.mgba_root/'lib/x86_64-linux-gnu'
    env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
    with tempfile.TemporaryDirectory(prefix='cpu-',dir=output) as temp:
        temp=Path(temp);rom=temp/'rom.gba';shutil.copyfile(args.rom,rom);binary=temp/'probe'
        with (output/'build.log').open('w') as log:
            subprocess.run(['cc',str(repo/'tools/compare/object_animation_cpu.c'),'-o',str(binary),
                '-I'+str(args.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],
                env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
        with (output/'probe.log').open('w') as log:
            subprocess.run([str(binary),str(rom),str(args.state.resolve()),str(packed),str(output/'trace.csv')],
                env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
        assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
    assert before==(hashlib.sha1(args.rom.read_bytes()).hexdigest(),hashlib.sha256(args.state.read_bytes()).hexdigest())
    rows=list(csv.DictReader((output/'trace.csv').read_text().splitlines()))
    for case in cases:
        selected=[r for r in rows if r['case']==case['name']]
        assert [int(r['phase']) for r in selected]==list(range(len(case['operations'])+1))
    assert (output/'trace.csv').read_bytes()==(fixtures/'trace.csv').read_bytes(),'native animation fixture differs'
    report=dict(cases=len(cases),phases=len(rows),rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,
        trace_sha256=hashlib.sha256((output/'trace.csv').read_bytes()).hexdigest(),
        scope='Isolated RAM sprite and AnimCmd inputs, original Thumb AnimateSprite/StartSpriteAnim/SeekSpriteAnim. Not natural Game callbacks, field pictures or complete gameplay.')
    (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom',type=Path,required=True);parser.add_argument('--state',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
    execute(parser.parse_args())
if __name__=='__main__':main()
