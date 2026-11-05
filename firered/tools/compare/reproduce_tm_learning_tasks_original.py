#!/usr/bin/env python3
"""Execute original PSA TM tasks with independent service inputs (not graphics)."""
import argparse,hashlib,json,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import function,COMMIT
FACADE=r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int bool32;
typedef void (*TaskFunc)(u8);
#define FALSE 0
#define TRUE 1
#include "original-constants.h"
#define B_BUTTON 2
#define JOY_NEW(n) (keys&(n))
#define PALETTES_ALL 0xffffffff
#define RGB_BLACK 0
#define SE_M_SPIT_UP 225
#define MUS_LEVEL_UP 258
struct PokemonSpecialAnim{u16 state,delayTimer;int cancelDisabled,field_00a4,itemId,animType;void(*savedCallback)(void);int sceneResources;};
static struct PokemonSpecialAnim work;
static struct {TaskFunc func;} gTasks[1];
static struct {int active;} gPaletteFade;
static int sCancelDisabled,keys,bits,logn,logs[32];
static void emit(int n){logs[logn++]=n;}
static int query(int n){if(n!=1)emit(200+n);return (bits>>n)&1;}
static uintptr_t GetWordTaskArg(u8 id,int arg){return(uintptr_t)&work;}
static void Task_UseTM_NoForget(u8);static void Task_ForgetMove(u8);static void Task_MachineSet(u8);static void Task_CleanUp(u8);
static void VBlankCB_PSA(void){}
static void SetVBlankCallback(void(*f)(void)){}
static void InitPokemonSpecialAnimScene(void*p,int n){emit(0);}
static void PSA_CreateMonSpriteAtCloseness(int n){if(n!=3)__builtin_trap();}
static int PokemonSpecialAnimSceneInitIsNotFinished(void){return query(0);}
static void BeginNormalPaletteFade(u32 mask,int d,int y,int end,int col){emit(1);}
static void PSA_ShowMessageWindow(void){emit(2);}static void PSA_HideMessageWindow(void){emit(3);}
static void PSA_PrintMessage(int id){emit(100+id);}static int PSA_IsMessagePrintTaskActive(void){return query(2);}
static void PlaySE(int id){emit(1000+id);}static void PSA_DarkenMonSprite(void){emit(4);}
static int PSA_RunPoofAnim(void){return query(3);}static void PSA_AfterPoof_ClearMessageWindow(void){emit(5);}
static void CreateItemIconSpriteAtMaxCloseness(int n){emit(6);}
static void PSA_UseTM_SetUpMachineSetWobble(void){emit(7);}static int PSA_UseTM_RunMachineSetWobble(void){return query(4);}
static void PSA_UseTM_SetUpZoomOutAnim(void){emit(8);}static int PSA_UseTM_RunZoomOutAnim(void){return query(5);}
static void PSA_UseTM_CleanUpForCancel(void){emit(9);}
static void BlendPalettes(u32 mask,int y,int col){emit(10);}
static void PlayFanfare(int id){emit(11);}static int IsFanfareTaskInactive(void){return !query(6);}
static int IsCryFinished(void){return 1;}
static void SetMainCallback2(void(*p)(void)){emit(work.cancelDisabled?13:12);}
static void DestroyTask(int id){}static void PSA_FreeWindowBuffers(void){}static void Free(void*p){}
#include "original-functions.c"
int main(void){TaskFunc funcs[]={Task_UseTM_NoForget,Task_ForgetMove,Task_MachineSet,Task_CleanUp};int states[]={4,14,10,2};int delays[]={0,20,21,30,31,65535};int masks[]={0,1,2,4,8,16,32,64,127};int first=1;
 puts("[");for(int task=0;task<4;task++)for(int state=0;state<states[task];state++)for(int cancel=0;cancel<2;cancel++)for(keys=0;keys<4;keys++)for(int d=0;d<6;d++)for(int m=0;m<9;m++){
  work.state=state;work.delayTimer=delays[d];work.cancelDisabled=cancel;work.field_00a4=0;work.itemId=316;
  bits=masks[m];gPaletteFade.active=(bits>>1)&1;gTasks[0].func=funcs[task];logn=0;funcs[task](0);
  int after=0;while(after<4&&funcs[after]!=gTasks[0].func)after++;
  printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,[",first?"":",\n",task,state,cancel,keys,delays[d],bits,after,work.state,work.delayTimer,work.cancelDisabled);first=0;
  for(int i=0;i<logn;i++)printf("%s%d",i?",":"",logs[i]);printf("]]");
 }puts("\n]");return 0;}
'''
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/tm_learning_native/tasks');a=p.parse_args();assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.decomp,text=True).strip()==COMMIT
 src=(a.decomp/'src/pokemon_special_anim.c').read_text();names=['SetUseItemAnimCallback','Task_UseTM_NoForget','Task_ForgetMove','Task_MachineSet','Task_CleanUp'];text='\n\n'.join(function(src,n) for n in names)+'\n';a.out.mkdir(parents=True,exist_ok=True)
 (a.out/'original-constants.h').write_bytes((a.decomp/'include/constants/pokemon_special_anim.h').read_bytes());(a.out/'original-functions.c').write_text(text);(a.out/'host-oracle.c').write_text(FACADE)
 with tempfile.TemporaryDirectory(prefix='firered-psa-oracle-') as d:
  exe=Path(d)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(a.out/'host-oracle.c'),'-o',str(exe)],check=True);cases=json.loads(subprocess.check_output([str(exe)],text=True))
 (a.out/'cases.json').write_text(json.dumps(cases,separators=(',',':'))+'\n')
 (a.out/'manifest.json').write_text(json.dumps({'upstream_commit':COMMIT,'functions':names,'cases':len(cases),'source_sha256':hashlib.sha256(src.encode()).hexdigest(),'extracted_sha256':hashlib.sha256(text.encode()).hexdigest(),'scope':'Single callback decisions, delay boundaries and service call order of original TM PSA parent tasks; renderer, child tasks, loading and audio are not stub evidence.'},indent=2)+'\n');print(len(cases),'original C task cases')
if __name__=='__main__':main()
