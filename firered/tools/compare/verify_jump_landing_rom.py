#!/usr/bin/env python3
"""Original BPRE jump selection, animation programs and actual impact art."""
import argparse,csv,hashlib,json,os,shutil,struct,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256
TEMPLATES=[0x083a5648,0x083a5698,0x083a583c,0x083a58e0,0x083a59a4]
NAMES=['dust','jump_tall_grass','jump_big_splash','jump_small_splash','jump_long_grass']
SIZES=[(16,8,3),(16,8,4),(16,16,4),(16,8,3),(16,16,6)]
DURATIONS=[[8,8,8],[8,8,8,8],[8,8,8,8],[4,4,4],[4,4,8,8,8,8]]
FIXTURE_SHA256={
 'selection.csv':'4a2f65e53e5260e10501440b3d687f8356eca68fb315a2b35044910a88f1b085',
 'animations.csv':'fda11f7246205fee6882b4c33efb5d2c2cddc265aaae1f08e82fd4b0f3e96571',
}
def linear_frame(raw,w,h):
 out=bytearray()
 for y in range(h):
  for x in range(0,w,2):
   o=((y//8)*(w//8)+(x//8))*32+(y%8)*4+(x%8)//2
   b=raw[o];out.append((b&15)<<4|b>>4)
 return bytes(out)
def main():
 p=argparse.ArgumentParser(description=__doc__)
 for n in ('rom','state','output'):p.add_argument('--'+n,type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 rom=a.rom.read_bytes();assert hashlib.sha1(rom).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='cpu-',dir=out) as tmp:
  tmp=Path(tmp);copy=tmp/'rom.gba';shutil.copyfile(a.rom,copy);binary=tmp/'probe'
  with (out/'build.log').open('w') as f:
   subprocess.run(['cc',str(repo/'tools/compare/jump_landing_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(copy),str(a.state.resolve()),str(out)],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(copy.read_bytes()).hexdigest()==ROM_SHA1
 hashes={}
 for name,count in [('selection.csv',1024),('animations.csv',405)]:
  raw=(out/name).read_bytes();assert raw==(repo/'docs/regression-jump-landing-rom'/name).read_bytes()
  assert len(list(csv.DictReader(raw.decode().splitlines())))==count;hashes[name]=hashlib.sha256(raw).hexdigest()
  assert hashes[name]==FIXTURE_SHA256[name]
 assets={}
 for template,name,(w,h,count),durations in zip(TEMPLATES,NAMES,SIZES,DURATIONS):
  off=template-0x08000000
  tag=struct.unpack_from('<H',rom,off+2)[0];assert tag==(4101 if name in ['jump_tall_grass','jump_long_grass'] else 4100)
  oam=struct.unpack_from('<I',rom,off+4)[0]-0x08000000
  attr0,attr1=struct.unpack_from('<HH',rom,oam)
  assert ((attr0>>14)&3,(attr1>>14)&3)==((1,0) if h==8 else (0,1)),name+' OAM dimensions'
  anims,pics=struct.unpack_from('<II',rom,off+8);assert struct.unpack_from('<I',rom,off+20)[0]==0x080dcce1
  program=struct.unpack_from('<I',rom,anims-0x08000000)[0]-0x08000000
  commands=[struct.unpack_from('<HH',rom,program+i*4) for i in range(count)]
  assert commands==list(enumerate(durations)),(name,commands)
  assert struct.unpack_from('<H',rom,program+count*4)[0]==0xffff
  frames=[];addresses=[]
  for i in range(count):
   ptr,size=struct.unpack_from('<IH',rom,pics-0x08000000+i*8);assert size==w*h//2
   frame=rom[ptr-0x08000000:ptr-0x08000000+size];frames.append(linear_frame(frame,w,h));addresses.append(hex(ptr))
  raw=b''.join(frames);assert raw==(repo/'assets/field_effects'/(name+'.bin')).read_bytes(),name+' ROM image-table mismatch'
  assets[name]=dict(template=hex(template),pics=addresses,bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),palette_tag=tag,durations=durations,animation_program=hex(program+0x08000000))
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,selection_function='0x08067f2c',selection_samples=1024,animation_samples=405,fixture_sha256=hashes,assets=assets,scope='Controlled original selection/AnimateSprite and ROM pic table assets, not native natural full callback scheduling.')
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
