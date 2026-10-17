#!/usr/bin/env python3
"""Original BPRE TELEPORT arrival initialization and weather gate; controlled task calls, not natural field scheduler."""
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
   subprocess.run(['cc',str(repo/'tools/compare/teleport_initialization_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'trace.csv')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'trace.csv').read_bytes();assert trace==(repo/'docs/regression-teleport-phase-rom/initialization.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==764
 # Independent original-source arithmetic, before accepting the Rust fixture.
 for row in rows:
  v={k:int(value) for k,value in row.items() if k!='data'}
  ready=v['weather']!=1
  assert v['ready']==ready
  y2=-(v['y']-v['corner']+v['offset']) if ready else 37
  assert v['y2']==(y2+32768)%65536-32768
  assert v['invisible']==(not ready)
  data=[0]*16
  if ready:
   data[0]=1;data[1]=8;data[2]=1;data[14]=v['mode'];data[15]=v['direction']
  assert bytes.fromhex(row['data'])==b''.join(x.to_bytes(2,'little',signed=True) for x in data)
 assert hashlib.sha256(trace).hexdigest()=='63babd93f2bfd21ed25ec52e219dc7e912b3081d902bf19b1a7a69c9ac00ce18'
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,samples=764,trace_sha256=hashlib.sha256(trace).hexdigest(),arrival_initialization='0x08085e0c',weather_predicate='0x0807aa70',scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
