#!/usr/bin/env python3
"""Run original PP effect fragments and move-menu input with a field-only facade.

Numeric branches, item bytes, friendship macro and CalculatePPWithBonus are
copied verbatim. Unrelated PokemonUseItemEffects branches and battle mutation
are excluded explicitly. This does not prove whole Party/PSA rendering/timing.
"""
import argparse
import hashlib
import itertools
import json
from pathlib import Path
import re
import subprocess
import tempfile

from reproduce_tm_field_context_original import COMMIT, function


def between(text, start, end):
    a = text.index(start)
    return text[a:text.index(end, a)]


PREFIX = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int8_t s8; typedef int32_t s32; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define MAX_MON_MOVES 4
#define MAX_BATTLERS_COUNT 4
#define MAX_FRIENDSHIP 255
#define HOLD_EFFECT_FRIENDSHIP_UP 27
#define ITEM_LUXURY_BALL 11
#define MOVE_IS_PERMANENT(b,s) 0
enum {MON_DATA_MOVE1,MON_DATA_PP1=4,MON_DATA_PP_BONUSES=8,
      MON_DATA_FRIENDSHIP,MON_DATA_POKEBALL,MON_DATA_MET_LOCATION};
struct Pokemon {u8 pp[4],bonus,friendship,ball,met;};
static struct {u8 pp;} gBattleMoves[4];
static struct {u8 inBattle;} gMain;
static struct {u8 pp[4];} gBattleMons[4];
static const u8 gPPUpGetMask[]={3,12,48,192};
static const u8 gPPUpClearMask[]={252,243,207,63};
static const u8 gPPUpAddValues[]={1,4,16,64};
static u8 bell;
static u32 GetMonData(struct Pokemon *m,int field,void *unused) {
    if(field<4)return field;
    if(field<8)return m->pp[field-4];
    switch(field) {
      case MON_DATA_PP_BONUSES:return m->bonus;
      case MON_DATA_FRIENDSHIP:return m->friendship;
      case MON_DATA_POKEBALL:return m->ball;
      case MON_DATA_MET_LOCATION:return m->met;
    } return 0;
}
static void SetMonData(struct Pokemon *m,int field,const void *value) {
    u8 v=*(const u8*)value;
    if(field>=4&&field<8)m->pp[field-4]=v;
    else if(field==MON_DATA_PP_BONUSES)m->bonus=v;
    else if(field==MON_DATA_FRIENDSHIP)m->friendship=v;
}
static u8 GetCurrentRegionMapSectionId(void){return 7;}
'''

NUMERIC_MAIN = r'''
int main(void) {
  u8 in[18],out[11];
  while(fread(in,1,18,stdin)==18) {
    struct Pokemon mon={0};
    mon.friendship=in[2];bell=in[3];mon.ball=in[4]?11:4;mon.met=in[5]?7:8;
    for(int i=0;i<4;i++){gBattleMoves[i].pp=in[6+i];mon.pp[i]=in[10+i];mon.bonus|=in[14+i]<<(2*i);}
    out[0]=no_effect(&mon,in[0],in[1]);
    out[1]=apply_effect(&mon,in[0],in[1]);out[2]=mon.friendship;
    for(int i=0;i<4;i++){out[3+i]=mon.pp[i];out[7+i]=(mon.bonus>>(2*i))&3;}
    fwrite(out,1,11,stdout);
  } return ferror(stdin)||ferror(stdout);
}
'''

MENU_PREFIX = r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8; typedef int8_t s8; typedef int32_t s32;
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define JOY_NEW(x) (keys & (x))
#define MENU_B_PRESSED -1
#define MENU_NOTHING_CHOSEN -2
#define SE_SELECT 5
static unsigned keys,sound,redraw;
static struct {u8 cursorPos,minCursorPos,maxCursorPos,APressMuted;} sMenu;
static void PlaySE(unsigned id){sound++;}
static void Menu_RedrawCursor(u8 old,u8 pos){redraw++;}
'''

