#!/usr/bin/env python3
"""Extract all native graphics-info dimensions used by object visibility."""
import argparse,json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def extract(decomp):
 source=(decomp/'src/data/object_events/object_event_graphics_info.h').read_text()
 definitions={}
 for name,body in re.findall(r'const struct ObjectEventGraphicsInfo (\w+)\s*=\s*\{(.*?)\};',source,re.S):
  definitions[name]=[int(re.search(r'\.'+field+r'\s*=\s*(\d+)',body)[1]) for field in ('width','height')]
 ids=json.loads((ROOT/'assets/object_graphics.json').read_text())
 pointers=(decomp/'src/data/object_events/object_event_graphics_info_pointers.h').read_text()
 dimensions=[None]*152
 for token,name in re.findall(r'\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&?(\w+)',pointers):
  if token in ids and ids[token]<152:dimensions[ids[token]]=definitions[name]
 assert all(d and all(v>0 for v in d) for d in dimensions)
 return dimensions
def main():
 parser=argparse.ArgumentParser(description=__doc__)
 parser.add_argument('--decomp',type=Path,required=True);parser.add_argument('--check',action='store_true')
 args=parser.parse_args();content=json.dumps(extract(args.decomp),separators=(',',':'))+'\n'
 path=ROOT/'assets/object_dimensions.json'
 if args.check:assert path.read_text()==content,'object dimensions are stale'
 else:path.write_text(content)
 print('verified' if args.check else 'wrote','152 native object dimensions')
if __name__=='__main__':main()
