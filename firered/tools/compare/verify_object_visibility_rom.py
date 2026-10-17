#!/usr/bin/env python3
"""Verify immutable original BPRE object visibility and dimension fixtures."""
import argparse,csv,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256
FIXTURES={
 'dimensions.csv':(152,'4aa35e920237fad7d06d7ed7a19a74afa9a3861a63c7cd4fecd48773914a0c00'),
 'visibility.csv':(24960,'bc7895ad228ef36b31fbc24a2e20ee5684cea4d0e1a0283249ac0866c7417484'),
}
def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ('rom','state','output'):p.add_argument('--'+name,type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='visibility-',dir=out) as temp:
  temp=Path(temp);rom=temp/'rom.gba';binary=temp/'probe';shutil.copyfile(a.rom,rom)
  with (out/'build.log').open('w') as f:
   subprocess.run(['cc',str(repo/'tools/compare/object_visibility_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out)],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 for name,(count,digest) in FIXTURES.items():
  raw=(out/name).read_bytes()
  assert hashlib.sha256(raw).hexdigest()==digest
  assert raw==(repo/'docs/regression-object-visibility-rom'/name).read_bytes()
  assert len(list(csv.DictReader(raw.decode().splitlines())))==count
 dimensions=json.loads((repo/'assets/object_dimensions.json').read_text())
 for r in csv.DictReader((out/'dimensions.csv').open()):
  assert dimensions[int(r['graphics'])]==[int(r['width']),int(r['height'])]
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,functions=dict(visibility='0x080679f8',offscreen='0x08067a10',sprite_visibility='0x08067b0c',graphics_info='0x0805f2c8'),fixtures=FIXTURES,scope='Controlled original-function calls, six native geometry classes, signed sprite/camera offsets, hide and old offscreen bits, ship-map boundary. Not complete native callback scheduling or Quest Log recording.')
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
