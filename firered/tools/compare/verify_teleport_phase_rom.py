#!/usr/bin/env python3
"""Original BPRE TELEPORT owned scalar phases; controlled task calls, not natural field scheduler."""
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
   subprocess.run(['cc',str(repo/'tools/compare/teleport_phase_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'trace.csv')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'trace.csv').read_bytes();assert trace==(repo/'docs/regression-teleport-phase-rom/trace.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==3048
 assert hashlib.sha256(trace).hexdigest()=='6c8a670cfbefe3190d31dd27650bf424c9f1bdd897200217a1030802da4fb230'
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,samples=3048,trace_sha256=hashlib.sha256(trace).hexdigest(),departure_spin='0x08085bd0',departure_rise='0x08085c60',arrival_descent='0x08085e98',arrival_spin='0x08085f9c',scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
