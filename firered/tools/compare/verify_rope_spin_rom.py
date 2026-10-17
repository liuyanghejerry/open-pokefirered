#!/usr/bin/env python3
"""Controlled original SpinObjectEvent; no Sprite callbacks or Quest Log playback."""
import argparse,csv,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256
TRACE_SHA256='860119461fc5b3185f54cbbf00bed8014e55eb0374205b70866c1e61b959be54'

def audit(trace):
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==2880
 for row in rows:
  v={k:int(s) for k,s in row.items()};delay=v['delay'];turns=v['turns'];held=v['held'];finished=v['finished'];act=29;d1=123;d2=456;result=v['direction']
  if not held or finished:
   if held and finished:held=0;finished=0;act=255;d1=d2=0
   if delay:delay=(delay-1+32768)%65536-32768
   if not delay:
    result=[1,3,4,2,1][v['direction']]
    if not v['single']:held=1;finished=0;act=result-1;d2=0
    if turns<12:turns=(turns+1+32768)%65536-32768
    shift=turns&255;delay=12>>shift if shift<32 else 0
  assert [v[k] for k in ['out_delay','out_turns','result','out_held','out_finished','action','out_direction','sprite_data1','sprite_data2']]==[delay,turns,result,held,finished,act,v['direction'],d1,d2],row
 return len(rows)

def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True);p.add_argument('--output',type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='cpu-',dir=out) as tmp:
  tmp=Path(tmp);rom=tmp/'rom.gba';shutil.copyfile(a.rom,rom);binary=tmp/'probe'
  with (out/'build.log').open('w') as log:
   subprocess.run(['cc',str(repo/'tools/compare/rope_spin_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as log:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/'trace.csv')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(out/'trace.csv').read_bytes();samples=audit(trace)
 assert hashlib.sha256(trace).hexdigest()==TRACE_SHA256
 assert trace==(repo/'docs/regression-rope-spin-rom/trace.csv').read_bytes()
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(samples=samples,trace_sha256=TRACE_SHA256,rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,spin='0x0808576c',runtime_integrated=False,scope=__doc__)
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
