#!/usr/bin/env python3
"""Unchanged MoveRelearnerStateMachine C with declared host service stubs.

Exercises state/print/fanfare/fade/result/overwrite gates. List input has a
separate original-C oracle. Printer, palette, Summary and GiveMoveToMon are
controlled services here; this is not a full ROM rendering/timing trace.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
from reproduce_daycare_menu_original import function

ROOT = Path(__file__).resolve().parents[2]
STUB = r'''
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef int8_t s8;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define PALETTES_ALL 0xffffffffu
#define RGB_BLACK 0
#define FONT_NORMAL_COPY_2 3
#define A_BUTTON 1
#define JOY_NEW(x) (newA)
#define MON_DATA_MOVE1 0
#define MUS_LEVEL_UP 258
#define SE_SELECT 5
struct {u8 state,selectedPartyMember,selectedIndex,selectedMoveSlot,listMenuTaskId;
 u16 learnableMoves[25],listMenuScrollPos,listMenuScrollRow;bool8 scheduleMoveInfoUpdate;}owner,*sMoveRelearner=&owner;
struct Pokemon {u16 moves[4];u8 pp[4];}gPlayerParty[1];
u8 gPlayerPartyCount=1,gStringVar2[1],gStringVar3[1],gMoveNames[256][1];
u16 gSpecialVar_0x8004;
struct {bool8 active;}gPaletteFade;
bool8 printer,newA,fanfare,give; s8 answer;
u16 events[32],nevents;
const u8 gText_TeachWhichMoveToMon[]={0},gText_TeachMoveQues[]={1},gText_MonLearnedMove[]={2},
 gText_MonIsTryingToLearnMove[]={3},gText_StopLearningMove[]={4},gText_1_2_and_Poof[]={5},
 gText_MonForgotOldMoveAndMonLearnedNewMove[]={6},gText_GiveUpTryingToTeachNewMove[]={7},
 gText_WhichMoveShouldBeForgotten[]={8},sMoveRelearnerYesNoMenuTemplate[]={0};
void event(u16 value){assert(nevents<32);events[nevents++]=value;}
void BeginNormalPaletteFade(uint32_t mask,int delay,int from,int to,int color){event(from==16?1:2);}
void ShowBg(int id){} void LoadMoveInfoUI(void){} void DrawTextBorderOnWindows6and7(void){}
void PrintTeachWhichMoveToStrVar1(bool8 init){if(!init)event(100);}
void MoveLearnerInitListMenu(void){}
void MoveRelearnerMenuHandleInput(void){} /* independently qualified ListMenu leaf */
void CreateYesNoMenu(const void*t,int font,int x,int y,int tile,int palette,int cursor){event(3);}
s8 YesNoMenuProcessInput(void){event(4);return answer;}
u16 GiveMoveToMon(struct Pokemon*p,u16 move){event(5);return give?0:0xffff;}
void StringExpandPlaceholdersAndPrintTextOnWindow7Color2(const u8*t){event(100+*t);}
void ListMenuGetScrollAndRow(int id,u16*s,u16*r){}
void FreeAllWindowBuffers(void){event(6);}
void CB2_MoveRelearner_Resume(void){} void CB2_ReturnToField(void){}
void ShowSelectMovePokemonSummaryScreen(struct Pokemon*p,u8 slot,u8 last,void(*cb)(void),u16 move){event(7);}
void Free(void*p){event(8);}
void SetMainCallback2(void(*cb)(void)){event(9);}
void PrintMoveInfoHandleCancel_CopyToVram(void){}
u16 GetMonData(struct Pokemon*p,u8 slot){event(10);return p->moves[slot];}
void StringCopy(u8*d,const u8*s){*d=*s;}
void RemoveMonPPBonus(struct Pokemon*p,u8 slot){event(11);p->pp[slot]=0;}
void SetMonMoveSlot(struct Pokemon*p,u16 move,u8 slot){event(12);p->moves[slot]=move;}
void PlayFanfare(u16 id){event(13);}
bool8 IsFanfareTaskInactive(void){return !fanfare;}
void PlaySE(u16 id){event(14);}
static void hash(uint32_t*h,u16 value){for(int i=0;i<2;i++){*h=(*h^(value&255))*16777619u;value>>=8;}}
'''
MAIN = r'''
int main(void){
 for(u16 i=0;i<256;i++)gMoveNames[i][0]=i;
 const u8 slots[]={0,3,4};
 for(u8 stage=0;stage<34;stage++){
  uint32_t h=2166136261u,count=0;
  for(printer=0;printer<2;printer++)for(gPaletteFade.active=0;gPaletteFade.active<2;gPaletteFade.active++)
  for(fanfare=0;fanfare<2;fanfare++)for(newA=0;newA<2;newA++)
  for(answer=-2;answer<=1;answer++)for(give=0;give<2;give++)for(u8 si=0;si<3;si++){
   memset(&owner,0,sizeof(owner));owner.state=stage;owner.selectedIndex=2;
   owner.selectedMoveSlot=slots[si];owner.learnableMoves[2]=102;
   gStringVar2[0]=gStringVar3[0]=255;gSpecialVar_0x8004=85;nevents=0;
   for(u8 i=0;i<4;i++){gPlayerParty[0].moves[i]=10+i;gPlayerParty[0].pp[i]=i;}
   if(!printer)MoveRelearnerStateMachine();
   u16 values[]={owner.state,gSpecialVar_0x8004,gStringVar2[0],gStringVar3[0],
    gPlayerParty[0].moves[0],gPlayerParty[0].moves[1],gPlayerParty[0].moves[2],gPlayerParty[0].moves[3],
    gPlayerParty[0].pp[0],gPlayerParty[0].pp[1],gPlayerParty[0].pp[2],gPlayerParty[0].pp[3],nevents};
   for(u8 i=0;i<sizeof(values)/sizeof(values[0]);i++)hash(&h,values[i]);
   for(u8 i=0;i<nevents;i++)hash(&h,events[i]);count++;
  }
  printf("%u %u %08x\n",stage,count,h);
 }
}
'''


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("reference", type=Path)
    ap.add_argument("--output", type=Path, default=ROOT / "crates/firered-app/tests/fixtures/relearner_flow")
    args = ap.parse_args()
    source = (args.reference / "src/learn_move.c").read_text()
    original = function(source, "MoveRelearnerStateMachine")
    defines = "\n".join(re.findall(r"^#define MENU_STATE_.*$", source, re.M))
    with tempfile.TemporaryDirectory(prefix="firered-relearner-flow-") as temp:
        src, exe = Path(temp) / "probe.c", Path(temp) / "probe"
        src.write_text(STUB + defines + "\n" + original + MAIN)
        subprocess.run(["cc", "-std=c99", "-O2", str(src), "-o", str(exe)], check=True)
        rows = subprocess.check_output([str(exe)], text=True).splitlines()
    observations = [{"stage": int(a), "cases": int(b), "fnv1a32": c}
                    for a, b, c in (row.split() for row in rows)]
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "states.json").write_text(json.dumps(observations, indent=2) + "\n")
    provenance = {
        "commit": subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip(),
        "function": "src/learn_move.c::MoveRelearnerStateMachine",
        "sha256": hashlib.sha256(original.encode()).hexdigest(),
        "scope": __doc__,
    }
    (args.output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(f"{sum(r['cases'] for r in observations)} original C controller cases")


if __name__ == "__main__":
    main()
