#define MAP_VIRIDIAN_FOREST 256
#define MAP_MT_EMBER_EXTERIOR 353
#define MAP_THREE_ISLAND_BERRY_FOREST 365
#define MAP_SIX_ISLAND_PATTERN_BUSH 377
#define MAP_TYPE_TOWN 1
#define MAP_TYPE_CITY 2
#define MAP_TYPE_ROUTE 3
#define FONT_NORMAL 2
#define ITEM_VS_SEEKER 362

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int16_t s16;typedef int32_t s32;
typedef uint8_t bool8;typedef uint16_t bool16;
#define TRUE 1
#define FALSE 0
#define QL_EVENT_USED_ITEM 1
#define QL_STATE_RECORDING 1
#define FLDEFF_USE_VS_SEEKER 65
#define SE_CONTEST_MONS_TURN 94
#define VSSEEKER_NOT_CHARGED 0
#define VSSEEKER_NO_ONE_IN_RANGE 1
#define VSSEEKER_CAN_USE 2
#define VSSEEKER_RESPONSE_NO_RESPONSE 0
#define VSSEEKER_RESPONSE_FOUND_REMATCHES 2
#define NO_REMATCH_LOCALID 255
#define PLAYER_AVATAR_FLAG_ACRO_BIKE 4
#define PLAYER_AVATAR_FLAG_MACH_BIKE 2
#define PLAYER_AVATAR_FLAG_SURFING 8
#define PLAYER_AVATAR_GFX_BIKE 1
#define PLAYER_AVATAR_GFX_RIDE 2
#define PLAYER_AVATAR_GFX_NORMAL 0
#define MOVEMENT_ACTION_START_ANIM_IN_DIRECTION 69
#define MAP_GROUP(n) ((n)>>8)
#define MAP_NUM(n) ((n)&255)
struct Task {void (*func)(u8);s16 data[16];};static struct Task gTasks[2];
static struct {u16 trainerRematchStepCounter;struct {u8 mapGroup,mapNum;} location;} save,*gSaveBlock1Ptr=&save;
static struct {u8 mapType;} gMapHeader;
static struct {u8 objectEventId,preventStep,flags;} gPlayerAvatar;
struct ObjectEvent {u8 facingDirection;};static struct ObjectEvent gObjectEvents[1];
struct VsSeekerStruct {u8 responseCode;};static struct VsSeekerStruct *sVsSeeker;
struct RematchData {int unused;};static const struct RematchData sRematches[1]={{0}};
static const u8 sMovementScript_Wait48[]={0};
static const u8 VSSeeker_Text_BatteryNotChargedNeedXSteps[]={1},VSSeeker_Text_NoTrainersWithinRange[]={2},VSSeeker_Text_TrainersNotReady[]={3};
static u8 gQuestLogState;static u16 gSpecialVar_ItemId=ITEM_VS_SEEKER;
static void (*sItemUseOnFieldCB)(u8),(*sMessageNextTask)(u8);static u8 sMessageWindowId;
static int eligible,response,anim_delay,face_delay,wait_delay,print_delay,held,held_left,script_left;
static int message,printer_left,records,gfx,beeps,closed,idles,cleared,freed,gate,gate_context;
static void Task_VsSeeker_0(u8);static void Task_VsSeeker_1(u8);static void Task_VsSeeker_2(u8);static void Task_VsSeeker_3(u8);
static void Task_ContinueTaskAfterMessagePrints(u8);static u8 CanUseVsSeeker(void);static u32 FldEff_UseVsSeeker(void);
static void Task_FldEffUseVsSeeker(u8);static void UseVsSeekerEffect_1(struct Task*);static void UseVsSeekerEffect_2(struct Task*);static void UseVsSeekerEffect_3(struct Task*);static void UseVsSeekerEffect_4(struct Task*);
static void (*const sUseVsSeekerEffectFuncs[])(struct Task*)={UseVsSeekerEffect_1,UseVsSeekerEffect_2,UseVsSeekerEffect_3,UseVsSeekerEffect_4};
static void PrintNotTheTimeToUseThat(u8 id,u8 context){gate=0;gate_context=context;}
static void SetUpItemUseOnFieldCallback(u8 id){gate=1;gate_context=gTasks[id].data[3];}
static void *AllocZeroed(size_t n){return calloc(1,n);}static void Free(void *p){free(p);sVsSeeker=NULL;freed++;}
static void GatherNearbyTrainerInfo(void){}
static u8 GetRematchableTrainerLocalId(void){return eligible?1:255;}
static void TV_PrintIntToStringVar(u8 var,s32 n){}
static void ItemUse_SetQuestLogEvent(int e,void *p,u16 item,u16 param){assert(e==QL_EVENT_USED_ITEM&&!p&&item==ITEM_VS_SEEKER&&param==65535);records++;}
static void QuestLogRecordPlayerAvatarGfxTransitionWithDuration(u8 state,u8 duration){assert(state==8&&duration==89);gfx++;}
static u8 CreateTask(void (*func)(u8),u8 priority){assert(priority==255);gTasks[1].func=func;return 1;}
static void DestroyTask(u8 id){gTasks[id].func=NULL;if(!id)closed++;}
static u8 FindTaskIdByFunc(void (*func)(u8)){assert(gTasks[1].func==func);return 1;}
static void FieldEffectStart(u8 id){assert(id==65);FldEff_UseVsSeeker();}
static bool8 FieldEffectActiveListContains(u8 id){return gTasks[1].func!=NULL;}
static void FieldEffectActiveListRemove(u8 id){assert(id==65);}
static void LockPlayerFieldControls(void){}static void FreezeObjectEvents(void){}static void UnlockPlayerFieldControls(void){}
static bool8 ObjectEventIsMovementOverridden(struct ObjectEvent *p){return held!=0;}
static bool8 ObjectEventClearHeldMovementIfFinished(struct ObjectEvent *p){if(held==2){held=0;return 1;}return 0;}
static void StartPlayerAvatarVsSeekerAnim(void){}
static void ObjectEventSetHeldMovement(struct ObjectEvent *p,u8 movement){held=1;held_left=anim_delay;}
static void ObjectEventForceSetHeldMovement(struct ObjectEvent *p,u8 movement){held=1;held_left=face_delay;}
static u8 GetPlayerAvatarGraphicsIdByStateId(u8 state){return state;}
static void ObjectEventSetGraphicsId(struct ObjectEvent *p,u8 gfx){}
static u8 GetFaceDirectionMovementAction(u8 d){return d;}
static void PlaySE(u16 id){assert(id==94);beeps++;}
static u8 GetVsSeekerResponseInArea(const struct RematchData *r){return response;}
static void ScriptMovement_StartObjectMovementScript(u8 id,u8 num,u8 group,const u8 *script){assert(id==255);script_left=wait_delay;}
static bool8 ScriptMovement_IsObjectMovementFinished(u8 id,u8 num,u8 group){return script_left==0;}
static void StartAllRespondantIdleMovements(void){idles++;}
static void ClearDialogWindowAndFrame(u8 id,bool8 copy){cleared++;}
static void ClearPlayerHeldMovementAndUnfreezeObjectEvents(void){if(held==2)held=0;}
static void Task_ItemUse_CloseMessageBoxAndReturnToField_VsSeeker(u8 id){ClearDialogWindowAndFrame(0,1);ClearPlayerHeldMovementAndUnfreezeObjectEvents();UnlockPlayerFieldControls();DestroyTask(id);}
static void DisplayItemMessageOnField(u8 id,u8 font,const u8 *text,void (*next)(u8)){assert(font==2);message=*text;printer_left=print_delay;sMessageNextTask=next;gTasks[id].func=Task_ContinueTaskAfterMessagePrints;}
static bool16 RunTextPrinters_CheckActive(u8 window){if(printer_left)printer_left--;return printer_left!=0;}
#include "original-functions.c"
static uint64_t hash;
static void word(u32 n){for(int i=0;i<4;i++){hash^=(n>>(8*i))&255;hash*=UINT64_C(1099511628211);}}
static void snapshot(void){
 int phase=!gTasks[0].func?4:gTasks[0].func==Task_VsSeeker_1?0:gTasks[0].func==Task_VsSeeker_2?1:gTasks[0].func==Task_VsSeeker_3?2:3;
 int effect=gTasks[1].func?gTasks[1].data[0]-1:3;
 int a[]={phase,effect,gTasks[0].data[0],gTasks[0].data[1],gTasks[0].data[2],save.trainerRematchStepCounter&255,message,printer_left,held,held_left,script_left,records,gfx,beeps,closed,idles,gPlayerAvatar.preventStep,cleared,freed};
 for(unsigned i=0;i<sizeof(a)/sizeof(*a);i++)word(a[i]);
}
int main(void){
 unsigned gates;assert(scanf("%u",&gates)==1);printf("{\"gates\":[");
 for(unsigned i=0;i<gates;i++){unsigned type,group,num,context;assert(scanf("%u%u%u%u",&type,&group,&num,&context)==4);gMapHeader.mapType=type;save.location.mapGroup=group;save.location.mapNum=num;gTasks[0].data[3]=context;FieldUseFunc_VsSeeker(0);printf("%s[%d,%d]",i?",":"",gate,gate_context);}
 unsigned count;assert(scanf("%u",&count)==1);printf("],\"flows\":[");
 for(unsigned i=0;i<count;i++){
  unsigned charge,ql;assert(scanf("%u%d%d%u%d%d%d%d",&charge,&eligible,&response,&ql,&anim_delay,&face_delay,&wait_delay,&print_delay)==8);
  memset(gTasks,0,sizeof(gTasks));memset(&gPlayerAvatar,0,sizeof(gPlayerAvatar));save.trainerRematchStepCounter=charge;gQuestLogState=ql;
  message=printer_left=records=gfx=beeps=closed=idles=cleared=freed=held=held_left=script_left=0;
  Task_VsSeeker_0(0);if(gTasks[1].func)gTasks[1].func(1);hash=UINT64_C(14695981039346656037);snapshot();int frames=1;
  while(gTasks[0].func){gTasks[0].func(0);if(gTasks[1].func)gTasks[1].func(1);if(held==1){if(held_left)held_left--;if(!held_left)held=2;}if(script_left)script_left--;snapshot();frames++;assert(frames<4000);}
  printf("%s{\"frames\":%d,\"hash\":\"%016llx\",\"beeps\":%d,\"message\":%d,\"records\":%d,\"gfx\":%d}",i?",":"",frames,(unsigned long long)hash,beeps,message,records,gfx);
 }
 puts("]}");return 0;
}
