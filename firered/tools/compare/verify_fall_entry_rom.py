#!/usr/bin/env python3
"""Controlled BPRE fall entry callbacks 1/2 and finish 7; not natural field scheduling."""
import argparse,csv,hashlib,json,os,shutil,struct,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256
TRACE_SHA256 = 'eea969a4de619b4f69950f7c5b1916ae4fa174af8d6c85d2f533013158e6da87'

FINISH_SHA256 = '45108040bf5b2a32b38158d0f9c710b82c7dea3cf6a8fbb2954fa93f036af3b1'

def audit(trace):
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==9264,len(rows)
 counts={};wrap=lambda v:(v+32768)%65536-32768
 for index,r in enumerate(rows):
  n=lambda name:int(r[name]);assert n('case')==index
  phase=n('phase');counts[phase]=counts.get(phase,0)+1
  data=list(struct.unpack('<16h',bytes.fromhex(r['data'])))
  flags,priority,packed,action,sd2,prevent,camera=n('flags'),n('priority'),n('packed'),n('action'),n('sprite_data2'),n('prevent_step'),123
  ret=0
  if phase==1:
   data[4]=packed>>6;data[0]=wrap(data[0]+1)
   if not flags&(2|64):
    if flags&1 and flags&256:flags&=~256
    flags=(flags|64)&~128;action=n('direction')-1;sd2=0
   flags|=(1<<13)|(1<<26)
   priority=(priority&0xf3)|4;packed=(packed&63)|128
   prevent,camera,ret=1,2,1
  elif phase==2:
   if n('palette')!=1:data[0]=wrap(data[0]+1)
  else:raise AssertionError(phase)
  expected=[ret,flags,priority,packed,action,sd2,prevent,camera]
  actual=[n(k) for k in ['ret','out_flags','out_priority','out_packed','out_action','out_sprite_data2','out_prevent_step','out_camera_data1']]
  assert expected==actual,(index,expected,actual)
  assert struct.pack('<16h',*data)==bytes.fromhex(r['out_data']),(index,data,r['out_data'])
 assert counts=={1:8240,2:1024},counts
 return counts


def audit_finish(trace):
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==32,len(rows)
 for index,r in enumerate(rows):
  n=lambda k:int(r[k]);assert n('case')==index
  hit=n('group')==1 and n('map') in (86,87) and n('water')==1
  assert n('behavior')==(21 if n('water') else 0)
  assert n('var_out')==(1 if hit else n('var_initial'))
  assert n('out_avatar_flags')==((n('avatar_flags')&224)|8 if hit else n('avatar_flags'))
  assert n('out_transition_flags')==0
  used=int(r['sprites_in_use'],16)
  free=next(i for i in range(63,-1,-1) if not (used>>i)&1)
  assert n('out_field_effect_id')==(free if hit and not n('already_surfing') else n('field_effect_id'))
  actual=[n(k) for k in ['ret','out_prevent_step','out_controls_lock','out_camera_data1','out_pan_x','out_pan_y','out_pan_callback','out_help','out_task_active']]
  assert actual==[0,0,0,1,0,32,0x0805ae75,22 if hit else 0,0],(index,actual)
  assert r['out_data']==r['data']
 return len(rows)

def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True);p.add_argument('--output',type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'));a=p.parse_args()
 repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='fall-entry-',dir=out) as tmp:
  tmp=Path(tmp);rom=tmp/'rom.gba';shutil.copyfile(a.rom,rom);binary=tmp/'probe'
  with (out/'build.log').open('w') as log:
   subprocess.run(['cc',str(repo/'tools/compare/fall_entry_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as log:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/'trace.csv')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
  binary=tmp/'finish-probe'
  with (out/'finish-build.log').open('w') as log:
   subprocess.run(['cc',str(repo/'tools/compare/fall_finish_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'finish-probe.log').open('w') as log:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/'finish.csv')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=60)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 finish=(out/'finish.csv').read_bytes();finish_count=audit_finish(finish)
 assert hashlib.sha256(finish).hexdigest()==FINISH_SHA256
 assert finish==(repo/'docs/regression-fall-entry-rom/finish.csv').read_bytes()
 trace=(out/'trace.csv').read_bytes();counts=audit(trace);digest=hashlib.sha256(trace).hexdigest()
 assert digest==TRACE_SHA256,(digest,TRACE_SHA256)
 assert trace==(repo/'docs/regression-fall-entry-rom/trace.csv').read_bytes()
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 result={'status':'pass','counts':counts,'samples':sum(counts.values()),'trace_sha256':digest,'finish_samples':finish_count,'finish_sha256':FINISH_SHA256,'scope':__doc__,'native_scheduler_equivalent':False}
 (out/'verification.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
if __name__=='__main__':main()
