#!/usr/bin/env python3
"""Export original object subsprite tables and primary OAM sizes without changing picture data."""
import argparse,json,re,hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def extract(ref):
 text=(ref/'src/data/object_events/object_event_subsprites.h').read_text()
 arrays={}
 for name,body in re.findall(r'const struct Subsprite (\w+)\[\] = \{(.*?)\n\};',text,re.S):
  parts=[]
  for block in re.findall(r'\{(.*?)\}',body,re.S):
   val=lambda k:int(re.search(r'\.'+k+r'\s*=\s*(-?\d+)',block)[1])
   w,h=map(int,re.search(r'\.shape\s*=\s*SPRITE_SHAPE\((\d+)x(\d+)\)',block).groups())
   assert re.search(r'\.size\s*=\s*SPRITE_SIZE\('+str(w)+'x'+str(h)+r'\)',block)
   parts.append(dict(x=val('x'),y=val('y'),width=w,height=h,tile_offset=val('tileOffset'),priority=val('priority')))
  arrays[name]=parts
 tables={}
 for name,body in re.findall(r'const struct SubspriteTable (\w+)\[\] = \{(.*?)\n\};',text,re.S):
  cases=[]
  for count,pointer in re.findall(r'\{(\d+),\s*(\w+)\}',body):
   parts=[] if pointer=='NULL' else arrays[pointer];assert len(parts)==int(count);cases.append(parts)
  tables[name]=cases
 ids=json.loads((ROOT/'assets/object_graphics.json').read_text())
 info=(ref/'src/data/object_events/object_event_graphics_info.h').read_text()
 blocks=dict(re.findall(r'const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\n\};',info,re.S))
 ptr=(ref/'src/data/object_events/object_event_graphics_info_pointers.h').read_text();bindings=[None]*152;seen=set()
 for token,symbol in re.findall(r'\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)',ptr):
  name=re.search(r'\.subspriteTables\s*=\s*(\w+)',blocks[symbol])[1];i=ids[token];seen.add(i)
  bindings[i]=None if name=='NULL' else name
  assert name=='NULL' or name in tables
 assert len(seen)==152
 return dict(graphics=bindings,tables=tables)
def extract_base_oam(ref):
 ids=json.loads((ROOT/'assets/object_graphics.json').read_text())
 info=(ref/'src/data/object_events/object_event_graphics_info.h').read_text()
 blocks=dict(re.findall(r'const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\n\};',info,re.S))
 ptr=(ref/'src/data/object_events/object_event_graphics_info_pointers.h').read_text()
 dimensions=[None]*152
 for token,symbol in re.findall(r'\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)',ptr):
  dimensions[ids[token]]=list(map(int,re.search(r'\.oam\s*=\s*&gObjectEventBaseOam_(\d+)x(\d+)',blocks[symbol]).groups()))
 assert all(dimensions)
 return dimensions
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('decomp',type=Path);p.add_argument('--check',action='store_true');a=p.parse_args()
 data=extract(a.decomp);encoded=json.dumps(data,sort_keys=True,indent=2)+'\n';target=ROOT/'assets/object_subsprites.json'
 base=json.dumps(extract_base_oam(a.decomp),indent=2)+'\n';base_path=ROOT/'assets/object_base_oam.json'
 if a.check:
  assert target.read_text()==encoded
  assert base_path.read_text()==base
 else:
  target.write_text(encoded)
  base_path.write_text(base)
 print(json.dumps(dict(graphics=len(data['graphics']),tables=len(data['tables']),cases=sum(map(len,data['tables'].values())),parts=sum(len(c) for t in data['tables'].values() for c in t),sha256=hashlib.sha256(encoded.encode()).hexdigest())))
if __name__=='__main__':main()
