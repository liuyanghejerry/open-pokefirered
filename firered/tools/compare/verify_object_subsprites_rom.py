#!/usr/bin/env python3
"""Original BPRE object graphics bindings and subsprite storage; controlled task calls, not natural field scheduler."""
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
   subprocess.run(['cc',str(repo/'tools/compare/object_subsprites_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'trace.csv')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'trace.csv').read_bytes();assert trace==(repo/'docs/regression-object-subsprites/trace.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==1479
 data=json.loads((repo/'assets/object_subsprites.json').read_text())
 assert hashlib.sha256((repo/'assets/object_subsprites.json').read_bytes()).hexdigest()=='5df0e044ab1c8446cdf98773c9f75ea7163ab9499deb700e278ae676f6f70231'
 for row in rows:
  v={k:int(value) for k,value in row.items()};name=data['graphics'][v['graphics']]
  parts=data['tables'][name][v['table']] if name else []
  assert len(parts)==v['count'],v
  if parts:
   part=parts[v['part']]
   assert [part[k] for k in ('x','y','width','height','tile_offset','priority')]==[v[k] for k in ('x','y','width','height','tile_offset','priority')],v
 assert hashlib.sha256(trace).hexdigest()=='bb91d9838367f2131191a48441cbd7080dcb64aa95242160a3c40f532264f7ee'
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,rows=1479,graphics=152,tables=9,cases=54,unique_parts=318,trace_sha256=hashlib.sha256(trace).hexdigest(),graphics_info='0x0805f2c8',scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