MENU_MAIN = r'''
int main(void){
  u8 in[4],out[4];
  while(fread(in,1,4,stdin)==4){
    keys=in[0]|(in[1]<<8);sound=redraw=0;
    sMenu.cursorPos=in[3];sMenu.minCursorPos=0;sMenu.maxCursorPos=in[2]-1;sMenu.APressMuted=0;
    s8 result=Menu_ProcessInput();
    out[0]=result>=0?1:result==MENU_B_PRESSED?2:redraw?3:0;
    out[1]=sMenu.cursorPos;out[2]=sound;out[3]=redraw;
    fwrite(out,1,4,stdout);
  }return 0;
}
'''


def build_sources(ref):
    pokemon = (ref/'src/pokemon.c').read_text()
    effects = (ref/'src/data/pokemon/item_effects.h').read_text()
    # Macro definitions only; the original header is independent of game structs.
    header = (ref/'include/constants/item_effects.h').read_text()
    full_apply = function(pokemon, 'PokemonUseItemEffects')
    full_check = function(pokemon, 'PokemonItemUseNoEffect')
    macro = between(pokemon, '#define UPDATE_FRIENDSHIP_FROM_ITEM()', '\nbool8 PokemonUseItemEffects')
    vitamin = re.search(r'#define VITAMIN_FRIENDSHIP_CHANGE\(.*?(?=\n\n)', effects, re.S).group()
    tables = '\n'.join(re.search(r'static const u8 sItemEffect_'+name+r'\[\d+\] = \{.*?\n\};', effects, re.S).group()
                       for name in ['Ether','MaxEther','Elixir','MaxElixir','PPUp','PPMax'])
    table = '\nstatic const u8 *const effects[]={sItemEffect_Ether,sItemEffect_MaxEther,sItemEffect_Elixir,sItemEffect_MaxElixir,sItemEffect_PPUp,sItemEffect_PPMax};\n'
    calc = function(pokemon, 'CalculatePPWithBonus')
    check_up = between(full_check, '            // PP Up\n', '            i = 0;')
    check_heal = between(full_check[full_check.index('// Loop through and try each of the remaining ITEM4'):], '                    case 3:', '                    // cases 4-6')
    check_max = between(full_check, '                    case 4: // ITEM5_PP_MAX', '                    case 5:')
    apply_up = between(full_apply, '            // PP Up\n', '            i = 0;')
    apply_heal = between(full_apply, '                    case 3: // ITEM4_HEAL_PP', '                    // cases 4-6')
    apply_max = between(full_apply, '                    case 4: // ITEM5_PP_MAX', '                    case 5:')
    friends = between(full_apply, '                    case 5: // ITEM5_FRIENDSHIP_LOW', '\n                    }')
    check = '''static bool8 no_effect(struct Pokemon *mon,u8 kind,u8 moveIndex){
      const u8 *itemEffect=effects[kind];u8 curEffect=itemEffect[4],idx=6;u32 data,i;u16 curMoveId;int tmp;bool8 retVal=TRUE;
    ''' + check_up + '\nif(curEffect & ITEM4_HEAL_PP_ALL){curEffect>>=3;switch(3){\n'+check_heal+'}}\nif(itemEffect[5]&ITEM5_PP_MAX){switch(4){\n'+check_max+'}}\nreturn retVal;}\n'
    apply = '''static bool8 apply_effect(struct Pokemon *mon,u8 kind,u8 moveIndex){
      const u8 *itemEffect=effects[kind];u8 val=itemEffect[4],idx=6,battleMonId=4,holdEffect=bell?HOLD_EFFECT_FRIENDSHIP_UP:0;
      u32 data,i,evDelta;int r5;s32 friendship;s8 friendshipChange=0;bool8 retVal=TRUE;
    '''+apply_up+'\nif(val & ITEM4_HEAL_PP_ALL){val>>=3;switch(3){\n'+apply_heal+'}}\nif(itemEffect[5]&ITEM5_PP_MAX){switch(4){\n'+apply_max+'}}\nif(itemEffect[5]&ITEM5_FRIENDSHIP_ALL){for(i=5;i<8;i++){switch(i){\n'+friends+'}}}\nreturn retVal;}\n'
    numeric = PREFIX+'\n'+header+'\n'+vitamin+'\n'+tables+table+calc+'\n'+macro+'\n'+check+apply+NUMERIC_MAIN
    menu = (ref/'src/menu.c').read_text()
    menu_source = MENU_PREFIX+'\n'+function(menu,'Menu_MoveCursor')+'\n'+function(menu,'Menu_ProcessInput')+'\n'+MENU_MAIN
    return numeric, menu_source, full_check+'\n\n'+full_apply


