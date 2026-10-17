#!/usr/bin/env python3
"""Extract TM/HM descriptions through the retail gItems pointers.

The unused description_english rows are also present in the ROM, so a text
substring match alone cannot select the description used by ItemId_GetDescription.
"""
import hashlib
import json
from pathlib import Path
import re
import struct

ROOT=Path(__file__).resolve().parents[2]
REF=Path('/tmp/open-pokefirered-audit-reference')
OUT=ROOT/'firered/assets/teachy_tv_native'
sha=lambda b:hashlib.sha256(b).hexdigest()
rom=(ROOT/'assets/Pokemon - Fire Red.GBA').read_bytes()
assert sha(rom)=='3d0c79f1627022e18765766f6cb5ea067f6b5bf7dca115552189ad65a5c3a8ac'
cmap={}
for line in (REF/'charmap.txt').read_text().splitlines():
 m=re.match(r"^('(?:\\.|[^'])*')\s*=\s*([0-9A-Fa-f ]+)",line)
 if m:cmap[m[1][1:-1].replace("\\'", "'")]=bytes.fromhex(m[2])
def encode(text):
 out=bytearray();i=0
 while i<len(text):
  if text[i]=='\\':out+=cmap[text[i:i+2]];i+=2
  else:out+=cmap[text[i]];i+=1
 return bytes(out)+b'\xff'
items=json.loads((REF/'src/data/items.json').read_text())['items']
name=encode(items[1]['english']);bases=[];at=rom.find(name)
while at>=0:
 base=at-44
 if base>=0 and all(int.from_bytes(rom[base+i*44+14:base+i*44+16],'little')==i for i in range(1,13)):bases.append(base)
 at=rom.find(name,at+1)
assert len(bases)==1
base=bases[0]
moves=dict(re.findall(r'const u8 gMoveDescription_(\w+)\[\] = _\("((?:\\.|[^"\\])*)"\);',(REF/'src/move_descriptions.c').read_text()))
blob=bytearray();index=bytearray();rows=[]
for item in range(289,347):
 row=items[item];source=moves[row['moveId']]
 field=base+item*44+20;address=int.from_bytes(rom[field:field+4],'little');offset=address-0x08000000
 assert 0<=offset<len(rom)
 raw=rom[offset:rom.index(255,offset)+1]
 assert raw==encode(source),(item,row['moveId'])
 rows.append({'item':item,'name':row['itemId'],'move':row['moveId'],'symbol':'gMoveDescription_'+row['moveId'],'item_pointer_field_offset':field,'rom_address':hex(address),'rom_offset':offset,'offset':len(blob),'length':len(raw),'sha256':sha(raw),'text':source})
 index+=struct.pack('<HH',len(blob),len(raw));blob+=raw
assert len(rows)==58 and len(index)==58*4
outputs={'tm_descriptions.bin':bytes(blob),'tm_descriptions.index.bin':bytes(index)}
for name,raw in outputs.items():(OUT/name).write_bytes(raw)
manifest={'schema':'retail-tm-hm-descriptions-1','rom_sha256':sha(rom),'item_table_address':hex(base+0x08000000),'item_record_size':44,'description_pointer_offset':20,'selection':'Original gItems[289..346].description pointers; independently encoded src/move_descriptions.c symbols must match all58 pointer targets.','original_sources':{p:sha((REF/p).read_bytes()) for p in ['include/item.h','src/item.c','src/data/items.json','src/data/items.json.txt','src/move_descriptions.c','charmap.txt']},'rows':rows,'outputs':{name:{'bytes':len(raw),'sha256':sha(raw)} for name,raw in outputs.items()}}
(OUT/'tm_descriptions.manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(json.dumps({'items':len(rows),'outputs':manifest['outputs'],'manifest_sha256':sha((OUT/'tm_descriptions.manifest.json').read_bytes())}))
