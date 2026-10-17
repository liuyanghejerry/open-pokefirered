#!/usr/bin/env python3
"""Preserve all six native sRematches slots, including SKIP and terminators."""
import argparse,hashlib,json,re,struct
from pathlib import Path

def extract(ref):
 text=(ref/'src/vs_seeker.c').read_text();body=text.split('static const struct RematchData sRematches[] = {',1)[1].split('\n};',1)[0]
 rows=[]
 for parties,map_id in re.findall(r'\{\s*\{([^}]+)\}\s*,\s*MAP\(MAP_(\w+)\)\s*\}',body):
  slots=[v.strip().removeprefix('TRAINER_') for v in parties.split(',')];assert 1<=len(slots)<=6
  rows.append({'map':map_id,'slots':slots+[None]*(6-len(slots))})
 assert len(rows)==221 and len({r['slots'][0] for r in rows})==221
 return rows

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('reference',type=Path);p.add_argument('--check',action='store_true');p.add_argument('--rom',type=Path);p.add_argument('--evidence',type=Path);a=p.parse_args()
 rows=extract(a.reference);target=Path(__file__).resolve().parents[1]/'assets/native_rematches.json';data=json.dumps(rows,separators=(',',':'))+'\n'
 if a.check:assert target.read_text()==data,'native rematch asset differs'
 else:target.write_text(data)
 if a.rom:
  rom=a.rom.read_bytes();assert hashlib.sha1(rom).hexdigest()=='41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
  constants=dict((name,int(value,0)) for name,value in re.findall(r'^#define\s+(TRAINER_\w+)\s+(0x[\da-fA-F]+|\d+)\s*$',(a.reference/'include/constants/opponents.h').read_text(),re.M))
  groups=json.loads((a.reference/'data/maps/map_groups.json').read_text());maps={}
  for group,key in enumerate(groups['group_order']):
   for number,name in enumerate(groups[key]):
    meta=json.loads((a.reference/'data/maps'/name/'map.json').read_text());maps[meta['id']]=(group,number)
  expected=bytearray()
  for row in rows:
   for slot in row['slots']:expected.extend(struct.pack('<H',0 if slot is None else 65535 if slot=='SKIP' else constants['TRAINER_'+slot]))
   expected.extend(struct.pack('<HH',*maps['MAP_'+row['map']]))
  offset=rom.find(expected);assert offset>=0 and rom.find(expected,offset+1)<0,'table not unique in retail ROM'
  report={'rows':len(rows),'bytes':len(expected),'rom_address':hex(0x08000000+offset),'table_sha256':hashlib.sha256(expected).hexdigest(),'asset_sha256':hashlib.sha256(data.encode()).hexdigest(),'scope':'All six party IDs, SKIP/zero and map words byte-identical to unique retail table; not natural VS SEEKER task timing'}
  if a.evidence:a.evidence.parent.mkdir(parents=True,exist_ok=True);a.evidence.write_text(json.dumps(report,indent=2)+'\n')
  print(json.dumps(report))
 else:print(f'Native rematches: {len(rows)} rows')
if __name__=='__main__':main()
