#!/usr/bin/env python3
"""Original BPRE animation-control helpers; controlled calls, not full scheduling."""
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
   subprocess.run(['cc',str(repo/'tools/compare/object_animation_control_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'control.csv')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'control.csv').read_bytes();assert trace==(repo/'docs/regression-object-animation-control-rom/control.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==4096
 assert hashlib.sha256(trace).hexdigest()=='7f28129af01092a1d63fb0e2b454623f0e0a363eee1d37a5ed8de66fb72b3a36'
 assert {(int(r['mode']),int(r['control']),int(r['sprite_before'])) for r in rows}=={(m,c,b) for m in range(4) for c in range(4) for b in range(256)}
 for r in rows:
  mode,control,byte,flags,out=map(int,r.values());expected_flags=0x96a5b135|(control&1)<<10|(control>>1)<<11;expected=byte
  for action in ([0],[1],[1,0],[0,1])[mode]:
   if action==0 and expected_flags&(1<<10):expected|=64
   if action==1 and expected_flags&(1<<11):expected&=~64;expected_flags&=~0xc00
  assert (flags,out)==(expected_flags,expected),r
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,samples=4096,inputs=1024,trace_sha256=hashlib.sha256(trace).hexdigest(),pause='0x080679ac',enable='0x080679c8',scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
