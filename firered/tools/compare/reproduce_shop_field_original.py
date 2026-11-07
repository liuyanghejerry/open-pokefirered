#!/usr/bin/env python3
"""Run original shop/menu callbacks in the original live 16-slot task list.

The message-printer service reports EOS on its first call. UI drawing is a
typed stub, and FadeScreen only records its invocation; the independent shop
transition fixture covers the palette implementation. No Rust implementation
or expected result is read by this generator.
"""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

from reproduce_tm_field_context_original import COMMIT, function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16;
typedef uint32_t u32; typedef int32_t s32; typedef int16_t s16;
typedef u8 bool8; typedef u16 bool16; typedef void (*TaskFunc)(u8);
#define TRUE 1
#define FALSE 0
#define NUM_TASKS 16
#define REVISION 0
#define HEAD_SENTINEL 254
#define TAIL_SENTINEL 255
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define JOY_NEW(mask) (keys & (mask))
#define MENU_NOTHING_CHOSEN -2
#define MENU_B_PRESSED -1
#define FONT_NORMAL 2
#define FONT_MALE 4
#define FONT_FEMALE 5
#define NPC_TEXT_COLOR_MALE 0
#define MART_TYPE_REGULAR 0
#define MART_TYPE_TMHM 1
#define POCKET_TM_CASE 3
#define COPYWIN_MAP 1
#define SE_SELECT 5
#define FADE_TO_BLACK 1
struct Task {TaskFunc func; u8 isActive,prev,next,priority; s16 data[16];};
static struct Task gTasks[16];
static struct {u8 cursorPos,minCursorPos,maxCursorPos,APressMuted;} sMenu;
static struct {u8 martType,selectedRow,fontId;u16 itemCount;const u16 *itemList;void(*callback)(void);} sShopData;
static const int sShopMenuWindowTemplate=0;
static u8 sShopMenuWindowId,sMessageWindowId;
static TaskFunc sMessageNextTask;
static unsigned keys,sounds,enables,fades,printer_reads;
static uintptr_t targets[16];
static void ScriptContext_Enable(void){enables++;}
static void PlaySE(u16 id){if(id!=SE_SELECT)abort();sounds++;}
static void FadeScreen(u8 mode,u8 delay){if(mode!=1||delay)abort();fades++;}
static u8 ContextNpcGetTextColor(void){return 0;}
static u8 ItemId_GetPocket(u16 id){return 1;}
static u8 AddWindow(const int *p){return 1;}
static void SetStdWindowBorderStyle(u8 id,u8 b){}
static u8 GetMenuCursorDimensionByFont(u8 f,u8 d){return 8;}
static void PrintTextArray(u8 id,...){}
static u8 Menu_InitCursor(u8 w,u8 f,u8 l,u8 t,u8 h,u8 n,u8 c){sMenu.cursorPos=c;sMenu.minCursorPos=0;sMenu.maxCursorPos=n-1;sMenu.APressMuted=0;return c;}
static void PutWindowTilemap(u8 id){}
static void CopyWindowToVram(u8 id,u8 kind){}
static void Menu_RedrawCursor(u8 before,u8 after){}
static void ClearStdWindowAndFrameToTransparent(u8 id,u8 b){}
static void RemoveWindow(u8 id){}
static void RecordTransactionForQuestLog(void){}
static void SetWordTaskArg(u8 id,u8 word,uintptr_t target){if(word!=14)abort();targets[id]=target;}
static void CB2_InitBuyMenu(void){}
static void CB2_GoToSellMenu(void){}
static bool16 RunTextPrinters_CheckActive(u8 id){printer_reads++;return FALSE;}
'''

TABLE = r'''
struct MenuAction {const char *text;union {void(*void_u8)(u8);} func;};
static const struct MenuAction sShopMenuActions_BuySellQuit[]={
 {"BUY",{Task_HandleShopMenuBuy}},{"SELL",{Task_HandleShopMenuSell}},{"SEE YA!",{Task_HandleShopMenuQuit}}
};
'''

DRIVER = r'''
int main(void){
 static const u16 stock[]={4,0};int comma=0;printf("[");
 for(int message=0;message<2;message++)for(int cursor=0;cursor<3;cursor++)
 for(int pressed=0;pressed<256;pressed++)for(int occupied=0;occupied<2;occupied++){
  ResetTasks();memset(&sShopData,0,sizeof(sShopData));memset(&sMenu,0,sizeof(sMenu));
  keys=pressed;sounds=enables=fades=printer_reads=0;memset(targets,0,sizeof(targets));
  if(occupied){CreateTask(TaskDummy,5);CreateTask(TaskDummy,8);CreateTask(TaskDummy,80);}
  sShopData.itemList=stock;sShopData.itemCount=1;sShopData.callback=ScriptContext_Enable;
  if(message){sMessageNextTask=ShowShopMenuAfterExitingBuyOrSellMenu;CreateTask(Task_ContinueTaskAfterMessagePrints,8);}
  else CreateShopMenu(0);
  sMenu.cursorPos=cursor;
  RunTasks();
  int id=255,phase=0;
  for(int i=0;i<16;i++)if(gTasks[i].isActive){
   if(gTasks[i].func==Task_ShopMenu){id=i;phase=1;}
   else if(gTasks[i].func==Task_GoToBuyOrSellMenu){id=i;phase=targets[i]==(uintptr_t)CB2_InitBuyMenu?2:3;}
  }
  printf("%s[%d,%d,%d,%d,%d,%d,%d,%u,%u,%u,%u]",comma++?",":"",message,cursor,pressed,occupied,id,phase,sMenu.cursorPos,enables,sounds,fades,printer_reads);
 }puts("]");
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    ref, out = args.reference, args.output
    assert subprocess.check_output(['git', '-C', str(ref), 'rev-parse', 'HEAD'], text=True).strip() == COMMIT
    out.mkdir(parents=True, exist_ok=False)
    groups = [
        ('src/task.c', ['ResetTasks', 'CreateTask', 'InsertTask', 'DestroyTask', 'RunTasks', 'FindFirstActiveTask', 'TaskDummy']),
        ('src/menu.c', ['Menu_MoveCursorNoWrapAround', 'Menu_GetCursorPos', 'Menu_ProcessInputNoWrapAround']),
        ('src/shop.c', ['CreateShopMenu', 'GetMartTypeFromItemList', 'Task_ShopMenu', 'Task_HandleShopMenuBuy',
                        'Task_HandleShopMenuSell', 'Task_HandleShopMenuQuit', 'ClearShopMenuWindow', 'ShowShopMenuAfterExitingBuyOrSellMenu']),
        ('src/menu_helpers.c', ['Task_ContinueTaskAfterMessagePrints']),
    ]
    chunks, records = [], []
    for path, names in groups:
        source = (ref / path).read_text()
        for name in names:
            chunk = function(source, name)
            chunks.append(chunk)
            records.append(dict(path=path, name=name, sha256=hashlib.sha256(chunk.encode()).hexdigest()))
    declarations = '\n'.join(c.split('{', 1)[0].strip() + ';' for c in chunks)
    # Only the two original callback-address casts need host pointer width.
    body = '\n'.join(chunks).replace('(u32)CB2_', '(uintptr_t)CB2_')
    unit = HOST + declarations + '\nstatic void Task_GoToBuyOrSellMenu(u8 id){abort();}\n' + TABLE + body + DRIVER
    source = out / 'shop-field.c'
    source.write_text(unit)
    results = []
    for opt in ['O0', 'O2']:
        executable = out / opt
        subprocess.run(['cc', '-std=gnu11', '-' + opt, '-fwrapv', '-w', str(source), '-o', str(executable)], check=True)
        results.append(subprocess.check_output([str(executable)]))
    assert results[0] == results[1]
    rows = json.loads(results[0])
    manifest = dict(commit=COMMIT, functions=records, O0_O2_identical=True, rows=rows,
                    scope='3072 initial fixtures: entry or printer EOS, three cursors, all 256 A/B/direction/START/SELECT NEW masks, empty or occupied shared pool. Original live task allocation/traversal and menu callbacks; fixed regular stock, no drawing/VRAM, no palette ticking or ordinary playthrough.')
    (out / 'cases.json').write_text(json.dumps(manifest, separators=(',', ':')) + '\n')
    print(json.dumps(dict(cases=len(rows), O0_O2_identical=True, eos_a=next(r for r in rows if r[:4]==[1,0,1,0]), eos_b=next(r for r in rows if r[:4]==[1,0,2,0]))))


if __name__ == '__main__':
    main()
