#!/usr/bin/env python3
"""Read native trainer flags from every normal/buried template's script +2."""
import argparse,hashlib,json,re,struct
from pathlib import Path

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('reference',type=Path);p.add_argument('rom',type=Path);p.add_argument('--check',action='store_true');p.add_argument('--evidence',type=Path);a=p.parse_args()
 root=Path(__file__).resolve().parents[1];rom=a.rom.read_bytes()
 assert hashlib.sha1(rom).hexdigest()=='41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
 names={int(value,0):name.removeprefix('TRAINER_') for name,value in re.findall(r'^#define\s+(TRAINER_\w+)\s+(0x[\da-fA-F]+|\d+)\s*$',(a.reference/'include/constants/opponents.h').read_text(),re.M)}
 headers=json.loads((root/'assets/object_template_headers.json').read_text());records={};templates=0
 groups=json.loads((a.reference/'data/maps/map_groups.json').read_text())
 maps={(group,number):name for group,key in enumerate(groups['group_order']) for number,name in enumerate(groups[key])}
 for header in headers.values():
  for b in header['objects']:
   if struct.unpack_from('<H',bytes(b),12)[0] not in (1,3):continue
   templates+=1;source=b
   if b[2]==255:
    number,group=struct.unpack_from('<HH',bytes(b),12);source=headers[maps[group,number]]['objects'][b[8]-1]
   pointer=struct.unpack_from('<I',bytes(source),16)[0];offset=pointer-0x08000000
   assert 0<=offset<len(rom)-3
   trainer=struct.unpack_from('<H',rom,offset+2)[0]
   records[pointer]={'script':pointer,'trainer_id':trainer,'trainer':names.get(trainer)}
 data=json.dumps([records[k] for k in sorted(records)],separators=(',',':'))+'\n';target=root/'assets/trainer_script_ids.json'
 if a.check:assert target.read_text()==data,'trainer script asset mismatch'
 else:target.write_text(data)
 report={'templates':templates,'unique_scripts':len(records),'unknown_flags':sum(r['trainer'] is None for r in records.values()),'asset_sha256':hashlib.sha256(data.encode()).hexdigest(),'scope':'Exact native +2/+3 little-endian trainer flag bytes for every normal/buried raw header template; dynamic scripts outside this pointer inventory remain unsupported.'}
 if a.evidence:a.evidence.write_text(json.dumps(report,indent=2)+'\n')
 print(json.dumps(report))
if __name__=='__main__':main()
