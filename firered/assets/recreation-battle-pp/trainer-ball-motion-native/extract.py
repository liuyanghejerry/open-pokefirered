#!/usr/bin/env python3
"""Extract literal pinned functions. Never reads product Rust expectations."""
import argparse,hashlib,json,re,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
FUNCTIONS={
 'src/battle_anim_special.c':['AnimTask_ThrowBall','AnimTask_ThrowBall_WaitAnimObjComplete','ItemIdToBallId','SpriteCB_ThrowBall_Init','SpriteCB_ThrowBall_ArcFlight','TrainerBallBlock','TrainerBallBlock2','BattleAnimObj_SignalEnd'],
 'src/battle_anim_mons.c':['InitAnimArcTranslation','TranslateAnimHorizontalArc','InitAnimLinearTranslation','AnimTranslateLinear'],
 'src/trig.c':['Sin'],
 'src/battle_anim.c':['DestroyAnimVisualTask']}
def sha(x):return hashlib.sha256(x).hexdigest()
def function(text,name):
 m=re.search(r'(?m)^(?:static )?[A-Za-z0-9_* ]+\b'+re.escape(name)+r'\([^;]*?\)\n\{',text);assert m,name
 start=m.start();i=text.index('{',m.start());depth=0
 while i<len(text):
  if text[i]=='{':depth+=1
  elif text[i]=='}':
   depth-=1
   if depth==0:return start,i+1,text[start:i+1]
  i+=1
 raise ValueError(name)
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path,required=True);a=ap.parse_args();assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==PIN
 manifest=[];bodies=[];prototypes=[]
 for file,names in FUNCTIONS.items():
  text=(a.reference/file).read_text()
  for name in names:
   start,end,body=function(text,name);manifest.append({'name':name,'source':file,'start_line':text.count('\n',0,start)+1,'end_line':text.count('\n',0,end)+1,'sha256':sha(body.encode()),'text':body});bodies.append(body);prototypes.append(body[:body.index('\n{')]+';')
 (HERE/'original-functions.c').write_text('\n\n'.join(bodies)+'\n');(HERE/'original-prototypes.h').write_text('\n'.join(prototypes)+'\n')
 text=(a.reference/'src/trig.c').read_text();start=text.index('const s16 gSineTable[] =');end=text.index('};',start)+2;table=text[start:end];(HERE/'original-sine-table.h').write_text(table+'\n');manifest.append({'name':'gSineTable','source':'src/trig.c','start_line':text.count('\n',0,start)+1,'end_line':text.count('\n',0,end)+1,'sha256':sha(table.encode()),'text':table})
 headers=[]
 for file,needle in [('include/pokeball.h','    BALL_POKE,'),('include/battle_controllers.h','    BALL_NO_SHAKES,'),('include/battle_anim.h','    BATTLER_COORD_X,')]:
  text=(a.reference/file).read_text();hit=text.index(needle);start=text.rfind('enum',0,hit);end=text.index('};',hit)+2;headers.append(text[start:end]);manifest.append({'name':needle.strip().rstrip(','),'source':file,'start_line':text.count('\n',0,start)+1,'end_line':text.count('\n',0,end)+1,'sha256':sha(text[start:end].encode()),'text':text[start:end]})
 text=(a.reference/'include/battle_anim.h').read_text();headers.extend(re.findall(r'(?m)^#define sTransl_[^\n]+',text));text=(a.reference/'include/global.h').read_text();headers.append(next(x for x in text.splitlines()if x.startswith('#define Q_8_8(')))
 (HERE/'original-macros.h').write_text('\n'.join(headers)+'\n');(HERE/'original-items.h').write_bytes((a.reference/'include/constants/items.h').read_bytes())
 (HERE/'literal-manifest.json').write_text(json.dumps({'reference_commit':PIN,'complete_literal_functions':14,'records':manifest},indent=2)+'\n');print('14 complete literal functions and whole original320-entry sine table extracted')
if __name__=='__main__':main()
