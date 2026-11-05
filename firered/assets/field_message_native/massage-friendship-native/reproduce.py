#!/usr/bin/env python3
"""Literal original AdjustFriendship, typed MonData/item/location leaves; not GBA ABI."""
import argparse, hashlib, json, re, subprocess, tempfile
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--reference',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));a=p.parse_args();out=Path(__file__).resolve().parent
source=(a.reference/'src/pokemon.c').read_text()
start=source.index('void AdjustFriendship(struct Pokemon *mon, u8 event)\n{');end=source.index('\nvoid MonGainEVs',start);function=source[start:end]
start=source.index('static const s8 sFriendshipEventDeltas[][3]');end=source.index('\n};',start)+3;table=source[start:end]
names=set(re.findall(r'\b[A-Z][A-Z_0-9]+\b',function+table)) - {'NULL'};names|={'ITEM_SOOTHE_BELL'}
defines={}
for file in ['pokemon.h','species.h','items.h','hold_effects.h','battle.h','trainers.h']:
 for line in (a.reference/'include/constants'/file).read_text().splitlines():
  m=re.match(r'#define\s+(\w+)\s+',line)
  if m and m[1]in names:defines[m[1]]=line
assert names==defines.keys(),names-defines.keys()
prefix='''#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef int8_t s8; typedef int16_t s16;
struct Pokemon { u16 species, held; u8 friendship, ball, met; };
struct { int inBattle; } gMain;
struct Enigma { u8 holdEffect; } gEnigmaBerries[1];
struct Save { struct Enigma enigmaBerry; } saveBlock, *gSaveBlock1Ptr = &saveBlock;
u32 gBattleTypeFlags; u16 gTrainerBattleOpponent_A;
struct { u8 trainerClass; } gTrainers[1];
'''
leaves='''
static u32 GetMonData(struct Pokemon *m, int field, void *unused) {
 switch(field) {
 case MON_DATA_SPECIES_OR_EGG:return m->species;
 case MON_DATA_HELD_ITEM:return m->held;
 case MON_DATA_FRIENDSHIP:return m->friendship;
 case MON_DATA_POKEBALL:return m->ball;
 case MON_DATA_MET_LOCATION:return m->met;
 default:abort(); }
}
static void SetMonData(struct Pokemon *m, int field, const void *value) {assert(field==MON_DATA_FRIENDSHIP);m->friendship=*(const s16*)value;}
static u8 ItemId_GetHoldEffect(u16 item) {assert(item==0 || item==ITEM_SOOTHE_BELL);return item==ITEM_SOOTHE_BELL?HOLD_EFFECT_FRIENDSHIP_UP:0;}
static u8 GetCurrentRegionMapSectionId(void) {return 88;}
static u16 Random(void) {abort();}
'''
main='''
int main(void) {
 for(int friendship=0;friendship<256;friendship++)
 for(int ball=1;ball<=12;ball++)
 for(int bell=0;bell<2;bell++)
 for(int same=0;same<2;same++)
 for(int egg=0;egg<2;egg++) {
  struct Pokemon m={egg?SPECIES_EGG:1,bell?ITEM_SOOTHE_BELL:0,friendship,ball,same?88:89};
  AdjustFriendship(&m,FRIENDSHIP_EVENT_MASSAGE);fputc(m.friendship,stdout);
 }
 return 0;
}
'''
c=prefix+'\n'.join(defines[n]for n in sorted(defines))+'\n'+table+'\n'+leaves+'\n'+function+'\n'+main
results=[]
with tempfile.TemporaryDirectory(prefix='frlg-massage-oracle-')as temp:
 temp=Path(temp);(temp/'oracle.c').write_text(c)
 for opt in ['O0','O2']:
  exe=temp/opt;subprocess.run(['cc','-std=c99','-'+opt,str(temp/'oracle.c'),'-o',str(exe)],check=True);results.append(subprocess.check_output([str(exe)]))
assert results[0]==results[1]and len(results[0])==24576
(out/'friendship.bin').write_bytes(results[0]);report={'reference_commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip(),'source_sha256':hashlib.sha256(source.encode()).hexdigest(),'function_sha256':hashlib.sha256(function.encode()).hexdigest(),'c_translation_sha256':hashlib.sha256(c.encode()).hexdigest(),'cases':len(results[0]),'order':['friendship=0..255','ball=1..12','soothe_bell=0..1','same_section=0..1','egg=0..1'],'O0_O2_equal':True,'result_sha256':hashlib.sha256(results[0]).hexdigest(),'scope':'Literal original function/table; typed field access, item hold-effect and location leaves. Massage only, no Enigma Berry, original ABI or full VM claim.'};(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
