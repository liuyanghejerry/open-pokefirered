#!/usr/bin/env python3
"""Verify original Cut/Smash callbacks and AnimateSprite on isolated RAM inputs.

The existing live field object/sprite come from a read-only Pallet state. Set a
held action in RAM and point a diagnostic usingSheet sprite to byte-identical
original ROM FRAME programs. Mask IRQ only during direct CPU calls. No ROM
opcode patch, task/script injection or fixture update is performed.
"""
import argparse,csv,hashlib,json,os,shutil,struct,subprocess,tempfile
from pathlib import Path

def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True)
 p.add_argument('--output',type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 fingerprint=lambda:(hashlib.sha1(a.rom.read_bytes()).hexdigest(),hashlib.sha256(a.state.read_bytes()).hexdigest())
 expected=('41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc','c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b')
 assert fingerprint()==expected
 data=a.rom.read_bytes();addresses=[]
 for duration in [6,8]:
  program=b''.join(struct.pack('<hH',i,duration) for i in range(4))+struct.pack('<hH',-1,0)
  offset=data.find(program);assert offset>=0
  addresses.append(0x08000000+offset)
 (out/'programs.txt').write_text(''.join(f'{x:08x}\n' for x in addresses))
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='obstacle-cpu-',dir=out) as temp:
  temp=Path(temp);rom=temp/'rom.gba';shutil.copyfile(a.rom,rom);binary=temp/'probe'
  with (out/'build.log').open('w') as log:
   subprocess.run(['cc',str(repo/'tools/compare/obstacle_animation_cpu.c'),'-o',str(binary),
    '-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],
    env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as log:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/'programs.txt'),str(out/'trace.csv')],
    env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==expected[0]
 assert fingerprint()==expected
 raw=(out/'trace.csv').read_bytes();assert raw==(repo/'docs/regression-obstacle-animation-rom/trace.csv').read_bytes(),'native obstacle fixture differs'
 rows=list(csv.DictReader(raw.decode().splitlines()));assert len(rows)==160
 for case,duration in [('tree',6),('rock',8)]:
  chosen=[{k:int(v) for k,v in r.items() if k!='case'} for r in rows if r['case']==case]
  assert [r['frame'] for r in chosen]==list(range(1,81))
  assert next(r['frame'] for r in chosen if r['ended'])==duration*4+1
  assert next(r['frame'] for r in chosen if r['invisible'])==duration*4+3
  assert next(r['frame'] for r in chosen if r['finished'])==duration*4+35
  assert all(r['paused']==0 for r in chosen),'Finish must not pause'
 report={'cases':2,'frames':160,'fields':14,'trace_sha256':hashlib.sha256(raw).hexdigest(),
  'rom_sha1':expected[0],'state_sha256':expected[1],'program_addresses':[f'{x:08x}' for x in addresses],
  'scope':'Controlled original live object held callbacks + AnimateSprite CPU calls, usingSheet diagnostics, IRQ masked; not natural HM scene or Game pixel equivalence.'}
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
