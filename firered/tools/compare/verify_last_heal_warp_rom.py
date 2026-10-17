#!/usr/bin/env python3
"""Original BPRE lastHealLocation eight-byte writes and copy; controlled calls, not natural field scheduler."""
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
   subprocess.run(['cc',str(repo/'tools/compare/last_heal_warp_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'trace.csv')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'trace.csv').read_bytes();assert trace==(repo/'docs/regression-last-heal-warp-rom/trace.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==1088
 native={int(r['id']):r for r in csv.DictReader((repo/'docs/regression-teleport-destination-rom/trace.csv').open())}
 for r in rows:
  expected=bytearray.fromhex(r['before']);id=int(r['id'])
  if r['kind']=='0' and id in native:
   n=native[id];expected[0]=int(n['group']);expected[1]=int(n['num']);expected[2]=255
   expected[4:6]=int(n['x']).to_bytes(2,'little',signed=True)
   expected[6:8]=int(n['y']).to_bytes(2,'little',signed=True)
  assert expected.hex()==r['last_heal'],r
  assert r['destination']==r['last_heal'],r
 assert hashlib.sha256(trace).hexdigest()=='67b93808fb6dde9b84e618e3a14b8a1fe2f1fd80cfb961d499e3087bded2ed78'
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,samples=1088,trace_sha256=hashlib.sha256(trace).hexdigest(),set_last_heal='0x080554cc',set_teleport_warp='0x080554a4',scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
