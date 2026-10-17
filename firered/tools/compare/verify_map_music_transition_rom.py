#!/usr/bin/env python3
"""Original BPRE map-music control states/setters; controlled task calls, not natural field scheduler."""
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
   subprocess.run(['cc',str(repo/'tools/compare/map_music_transition_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'trace.csv')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'trace.csv').read_bytes();assert trace==(repo/'docs/regression-map-music-transition-rom/trace.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==2520
 for row in rows:
  v={k:int(value) for k,value in row.items()}
  op=v['op'];state=v['initial_state'];current=301;next_=v['song'];fade=v['speed'];ready=state not in (5,6,7)
  if op==0:
   if state==1:state=2
   elif state==5 and not v['active']:state=0;next_=0
   elif state in (6,7) and not v['active'] and not v['fanfare']:
    if state==7:fade=0
    state=2;current=next_;next_=0
  elif op==1:current=0;next_=0;state=0;fade=0
  elif op==2:current=v['song'];next_=0;state=1
  elif op==3:current=0;next_=0;state=1
  else:
   current=0;next_=0;state=5
   if op in (5,6):next_=v['song'];state=op+1
   if op==6:fade=v['speed']
   assert v['fade_interval']==(v['speed'] if ready else 9),v
  assert [v['current'],v['next'],v['state'],v['fade_in'],v['ready']]==[current,next_,state,fade,int(state not in (5,6,7))],v
 assert hashlib.sha256(trace).hexdigest()=='a33dff0e3033653556cb8b63b79d0c460f17d39ea690f34520580460e326a561'
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,samples=2520,trace_sha256=hashlib.sha256(trace).hexdigest(),functions={'main':'0x0807194c','reset':'0x08071a44','play_new':'0x08071a74','stop':'0x08071a94','fade_out':'0x08071ab4','fade_to':'0x08071aec','fade_to_in':'0x08071b20','ready':'0x08071ba0'},scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
