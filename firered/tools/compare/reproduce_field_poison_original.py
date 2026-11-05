#!/usr/bin/env python3
"""Execute the pinned, complete field_poison.c and AdjustFriendship functions.

Get/SetMonData, message visibility, task allocation and script enable are host
facades. These cases prove callback semantics, not ARM layout or rendering.
"""
import argparse,gzip,hashlib,json,subprocess,tempfile
from pathlib import Path
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
def extract(s,signature):
 a=s.index(signature+'\n{');start=s.index('{',a);depth=0
 for i in range(start,len(s)):
  depth+=(s[i]=='{')-(s[i]=='}')
  if depth==0:return s[a:i+1]
 raise ValueError(signature)
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('reference',type=Path);p.add_argument('--output',type=Path,default=Path(__file__).resolve().parents[2]/'assets/field_poison_native');a=p.parse_args();ref=a.reference
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ref).decode().strip()==PIN
 poison=(ref/'src/field_poison.c').read_text();pokemon=(ref/'src/pokemon.c').read_text();adjust=extract(pokemon,'void AdjustFriendship(struct Pokemon *mon, u8 event)');table=pokemon[pokemon.index('static const s8 sFriendshipEventDeltas'):];table=table[:table.index('};')+2]
 body='\n'.join(x for x in poison.splitlines() if not x.startswith('#include'))
 facade=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdarg.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef int bool32;
#define FALSE 0
#define TRUE 1
#define NULL ((void*)0)
#define PARTY_SIZE 6
#define SPECIES_NONE 0
#define SPECIES_EGG 412
#define STATUS1_NONE 0
#define AILMENT_PSN 1
#define FLDPSN_NONE 0
#define FLDPSN_PSN 1
#define FLDPSN_FNT 2
#define FRIENDSHIP_EVENT_GROW_LEVEL 0
#define FRIENDSHIP_EVENT_VITAMIN 1
#define FRIENDSHIP_EVENT_BATTLE_ITEM 2
#define FRIENDSHIP_EVENT_LEAGUE_BATTLE 3
#define FRIENDSHIP_EVENT_LEARN_TMHM 4
#define FRIENDSHIP_EVENT_WALKING 5
#define FRIENDSHIP_EVENT_MASSAGE 6
#define FRIENDSHIP_EVENT_FAINT_SMALL 7
#define FRIENDSHIP_EVENT_FAINT_OUTSIDE_BATTLE 8
#define FRIENDSHIP_EVENT_FAINT_LARGE 9
#define ITEM_ENIGMA_BERRY 175
#define ITEM_LUXURY_BALL 11
#define HOLD_EFFECT_FRIENDSHIP_UP 27
#define BATTLE_TYPE_TRAINER 8
#define TRAINER_CLASS_LEADER 1
#define TRAINER_CLASS_ELITE_FOUR 2
#define TRAINER_CLASS_CHAMPION 3
#define MAX_FRIENDSHIP 255
#define MON_DATA_SPECIES_OR_EGG 0
#define MON_DATA_HP 1
#define MON_DATA_STATUS 2
#define MON_DATA_NICKNAME 3
#define MON_DATA_SANITY_HAS_SPECIES 4
#define MON_DATA_HELD_ITEM 5
#define MON_DATA_FRIENDSHIP 6
#define MON_DATA_POKEBALL 7
#define MON_DATA_MET_LOCATION 8
struct Pokemon {u16 species,hp;u32 status;u8 egg,friendship;};
static struct Pokemon gPlayerParty[6];
static struct {s16 data[16];} gTasks[1];
static u16 gSpecialVar_Result;static u8 active,stopped,hidden,effects;static u8 gStringVar1[32];static const u8 gText_PkmnFainted3[]={255};
static struct {u8 inBattle;} gMain;
static struct {u8 holdEffect;} gEnigmaBerries[1];
static struct {struct {u8 holdEffect;} enigmaBerry;} saveBlock,*gSaveBlock1Ptr=&saveBlock;
static u32 gBattleTypeFlags;static u16 gTrainerBattleOpponent_A;
static struct {u8 trainerClass;} gTrainers[1];
static u32 GetMonData(struct Pokemon*m,int field,...){switch(field){case MON_DATA_SPECIES_OR_EGG:return m->species?(m->egg?SPECIES_EGG:m->species):0;case MON_DATA_HP:return m->hp;case MON_DATA_STATUS:return m->status;case MON_DATA_SANITY_HAS_SPECIES:return !!m->species;case MON_DATA_FRIENDSHIP:return m->friendship;case MON_DATA_NICKNAME:{va_list ap;va_start(ap,field);u8*out=va_arg(ap,u8*);out[0]='A'+(m-gPlayerParty);out[1]=255;va_end(ap);return 0;}default:return 0;}}
static void SetMonData(struct Pokemon*m,int field,const void*p){switch(field){case MON_DATA_HP:m->hp=*(const u32*)p;break;case MON_DATA_STATUS:m->status=*(const u32*)p;break;case MON_DATA_FRIENDSHIP:m->friendship=*(const s16*)p;break;}}
static u8 GetAilmentFromStatus(u32 s){return s==1?AILMENT_PSN:0;}
static u8 ItemId_GetHoldEffect(u16 x){return 0;}
static u8 GetCurrentRegionMapSectionId(void){return 0;}
static u16 Random(void){return 0;}
static void StringGet_Nickname(u8*s){}
static void ShowFieldMessage(const u8*s){if(hidden)hidden=0;}
static bool32 IsFieldMessageBoxHidden(void){return hidden;}
static void DestroyTask(u8 id){active=0;}
static void ScriptContext_Enable(void){stopped=0;}
static void ScriptContext_Stop(void){stopped=1;}
static u8 CreateTask(void(*f)(u8),u8 priority){memset(gTasks,0,sizeof(gTasks));active=1;return 0;}
static void FldEffPoison_Start(void){effects++;}
'''
 main=r'''
