#!/usr/bin/env python3
"""Original BPRE Sprite table writes, FireRed long-grass no-op and primary OAM geometry/tile bytes; controlled function calls, not natural field scheduler."""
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
   subprocess.run(['cc',str(repo/'tools/compare/object_subsprite_state_cpu.c'),'-o',str(binary),'-I'+str(a.mgba_root/'include'),'-L'+str(lib),'-Wl,-rpath-link,'+str(lib),'-lmgba'],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  with (output/'probe.log').open('w') as f:
   subprocess.run([str(binary),str(rom),str(a.state.resolve()),str(output/'trace.csv'),str(output/'primary.csv'),str(output/'primary-tiles.bin')],env=env,stdout=f,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==ROM_SHA1
 trace=(output/'trace.csv').read_bytes();assert trace==(repo/'docs/regression-subsprite-state/trace.csv').read_bytes()
 rows=list(csv.DictReader(trace.decode().splitlines()));assert len(rows)==66048
 tables=[1,1,1,1,2,1,2,1,2,1,2,1,2,0,0,1]
 priorities=[2,2,2,2,1,2,1,2,1,2,1,2,1,0,0,2]
 for row in rows:
  v={k:int(value) for k,value in row.items()};previous=v['previous'];current=(previous+5)&15
  packed=current|(previous<<4);table=v['table_byte'];oam=v['oam_byte']
  if v['operation']==0 and not v['fixed']:
   if v['current_tile']!=15 and v['previous_tile']!=15:
    current=v['current_tile'];previous=current if current else previous;packed=current|(previous<<4)
   table=(table&192)|tables[previous];oam=(oam&243)|(priorities[previous]<<2)
  if v['operation']==1:packed=0x43
  assert (packed,table,oam)==(v['result_elevations'],v['result_table_byte'],v['result_oam_byte']),v
 assert hashlib.sha256(trace).hexdigest()=='2fbb9f9878f8c4529527a586b5220ecc22b98d556367eaf78ebe05dac771acb2'
 primary=(output/'primary.csv').read_bytes();assert primary==(repo/'docs/regression-subsprite-state/primary.csv').read_bytes()
 assert hashlib.sha256(primary).hexdigest()=='fcae64bb7d672212da60a9e601e6715413603b184f9650448da916c34cf67f99'
 dimensions=json.loads((repo/'assets/object_base_oam.json').read_text())
 primary_rows=list(csv.DictReader(primary.decode().splitlines()));assert len(primary_rows)==152
 for row in primary_rows:assert dimensions[int(row['graphics'])]==[int(row['width']),int(row['height'])],row
 tiles=(output/'primary-tiles.bin').read_bytes();assert tiles==(repo/'docs/regression-subsprite-state/primary-tiles.bin').read_bytes()
 assert hashlib.sha256(tiles).hexdigest()=='760663c17be1551efedde9f8e62c2dcdff65878c345464bc8c281c7a1b49c349'
 assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
 assert hashlib.sha256(a.state.read_bytes()).hexdigest()==STATE_SHA256
 report=dict(rom_sha1=ROM_SHA1,state_sha256=STATE_SHA256,rows=66048,elevation_write_rows=65536,long_grass_rows=512,primary_oam_rows=152,primary_sha256=hashlib.sha256(primary).hexdigest(),primary_tiles_sha256=hashlib.sha256(tiles).hexdigest(),trace_sha256=hashlib.sha256(trace).hexdigest(),elevation_update='0x080681ec',long_grass_table='0x08068154',long_grass_predicate='0x08059f4c',scope=__doc__)
 (output/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
