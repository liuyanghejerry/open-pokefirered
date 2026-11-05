#!/usr/bin/env python3
"""Run pinned complete walking counter, AdjustFriendship and retail Random C."""
import argparse,gzip,hashlib,json,re,subprocess,tempfile
from pathlib import Path
from reproduce_field_poison_original import extract,PIN

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('reference',type=Path);p.add_argument('--output',type=Path,default=Path(__file__).resolve().parents[2]/'assets/walking_friendship_native');a=p.parse_args();ref=a.reference
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ref).decode().strip()==PIN
 pokemon=(ref/'src/pokemon.c').read_text();field=(ref/'src/field_control_avatar.c').read_text();rnd=(ref/'src/random.c').read_text();header=(ref/'include/random.h').read_text();items=(ref/'include/constants/items.h').read_text()
 adjust=extract(pokemon,'void AdjustFriendship(struct Pokemon *mon, u8 event)');counter=extract(field,'static void UpdateHappinessStepCounter(void)');random=extract(rnd,'u16 Random(void)');table=pokemon[pokemon.index('static const s8 sFriendshipEventDeltas'):];table=table[:table.index('};')+2]
 bell=int(re.search(r'^#define ITEM_SOOTHE_BELL\s+(\d+)',items,re.M)[1]);enigma=int(re.search(r'^#define ITEM_ENIGMA_BERRY\s+(\d+)',items,re.M)[1]);assert enigma==175
 base=(Path(__file__).resolve().parents[2]/'assets/field_poison_native/host-facade.c').read_text().split('static void byte')[0]
 def replace(old,new):
  nonlocal base
  assert base.count(old)==1,(old,base.count(old));base=base.replace(old,new)
 replace('struct Pokemon {u16 species,hp;u32 status;u8 egg,friendship;};','struct Pokemon {u16 species,hp,held;u32 status;u8 egg,bad,friendship,ball,met;};')
 replace('m->egg?SPECIES_EGG:m->species','(m->egg||m->bad)?SPECIES_EGG:m->species')
 replace('case MON_DATA_FRIENDSHIP:return m->friendship;','case MON_DATA_FRIENDSHIP:return m->friendship;case MON_DATA_HELD_ITEM:return m->held;case MON_DATA_POKEBALL:return m->ball;case MON_DATA_MET_LOCATION:return m->met;')
 replace('static u8 ItemId_GetHoldEffect(u16 x){return 0;}',f'static u8 ItemId_GetHoldEffect(u16 x){{return x=={bell}?HOLD_EFFECT_FRIENDSHIP_UP:0;}}')
 replace('static u8 GetCurrentRegionMapSectionId(void){return 0;}','static u8 current_section=88;static u8 GetCurrentRegionMapSectionId(void){return current_section;}')
 replace('static u16 Random(void){return 0;}','static u32 gRngValue,calls;\nstatic u16 happiness;\n#define VAR_HAPPINESS_STEP_COUNTER 0x4021\nstatic u16* GetVarPointer(u16 id){return &happiness;}')
 macros='\n'.join(x for x in header.splitlines()if x.startswith('#define RAND_MULT ')or x.startswith('#define ISO_RANDOMIZE1('))
 original_random=macros+'\n#define Random OriginalRandom\n'+random+'\n#undef Random\nstatic u16 Random(void){calls++;return OriginalRandom();}\n'
 main=r'''
#include <stdlib.h>
static void byte(u8 b){fputc(b,stdout);}static void word(u16 v){byte(v);byte(v>>8);}static void dword(u32 v){word(v);word(v>>16);}
static const u32 seeds[]={0,3,0xffffffff,0x12345678};
static void counters(void){for(u32 n=0;n<65536;n++){memset(gPlayerParty,0,sizeof(gPlayerParty));gPlayerParty[0]=(struct Pokemon){.species=4,.friendship=50,.ball=4,.met=255};happiness=n;gRngValue=0;calls=0;UpdateHappinessStepCounter();word(n);word(happiness);byte(gPlayerParty[0].friendship);dword(gRngValue);byte(calls);}}
static void individual(void){for(int kind=0;kind<4;kind++)for(int f=0;f<256;f++)for(int item=0;item<4;item++)for(int lux=0;lux<2;lux++)for(int same=0;same<2;same++)for(int seed=0;seed<4;seed++){struct Pokemon*m=&gPlayerParty[0];*m=(struct Pokemon){.species=kind==3?0:4,.egg=kind==1,.bad=kind==2,.friendship=f,.held=item==1?BELL:(item>=2?ITEM_ENIGMA_BERRY:0),.ball=lux?ITEM_LUXURY_BALL:4,.met=same?88:255};gSaveBlock1Ptr->enigmaBerry.holdEffect=item==3?HOLD_EFFECT_FRIENDSHIP_UP:0;gRngValue=seeds[seed];calls=0;AdjustFriendship(m,FRIENDSHIP_EVENT_WALKING);byte(kind);byte(f);byte(item);byte(lux);byte(same);dword(seeds[seed]);byte(m->friendship);dword(gRngValue);byte(calls);}}
static void parties(void){const u8 values[]={0,99,100,199,200,254};const u16 counters[]={126,127,65535};for(u16 code=0;code<4096;code++)for(int seed=0;seed<4;seed++)for(int c=0;c<3;c++){for(int i=0;i<6;i++){u8 kind=code>>(i*2)&3;gPlayerParty[i]=(struct Pokemon){.species=kind==3?0:4,.hp=kind==1?0:1,.egg=kind==2,.friendship=values[i],.held=i%3==0?BELL:0,.ball=i%2?ITEM_LUXURY_BALL:4,.met=i%3==0?88:255};}happiness=counters[c];gRngValue=seeds[seed];calls=0;UpdateHappinessStepCounter();word(code);dword(seeds[seed]);word(counters[c]);word(happiness);for(int i=0;i<6;i++)byte(gPlayerParty[i].friendship);dword(gRngValue);byte(calls);}}
static void runtime(int argc,char**argv){memset(gPlayerParty,0,sizeof(gPlayerParty));happiness=strtoul(argv[2],0,0);gRngValue=strtoul(argv[3],0,0);calls=0;gPlayerParty[0]=(struct Pokemon){.species=4,.friendship=strtoul(argv[4],0,0),.ball=strtoul(argv[5],0,0),.met=strtoul(argv[6],0,0)};current_section=strtoul(argv[7],0,0);if(argc>8){for(int i=0;i<atoi(argv[8]);i++)Random();}UpdateHappinessStepCounter();printf("{\"counter\":%u,\"friendship\":%u,\"rng\":%u,\"calls\":%u}\n",happiness,gPlayerParty[0].friendship,gRngValue,calls);}
int main(int argc,char**argv){if(argv[1][0]=='r'){runtime(argc,argv);return 0;}if(argv[1][0]=='c')counters();else if(argv[1][0]=='i')individual();else parties();return ferror(stdout)?1:0;}
'''.replace('BELL',str(bell))
 a.output.mkdir(parents=True,exist_ok=True)
 source=base+'\n'+original_random+'\n'+table+'\n'+adjust+'\n'+counter+'\n'+main
 with tempfile.TemporaryDirectory(prefix='firered-walking-original-')as tmp:
  t=Path(tmp);(t/'oracle.c').write_text(source);subprocess.run(['cc','-std=c99','-O2',str(t/'oracle.c'),'-o',str(t/'oracle')],capture_output=True,check=True)
  m={'reference':PIN,'scope':'Complete original UpdateHappinessStepCounter, AdjustFriendship and Random with native ISO_RANDOMIZE1 macro; Get/SetMonData and current map section are declared typed facades, no ARM memory/timing proof.','original_sha256':{name:hashlib.sha256(text.encode()).hexdigest()for name,text in [('counter',counter),('adjust',adjust),('table',table),('random',random),('random_macros',macros)]},'harness_sha256':hashlib.sha256(source.encode()).hexdigest(),'items':{'soothe_bell':bell,'enigma_berry':enigma},'cases':{}}
  for name,count,width in [('counters',65536,10),('individual',65536,15),('parties',49152,21)]:
   raw=subprocess.check_output([str(t/'oracle'),name]);assert len(raw)==count*width,(name,len(raw),count*width);gz=gzip.compress(raw,mtime=0);(a.output/(name+'.bin.gz')).write_bytes(gz);m['cases'][name]={'count':count,'row_bytes':width,'raw_sha256':hashlib.sha256(raw).hexdigest(),'gzip_sha256':hashlib.sha256(gz).hexdigest()}
  (a.output/'host-oracle.c').write_text(source);(a.output/'original-functions.c').write_text(macros+'\n'+random+'\n'+table+'\n'+adjust+'\n'+counter+'\n');(a.output/'host-facade.c').write_text(base+'\n'+main);(a.output/'manifest.json').write_text(json.dumps(m,indent=2)+'\n');print(json.dumps(m))
if __name__=='__main__':main()
