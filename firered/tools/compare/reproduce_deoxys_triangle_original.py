#!/usr/bin/env python3
"""Execute the original triangle interaction/wait/movement tasks at O0 and O2.

Declared host leaves own one object, translated sprite coordinates, vars,
flags, sound and the field-effect active bit. The original task.c traversal
and original field_specials.c/field_effect.c callbacks supply all expectations.
This is a task oracle, not a playthrough or a hardware/video oracle.
"""
import argparse
import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef int32_t s32; typedef uint8_t bool8;
typedef void (*TaskFunc)(u8);
#define TRUE 1
#define FALSE 0
#define NUM_TASKS 16
#define HEAD_SENTINEL 254
#define TAIL_SENTINEL 255
#define FLAG_SYS_DEOXYS_AWAKENED 0
#define VAR_DEOXYS_INTERACTION_NUM 0
#define VAR_DEOXYS_INTERACTION_STEP_COUNTER 1
#define OBJ_PLTT_ID(n) (n)
#define PLTT_SIZEOF(n) ((n)*32)
#define LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK 1
#define MAP_BIRTH_ISLAND_EXTERIOR 0
#define MAP_NUM(n) 0
#define MAP_GROUP(n) 0
#define SE_M_CONFUSE_RAY 1
#define SE_DEOXYS_MOVE 2
#define FLDEFF_MOVE_DEOXYS_ROCK 67
#define SAFE_DIV(a,b) ((b)?(a)/(b):0)
struct Task {TaskFunc func; u8 isActive,prev,next,priority; s16 data[16];};
static struct Task gTasks[16];
struct ObjectEvent {struct {s16 x,y;} currentCoords,previousCoords; u8 spriteId,triggerGroundEffectsOnStop;};
static struct ObjectEvent gObjectEvents[1];
struct Sprite {s16 x,y;}; static struct Sprite gSprites[1];
static struct {struct {u8 mapNum,mapGroup;} location;} save;
static typeof(save) *gSaveBlock1Ptr=&save;
static u16 vars[2],gSpecialVar_Result; static u32 gFieldEffectArguments[8];
static int awakened,enabled,active,present,sounds,last_sound,tx,ty;
static const u16 sDeoxysObjectPals[11][64]={0};
/* ORIGINAL_TABLES */
static bool8 FlagGet(u16 id){return awakened;}
static void FlagSet(u16 id){awakened=1;}
static u16 VarGet(u16 id){return vars[id];}
static void VarSet(u16 id,u16 v){vars[id]=v;}
static void ScriptContext_Enable(void){enabled++;}
static void LoadPalette(const void *p,u16 at,u16 size){}
static void ApplyGlobalFieldPaletteTint(u8 bank){}
static bool8 TryGetObjectEventIdByLocalIdAndMap(u8 id,u8 num,u8 group,u8 *out){*out=0;return !present;}
static void PlaySE(u16 id){sounds++;last_sound=id;}
static bool8 FieldEffectActiveListContains(u8 id){return active;}
static void FieldEffectActiveListRemove(u8 id){active=0;}
static u32 FldEff_MoveDeoxysRock(void);
static void FieldEffectStart(u8 id){active=1;FldEff_MoveDeoxysRock();}
static void SetObjEventTemplateCoords(u8 id,s16 x,s16 y){tx=x;ty=y;}
static void ShiftObjectEventCoords(struct ObjectEvent *o,s16 x,s16 y){o->previousCoords=o->currentCoords;o->currentCoords.x=x;o->currentCoords.y=y;}
static void ShiftStillObjectEventCoords(struct ObjectEvent *o){o->previousCoords=o->currentCoords;}
'''

DRIVER = r'''
static void row(int frame){
 int interaction=-1,wait=-1,move=-1;
 for(int i=0;i<16;i++)if(gTasks[i].isActive){
  if(gTasks[i].func==Task_DoDeoxysTriangleInteraction)interaction=i;
  if(gTasks[i].func==Task_WaitDeoxysFieldEffect)wait=i;
  if(gTasks[i].func==Task_MoveDeoxysRock_Step)move=i;
 }
 printf("%s[%d,%u,%u,%u,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d]",frame==-1?"":",",
  frame,vars[0],vars[1],gSpecialVar_Result,awakened,enabled,active,gSprites[0].x,gSprites[0].y,
  gObjectEvents[0].currentCoords.x-7,gObjectEvents[0].currentCoords.y-7,
  gObjectEvents[0].previousCoords.x-7,gObjectEvents[0].previousCoords.y-7,tx,ty,
  gObjectEvents[0].triggerGroundEffectsOnStop,interaction,wait,move,sounds,last_sound);
}
static void run(int stage,int steps,int awake,int has_object,int comma){
 ResetTasks();memset(gObjectEvents,0,sizeof gObjectEvents);memset(gFieldEffectArguments,0,sizeof gFieldEffectArguments);
 vars[0]=stage;vars[1]=steps;gSpecialVar_Result=99;awakened=awake;present=has_object;
 enabled=active=sounds=last_sound=0;tx=sDeoxysCoords[stage][0];ty=sDeoxysCoords[stage][1];
 gSprites[0].x=tx*16;gSprites[0].y=ty*16;
 gObjectEvents[0].currentCoords.x=tx+7;gObjectEvents[0].currentCoords.y=ty+7;
 gObjectEvents[0].previousCoords=gObjectEvents[0].currentCoords;
 printf("%s{\"stage\":%d,\"steps\":%d,\"awakened\":%d,\"present\":%d,\"rows\":[",comma?",":"",stage,steps,awake,has_object);
 DoDeoxysTriangleInteraction();row(-1);
 for(int i=0;i<65;i++){RunTasks();row(i);if(enabled)break;}
 printf("]}");
}
int main(void){
 int comma=0;puts("[");
 run(0,0,0,1,comma++);run(0,99,0,1,comma++);
 for(int stage=1;stage<=10;stage++){
  run(stage,0,0,1,comma++);run(stage,sDeoxysStepCaps[stage-1],0,1,comma++);
  run(stage,sDeoxysStepCaps[stage-1]+1,0,1,comma++);
 }
 run(10,99,1,1,comma++);run(0,0,0,0,comma++);puts("]");
}
'''


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--reference', type=Path, required=True)
    p.add_argument('--output', type=Path, required=True)
    args = p.parse_args()
    chunks, records, tables = [], [], []
    for name, symbols in [
        ('task.c', ['ResetTasks','CreateTask','InsertTask','DestroyTask','RunTasks','FindFirstActiveTask','TaskDummy']),
        ('field_specials.c', ['DoDeoxysTriangleInteraction','Task_DoDeoxysTriangleInteraction','MoveDeoxysObject','Task_WaitDeoxysFieldEffect']),
        ('field_effect.c', ['FldEff_MoveDeoxysRock','Task_MoveDeoxysRock_Step']),
    ]:
        source = subprocess.check_output(['git','-C',str(args.reference),'show',f'{COMMIT}:src/{name}'], text=True)
        if name == 'field_specials.c':
            for symbol in ['sDeoxysCoords','sDeoxysStepCaps']:
                table = re.search(r'static const u8 '+symbol+r'\[.*?\n};',source,re.S)[0]
                tables.append(table)
                records.append(dict(path='src/'+name,name=symbol,sha256=hashlib.sha256(table.encode()).hexdigest()))
        for symbol in symbols:
            chunk = function(source, symbol)
            chunks.append(chunk)
            records.append(dict(path='src/'+name, name=symbol, sha256=hashlib.sha256(chunk.encode()).hexdigest()))
    declarations = '\n'.join(c.split('{',1)[0].strip()+';' for c in chunks)
    with tempfile.TemporaryDirectory(prefix='deoxys-triangle-c-') as tmp:
        root = Path(tmp)
        source = root/'oracle.c'
        source.write_text(HOST.replace('/* ORIGINAL_TABLES */','\n'.join(tables))+declarations+'\n'+'\n'.join(chunks)+DRIVER)
        results = []
        for opt in ['O0','O2']:
            binary = root/opt
            subprocess.run(['cc','-std=gnu11','-'+opt,'-fwrapv','-w',str(source),'-o',str(binary)],check=True)
            results.append(subprocess.check_output([str(binary)]))
    assert results[0] == results[1]
    fixture = dict(commit=COMMIT, functions=records, scope=__doc__.strip(), O0_O2_identical=True,
        columns=['frame','stage','steps','result','awakened','enables','effect_active','x','y','current_x','current_y',
                 'previous_x','previous_y','template_x','template_y','ground_stop','interaction_task','wait_task','move_task','sounds','last_sound'],
        cases=json.loads(results[0]))
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.write_text(json.dumps(fixture,separators=(',',':'))+'\n')
    print(f'Original C: {len(fixture["cases"])} cases, {sum(len(c["rows"]) for c in fixture["cases"])} snapshots; O0/O2 identical')


if __name__ == '__main__': main()
