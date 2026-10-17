#!/usr/bin/env python3
"""Original escape WarpData setter/copy and entry updates, controlled CPU calls."""
import argparse,csv,hashlib,json,os,shutil,struct,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256
HASHES={'trace.csv':'85c09bd70e6299718cb37baa258ad69147c73665bd6abf7d0494ba9c35013981','entry.csv':'f9c44eecc38ff2c0e1acba03ccd814917447b656dbfc9063c6e0728f9094e3c9'}
MAPS={'Route4':(3,22,True),'ViridianForest':(1,0,True),'PalletTown':(3,0,True),'PalletTown_PlayersHouse_1F':(4,0,False),'MtMoon_1F':(1,1,False)}
def signed8(value):return struct.pack('<h',(value+128)%256-128)
def audit(trace,entry=False):
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==(400 if entry else 2112)
 for r in rows:
  raw=bytearray.fromhex(r['before'])
  if entry:
   group,num,outdoor=MAPS[r['source']];dstout=MAPS[r['destination']][2]
   if outdoor and not dstout and r['source']!='ViridianForest':
    raw[:3]=bytes([group,num,255]);raw[4:6]=signed8(int(r['x'])-7);raw[6:8]=signed8(int(r['y'])-7+(int(r['direction'])!=1))
   assert r['dest_before']==r['dest_after'],r
  else:
   if r['kind']=='0':
    raw[:3]=bytes(int(r[k]) for k in ['group','number','id']);raw[4:6]=signed8(int(r['x']));raw[6:8]=signed8(int(r['y']))
   assert raw.hex()==r['destination'],r
  assert raw.hex()==r['escape'],r
 return len(rows)
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True);p.add_argument('--output',type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'));a=p.parse_args()
 repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1;assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 reports={}
 with tempfile.TemporaryDirectory(prefix='cpu-',dir=out) as tmp:
  tmp=Path(tmp);rom=tmp/'rom.gba';shutil.copyfile(a.rom,rom)
  for name,source in [('trace.csv','escape_warp_cpu.c'),('entry.csv','escape_warp_entry_cpu.c')]:
   binary=tmp/source
   with (out/(name+'.build.log')).open('w') as log:
    subprocess.run(['cc',str(repo/'tools/compare'/source),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
   with (out/(name+'.probe.log')).open('w') as log:
    subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out/name)],env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
   trace=(out/name).read_bytes();samples=audit(trace,name=='entry.csv')
   assert trace==(repo/'docs/regression-escape-warp-rom'/name).read_bytes();assert hashlib.sha256(trace).hexdigest()==HASHES[name]
   reports[name]={'samples':samples,'sha256':HASHES[name]}
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1;assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(fixtures=reports,rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,setter='0x080555a0',copy='0x080555e0',entry='0x0805550c',scope=__doc__)
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
