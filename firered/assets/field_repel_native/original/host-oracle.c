
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;
#define FONT_NORMAL 2
#define VAR_REPEL_STEP_COUNT 0
#define SE_REPEL 1
#define QL_EVENT_USED_ITEM 4
static struct{void(*func)(u8);}gTasks[1];static u16 gSpecialVar_ItemId,steps,effect_steps;static int busy,effects[32],n;
static u8 gStringVar4[64],gStringVar2[64],gText_PlayerUsedVar2[1],gText_RepelEffectsLingered[1];
static void Task_UseRepel(u8);static void RemoveUsedItem(void);static void Message(u8 t){}
static void Task_ReturnToBagFromContextMenu(u8 t){}
static int VarGet(int var){return steps;}static void VarSet(int v,int value){steps=value;effects[n++]=2;}
static void PlaySE(int id){effects[n++]=0;}static int IsSEPlaying(void){return busy;}
static void ItemUse_SetQuestLogEvent(int a,void*b,int c,int d){effects[n++]=1;}
static void RemoveBagItem(int a,int b){effects[n++]=3;}static int ItemId_GetPocket(int a){return 1;}
static int ItemId_GetHoldEffectParam(int a){return effect_steps;}
static void Pocket_CalculateNItemsAndMaxShowed(int a){effects[n++]=4;}
static void PocketCalculateInitialCursorPosAndItemsAbove(int a){effects[n++]=5;}
static void CopyItemName(int a,void*b){effects[n++]=6;}
static void StringExpandPlaceholders(void*a,void*b){effects[n++]=7;}
static void DisplayItemMessageInBag(int a,int b,void*text,void(*cb)(u8)){effects[n++]=text==gStringVar4?8:9;gTasks[0].func=Message;}
#include "original-functions.c"
int main(void){int first=1;int counts[]={0,1,99,65535};int durations[]={100,200,250};puts("[");
for(int a=0;a<4;a++)for(int b=0;b<3;b++)for(int mask=0;mask<64;mask++){
 steps=counts[a];effect_steps=durations[b];gTasks[0].func=FieldUseFunc_Repel;
 printf("%s{\"steps_in\":%d,\"effect_steps\":%d,\"busy\":[",first?"":",\n",steps,effect_steps);first=0;
 for(int i=0;i<7;i++)printf("%s%s",i?",":"",(mask>>(i%6))&1?"true":"false");printf("],\"trace\":[");
 for(int i=0;i<7;i++){busy=(mask>>(i%6))&1;n=0;gTasks[0].func(0);printf("%s{\"task\":%d,\"steps\":%d,\"effects\":[",i?",":"",gTasks[0].func==Task_UseRepel?1:gTasks[0].func==Message?2:0,steps);for(int j=0;j<n;j++)printf("%s%d",j?",":"",effects[j]);printf("]}");}printf("]}");}
puts("]");}
