#!/usr/bin/env python3
"""Verify native Oak callbacks/animation on an isolated BPRE copy; fixtures are read-only.

Controlled Pallet scene variable triggers the original map script. Original
script/task/sprite callbacks execute normally; no opcode or action injection.
"""
import argparse,csv,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path

def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--rom',type=Path,required=True);p.add_argument('--state',type=Path,required=True)
 p.add_argument('--output',type=Path,required=True);p.add_argument('--mgba',type=Path,default=Path('/tmp/mgba-headless'))
 a=p.parse_args();repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 fingerprint=lambda:(hashlib.sha1(a.rom.read_bytes()).hexdigest(),hashlib.sha256(a.state.read_bytes()).hexdigest())
 expected=('41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc','c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b')
 assert fingerprint()==expected
 with tempfile.TemporaryDirectory(prefix='npc-clock-',dir=out) as temp:
  rom=Path(temp)/'rom.gba';shutil.copyfile(a.rom,rom)
  with (out/'probe.log').open('w') as log:
   subprocess.run([str(a.mgba),str(rom),str(repo/'tools/mgba/npc_animation_timeline_probe.lua')],
    env=dict(os.environ,MOVE_STATE=str(a.state.resolve()),MOVE_OUT=str(out)),stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
  assert hashlib.sha1(rom.read_bytes()).hexdigest()==expected[0]
 assert fingerprint()==expected
 raw=(out/'animation.csv').read_bytes()
 assert raw==(repo/'docs/regression-npc-animation-rom/oak-animation.csv').read_bytes(),'native animation timeline differs'
 rows=list(csv.DictReader(raw.decode().splitlines()))
 assert [int(row['frame']) for row in rows]==list(range(3,251))
 old=list(csv.DictReader((repo/'docs/regression-driver-timeline-rom/oak-timeline.csv').read_text().splitlines()))
 assert [{key:row[key] for key in old[0]} for row in rows]==old,'existing held-driver/coordinate trace differs'
 report={'frames':len(rows),'animation_fields':9,'trace_sha256':hashlib.sha256(raw).hexdigest(),
  'rom_sha1':expected[0],'state_sha256':expected[1],'scope':'Controlled Pallet map variable triggers native Oak script/tasks/sprite callbacks and animation; not natural new-game storyline or pixel comparison.'}
 (out/'verification.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
