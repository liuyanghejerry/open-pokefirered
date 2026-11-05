#!/usr/bin/env python3
"""Replay unchanged learn_move.c and ListMenu input; save compact per-size hashes.

Text, sprites, sound and VRAM APIs are observation stubs. This checks input,
selection, scroll, prompt choice and visibility, not graphics or frame timing.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_daycare_menu_original import function

ROOT = Path(__file__).resolve().parents[2]
FUNCTIONS = {
    "src/list_menu.c": ["ListMenuUpdateSelectedRowIndexAndScrollOffset",
        "ListMenuChangeSelection", "ListMenu_ProcessInput"],
    "src/learn_move.c": ["MoveRelearnerMenu_MoveCursorFunc", "MoveRelearnerMenuHandleInput"],
}
STUB = r'''
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;
typedef int32_t s32;typedef u8 bool8;typedef u16 bool16;
#define TRUE 1
#define FALSE 0
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define DPAD_LEFT 32
#define DPAD_RIGHT 16
#define L_BUTTON 512
#define R_BUTTON 256
#define JOY_NEW(k) (gMain.newKeys&(k))
#define LIST_CANCEL -2
#define LIST_HEADER -3
#define LIST_NOTHING_CHOSEN -1
#define LIST_NO_MULTIPLE_SCROLL 0
#define LIST_MULTIPLE_SCROLL_DPAD 1
#define LIST_MULTIPLE_SCROLL_L_R 2
#define COPYWIN_GFX 2
#define SE_SELECT 5
struct {u16 newKeys,newAndRepeatedKeys;}gMain;
struct ListMenuItem {const u8*label;s32 index;};
struct ListMenuTemplate {const struct ListMenuItem*items;u16 totalItems,maxShowed;u8 windowId,scrollMultiple;};
struct ListMenu {struct ListMenuTemplate template;u16 cursorPos,itemsAbove;};
struct {struct ListMenu data[1];} gTasks[1];
struct {u8 state,numLearnableMoves,selectedIndex,listMenuTaskId,scrollPositionMaybe;
        bool8 scheduleMoveInfoUpdate;u8 listMenuStrbufs[25][13];} relearner,*sMoveRelearner=&relearner;
struct {bool8 invisible;}gSprites[2];
static const u8 gText_TeachMoveQues[]={1},gText_GiveUpTryingToTeachNewMove[]={2};
u8 gStringVar2[1],sounds,text;
void PlaySE(u16 id){assert(id==SE_SELECT);sounds++;}
void StringCopy(u8*d,const u8*s){*d=*s;}
void StringExpandPlaceholdersAndPrintTextOnWindow7Color2(const u8*s){text=*s;}
void CopyWindowToVram(u8 id,u8 mode){}
void ListMenuErasePrintedCursor(struct ListMenu*l,u16 row){}
void ListMenuDrawCursor(struct ListMenu*l){}
void ListMenuScroll(struct ListMenu*l,u8 count,bool8 down){}
static void MoveRelearnerMenu_MoveCursorFunc(s32,bool8,struct ListMenu*);
static void ListMenuCallSelectionChangedCallback(struct ListMenu*l,u8 init){
 MoveRelearnerMenu_MoveCursorFunc(l->template.items[l->cursorPos+l->itemsAbove].index,init,l);
}
static void hash_value(u32*h,u16 value){for(int i=0;i<2;i++){*h=(*h^(value&255))*16777619u;value>>=8;}}
'''
MAIN = r'''
int main(void){
 const u16 keys[]={0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,32,64,128,256,512,192,768,1023};
 struct ListMenuItem items[25];
 for(u16 total=1;total<=25;total++){
  u32 hash=2166136261u,count=0;u16 max=total<7?total:7;
  for(u16 i=0;i<total;i++){items[i].index=i==total-1?0xFE:i;items[i].label=NULL;}
  for(u16 scroll=0;scroll<=total-max;scroll++)for(u16 row=0;row<max;row++)
  for(u16 k=0;k<sizeof(keys)/sizeof(keys[0]);k++)for(u16 r=0;r<16;r++){
   memset(&relearner,0,sizeof(relearner));sounds=text=0;gStringVar2[0]=255;
   relearner.state=4;relearner.numLearnableMoves=total;
   relearner.selectedIndex=items[scroll+row].index;
   for(u16 i=0;i<total;i++)relearner.listMenuStrbufs[i][0]=i;
   gSprites[0].invisible=gSprites[1].invisible=TRUE;
   gTasks[0].data[0]=(struct ListMenu){{items,total,max,6,0},scroll,row};
   gMain.newKeys=keys[k];gMain.newAndRepeatedKeys=r<<4;
   MoveRelearnerMenuHandleInput();
   u16 values[]={scroll,row,keys[k],r<<4,gTasks[0].data[0].cursorPos,
    gTasks[0].data[0].itemsAbove,relearner.selectedIndex,relearner.state,sounds,
    relearner.scheduleMoveInfoUpdate,gSprites[0].invisible,gSprites[1].invisible,
    text,gStringVar2[0]};
   for(u16 i=0;i<sizeof(values)/sizeof(values[0]);i++)hash_value(&hash,values[i]);
   count++;
  }
  printf("%u %u %08x\n",total,count,hash);
 }
}
'''


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("reference", type=Path)
    ap.add_argument("--output", type=Path, default=ROOT / "crates/firered-app/tests/fixtures/relearner_list")
    args = ap.parse_args()
    files = {name: (args.reference / name).read_text() for name in FUNCTIONS}
    extracted = {name: {symbol: function(files[name], symbol) for symbol in symbols}
                 for name, symbols in FUNCTIONS.items()}
    body = STUB + "\n" + "\n".join(f for fs in extracted.values() for f in fs.values()) + MAIN
    with tempfile.TemporaryDirectory(prefix="firered-relearner-list-") as temp:
        source, binary = Path(temp) / "probe.c", Path(temp) / "probe"
        source.write_text(body)
        subprocess.run(["cc", "-std=c99", "-O2", str(source), "-o", str(binary)], check=True)
        lines = subprocess.check_output([str(binary)], text=True).splitlines()
    rows = [{"total": int(n), "cases": int(count), "fnv1a32": hash_}
            for n, count, hash_ in (line.split() for line in lines)]
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "input.json").write_text(json.dumps(rows, indent=2) + "\n")
    provenance = {
        "commit": subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip(),
        "functions": {name: {symbol: hashlib.sha256(text.encode()).hexdigest()
                            for symbol, text in fs.items()} for name, fs in extracted.items()},
        "scope": "Unchanged C input and selection callbacks; text/sound/sprite/VRAM services are stubs. No rendering or frame timing claim.",
    }
    (args.output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(f"{sum(row['cases'] for row in rows)} original C input cases; {len(rows)} compact hashes")


if __name__ == "__main__":
    main()
