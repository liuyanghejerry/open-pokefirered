from pathlib import Path
import json,struct,re,hashlib,itertools
import argparse
parser=argparse.ArgumentParser(description="Verify all original map headers and popup floor and weather bytes against BPRE rev0.")
parser.add_argument('--rom',type=Path,required=True)
parser.add_argument('--reference',type=Path,required=True)
parser.add_argument('--assets',type=Path,required=True)
parser.add_argument('--report',type=Path,required=True)
args=parser.parse_args();ref=args.reference;rom=args.rom.read_bytes();BASE=0x08000000
assert hashlib.sha1(rom).hexdigest()=='41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
constants={}
for p in (ref/'include/constants').glob('*.h'):
 for k,v in re.findall(r'^#define\s+(\w+)\s+(0x[0-9a-fA-F]+|\d+)\b',p.read_text(),re.M):constants[k]=int(v,0)
sections=json.loads((ref/'src/data/region_map/region_map_sections.json').read_text())['map_sections'];constants.update({s['id']:i for i,s in enumerate(sections)})
layouts=json.loads((ref/'data/layouts/layouts.json').read_text())['layouts'];ids={x['id']:i+1 for i,x in enumerate(layouts) if x}
groups=json.loads((ref/'data/maps/map_groups.json').read_text());headers={}
def u32(off):return struct.unpack_from('<I',rom,off)[0]
def candidates(name):
 d=json.loads((ref/'data/maps'/name/'map.json').read_text());layout=d['layout'];layout=layout[0] if isinstance(layout,list) else layout;lid=ids[layout];ptr=u32(0x0834eb8c-BASE+(lid-1)*4)
 flags=int(d['allow_escaping'])|(int(d['allow_running'])<<1)|(int(d['show_map_name'])<<2)
 tail=struct.pack('<HH6BbB',constants[d['music']],lid,constants[d['region_map_section']],int(d['requires_flash']),constants[d['weather']],constants[d['map_type']],int(d['allow_cycling']),flags,d['floor_number'],constants[d['battle_scene']])
 headers[name]=(ptr,tail,d['floor_number']);hits=[];needle=struct.pack('<I',ptr);pos=rom.find(needle)
 while pos>=0:
  if pos%4==0 and rom[pos+16:pos+28]==tail:hits.append(BASE+pos)
  pos=rom.find(needle,pos+1)
 return hits
link=groups[groups['group_order'][0]];choices=[candidates(n) for n in link];assert all(choices);group0=[]
for combo in itertools.product(*choices):
 needle=struct.pack('<'+'I'*len(combo),*combo);pos=rom.find(needle)
 while pos>=0:
  if pos%4==0:group0.append(BASE+pos)
  pos=rom.find(needle,pos+1)
assert len(group0)==1,group0
tables=[];needle=struct.pack('<I',group0[0]);pos=rom.find(needle)
while pos>=0:
 if pos%4==0:
  good=True;found=[]
  for gi,key in enumerate(groups['group_order']):
   gp=u32(pos+gi*4)-BASE
   if not 0<=gp<len(rom)-4*len(groups[key]):good=False;break
   for ni,name in enumerate(groups[key]):
    if name not in headers:candidates(name)
    ptr,tail,floor=headers[name];hp=u32(gp+ni*4)-BASE
    if not 0<=hp<len(rom)-28 or u32(hp)!=ptr or rom[hp+16:hp+28]!=tail:good=False;break
    found.append({'map':name,'header':BASE+hp,'floor_number':struct.unpack_from('<b',rom,hp+26)[0],'weather':rom[hp+22]})
   if not good:break
  if good:tables.append((BASE+pos,found))
 pos=rom.find(needle,pos+1)
assert len(tables)==1,len(tables)
address,rows=tables[0]
index=json.loads((args.assets/'maps/index.json').read_text())['maps'];by_name={row['name']:row for row in index};assert len(by_name)==len(rows)==425
for row in rows:
 name=row['map'];floor=row['floor_number'];assert by_name[name]['floor_number']==floor,name
 meta=json.loads((args.assets/'maps'/name/'meta.json').read_text());assert meta['floor_number']==floor,name
 assert constants[meta['weather']]==constants[by_name[name]['weather']]==row['weather'],name
args.report.parent.mkdir(parents=True,exist_ok=True);args.report.write_text(json.dumps({'sha1':hashlib.sha1(rom).hexdigest(),'map_groups_table':address,'maps':rows},indent=2)+'\n');print('unique native map groups table',hex(address),'headers',len(rows),'nonzero floors',sum(bool(x['floor_number']) for x in rows),flush=True)
