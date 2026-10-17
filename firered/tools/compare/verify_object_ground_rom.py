#!/usr/bin/env python3
"""Verify immutable original BPRE ground pass, covering-state and filter fixtures."""
import argparse,csv,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
from verify_object_animation_rom import ROM_SHA1,STATE_SHA256
FIXTURES={
 'phases.csv':(3072,'907b4e63c2ba31776b5026984406adf0d5a9810406419bcdce66fb7d21d6ee8d'),
 'filters.csv':(512,'a6b5cd45b22fd109400bc25b2d62c43603ad6359804bceaff2c761974a9f5d53'),
 'covering.csv':(20480,'5ed4c53c08dd85523bc5fda92125b08f2e125efb03fbf196582ab183a22df2a7'),
}

def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ('rom','state','output'):p.add_argument('--'+name,type=Path,required=True)
 p.add_argument('--mgba-root',type=Path,default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 lib=a.mgba_root/'lib/x86_64-linux-gnu';env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+':'+os.environ.get('LD_LIBRARY_PATH',''))
 with tempfile.TemporaryDirectory(prefix='ground-',dir=out) as temp:
  temp=Path(temp);rom=temp/'rom.gba';binary=temp/'probe';shutil.copyfile(a.rom,rom)
  with (out/'build.log').open('w') as f:
   subprocess.run(['cc',str(repo/'tools/compare/object_ground_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (out/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(out)],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 for name,(count,digest) in FIXTURES.items():
  raw=(out/name).read_bytes()
  assert hashlib.sha256(raw).hexdigest()==digest
  assert raw==(repo/'docs/regression-object-ground-rom'/name).read_bytes()
  assert len(list(csv.DictReader(raw.decode().splitlines())))==count
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,functions=dict(spawn='0x080687f0',begin='0x0806883c',finish='0x08068890',metatile_update='0x08067c24',cover_filter='0x0806879c',puddle_filter='0x080687d4'),fixtures=FIXTURES,scope='Controlled original ground passes on invisible camera objects suppress visual creation but execute real detectors. Compare only owned gate/cover fields and behavior caches; reflection and remaining effect rendering/scheduling are not covered.')
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
