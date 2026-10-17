#!/usr/bin/env python3
"""Strictly reproduce controlled original get-on/off-surf held callbacks.
Read-only state and isolated ROM copy; no opcode patch or fixture update.
This is not a natural Surf task scene or same-screen pixel comparison.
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
 for image,word in [(9,32),(10,32),(11,32),(11,96)]:
  program=struct.pack('<hHhH',image,word,-2,0)
  offset=data.find(program);assert offset>=0
  addresses.append(0x08000000+offset)
 (out/'programs.txt').write_text(''.join(f'{x:08x}\n' for x in addresses))
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='surf-cpu-',dir=out) as temp:
  temp=Path(temp);rom=temp/'rom.gba';shutil.copyfile(a.rom,rom);binary=temp/'probe'
  with (out/'build.log').open('w') as log:
   subprocess.run(['cc',str(repo/'tools/compare/surf_jump_animation_cpu.c'),'-o',str(binary),
    '-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],
    env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as log:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/'programs.txt'),str(out/'trace.csv')],
    env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==expected[0]
 assert fingerprint()==expected
 raw=(out/'trace.csv').read_bytes();assert raw==(repo/'docs/regression-surf-animation-rom/trace.csv').read_bytes(),'native Surf fixture differs'
 rows=list(csv.DictReader(raw.decode().splitlines()));assert len(rows)==320
 for case in range(8):
  chosen=[{k:int(v) for k,v in r.items()} for r in rows if int(r['case'])==case]
  assert [r['frame'] for r in chosen]==list(range(1,41))
  assert next(r['frame'] for r in chosen if r['finished'])==32
  assert next(r['frame'] for r in chosen if r['paused'])==32
  direction=case%4;dx,dy=[(0,1),(0,-1),(-1,0),(1,0)][direction]
  assert all(r['number']==20+direction and r['image']==[9,10,11,11][direction] and r['h_flip']==int(direction==3) for r in chosen)
  for r in chosen:
   distance=min((r['frame']+1)//2,16)
   assert (r['x_offset'],r['y_offset'])==(dx*distance,dy*distance)
  assert all(r['delay']==1 and r['jump_z']==0 for r in chosen[31:])
 report={'cases':8,'frames':320,'fields':15,'trace_sha256':hashlib.sha256(raw).hexdigest(),
  'rom_sha1':expected[0],'state_sha256':expected[1],'program_addresses':[f'{x:08x}' for x in addresses],
  'scope':'Controlled original held callbacks + AnimateSprite CPU calls; animation and sprite displacement/high arc, usingSheet diagnostic; not natural Surf task scene or pixel equivalence.'}
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
