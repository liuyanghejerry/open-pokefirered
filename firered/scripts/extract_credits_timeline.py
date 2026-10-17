#!/usr/bin/env python3
"""Translate the original macro command order into editable presentation data.

Print/wait durations and map origins/pans come from original source. MON
state expansion is an explicit approximation using the currently exposed art,
Species fronts and non-ducking cries are exposed; exact window/affine timing is not claimed.
"""
import argparse,copy,hashlib,json,re,sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tools'))
from studio_credits_timeline import TEMPLATES

def extract(source,map_names,enabled=False):
 text=source.read_text();enum=re.search(r'enum CreditsString\s*\{(.*?)\};',text,re.S)[1]
 ids={label:i for i,label in enumerate(re.findall(r'CREDITS_STRING_(\w+)',enum))}
 map_enum=re.search(r'enum CreditsMap\s*\{(.*?)\};',text,re.S)[1];labels=re.findall(r'CREDITS_MAP_(\w+)',map_enum)
 array=re.search(r'sOverworldMapScenes\[\]\s*=\s*\{(.*?)\};',text,re.S)[1];map_scripts=re.findall(r'sOverworldCmd_(\w+)',array);shots={}
 for label,script in zip(labels,map_scripts):
  body=re.search(r'sOverworldCmd_'+script+r'\[\]\s*=\s*\{(.*?)\};',text,re.S)[1]
  name,x,y=re.search(r'CREDITSOVWLDLOADMAP\(MAP_(\w+),\s*(\d+),\s*(\d+),',body).groups();dx,dy,ticks=re.search(r'CREDITSOVWLDSCROLL\((-?\d+),\s*(-?\d+),\s*(0x[0-9A-Fa-f]+|\d+)\)',body).groups()
  candidates=[m for m in map_names if m.upper().replace('_','')==name.replace('_','')];assert len(candidates)==1,(name,candidates)
  shots[label]=dict(map=candidates[0],x=int(x),y=int(y),dx=int(dx),dy=int(dy),pan_frames=int(ticks,0))
 script=re.search(r'sCreditsScript\[\]\s*=\s*\{(.*?)\};',text,re.S)[1];raw=re.findall(r'CREDITS_(PRINT|MAPNEXT|MAP|MON|THEENDGFX|WAITBUTTON)\(([^)]+)\)',script);commands=[];phase=0;new_phase=True
 def add(kind,**kwargs):c=copy.deepcopy(TEMPLATES[kind]);c.update(copy.deepcopy(kwargs));commands.append(c)
 for kind,args in raw:
  args=[a.strip() for a in args.split(',')]
  if kind in ('MAP','MAPNEXT'):
   ground=['city','dirt','city','grass','grass'][min(phase,4)];motion=('enter_right','none','none','enter_bottom','exit_left')[min(phase,4)] if new_phase else 'none'
   add('map',**shots[args[0]],duration=max(1,int(args[1])),fade_in=int(args[1]),avatar='rival' if phase==3 else 'player',ground=ground,ground_speed=0 if phase==3 else 1,avatar_motion=motion);new_phase=False
  elif kind=='PRINT':
   if args[0]=='DUMMY':add('wait',duration=int(args[1]),button=False,clear_text=True)
   else:add('staff',page=f'native_{ids[args[0]]:03}',duration=int(args[1]))
  elif kind=='MON':
   name=args[0].lower();body=re.search(r'sWindowTemplates_'+name.capitalize()+r'\[\]\s*=\s*\{(.*?)DUMMY_WIN_TEMPLATE',text,re.S)[1]
   positions=[dict(x=int(x)*8+int(w)*4,y=int(y)*8) for x,y,w in re.findall(r'tilemapLeft\s*=\s*(\d+).*?tilemapTop\s*=\s*(\d+).*?width\s*=\s*(\d+)',body,re.S)]
   assert len(positions)==3
   base=dict(sprite='species:'+args[0],**positions[0]);first=dict(sprite=name+'_1',**positions[1],scale=100,replace=True);second=dict(sprite=name+'_2',**positions[2],scale=100,replace=True)
   affine=dict(ring_mode='affine',ring_affine_from=0,ring_affine_to=0)
   add('mon',**base,duration=40,fade_in=16,**affine)
   add('mon',**base,duration=8,**affine)
   add('mon',**base,duration=4,layers=[first],**affine)
   add('mon',**base,duration=4,layers=[first,second],**affine)
   add('mon',**base,duration=16,layers=[first,second],ring_mode='affine',ring_affine_from=16,ring_affine_to=256)
   add('mon',**base,duration=32,layers=[first,second])
   add('mon',**base,duration=128,layers=[first,second],backdrop='ball',cry_species=args[0],cry_frame=0)
   add('mon',**base,duration=16,layers=[first,second],backdrop='ball',fade_out=16);phase+=1;new_phase=True
  elif kind=='THEENDGFX':add('closing',screen='copyright' if args[0]=='ALLRIGHTSRESERVED' else 'the_end',duration=int(args[1]),fade_in=16 if args[0]=='ALLRIGHTSRESERVED' else 0)
  elif kind=='WAITBUTTON':add('wait',duration=int(args[0]),button=True,clear_text=False)
 return dict(enabled=enabled,commands=commands),dict(source='https://github.com/pret/pokefirered/blob/master/src/credits.c',source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),native_macro_commands=len(raw),expanded_commands=len(commands),staff_pages=sum(c['kind']=='staff' for c in commands),mon_state_expansion='Source window positions and rectangle replacement, 8.8 affine sampling, species fronts and no-duck cries; loader overhead and palette fade task scheduling not original-ROM parity.',zero_map_hold='A zero macro hold becomes one presentation frame for loading.')
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('--source',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--enabled',action='store_true');a=p.parse_args();import firered_studio as studio;doc,proof=extract(a.source,studio.map_registry(),a.enabled);studio.studio_credits_timeline.validate(studio,doc);a.output.write_text(json.dumps(doc,indent=2)+'\n');print(json.dumps(proof,indent=2))
