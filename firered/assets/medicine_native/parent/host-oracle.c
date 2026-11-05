
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int bool32;
typedef void (*TaskFunc)(u8);
#define FALSE 0
#define TRUE 1
#include "original-constants.h"
#define A_BUTTON 1
#define B_BUTTON 2
#define JOY_HELD(n) (held&(n))
#define JOY_NEW(n) (keys&(n))
#define PALETTES_ALL 0xffffffff
#define RGB_BLACK 0
#define SE_M_SPIT_UP 225
#define MUS_LEVEL_UP 258
struct PokemonSpecialAnim{u16 state,delayTimer;int cancelDisabled,field_00a4,itemId,animType,closeness,species;void(*savedCallback)(void);int sceneResources;};
static struct PokemonSpecialAnim work;
static struct {TaskFunc func;} gTasks[1];
static struct {int active;} gPaletteFade;
static int sCancelDisabled,keys,held,bits,logn,logs[32];
static void emit(int n){logs[logn++]=n;}
static int query(int n){if(n!=1)emit(200+n);return (bits>>n)&1;}
static uintptr_t GetWordTaskArg(u8 id,int arg){return(uintptr_t)&work;}
static void Task_UseTM_NoForget(u8);static void Task_ForgetMove(u8);static void Task_MachineSet(u8);static void Task_CleanUp(u8);
static void VBlankCB_PSA(void){}
static void SetVBlankCallback(void(*f)(void)){}
static void InitPokemonSpecialAnimScene(void*p,int n){emit(0);}
static void PSA_CreateMonSpriteAtCloseness(int n){if(n!=0)__builtin_trap();}
static int PokemonSpecialAnimSceneInitIsNotFinished(void){return query(0);}
static void BeginNormalPaletteFade(u32 mask,int d,int y,int end,int col){emit(end==16?6:1);}
static void PSA_ShowMessageWindow(void){emit(4);}static void PSA_HideMessageWindow(void){emit(3);}
static void PSA_PrintMessage(int id){emit(5);}static int PSA_IsMessagePrintTaskActive(void){return query(5);}
static void PlaySE(int id){emit(1000+id);}static void PSA_DarkenMonSprite(void){emit(4);}
static int PSA_RunPoofAnim(void){return query(3);}static void PSA_AfterPoof_ClearMessageWindow(void){emit(5);}
static void CreateItemIconSpriteAtMaxCloseness(int n){emit(6);}
static void PSA_UseTM_SetUpMachineSetWobble(void){emit(7);}static int PSA_UseTM_RunMachineSetWobble(void){return query(4);}
static void PSA_UseTM_SetUpZoomOutAnim(void){emit(8);}static int PSA_UseTM_RunZoomOutAnim(void){return query(5);}
static void PSA_UseTM_CleanUpForCancel(void){emit(9);}
static void BlendPalettes(u32 mask,int y,int col){emit(8);}
static void PlayFanfare(int id){emit(11);}static int IsFanfareTaskInactive(void){return !query(6);}
static int IsCryFinished(void){return 1;}
static void SetMainCallback2(void(*p)(void)){emit(9);}
static void DestroyTask(int id){}static void PSA_FreeWindowBuffers(void){}static void Free(void*p){}

static void Task_UseItem_Normal(u8);
static void PSA_SetUpZoomAnim(u8 n){emit(10+n);}
static int PSA_IsZoomTaskActive(void){return query(2);}
static int PSA_LevelUpVerticalSpritesTaskIsRunning(void){return query(3);}
static void PSA_SetUpItemUseOnMonAnim(int item,int close,int yes){emit(2);}
static int PSA_IsItemUseOnMonAnimActive(void){return query(4);}
static void PlayCry_Normal(int species,int pan){emit(3);}
static int CheckIfItemIsTMHMOrEvolutionStone(int item){return 0;}
static void PSA_UseItem_CleanUpForCancel(void){emit(7);}
#include "original-functions.c"
int main(void){TaskFunc funcs[]={Task_UseItem_Normal,Task_CleanUp};int states[]={15,2};int masks[]={0,1,2,4,8,16,32};int first=1;
 puts("[");for(int t=0;t<2;t++)for(int state=0;state<states[t];state++)for(int cancel=0;cancel<2;cancel++)for(keys=0;keys<4;keys++)for(held=0;held<4;held++)for(int c=0;c<4;c++)for(int m=0;m<7;m++){
 work.state=state;work.delayTimer=31;work.cancelDisabled=cancel;work.field_00a4=0;work.itemId=13;work.closeness=c;bits=masks[m];gPaletteFade.active=(bits>>1)&1;gTasks[0].func=funcs[t];logn=0;funcs[t](0);
 printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,[",first?"":",\n",t,state,cancel,keys,held,c,bits,gTasks[0].func==Task_CleanUp,work.state,work.delayTimer,work.cancelDisabled);first=0;
 for(int i=0;i<logn;i++)printf("%s%d",i?",":"",logs[i]);printf("]]");}puts("\n]");}
