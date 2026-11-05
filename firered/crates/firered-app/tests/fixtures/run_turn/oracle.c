#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define BATTLE_OPPOSITE(b) ((b)^1)
#include "constants.h"
static u8 gActiveBattler, gBattlerAttacker, gBattlerTarget, gBattlersCount=2, gAbsentBattlerFlags;
static u8 gChosenActionByBattler[2], gActionsByTurnOrder[2], gBattlerByTurnOrder[2];
static u8 gCurrentTurnActionNumber, gCurrentActionFuncId, gBattleOutcome, gBattleCommunication[8];
static u8 gPotentialItemEffectBattler, gLastUsedAbility;
static u16 gLastUsedItem, gChosenMoveByBattler[2], gRandomTurnNumber, gDynamicBasePower;
static u32 gBattleTypeFlags, gHitMarker, gStatuses3[2], gBitTable[4]={1,2,4,8};
static struct {u16 item,speed;u8 ability;u32 status1,status2;} gBattleMons[2];
static struct {u8 fleeType,noValidMoves;} gProtectStructs[2];
static struct {u8 truantCounter,furyCutterCounter;} gDisableStructs[2];
static struct {u8 holdEffect;} gEnigmaBerries[2];
static struct {u8 runTries,focusPunchBattlerId,dynamicMoveType;} state,*gBattleStruct=&state;
static struct {u8 multihitMoveEffect;} gBattleScripting;
struct ScriptStack {u8 size;};
static struct ScriptStack scripts;
static struct {struct ScriptStack *battleScriptsStack;} resources={&scripts},*gBattleResources=&resources;
static void (*gBattleMainFunc)(void);
static const u8 BattleScript_PrintFailedToRunString[]={0}, BattleScript_FocusPunchSetUp[]={1};
static const u8 *gBattlescriptCurrInstr;
struct ChooseMoveStruct {u16 moves[4];};
static u8 gBattleBufferA[2][32];
static struct {u8 target;} gBattleMoves[355];
static u32 random_state,calls,selected,focus_calls;
static u16 Random(void){++calls;random_state=1103515245u*random_state+24691u;return random_state>>16;}
static u8 GetBattlerSide(u8 b){return b&1;}
static u8 GetBattlerAtPosition(u8 b){return b;}
static u8 ItemId_GetHoldEffect(u16 item){return item==ITEM_SMOKE_BALL?HOLD_EFFECT_CAN_ALWAYS_RUN:0;}
static void BattleAI_SetupAIData(void){assert(0);}
static u8 BattleAI_ChooseMoveOrAction(void){assert(0);return 0;}
static void BtlController_EmitTwoReturnValues(u8 buffer,u8 action,u16 value){assert(buffer==1&&action==10);selected=value&255;}
static void OpponentBufferExecCompleted(void){}
static void RunTurnActionsFunctions(void){}
static void BattleScriptExecute(const u8*p){assert(p==BattleScript_FocusPunchSetUp);++focus_calls;}
static u8 GetWhoStrikesFirst(u8 a,u8 b,u8 ignore){assert(0);return 0;}
static void SwapTurnOrder(u8 a,u8 b){assert(0);}
static void CheckFocusPunch_ClearVarsBeforeTurnStarts(void);
#include "cleanup.inc"
#include "selection.inc"
#include "turn.inc"
int main(void){
 for(u32 profile=0;profile<6;++profile)for(u32 seed=1;seed<=32;++seed){
  memset(&state,0,sizeof state);memset(gBattleMons,0,sizeof gBattleMons);
  memset(gProtectStructs,0,sizeof gProtectStructs);memset(gDisableStructs,0,sizeof gDisableStructs);
  memset(gBattleCommunication,0,sizeof gBattleCommunication);memset(gChosenMoveByBattler,0,sizeof gChosenMoveByBattler);
  random_state=seed;calls=focus_calls=0;gBattleOutcome=gCurrentTurnActionNumber=gCurrentActionFuncId=0;
  gBattleTypeFlags=profile==5?BATTLE_TYPE_GHOST:0;gHitMarker=HITMARKER_RUN;
  gBattleMons[0].speed=profile==1?200:profile==2?1:0;gBattleMons[1].speed=profile==1?1:200;
  state.runTries=profile==2?2:0;
  gBattleMons[0].item=profile==3?ITEM_SMOKE_BALL:0;
  gBattleMons[0].ability=profile==4?ABILITY_RUN_AWAY:0;
  gBattleMons[0].status2=STATUS2_DESTINY_BOND|STATUS2_RAGE;gBattleMons[1].status2=STATUS2_RAGE;
  gStatuses3[0]=STATUS3_GRUDGE;gStatuses3[1]=0;gDisableStructs[0].furyCutterCounter=4;
  gRandomTurnNumber=Random();
  struct ChooseMoveStruct moves={{MOVE_SPLASH,MOVE_NONE,MOVE_FOCUS_PUNCH,MOVE_RAGE}};
  memcpy(&gBattleBufferA[1][4],&moves,sizeof moves);gActiveBattler=1;OpponentHandleChooseMove();
  gChosenActionByBattler[0]=B_ACTION_RUN;gChosenActionByBattler[1]=B_ACTION_USE_MOVE;
  gChosenMoveByBattler[1]=moves.moves[selected];
  SetActionsAndBattlersTurnOrder();assert(gBattleMainFunc==CheckFocusPunch_ClearVarsBeforeTurnStarts);
  gBattleMainFunc();assert(gBattleMainFunc==RunTurnActionsFunctions);
  u32 selected_calls=calls,selected_state=random_state;
  HandleAction_Run();
  printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",profile,seed,gRandomTurnNumber,selected,selected_calls,selected_state,gBattlerAttacker,gBattlerByTurnOrder[0],gBattlerByTurnOrder[1],focus_calls,(gBattleMons[1].status2&STATUS2_RAGE)!=0,gBattleOutcome,state.runTries,calls,random_state,gDisableStructs[0].furyCutterCounter,(gBattleMons[0].status2&STATUS2_DESTINY_BOND)!=0,(gStatuses3[0]&STATUS3_GRUDGE)!=0,gCurrentActionFuncId,gBattleCommunication[MULTISTRING_CHOOSER]);
  assert(!(gBattleMons[0].status2&STATUS2_RAGE));
  if(!gBattleOutcome)assert(gBattlescriptCurrInstr==BattleScript_PrintFailedToRunString);
 }
}
