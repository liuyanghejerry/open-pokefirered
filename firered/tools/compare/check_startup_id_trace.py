#!/usr/bin/env python3
"""Audit original snapshot-before-runFrame startup ID traces; no native claim."""
import csv, json, hashlib, sys
from pathlib import Path
path=Path(sys.argv[1]); replay=Path(sys.argv[2]);assert path.read_bytes()==replay.read_bytes()
rows=list(csv.DictReader(path.open()));report={}
def lcg(raw):return (raw*0x41c64e6d+0x6073)&0xffffffff
for name in ['boy','girl','rival']:
 r=[{k:int(v) for k,v in row.items() if k!='case'} for row in rows if row['case']==name]
 assert len(r)==2500 and [a['frame'] for a in r]==list(range(2500))
 seeds=[];ids=[];other=[]
 for a,b in zip(r,r[1:]):
  if a['control']==128 and b['control']==0:
   assert b['rng']==b['generated_lower'];seeds.append({'before':a,'after':b});continue
  raw=a['rng'];calls=None
  for n in range(1,257):
   raw=lcg(raw)
   if raw==b['rng']:calls=n;break
  assert calls is not None,(name,a,b)
  if a['trainer_id']!=b['trainer_id']:
   assert calls==2
   assert b['trainer_id']&65535==b['generated_lower']
   assert b['trainer_id']>>16==lcg(lcg(a['rng']))>>16
   ids.append({'before':a,'after':b,'global_draws':calls,'id_high_draw':2})
  elif calls!=1:other.append({'frame':b['frame'],'calls':calls})
 assert len(ids)==1
 assert len(seeds)==(name!='rival')
 report[name]={'samples':len(r),'seed_events':seeds,'id_events':ids,'other_multi_draw_frames':other}
result={'scope':'Original private BPRE/mGBA snapshots, repeated START/A inputs from pre-existing ready states. Actual ID bytes reconstructed via read8; no full boot, retry, CPU-cycle-exact native Timer1 or native ID parity claim.','samples':len(rows),'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'replay_byte_identical':True,'cases':report}
Path(sys.argv[3]).write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({name:{'id':v['id_events'][0]['after']['trainer_id'],'frame':v['id_events'][0]['after']['frame'],'other_multi_draw_frames':v['other_multi_draw_frames']} for name,v in report.items()}))
