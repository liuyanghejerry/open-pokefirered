#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16; typedef uint32_t u32; typedef int32_t s32; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define NELEMS(a) (sizeof(a)/sizeof((a)[0]))
#include "original-global.h"
#include "original-battle.h"
#include "original-battle_ai.h"
#include "original-battle_script_commands.h"
#include "original-moves.h"
#include "original-pokemon.h"
#include "original-party_menu.h"
#include "original-abilities.h"
#include "original-trainers.h"
#include "original-extra-macros.h"
#include "original-declarations.h"
#include "original-forward.h"
/* Host touched-field carriers, not the native complete structure ABI. */
struct Mon {u32 status2;u16 species,moves[4];u8 pp[4],type1,type2,ppBonuses,ability;};
static struct Mon gBattleMons[4];
static struct {u16 encoredMove;u8 encoredMovePos;}gDisableStructs[4];
static struct {u8 absentBattlerFlags,monToSwitchIntoId[4],selectionScriptFinished[4],stateIdAfterSelScript[4],moveTarget[4],chosenMovePositions[4],battlerPartyOrders[4][3],battlerPartyIndexes[4],AI_monToSwitchIntoId[2];u8 safariRockThrowCounter,safariBaitThrowCounter,safariEscapeFactor;}bs,*gBattleStruct=&bs;
static struct AI_ThinkingStruct ai;
static struct {u16 usedMoves[2][8];}history;
static struct {u8 size;}stack;
static struct {struct AI_ThinkingStruct *ai;typeof(history)*battleHistory;typeof(stack)*AI_ScriptsStack;}resources={&ai,&history,&stack},*gBattleResources=&resources;
static struct {u32 aiFlags;}gTrainers[1024];
static struct {u8 target;}gBattleMoves[512];
static struct {u8 unused;}gEnemyParty[6];
static u8 gBattlersCount,gBattlerPositions[4],gActiveBattler,gBattlerAttacker,gBattlerTarget,gAbsentBattlerFlags,gChosenActionByBattler[4],gActionSelectionCursor[4],gMoveSelectionCursor[4],gBattleCommunication[8],gBattlerPartyIndexes[4],gLastUsedAbility;
static u16 gBattle_BG0_X,gBattle_BG0_Y,gChosenMoveByBattler[4],gLastMoves[4],gLastUsedItem,gTrainerBattleOpponent_A;
static u32 gBattleTypeFlags,gBattleControllerExecFlags,gStatuses3[4],gHitMarker,gRngValue;
static const u32 gBitTable[4]={1,2,4,8};
static void (*gBattlerControllerFuncs[4])(void),(*gBattleMainFunc)(void);
static _Alignas(struct ChooseMoveStruct) u8 gBattleBufferA[4][512],gBattleBufferB[4][512];
static const u8 *gSelectionBattleScripts[4],*gBattlescriptCurrInstr,*sAIScriptPtr;
static struct {u16 newKeys;}gMain;
static const u8 gText_EmptyString3[]={0xff},gText_SafariZoneMenu[]={0xff},gText_WhatWillPlayerThrow[]={0xff};
static u8 gDisplayedStringBattle[256];
static const u8 BattleScript_ActionSelectionItemsCantBeUsed[]={0x44},BattleScript_PrintCantRunFromTrainer[]={0x44},BattleScript_PrintCantEscapeFromBattle[]={0x44};
/* Original printselectionstring(344), endselectionscript opcodes; no VM algorithm substituted. */
static const u8 BattleScript_PrintFullBox[]={0x11,0x58,0x01,0x44};
/* Original AI_Safari: if_random_safari_flee -> watch -> flee. Pointer relocation token6 only. */
static const u8 safari_script[]={0x46,6,0,0,0,0x47,0x45};
static const u8 *gBattleAI_ScriptsTable[32]={[30]=safari_script};
static void fail_unadmitted(void){abort();}
static const u8 *read_ai_ptr(const u8*p){assert(p==safari_script+1&&T1_READ_32(p)==6);return safari_script+6;}
#define T1_READ_PTR(p) read_ai_ptr(p)
static u32 calls,draws[8];
#define Random OriginalRandom
#include "original-random.c"
#undef Random
static u16 Random(void){u16 v=OriginalRandom();assert(calls<8);draws[calls++]=v;return v;}
static u8 GetBattlerPosition(u8 id){assert(id<4);return gBattlerPositions[id];}
static u8 GetBattlerAtPosition(u8 pos){for(u8 i=0;i<4;i++)if(gBattlerPositions[i]==pos)return i;abort();}
static u8 GetBattlerSide(u8 id){return GetBattlerPosition(id)&BIT_SIDE;}
static u8 AreAllMovesUnusable(void){assert(gActiveBattler==1);return FALSE;}
static u8 TrySetCantSelectMoveBattleScript(void){fail_unadmitted();return 0;}
static u8 IsRunningFromBattleImpossible(void){return BATTLE_RUN_SUCCESS;}
static u8 CalculatePPWithBonus(u16 move,u8 bonuses,u8 slot){assert(move==MOVE_POUND&&bonuses==0&&slot<4);return 35;}
static u8 AbilityBattleEffects(u8 c,u8 b,u8 a,u8 x,u16 m){(void)c;(void)b;(void)a;(void)x;(void)m;fail_unadmitted();return 0;}
static u8 IsPlayerPartyAndPokemonStorageFull(void);
static u8 CheckMoveLimitations(u8 b,u8 x,u8 mask){assert(b==1&&x==0&&mask==255);return 0;}
static u8 ShouldSwitch(void){fail_unadmitted();return 0;}
static u8 ShouldUseItem(void){fail_unadmitted();return 0;}
static u8 GetMostSuitableMonToSwitchInto(void){fail_unadmitted();return 0;}
static u32 GetMonData(const void*p,u32 f){(void)p;(void)f;fail_unadmitted();return 0;}
static void BeginBattleIntro(void){fail_unadmitted();}
static void SetControllerToPokedude(void){fail_unadmitted();}
static void SetControllerToOakOrOldMan(void){fail_unadmitted();}
static void SetControllerToPlayer(void){fail_unadmitted();}
static u8 order_reached;
static void SetActionsAndBattlersTurnOrder(void){order_reached=1;}
static void MarkBattlerForControllerExec(u8 id){assert(id<2);gBattleControllerExecFlags|=gBitTable[id];}
/* Bounded original wire leaves: emit actual command bytes into owning bank. */
static void BtlController_EmitChooseAction(u8 buf,u8 a,u16 x){assert(buf==0);(void)a;(void)x;gBattleBufferA[gActiveBattler][0]=CONTROLLER_CHOOSEACTION;}
static void BtlController_EmitChooseMove(u8 buf,u8 dbl,u8 x,const struct ChooseMoveStruct*m){assert(buf==0&&dbl==0&&x==0);gBattleBufferA[gActiveBattler][0]=CONTROLLER_CHOOSEMOVE;memcpy(&gBattleBufferA[gActiveBattler][4],m,sizeof(*m));}
static void BtlController_EmitTwoReturnValues(u8 buf,u8 a,u16 x){assert(buf==1);gBattleBufferB[gActiveBattler][1]=a;gBattleBufferB[gActiveBattler][2]=x&255;gBattleBufferB[gActiveBattler][3]=x>>8;}
static void BtlController_EmitChooseItem(u8 b,const u8*p){(void)b;(void)p;fail_unadmitted();}
static void BtlController_EmitChoosePokemon(u8 b,u8 a,u8 c,u8 d,const u8*p){(void)b;(void)a;(void)c;(void)d;(void)p;fail_unadmitted();}
static void BtlController_EmitEndBounceEffect(u8 b){(void)b;fail_unadmitted();}
static void BattleScriptExecute(const u8*p){(void)p;fail_unadmitted();}
static void HostLinkStandby(void){if(GetBattlerSide(gActiveBattler)==B_SIDE_OPPONENT)OpponentBufferExecCompleted();else SafariBufferExecCompleted();}
static void BtlController_EmitLinkStandbyMsg(u8 b,u8 msg){assert(b==0&&msg==LINK_STANDBY_MSG_STOP_BOUNCE);gBattleBufferA[gActiveBattler][0]=CONTROLLER_LINKSTANDBYMSG;}
static u16 last_selection_string;
static unsigned selections,refusals;
static bool8 capacity_full;
static u8 IsPlayerPartyAndPokemonStorageFull(void){assert(gActiveBattler==0);selections++;if(capacity_full)refusals++;return capacity_full;}
static void BtlController_EmitPrintSelectionString(u8 b,u16 sid){assert(b==0&&gActiveBattler==0&&sid==344);last_selection_string=sid;gBattleBufferA[gActiveBattler][0]=CONTROLLER_PRINTSTRINGPLAYERONLY;}
/* Printer is an opaque controlled-input leaf. It stays busy until a declared A. */
static void HostParagraph(void){if(JOY_NEW(A_BUTTON))SafariBufferExecCompleted();}
static void SafariHandlePrintString(void){assert(last_selection_string==344);gBattlerControllerFuncs[gActiveBattler]=HostParagraph;}
static void PlaySE(u16 song){assert(song==SE_SELECT);}
static bool8 IsDma3ManagerBusyWithBgCopy(void){return FALSE;}
static void BattlePutTextOnWindow(const u8*s,u8 w){(void)s;(void)w;}
static void ActionSelectionDestroyCursorAt(u8 i){assert(i<4);}
static void ActionSelectionCreateCursorAt(u8 i,u8 x){assert(i<4&&x==0);}
static void BattleStringExpandPlaceholdersToDisplayedString(const u8*s){(void)s;}
static u8 GetMultiplayerId(void){fail_unadmitted();return 0;}
static void PrepareBufferDataTransferLink(u8 a,u8 b,const u8*p){(void)a;(void)b;(void)p;fail_unadmitted();}
static void (*const sSafariBufferCommands[CONTROLLER_CMDS_COUNT])(void)={[CONTROLLER_CHOOSEACTION]=SafariHandleChooseAction,[CONTROLLER_PRINTSTRINGPLAYERONLY]=SafariHandlePrintSelectionString,[CONTROLLER_LINKSTANDBYMSG]=HostLinkStandby};
static void (*const sOpponentBufferCommands[CONTROLLER_CMDS_COUNT])(void)={[CONTROLLER_CHOOSEACTION]=OpponentHandleChooseAction,[CONTROLLER_CHOOSEMOVE]=OpponentHandleChooseMove,[CONTROLLER_LINKSTANDBYMSG]=HostLinkStandby};
static void (*const sBattleAICmdTable[0x48])(void)={[0x45]=Cmd_flee,[0x46]=Cmd_if_random_safari_flee,[0x47]=Cmd_watch};
static void (*const gBattleScriptingCommandsTable[0x45])(void)={[0x11]=Cmd_printselectionstring,[0x44]=Cmd_endselectionscript};
#include "original-functions.c"
static void vector(const u8*p,unsigned n){putchar('[');for(unsigned i=0;i<n;i++)printf("%s%u",i?",":"",p[i]);putchar(']');}
static void snapshot(unsigned seed,unsigned full,unsigned mode,unsigned f,const char*phase){printf("{\"seed\":%u,\"capacity_full\":%s,\"bait_rock_mode\":%u,\"frame\":%u,\"phase\":\"%s\",\"new_keys\":%u,\"rng_calls\":%u,\"rng_state\":%u,\"draws\":[",seed,full?"true":"false",mode,f,phase,gMain.newKeys,calls,gRngValue);for(unsigned i=0;i<calls;i++)printf("%s%u",i?",":"",draws[i]);printf("],\"selection_state\":");vector(gBattleCommunication,2);printf(",\"chosen\":");vector(gChosenActionByBattler,2);printf(",\"returned_actions\":[%u,%u],\"exec\":%u,\"capacity_checks\":%u,\"refusals\":%u,\"last_selection_string\":%u,\"enemy_has_frozen_action\":%s,\"next_is_turn_order\":%s}\n",gBattleBufferB[0][1],gBattleBufferB[1][1],gBattleControllerExecFlags,selections,refusals,last_selection_string,gBattleCommunication[1]==STATE_WAIT_ACTION_CONFIRMED?"true":"false",gBattleMainFunc==SetActionsAndBattlersTurnOrder?"true":"false");}
static void run(unsigned seed,bool8 full,unsigned mode){memset(&bs,0,sizeof bs);memset(gBattleMons,0,sizeof gBattleMons);memset(gBattleBufferA,0,sizeof gBattleBufferA);memset(gBattleBufferB,0,sizeof gBattleBufferB);memset(gBattleCommunication,0,sizeof gBattleCommunication);memset(gChosenActionByBattler,0,sizeof gChosenActionByBattler);memset(&history,0,sizeof history);memset(gActionSelectionCursor,0,sizeof gActionSelectionCursor);memset(gLastMoves,0,sizeof gLastMoves);memset(gDisableStructs,0,sizeof gDisableStructs);gBattleControllerExecFlags=0;gRngValue=seed;calls=selections=refusals=last_selection_string=order_reached=0;capacity_full=full;gBattleTypeFlags=BATTLE_TYPE_SAFARI;gHitMarker=0;gAbsentBattlerFlags=0;gMain.newKeys=0;bs.safariEscapeFactor=7;bs.safariBaitThrowCounter=mode==1;bs.safariRockThrowCounter=mode==2;for(unsigned i=0;i<4;i++)for(unsigned j=0;j<4;j++){gBattleMons[i].moves[j]=MOVE_POUND;gBattleMons[i].pp[j]=35;}InitSinglePlayerBtlControllers();assert(gBattlersCount==2&&gBattlerControllerFuncs[0]==SetControllerToSafari&&gBattlerControllerFuncs[1]==SetControllerToOpponent);snapshot(seed,full,mode,0,"original-configured");for(gActiveBattler=0;gActiveBattler<gBattlersCount;gActiveBattler++)gBattlerControllerFuncs[gActiveBattler]();gBattleMainFunc=HandleTurnActionSelectionState;for(unsigned frame=1;frame<=42;frame++){gMain.newKeys=(frame==15||frame==22||frame==32||frame==39)?A_BUTTON:0;BattleMainCB1();snapshot(seed,full,mode,frame,"actual-CB1");if(frame==14){assert(calls==5&&selections==0&&gBattleCommunication[0]==STATE_WAIT_ACTION_CHOSEN&&gBattleCommunication[1]==STATE_WAIT_ACTION_CONFIRMED);}if(frame>=14)assert(calls==5);if(full&&frame==16)assert(selections==1&&refusals==1&&gBattleCommunication[0]==STATE_SELECTION_SCRIPT&&gBattleCommunication[1]==STATE_WAIT_ACTION_CONFIRMED);if(full&&frame==33)assert(selections==2&&refusals==2&&gBattleCommunication[1]==STATE_WAIT_ACTION_CONFIRMED);}}
int main(void){const unsigned seeds[]={0,1,29,202,0xdeadbeef};for(unsigned i=0;i<NELEMS(seeds);i++)for(unsigned full=0;full<2;full++)for(unsigned mode=0;mode<3;mode++)run(seeds[i],full,mode);return 0;}
