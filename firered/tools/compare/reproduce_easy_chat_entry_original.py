#!/usr/bin/env python3
"""Run original Easy Chat entry tasks inside the original Overworld callback.

The nonlink Common_ShowEasyChatScreen caller has finished its initial fade.
Graphics allocation succeeds; a declared DMA service interrupts the spinning
initializer once. This checks callback/task ordering, not graphics or CPU cycles.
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
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int8_t s8; typedef int16_t s16; typedef uint8_t bool8; typedef uint32_t bool32;
typedef void (*MainCallback)(void); typedef void (*TaskFunc)(u8);
#define TRUE 1
#define FALSE 0
#define NUM_TASKS 16
#define HEAD_SENTINEL 254
#define TAIL_SENTINEL 255
#define EZCHAT_TASK_STATE 0
#define EZCHAT_TASK_TYPE 1
#define EZCHAT_TASK_WORDS 2
#define EZCHAT_TASK_MAINCALLBACK 4
#define EASY_CHAT_TYPE_PROFILE 0
#define EASY_CHAT_TYPE_QUESTIONNAIRE 14
#define PALETTES_ALL 0xffffffff
#define RGB_BLACK 0
#define SE_SELECT 5
#define FLAG_SYS_SET_TRAINER_CARD_PROFILE 1
struct Task {TaskFunc func; u8 isActive,prev,next,priority; s16 data[16];};
static struct Task gTasks[16];
static struct {MainCallback callback2;} gMain;
static struct {bool8 active;} gPaletteFade;
static MainCallback vblank;
static uintptr_t args[16][8];
static u16 words[4];
static int kind,read_keys,scripts,animate,oam,palette,tileset,clock_ticks,irqs,load_calls,comma;
static void row(int phase);
static void DoEasyChatScreen(u8,u16 *,MainCallback);
static void FieldVBlank(void){}
static void Caller(void){abort();}
static void SetVBlankCallback(MainCallback cb){vblank=cb;}
static void SetMainCallback2(MainCallback cb){gMain.callback2=cb;}
static void SetWordTaskArg(u8 id,u8 at,uintptr_t value){args[id][at]=value;}
static uintptr_t GetWordTaskArg(u8 id,u8 at){return args[id][at];}
static bool8 IsUpdateLinkStateCBActive(void){return FALSE;}
static void SetFieldVBlankCallback(void){vblank=FieldVBlank;}
static void ResetSpriteData(void){}
static void FreeAllSpritePalettes(void){}
static void ResetPaletteFade(void){gPaletteFade.active=FALSE;}
static bool8 InitEasyChatSelection(void){return TRUE;}
static bool8 EasyChat_AllocateResources(u8 type,u16 *w){return TRUE;}
static bool8 InitEasyChatGraphicsWork(void){return TRUE;}
static bool8 LoadEasyChatGraphics(void){
 if(load_calls++==0)return TRUE;
 row(0); /* The same Task_InitEasyChat is suspended on its pending DMA. */
 if(vblank)vblank();irqs++; /* VBlank services the declared DMA. */
 return FALSE;
}
static void DestroyEasyChatSelectionData(void){}
static void EasyChat_FreeResources(void){}
static void DestroyEasyChatGraphicsResources(void){}
static void FreeAllWindowBuffers(void){}
static void TransferPlttBuffer(void){}
static void LoadOam(void){}
static void ProcessSpriteCopyRequests(void){}
static void BlendPalettes(u32 mask,u8 coefficient,u16 color){}
static void BeginNormalPaletteFade(u32 mask,s8 delay,u8 start,u8 end,u16 color){gPaletteFade.active=TRUE;}
static u16 EasyChatScreen_HandleJoypad(void){return 0;}
static void PlaySE(u16 id){}
static void EasyChatInterfaceCommand_Setup(u16 id){}
static bool8 EasyChatInterfaceCommand_Run(void){return FALSE;}
static void CompareQuestionnaireResponseWithPassphrase(void){}
static void CompareProfileResponseWithPassphrase(void){}
static void FlagSet(u16 flag){}
static void ScriptContext_RunScript(void){
 scripts++;
 DoEasyChatScreen(kind,words,Caller);
 /* The immediately following fadescreen FADE_FROM_BLACK, with no waitstate. */
 BeginNormalPaletteFade(PALETTES_ALL,0,16,0,RGB_BLACK);
}
static void AnimateSprites(void){animate++;}
static void CameraUpdate(void){}
static void SetQuestLogEvent_Arrived(void){}
static void UpdateCameraPanning(void){}
static void BuildOamBuffer(void){oam++;}
static void UpdatePaletteFade(void){palette++;}
static void UpdateTilesetAnimations(void){tileset++;}
static void DoScheduledBgTilemapCopiesToVram(void){}
'''

DRIVER = r'''
static void row(int phase){
 int id=FindFirstActiveTask(),count=0;
 for(int i=0;i<16;i++)count+=gTasks[i].isActive;
 printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d]",comma++?",":"",
  phase,gTasks[id].func==Task_RunEasyChat,gTasks[id].data[EZCHAT_TASK_STATE],id,count,
  gTasks[id].priority,read_keys,scripts,animate,oam,palette,tileset,clock_ticks,
  gPaletteFade.active,irqs);
}
int main(void){
 puts("[");
 for(int i=0;i<2;i++){
  kind=i?14:0;read_keys=scripts=animate=oam=palette=tileset=clock_ticks=irqs=load_calls=comma=0;
  ResetTasks();CreateTask(TaskDummy,80);gPaletteFade.active=FALSE;vblank=FieldVBlank;
  printf("%s{\"type\":%d,\"rows\":[",i?",":"",kind);
  read_keys++;CB2_Overworld();clock_ticks++;row(1);
  read_keys++;gMain.callback2();clock_ticks++;row(2);
  puts("]}");
 }puts("]");
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    assert subprocess.check_output(
        ['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip() == COMMIT
    args.output.mkdir(parents=True, exist_ok=False)
    groups = [
        ('task.c', ['ResetTasks', 'CreateTask', 'InsertTask', 'DestroyTask',
                    'RunTasks', 'FindFirstActiveTask', 'TaskDummy']),
        ('easy_chat_2.c', ['DoEasyChatScreen', 'CB2_EasyChatScreen',
                           'VBlankCallback_EasyChatScreen', 'SetEasyChatTaskFunc',
                           'Task_InitEasyChat', 'Task_RunEasyChat',
                           'Task_InitEasyChatInternal', 'DismantleEasyChat']),
        ('overworld.c', ['OverworldBasic', 'CB2_Overworld']),
    ]
    chunks, records = [], []
    for name, names in groups:
        source = (args.reference / 'src' / name).read_text()
        for symbol in names:
            chunk = function(source, symbol)
            chunks.append(chunk)
            records.append(dict(path='src/' + name, name=symbol,
                                sha256=hashlib.sha256(chunk.encode()).hexdigest()))
    declarations = '\n'.join(c.split('{', 1)[0].strip() + ';' for c in chunks)
    source = args.output / 'entry.c'
    source.write_text(HOST + declarations + '\n' + '\n'.join(chunks) + DRIVER)
    results = []
    for opt in ['O0', 'O2']:
        binary = args.output / opt
        subprocess.run(['cc', '-std=gnu11', '-' + opt, '-fwrapv', '-w',
                        str(source), '-o', str(binary)], check=True)
        results.append(subprocess.check_output([str(binary)]))
    assert results[0] == results[1]
    manifest = dict(commit=COMMIT, functions=records, O0_O2_identical=True,
                    scope=__doc__.strip(), cases=json.loads(results[0]),
                    columns=['phase', 'run_task', 'state', 'task_id', 'task_count',
                             'priority', 'read_keys', 'scripts', 'animate', 'oam',
                             'palette', 'tileset', 'clock', 'fade_active', 'irqs'])
    (args.output / 'cases.json').write_text(json.dumps(manifest, separators=(',', ':')) + '\n')
    print(json.dumps(dict(cases=manifest['cases'], O0_O2_identical=True)))


if __name__ == '__main__':
    main()