static void byte(u8 b){fputc(b,stdout);}static void word(u16 v){byte(v);byte(v>>8);}
static void damage(void){for(u32 code=0;code<117649;code++){u32 n=code;for(int i=0;i<6;i++){u8 kind=n%7;n/=7;byte(kind);gPlayerParty[i]=(struct Pokemon){.species=kind?1:0,.hp=kind==0||kind==4?0:(kind==1||kind==2?2:1),.status=kind>=2&&kind<=5?1:(kind==6?2:0),.egg=kind==5};}effects=0;u8 result=DoPoisonFieldEffect();for(int i=0;i<6;i++)byte(gPlayerParty[i].hp);byte(result);byte(effects);}}
static void tasks(void){const u8 friendships[]={0,4,50,100,199,200,255};for(int phase=0;phase<2;phase++)for(int excluded=0;excluded<64;excluded++)for(int faint=0;faint<64;faint++){byte(faint);byte(excluded);byte(phase);for(int i=0;i<6;i++){int invalid=excluded>>i&1;int egg=invalid&&((i+phase)%2==0);gPlayerParty[i]=(struct Pokemon){.species=invalid&&!egg?0:1,.hp=faint>>i&1?0:2,.status=faint>>i&1?1:0,.egg=egg,.friendship=friendships[(faint+i)%7]};}gSpecialVar_Result=0xbeef;TryFieldPoisonWhiteOut();for(int frame=0;frame<32;frame++){hidden=frame%3==2;if(active)Task_TryFieldPoisonWhiteOut(0);word(gTasks[0].data[0]);word(gTasks[0].data[1]);byte(active);word(gSpecialVar_Result);u8 mask=0;for(int i=0;i<6;i++)if(gPlayerParty[i].status==1)mask|=1<<i;byte(mask);for(int i=0;i<6;i++)byte(gPlayerParty[i].friendship);byte(stopped);}}}
int main(int argc,char**argv){if(argc>1&&argv[1][0]=='d')damage();else tasks();return ferror(stdout)?1:0;}
'''
 a.output.mkdir(parents=True,exist_ok=True)
 with tempfile.TemporaryDirectory(prefix='firered-poison-original-')as tmp:
  t=Path(tmp);src=t/'oracle.c';src.write_text(facade+'\n'+table+'\n'+adjust+'\n'+body+'\n'+main);subprocess.run(['cc','-std=c99','-O2','-Wno-incompatible-pointer-types',str(src),'-o',str(t/'oracle')],check=True,capture_output=True)
  manifest={'reference':PIN,'scope':'Complete original field_poison.c and AdjustFriendship. Mon/save/task/message facades; no ARM or printer/render timing claim.','original_sha256':{'field_poison.c':hashlib.sha256(poison.encode()).hexdigest(),'AdjustFriendship':hashlib.sha256(adjust.encode()).hexdigest(),'friendship_table':hashlib.sha256(table.encode()).hexdigest()},'harness_sha256':hashlib.sha256(src.read_bytes()).hexdigest(),'cases':{}}
  for name,mode,count,width in [('damage','damage',117649,14),('tasks','tasks',8192,483)]:
   raw=subprocess.check_output([str(t/'oracle'),mode]);assert len(raw)==count*width,(name,len(raw),count*width);out=a.output/(name+'.bin.gz');out.write_bytes(gzip.compress(raw,mtime=0));manifest['cases'][name]={'count':count,'row_bytes':width,'raw_sha256':hashlib.sha256(raw).hexdigest(),'gzip_sha256':hashlib.sha256(out.read_bytes()).hexdigest()}
  (a.output/'original-field-poison.c').write_text(body+'\n');(a.output/'original-adjust-friendship.c').write_text(table+'\n'+adjust+'\n');(a.output/'host-facade.c').write_text(facade+'\n'+main);(a.output/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n');print(json.dumps(manifest))
if __name__=='__main__':main()
