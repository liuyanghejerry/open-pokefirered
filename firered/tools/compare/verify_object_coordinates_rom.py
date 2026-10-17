#!/usr/bin/env python3
"""Original BPRE coordinate helpers and active camera translation; controlled calls."""
import argparse,csv,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256

def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True)
 p.add_argument('--output',type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2]
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 output=a.output.resolve();output.mkdir(parents=True,exist_ok=True)
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='cpu-',dir=output) as d:
  d=Path(d);rom=d/'rom.gba';shutil.copyfile(a.rom,rom);binary=d/'probe'
  with (output/'build.log').open('w') as f:
   subprocess.run(['cc',str(repo/'tools/compare/object_coordinates_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'coordinates.csv')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'coordinates.csv').read_bytes();assert trace==(repo/'docs/regression-object-coordinates-rom/coordinates.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==12352
 assert hashlib.sha256(trace).hexdigest()=='445edaea094d7b8a2c040b804b876a1c3964267628b7b64637b1372255c9e89d'
 values=[-32768,-32767,-8,-7,0,7,32760,32767]
 for r in rows:
  mode,ix,iy,tx,ty,slot,active,camera=map(int,list(r.values())[:8]);expected=bytearray((b*13+ix*7+iy*3)&255 for b in range(36));expected[0]=(expected[0]&~1)|active
  coords=[3210,-6543,values[ix],values[iy],-17,23]
  if mode==0:coords[4:]=coords[2:4];coords[2:4]=[values[tx],values[ty]]
  if mode==1:coords[2:]=[values[tx],values[ty]]*2
  if mode==2:coords[4:]=coords[2:4]
  if mode==3 and active and camera:coords=[v-values[tx if k%2==0 else ty] for k,v in enumerate(coords)]
  for i,v in enumerate(coords):expected[12+i*2:14+i*2]=(v&65535).to_bytes(2,'little')
  assert expected.hex()==r['bytes'],r
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,samples=12352,trace_sha256=hashlib.sha256(trace).hexdigest(),shift='0x0805f700',set='0x0805f710',still='0x0805f818',camera='0x0805f82c',scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