def numeric_cases(base_pp):
    for kind,slot,ups,base,pattern in itertools.product(range(6),range(4),range(4),base_pp,range(4)):
        bases=[35,40,1,5];bases[slot]=base
        bonuses=[0,1,2,3];bonuses[slot]=ups
        caps=[b+b*20*u//100 for b,u in zip(bases,bonuses)]
        pp=[0 if pattern==0 else max(0,c-1) if pattern==1 else c if pattern==2 else c+1 for c in caps]
        yield bytes([kind,slot,99,1,1,1,*bases,*pp,*bonuses])
    for kind,slot,ups,friend,bonuses in itertools.product([4,5],range(4),range(4),range(256),range(8)):
        bs=[0,1,2,3];bs[slot]=ups
        yield bytes([kind,slot,friend,bonuses&1,(bonuses>>1)&1,(bonuses>>2)&1,35,40,1,5,7,8,0,1,*bs])


def main():
    p=argparse.ArgumentParser();p.add_argument('--reference',type=Path,required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args()
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==COMMIT
    a.out.mkdir(parents=True,exist_ok=True)
    numeric,menu,full=build_sources(a.reference)
    (a.out/'original-pokemon-functions.c').write_text(full+'\n')
    base_pp=sorted({int(v) for v in re.findall(r'\.pp\s*=\s*(\d+)',(a.reference/'src/data/battle_moves.h').read_text())})
    inputs={'numeric':b''.join(numeric_cases(base_pp)),'menu':b''.join(bytes([key&255,key>>8,count,slot]) for count in range(1,5) for slot in range(count) for key in range(1024))}
    metadata={'commit':COMMIT,'scope':'Verbatim PP-specific branches and macro; field-only host facade. Menu input functions verbatim. No parent rendering/PSA claim.','base_pp':base_pp,'sources':{},'cases':{}}
    for rel in ['src/pokemon.c','src/menu.c','src/data/pokemon/item_effects.h','src/data/battle_moves.h','include/constants/item_effects.h']:
        data=(a.reference/rel).read_bytes()
        assert data==subprocess.check_output(['git','show',f'{COMMIT}:{rel}'],cwd=a.reference),rel
        metadata['sources'][rel]=hashlib.sha256(data).hexdigest()
    with tempfile.TemporaryDirectory(prefix='firered-pp-oracle-') as temp:
        for kind,source,size in [('numeric',numeric,18),('menu',menu,4)]:
            c=a.out/(kind+'-oracle.c');c.write_text(source)
            (a.out/(kind+'-inputs.bin')).write_bytes(inputs[kind])
            results=[]
            for flags in [['-O0'],['-O2'],['-O1','-g','-fsanitize=address,undefined','-fno-omit-frame-pointer']]:
                exe=Path(temp)/(kind+str(len(results)))
                subprocess.run(['cc','-std=c99',*flags,str(c),'-o',str(exe)],check=True)
                results.append(subprocess.run([str(exe)],input=inputs[kind],stdout=subprocess.PIPE,check=True).stdout)
            assert results[0]==results[1]==results[2]
            (a.out/(kind+'-expected.bin')).write_bytes(results[0])
            metadata['cases'][kind]=len(inputs[kind])//size
    metadata['sha256']={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(a.out.iterdir()) if f.name!='provenance.json'}
    (a.out/'provenance.json').write_text(json.dumps(metadata,indent=2)+'\n')
    print(json.dumps(metadata['cases']))


if __name__=='__main__': main()
