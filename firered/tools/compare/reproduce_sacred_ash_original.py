#!/usr/bin/env python3
"""Execute the original Sacred Ash callbacks and HP task with field services.

The PokemonUseItemEffects HP branch is copied verbatim; rendering, sound,
printer readiness and Quest Log admission are explicit host boundaries.
"""
import argparse
import ast
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
from reproduce_tm_field_context_original import COMMIT, function

PREFIX = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16;
typedef int16_t s16; typedef uint32_t u32; typedef int32_t s32;
typedef u8 bool8; typedef void (*TaskFunc)(u8); typedef void (*MainCallback)(void);
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
#define SPECIES_NONE 0
#define PARTY_MENU_TYPE_FIELD 0
#define PARTY_MENU_TYPE_IN_BATTLE 1
#define PARTY_LAYOUT_SINGLE 0
#define PARTY_ACTION_USE_ITEM 1
#define PARTY_MSG_NONE 127
#define PARTY_MSG_USE_ON_WHICH_MON 5
#define PARTY_MSG_TEACH_WHICH_MON 6
#define POCKET_BERRY_POUCH 2
#define POCKET_TM_CASE 3
#define ITEM_EFFECT_SACRED_ASH 10
#define DRAW_MENU_BOX_AND_TEXT 1
#define STR_CONV_MODE_LEFT_ALIGN 0
#define SE_USE_ITEM 1
#define QL_EVENT_USED_ITEM 4
#define MAX_BATTLERS_COUNT 4
#define B_SIDE_PLAYER 0
#define BUFFER_A 0
#define REQUEST_ALL_BATTLE 0
enum {MON_DATA_SPECIES,MON_DATA_HP,MON_DATA_MAX_HP};
struct Pokemon {u16 species,hp,maxhp;u8 status;};
static struct Pokemon gPlayerParty[6],*sSacredAshQuestLogMonBackup;
static struct {u8 slotId,menuType;} gPartyMenu;
static struct {s16 data[16];void *exitCallback;} internal,*sPartyMenuInternal=&internal;
static struct {s16 data[16];TaskFunc func,follow;} gTasks[1];
static struct {u8 statusSpriteId;} sPartyMenuBoxes[6];
static struct {u8 invisible;} gSprites[6];
static struct {u8 active;} gPaletteFade;
static struct {u8 inBattle;} gMain;
static struct {u16 hp;} gBattleMons[4];
static struct {u8 numRevivesUsed,numHealingItemsUsed;} gBattleResults;
static struct {u16 levelUpHP;} gBattleScripting;
static u8 gAbsentBattlerFlags,gActiveBattler,gBattlerPartyIndexes[4];
static const u8 gBitTable[]={1,2,4,8};
static s32 gBattleMoveDamage;
static u16 gSpecialVar_ItemId=45;
static bool8 gPartyMenuUseExitCallback;
static u8 gStringVar1[64],gStringVar2[64],gStringVar4[128];
static const u8 gText_WontHaveEffect[]={0},gText_PkmnHPRestoredByVar2[]={1};
static unsigned visual,wait_left,wait_length,consumed,recorded=255;
static uint64_t events;
static void mix(uint64_t *h,uint64_t v){for(int i=0;i<8;i++){*h^=(u8)(v>>(i*8));*h*=UINT64_C(1099511628211);}}
static void event(unsigned id,unsigned a,unsigned b){mix(&events,id);mix(&events,a);mix(&events,b);}
static u32 get(struct Pokemon*m,int f){return f==MON_DATA_SPECIES?m->species:f==MON_DATA_HP?m->hp:m->maxhp;}
#define GetMonData(m,f,...) get(m,f)
static void SetMonData(struct Pokemon*m,int f,const void*p){if(f==MON_DATA_HP){memcpy(&m->hp,p,sizeof(m->hp));event(1,m-gPlayerParty,m->hp);}}
static void PlaySE(int id){event(2,0,0);}
static void SetPartyMonAilmentGfx(struct Pokemon*m,void*b){event(3,m-gPlayerParty,0);}
static void DisplayPartyPokemonLevelCheck(struct Pokemon*m,void*b,int mode){event(4,m-gPlayerParty,0);}
static void AnimatePartySlot(u8 slot,u8 active){event(5,slot,active);if(active)visual=slot;}
static void DisplayPartyPokemonHPCheck(struct Pokemon*m,void*b,int mode){}
static void DisplayPartyPokemonHPBarCheck(struct Pokemon*m,void*b){}
static void SetTaskFuncWithFollowupFunc(u8 t,TaskFunc f,TaskFunc next){gTasks[t].func=f;gTasks[t].follow=next;}
static void SwitchTaskToFollowupFunc(u8 t){gTasks[t].func=gTasks[t].follow;}
static void ConvertIntToDecimalStringN(u8*b,unsigned n,int mode,int digits){event(6,n,0);}
static void GetMonNickname(struct Pokemon*m,u8*b){event(12,m-gPlayerParty,0);}
static void StringExpandPlaceholders(u8*dst,const u8*src){event(13,src[0],0);}
static void DisplayPartyMenuMessage(const u8*text,bool8 keep){event(7,text==gText_WontHaveEffect?0:1,keep);wait_left=wait_length;}
static void ScheduleBgCopyTilemapToVram(u8 bg){event(8,bg,0);}
static bool8 IsPartyMenuTextPrinterActive(void){return wait_left!=0;}
static void ItemUse_SetQuestLogEvent(int e,struct Pokemon*m,u16 item,u16 param){recorded=m-gPlayerParty;event(9,recorded,0);}
static void RemoveBagItem(u16 item,u16 n){consumed+=n;event(10,n,0);}
static void End(u8 task){}
static void Task_ClosePartyMenu(u8 task){event(11,0,0);gTasks[task].func=End;}
static void CB2_SetUpExitToBattleScreen(void){}
static void CB2_ReturnToBagMenu(void){}
static void CB2_ReturnToBerryPouchMenu(void){}
static void CB2_ReturnToTMCaseMenu(void){}
static u8 GetItemEffectType(u16 item){return ITEM_EFFECT_SACRED_ASH;}
static u8 GetPartyLayoutFromBattleType(void){return 0;}
static u8 GetPocketByItemId(u16 item){return 0;}
static void Task_HandleChooseMonInput(u8 t){}
static void InitPartyMenu(u8 type,u8 layout,u8 action,u8 keep,u8 msg,TaskFunc task,MainCallback cb){gPartyMenu.menuType=type;gTasks[0].func=task;visual=gPartyMenu.slotId;}
static void CopyPlayerPartyMonToBattleData(u8 a,u8 b){}
static u8 GetPartyIdFromBattlePartyId(u8 i){return i;}
static u8 GetBattlerSide(u8 i){return 0;}
static void BtlController_EmitGetMonData(int a,int b,int c){}
static void MarkBattlerForControllerExec(u8 i){}
static void Task_SetSacredAshCB(u8);
static void Task_SacredAshLoop(u8);
static void UseSacredAsh(u8);
static void Task_SacredAshDisplayHPRestored(u8);
static void Task_ClosePartyMenuAfterText(u8);
void ItemUseCB_SacredAsh(u8,TaskFunc);
static void (*gItemUseCB)(u8,TaskFunc)=ItemUseCB_SacredAsh;
'''

MAIN = r'''
static unsigned phase(void){TaskFunc f=gTasks[0].func;return f==Task_SetSacredAshCB?0:f==Task_PartyMenuModifyHP?1:f==Task_SacredAshDisplayHPRestored?2:f==Task_SacredAshLoop?3:f==Task_ClosePartyMenuAfterText?4:5;}
int main(void){
 printf("[");unsigned cases=0;
 for(unsigned count=0;count<=6;count++)for(unsigned mask=0;mask<(1u<<count);mask++)for(unsigned pattern=0;pattern<3;pattern++)for(unsigned waiting=0;waiting<2;waiting++){
  memset(gPlayerParty,0,sizeof(gPlayerParty));memset(&gPartyMenu,0,sizeof(gPartyMenu));memset(&internal,0,sizeof(internal));memset(gTasks,0,sizeof(gTasks));
  sSacredAshQuestLogMonBackup=NULL;gPartyMenuUseExitCallback=0;consumed=wait_left=0;recorded=255;wait_length=waiting?3:0;
  const u16 maxes[3][6]={{1,2,3,4,5,6},{1,41,97,100,256,714},{0,1,1,0,1,1}};
  for(unsigned i=0;i<6;i++){gPlayerParty[i]=(struct Pokemon){i<count?i+1:0,i<count&&!(mask&(1u<<i))?maxes[pattern][i]:0,maxes[pattern][i],i%2};sPartyMenuBoxes[i].statusSpriteId=i;gSprites[i].invisible=!(i%2);}
  CB2_ShowPartyMenuForItemUse();unsigned initial=gPartyMenu.slotId;
  uint64_t hash=UINT64_C(14695981039346656037);unsigned frames=0;
  do {
   gPaletteFade.active=waiting&&frames<3;events=UINT64_C(14695981039346656037);gTasks[0].func(0);
   unsigned first=sSacredAshQuestLogMonBackup?(unsigned)(sSacredAshQuestLogMonBackup-gPlayerParty):255;
   unsigned values[]={phase(),gPartyMenu.slotId,internal.data[0],internal.data[1],internal.data[2],first,visual,
     gTasks[0].data[0],gTasks[0].data[1],gTasks[0].data[5],gTasks[0].data[3],wait_left,consumed,recorded};
   for(unsigned i=0;i<14;i++)mix(&hash,values[i]);for(unsigned i=0;i<6;i++)mix(&hash,gPlayerParty[i].hp);mix(&hash,events);
   if(wait_left)--wait_left;if(++frames>10000)return 2;
  } while(gTasks[0].func!=End);
  printf("%s{\"input\":[%u,%u,%u,%u],\"initial\":%u,\"frames\":%u,\"hash\":%llu,\"consumed\":%u,\"recorded\":%u}",cases++?",":"",count,mask,pattern,waiting,initial,frames,(unsigned long long)hash,consumed,recorded);
 }
 puts("]");return 0;
}
'''


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--decomp', type=Path, required=True)
    parser.add_argument('--out', type=Path, default=Path(__file__).resolve().parents[2]/'assets/sacred_ash_native')
    args = parser.parse_args()
    paths = ['src/party_menu.c', 'src/pokemon.c', 'src/data/pokemon/item_effects.h',
             'include/constants/item_effects.h', 'src/strings.c', 'charmap.txt']
    sources = {}
    for rel in paths:
        raw = (args.decomp/rel).read_bytes()
        assert raw == subprocess.check_output(['git', 'show', f'{COMMIT}:{rel}'], cwd=args.decomp), rel
        sources[rel] = raw
    party = sources['src/party_menu.c'].decode()
    pokemon = sources['src/pokemon.c'].decode()
    functions = ['CB2_ShowPartyMenuForItemUse', 'Task_SetSacredAshCB', 'ItemUseCB_SacredAsh',
                 'UseSacredAsh', 'Task_SacredAshLoop', 'Task_SacredAshDisplayHPRestored', 'Task_ClosePartyMenuAfterText']
    ash = '\n\n'.join(function(party, name) for name in functions)
    hp_start = party.index('#define tHP           data[0]')
    hp_end = party.index('#undef tStartHP', hp_start) + len('#undef tStartHP')
    hp = party[hp_start:hp_end]
    table = re.search(r'static const u8 sItemEffect_SacredAsh\[7\] = \{.*?\n\};', sources['src/data/pokemon/item_effects.h'].decode(), re.S).group()
    original_apply = function(pokemon, 'PokemonUseItemEffects')
    start = original_apply.index('                    case 2: // ITEM4_HEAL_HP')
    end = original_apply.index('                    case 3: // ITEM4_HEAL_PP', start)
    branch = original_apply[start:end]
    numeric = 'static bool8 ExecuteTableBasedItemEffect_(u8 slot,u16 item,u8 move){\nstruct Pokemon *mon=&gPlayerParty[slot];const u8 *itemEffect=sItemEffect_SacredAsh;u8 val=itemEffect[4]>>2,idx=6,battleMonId=4,usedByAI=0;u32 data=0;int r5;bool8 retVal=TRUE;switch(2){\n' + branch + '}return retVal;}\n'
    macros = '\n#define tUsedOnSlot data[0]\n#define tHadEffect data[1]\n#define tLastSlotUsed data[2]\n'
    source = PREFIX + sources['include/constants/item_effects.h'].decode() + table + numeric + hp + macros + ash + MAIN
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out/'original-functions.c').write_text(hp+'\n'+ash+'\n\n'+original_apply+'\n')
    (args.out/'host-oracle.c').write_text(source)
    results = []
    with tempfile.TemporaryDirectory(prefix='firered-sacred-ash-original-') as temp:
        for flags in [['-O0'], ['-O2'], ['-O1', '-g', '-fsanitize=address,undefined', '-fno-omit-frame-pointer']]:
            exe = Path(temp)/str(len(results))
            subprocess.run(['cc', '-std=c99', *flags, str(args.out/'host-oracle.c'), '-o', str(exe)], check=True)
            results.append(subprocess.run([str(exe)], check=True, capture_output=True))
            assert not results[-1].stderr, results[-1].stderr
    assert len({r.stdout for r in results}) == 1
    cases = json.loads(results[0].stdout)
    (args.out/'cases.json').write_text(json.dumps(cases, separators=(',', ':'))+'\n')
    charmap = sources['charmap.txt'].decode()
    chars = {m[1].replace(r"\'", "'"):bytes.fromhex(m[2]) for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b",charmap,re.M)}
    controls = {m[1]:bytes.fromhex(m[2]) for m in re.finditer(r'^([A-Z_0-9]+)\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b',charmap,re.M)}
    for name, label in [('NoEffect','gText_WontHaveEffect'),('Restored','gText_PkmnHPRestoredByVar2')]:
        literal = re.search(r'const u8 '+label+r'\[\] = _\((".*?")\);',sources['src/strings.c'].decode()).group(1)
        text = ast.literal_eval(literal)
        tokens = re.findall(r'\{([^}]+)\}|([^{}])',text)
        raw = b''.join(controls[a] if a else (b'\xfe' if b=='\n' else chars[b]) for a,b in tokens)+b'\xff'
        (args.out/(name+'.bin')).write_bytes(raw)
    metadata = dict(commit=COMMIT,cases=len(cases),frames=sum(c['frames'] for c in cases),
                    scope='Original Sacred Ash entry/callbacks/HP tasks and verbatim field HP effect branch; source text. Graphics, audio, printer readiness and Quest Log admission are host services. No full-machine or battle fidelity claim.',
                    O0_O2_equal=True,ASan_UBSan_diagnostics=[],sources={p:hashlib.sha256(v).hexdigest() for p,v in sources.items()},
                    sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(args.out.iterdir()) if p.name!='manifest.json'})
    (args.out/'manifest.json').write_text(json.dumps(metadata,indent=2)+'\n')
    print(json.dumps({k:metadata[k] for k in ('cases','frames','O0_O2_equal','ASan_UBSan_diagnostics')}))


if __name__ == '__main__':
    main()
