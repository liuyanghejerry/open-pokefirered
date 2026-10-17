#!/usr/bin/env python3
"""Re-run isolated original BPRE RaiseHand type callbacks + AnimateSprite.

Compares immutable original CPU snapshots. Not a natural field scheduler,
map transition, freeze task, graphics selector or complete-game acceptance.
"""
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
from verify_object_animation_rom import ROM_SHA1, STATE_SHA256


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom',type=Path,required=True)
    parser.add_argument('--state',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
    args=parser.parse_args()
    repo=Path(__file__).resolve().parents[2]
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest()==ROM_SHA1
    assert hashlib.sha256(args.state.read_bytes()).hexdigest()==STATE_SHA256
    tables=json.loads((repo/'assets/object_animations.json').read_text())
    rom=args.rom.read_bytes()
    assert tables['graphics'][18]=='sAnimTable_Standard'
    for number,address in [(0,0x083a2964),(20,0x083a2c24)]:
        name=tables['tables']['sAnimTable_Standard'][number]
        raw=b''.join(struct.pack('<hH',*command) for command in tables['animations'][name])
        offset=address-0x08000000
        assert rom[offset:offset+len(raw)]==raw
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=True)
    lib=args.mgba_root/'lib/x86_64-linux-gnu'
    env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
    with tempfile.TemporaryDirectory(prefix='cpu-',dir=output) as directory:
        directory=Path(directory);copy=directory/'rom.gba';shutil.copyfile(args.rom,copy)
        binary=directory/'probe'
        with (output/'build.log').open('w') as log:
            subprocess.run(['cc',str(repo/'tools/compare/trainer_idle_cpu.c'),'-o',str(binary),
                '-I'+str(args.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],
                env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
        with (output/'probe.log').open('w') as log:
            subprocess.run([str(binary),str(copy),str(args.state.resolve()),str(output/'trace.csv')],
                env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
        assert hashlib.sha1(copy.read_bytes()).hexdigest()==ROM_SHA1
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest()==ROM_SHA1
    assert hashlib.sha256(args.state.read_bytes()).hexdigest()==STATE_SHA256
    trace=(output/'trace.csv').read_bytes()
    assert trace==(repo/'docs/regression-trainer-idle-rom/trace.csv').read_bytes()
    rows=list(csv.DictReader(trace.decode().splitlines()))
    assert len(rows)==903
    for kind in range(3):
        assert [int(r['frame']) for r in rows if int(r['kind'])==kind]==list(range(301))
    report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,phases=903,
        callbacks=['0x08063304','0x08063324','0x08063344'],
        trace_sha256=hashlib.sha256(trace).hexdigest(),scope=__doc__.strip())
    (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report))


if __name__=='__main__':main()
