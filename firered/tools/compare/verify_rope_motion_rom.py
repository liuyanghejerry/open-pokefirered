#!/usr/bin/env python3
"""Controlled original DIG/Escape Rope vertical calls, not a natural task run."""
import argparse,csv,hashlib,json,os,shutil,struct,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256

def audit(trace):
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==7680
 wrap=lambda v:(v+32768)%65536-32768
 for row in rows:
  d=list(struct.unpack('<16h',bytes.fromhex(row['data'])))
  y,p,s,m,f=[int(row[k]) for k in ('y2','priority','subpriority','mode','fixed')]
  kind=int(row['kind']);moving=1
  if d[0]==0:
   if kind:
    d[1]=-88;y=wrap(y-88);d[2:5]=[p,s,m];f,p,s,m=1,1,0,0
   d[0]=1
  if d[0] in (1,2):
   stage=d[0];delta=4 if kind else -8;y=wrap(y+delta);d[1]=wrap(d[1]+delta)
   threshold=(-16 if stage==1 else 0) if kind else (-16 if stage==1 else -88)
   crossed=d[1]>=threshold if kind else d[1]<=threshold
   if crossed:
    if stage==1:
     if kind:p,s,m=d[2]&3,d[3]&255,d[4]&3
     else:f,p,s,m=1,1,0,0
    else:moving=0
    d[0]+=1
  elif d[0]==3:moving=0
  expected=[y,p,s,m,f,moving]
  actual=[int(row[k]) for k in ('out_y2','out_priority','out_subpriority','out_mode','out_fixed','moving')]
  assert actual==expected,(row,expected)
  assert bytes.fromhex(row['out_data'])==struct.pack('<16h',*d),row
 return len(rows)

def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True)
 p.add_argument('--output',type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='cpu-',dir=out) as tmp:
  tmp=Path(tmp);rom=tmp/'rom.gba';shutil.copyfile(a.rom,rom);binary=tmp/'probe'
  with (out/'build.log').open('w') as log:
   subprocess.run(['cc',str(repo/'tools/compare/rope_motion_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as log:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/'trace.csv')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(out/'trace.csv').read_bytes();samples=audit(trace)
 assert hashlib.sha256(trace).hexdigest()=='beef6b4a5469957901688482b5672cd3dbfd0e0b92733a1d05545245dffc4563'
 assert trace==(repo/'docs/regression-rope-motion-rom/trace.csv').read_bytes()
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(samples=samples,trace_sha256=hashlib.sha256(trace).hexdigest(),rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,departure='0x080857f0',arrival='0x080858a4',runtime_integrated=False,scope=__doc__)
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
