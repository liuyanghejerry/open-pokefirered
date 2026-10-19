#!/usr/bin/env python3
from pathlib import Path
import argparse,re,json,hashlib,subprocess
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14';O=Path(__file__).resolve().parent
ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path,required=True);a=ap.parse_args();R=a.reference
assert subprocess.check_output(['git','-C',str(R),'rev-parse','HEAD'],text=True).strip()==PIN
manifest=[];sources=[];tables=[]
def add(file,name,body,start):
 manifest.append({'file':file,'symbol':name,'line':start,'sha256':hashlib.sha256(body.encode()).hexdigest(),'bytes':len(body.encode()),'literal':body});return body

def function(file,name):
 s=(R/file).read_text();m=re.search(r'^(?:static )?(?:void|s16|bool8) '+re.escape(name)+r'\([^;\n]*\)\n\{',s,re.M);assert m,name
 begin=s.index('{',m.start());depth=0
 for end in range(begin,len(s)):
  if s[end]=='{':depth+=1
  elif s[end]=='}':
   depth-=1
   if depth==0:break
 body=s[m.start():end+1];sources.append(add(file,name,body,s[:m.start()].count('\n')+1));return body

def literal(file,name,pattern):
 s=(R/file).read_text();m=re.search(pattern,s,re.M|re.S);assert m,name
 b=add(file,name,m.group(),s[:m.start()].count('\n')+1);tables.append(b);return b
literal('include/sprite.h','AnimCmd',r'struct AnimFrameCmd\n\{.*?#define ANIMCMD_END \\\n    \{.type = -1\}')
literal('src/trig.c','gSineTable',r'const s16 gSineTable\[\] =\n\{.*?\n\};')
literal('src/data.c','sAnim_GeneralFrame0',r'static const union AnimCmd sAnim_GeneralFrame0\[\] =\n\{.*?\n\};')
for name in ['Red','Leaf']:
 literal('src/data/trainer_graphics/back_pic_anims.h','sAnimCmd_'+name+'_1',r'static const union AnimCmd sAnimCmd_'+name+r'_1\[\] = \{.*?\n\};')
 literal('src/data/trainer_graphics/back_pic_anims.h','sBackAnims_'+name,r'const union AnimCmd \*const sBackAnims_'+name+r'\[\] = \{.*?\n\};')
literal('src/battle_main.c','sPlayerThrowXTranslation',r'static const s8 sPlayerThrowXTranslation\[\] = \{[^\n]*\};')
literal('src/battle_anim_special.c','sSpriteAnim_SafariRock_0',r'static const union AnimCmd sSpriteAnim_SafariRock_0\[\] =\n\{.*?\n\};')
literal('src/battle_anim_mons.c','sBattlerCoords',r'static const struct UCoords8 sBattlerCoords\[\]\[MAX_BATTLERS_COUNT\] =\n\{.*?\n\};')
literal('include/battle_anim.h','sTransl macros',r'#define sTransl_Speed[^\n]*\n(?:#define sTransl_[^\n]*\n)+')
for file,names in [
 ('src/trig.c',['Sin']),
 ('src/sprite.c',['StartSpriteAnim','BeginAnim','ContinueAnim','AnimCmd_frame','AnimCmd_end','AnimCmd_jump','AnimCmd_loop','BeginAnimLoop','ContinueAnimLoop','JumpToTopOfAnimLoop','DecrementAnimDelayCounter','AnimateSprite','AnimateSprites']),
 ('src/battle_anim_mons.c',['SetAnimSpriteInitialXOffset','InitSpritePosToAnimAttacker','InitAnimLinearTranslation','AnimTranslateLinear','InitAnimArcTranslation','TranslateAnimHorizontalArc']),
 ('src/battle_main.c',['SpriteCB_Idle','SpriteCB_PlayerThrowInit','UpdatePlayerPosInThrowAnim','SpriteCB_PlayerThrowUpdate']),
 ('src/battle_anim_special.c',['AnimTask_LoadBaitGfx','AnimTask_FreeBaitGfx','SpriteCB_SafariBaitOrRock_Init','SpriteCB_SafariBaitOrRock_WaitPlayerThrow','SpriteCB_SafariBaitOrRock_ArcFlight','SpriteCB_SafariBaitOrRock_Finish','AnimTask_SafariOrGhost_DecideAnimSides','AnimTask_SafariGetReaction']),
 ('src/battle_anim_mon_movement.c',['AnimTask_SwayMon','AnimTask_SwayMon_Step'])]:
 for n in names:function(file,n)
# Source-only definitions preserve actual resource/callback relationships.
source_only=[]
for file,name,pattern in [
 ('src/battle_anim_special.c','gSafariBaitSpriteTemplate',r'const struct SpriteTemplate gSafariBaitSpriteTemplate =\n\{.*?\n\};'),
 ('src/battle_anim_special.c','gSafariRockTemplate',r'const struct SpriteTemplate gSafariRockTemplate =\n\{.*?\n\};'),
 ('src/battle_anim_effects_2.c','sAngerMarkAffineAnimCmds',r'static const union AffineAnimCmd sAngerMarkAffineAnimCmds\[\] =\n\{.*?\n\};'),
 ('src/battle_anim_effects_2.c','gAngerMarkSpriteTemplate',r'const struct SpriteTemplate gAngerMarkSpriteTemplate =\n\{.*?\n\};'),
 ('data/battle_anim_scripts.s','General_BaitThrow',r'^General_BaitThrow:\n.*?\n\tend'),
 ('data/battle_anim_scripts.s','General_SafariRockThrow',r'^General_SafariRockThrow:\n.*?\n\tend'),
 ('data/battle_anim_scripts.s','General_SafariReaction',r'^General_SafariReaction:\n.*?\nSafariReaction_Eating:\n.*?\n\tend')]:
 s=(R/file).read_text();m=re.search(pattern,s,re.M|re.S);assert m,name;source_only.append(add(file,name,m.group(),s[:m.start()].count('\n')+1))
# Anger initializer is retained full literal but not compiled in core module.
file='src/battle_anim_effects_2.c';s=(R/file).read_text();m=re.search(r'^static void AnimAngerMark\([^\n]*\)\n\{.*?^\}',s,re.M|re.S);assert m;source_only.append(add(file,'AnimAngerMark',m.group(),s[:m.start()].count('\n')+1))
(O/'original-tables.h').write_text('\n\n'.join(tables)+'\n')
(O/'original-functions.c').write_text('\n\n'.join(sources)+'\n')
(O/'original-source-only.txt').write_text('\n\n'.join(source_only)+'\n')
# Exact signature declarations, no function-body rewrite.
(O/'original-prototypes.h').write_text('\n'.join(body.split('\n{')[0]+';' for body in sources)+'\n')
for row in manifest:row['execution']='source-only'if row['literal']in source_only else 'compiled-core'
(O/'functions.json').write_text(json.dumps({'original_commit':PIN,'literal_sources':manifest},indent=2)+'\n')
print('literal fragments',len(manifest),'compiled functions',len(sources))
