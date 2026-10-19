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
#include "original-items.h"
#include "original-extra-action.h"
#include "original-songs.h"
#include "original-battle_string_ids.h"
/* Host touched-field carriers, not the native complete structure ABI. */
struct Mon {u32 status1,status2;u16 species,moves[4],hp;u8 pp[4],type1,type2,ppBonuses,ability;};
static struct Mon gBattleMons[4];
static struct {u16 encoredMove;u8 encoredMovePos,isFirstTurn,rechargeTimer,substituteHP,truantCounter;}gDisableStructs[4];
static struct {u8 absentBattlerFlags,monToSwitchIntoId[4],selectionScriptFinished[4],stateIdAfterSelScript[4],moveTarget[4],chosenMovePositions[4],battlerPartyOrders[4][3],battlerPartyIndexes[4],AI_monToSwitchIntoId[2];u8 safariRockThrowCounter,safariBaitThrowCounter,safariEscapeFactor,safariCatchFactor,focusPunchBattlerId,dynamicMoveType,faintedActionsState,turnEffectsTracker,turnEffectsBattlerId,wishPerishSongState,wishPerishSongBattlerId,turnCountersTracker,savedTurnActionNumber,faintedActionsBattlerId,givenExpMons;}bs,*gBattleStruct=&bs;
static struct AI_ThinkingStruct ai;
static struct {u16 usedMoves[2][8];}history;
static struct {u8 size;}stack;
static struct {struct AI_ThinkingStruct *ai;typeof(history)*battleHistory;typeof(stack)*AI_ScriptsStack,*battleScriptsStack;}resources={&ai,&history,&stack,&stack},*gBattleResources=&resources;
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
static struct {u16 newKeys;u32*vblankCounter1;void(*vblankCallback)(void);u32 vblankCounter2;u16 intrCheck;}gMain;
static u8 gWirelessCommType,gLinkVSyncDisabled,gPcmDmaCounter;static struct{u8 pcmDmaCounter;}gSoundInfo;static u16 sVcountBeforeSound,sVcountAfterSound,REG_VCOUNT,host_intr_check;
#define INTR_CHECK host_intr_check
#define INTR_FLAG_VBLANK (1 << 0)
#define REVISION 0
static void RfuVSync(void){}static void LinkVSync(void){}static void CopyBufferedValuesToGpuRegs(void){}static void ProcessDma3Requests(void){}static void m4aSoundMain(void){}static void TryReceiveLinkBattleData(void){}static void UpdateWirelessStatusIndicatorSprite(void){}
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
static unsigned current_frame,scenario_index,clock_mode,ai_calls,clock_calls;static const char*draw_domain="engine";static u32 calls,draws[1024];static void emit_draw(u16 v);
#define Random OriginalRandom
#include "original-random.c"
#undef Random
static u16 Random(void){u16 v=OriginalRandom();assert(calls<1024);draws[calls++]=v;if(!strcmp(draw_domain,"VBlank"))clock_calls++;else ai_calls++;emit_draw(v);return v;}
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
static u32 GetMonData(const void*p,u32 f){assert(p==gEnemyParty&&f==MON_DATA_SPECIES);return 25;}
static void BeginBattleIntro(void){fail_unadmitted();}
static void SetControllerToPokedude(void){fail_unadmitted();}
static void SetControllerToOakOrOldMan(void){fail_unadmitted();}
static void SetControllerToPlayer(void){fail_unadmitted();}
static u8 gBattlerFainted;
#define FAINTED_ACTIONS_MAX_CASE 7
static const u8 BattleScript_GiveExp[]={0xff},BattleScript_HandleFaintedMon[]={0xff};
static u8 HasNoMonsToSwitch(u8 a,u8 b,u8 c){(void)a;(void)b;(void)c;abort();return 0;}static void OpponentSwitchInResetSentPokesToOpponentValue(u8 b){(void)b;abort();}static u8 ItemBattleEffects(u8 a,u8 b,u8 c){(void)a;(void)b;(void)c;abort();return 0;}
static u8 gActionsByTurnOrder[4],gBattlerByTurnOrder[4],gCurrentTurnActionNumber,gCurrentActionFuncId,gBattleOutcome,gNumSafariBalls,gMoveResultFlags;
static u16 gCurrentMove,gDynamicBasePower,gRandomTurnNumber,gLastLandedMoves[4],gLastHitByType[4];static s32 gBattleMoveDamage;
static struct{u8 animTurn,animTargetsHit,moveendState,multihitMoveEffect;}gBattleScripting;
static struct{u8 battleTurnCounter;}gBattleResults;
struct ProtectStruct{u8 protected,endured,noValidMoves;};static struct ProtectStruct gProtectStructs[4];
struct SpecialStatus{u32 opaque[4];};static struct SpecialStatus gSpecialStatuses[4];static struct{u8 followmeTimer;}gSideTimers[2];
static const u8 BattleScript_FocusPunchSetUp[]={0xff},BattleScript_PrintFailedToRunString[]={0xff};
static const u8 safari_ball_entry[]={0xff},watch_entry[]={0xff},rock_entry[]={0xff},bait_entry[]={0xff};
static const u8*gBattlescriptsForBallThrow[13]={[5]=safari_ball_entry};static const u8*gBattlescriptsForSafariActions[4]={watch_entry,rock_entry,bait_entry,NULL};
static struct {u8 catchRate;}gSpeciesInfo[512]={[25]={190}};
static void CancelMultiTurnMoves(u8 b){(void)b;abort();}static u8 DoFieldEndTurnEffects(void){return FALSE;}static u8 DoBattlerEndTurnEffects(void){return FALSE;}static u8 HandleWishPerishSongOnTurnEnd(void){return FALSE;}
static u8 GetWhoStrikesFirst(u8 a,u8 b,u8 c){(void)a;(void)b;(void)c;abort();}static void SwapTurnOrder(u8 a,u8 b){(void)a;(void)b;abort();}
static u8 TryRunFromBattle(u8 b){(void)b;abort();return FALSE;}static void ClearFuryCutterDestinyBondGrudge(u8 b){(void)b;abort();}
static void TerminalRan(void){abort();}static void TerminalFled(void){abort();}static void TerminalCaught(void){abort();}static void TerminalUnsupported(void){abort();}
static void BoundaryWaitScriptTail(void){}
static void (*const sTurnActionsFuncsTable[])(void)={[B_ACTION_RUN]=HandleAction_Run,[B_ACTION_SAFARI_WATCH_CAREFULLY]=HandleAction_WatchesCarefully,[B_ACTION_SAFARI_BALL]=HandleAction_SafariZoneBallThrow,[B_ACTION_SAFARI_BAIT]=HandleAction_ThrowBait,[B_ACTION_SAFARI_GO_NEAR]=HandleAction_ThrowRock,[B_ACTION_SAFARI_RUN]=HandleAction_SafariZoneRun,[B_ACTION_EXEC_SCRIPT]=HandleAction_RunBattleScript,[B_ACTION_TRY_FINISH]=HandleAction_TryFinish,[B_ACTION_FINISHED]=HandleAction_ActionFinished};
static void (*const sEndTurnFuncsTable[])(void)={[0]=HandleEndTurn_ContinueBattle,[1]=TerminalUnsupported,[2]=TerminalUnsupported,[3]=TerminalUnsupported,[4]=TerminalRan,[5]=TerminalUnsupported,[6]=TerminalFled,[7]=TerminalCaught,[8]=TerminalCaught};
static const u8 cmd_lastballs[];
static const u8 cmd_end2[]={0x3e},cmd_finish[]={0xf6},cmd_caught[]={0x2e,1,0,0,0,7,0xf7};
static void *read_native_ptr(const u8*q){assert((q==cmd_caught+1||q==cmd_lastballs+1)&&T2_READ_32(q)==1);return &gBattleOutcome;}
#define T2_READ_PTR(p) read_native_ptr(p)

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
static void PlaySE(u16 song){assert(song==SE_SELECT||song==17);}
static unsigned dma_busy_until;static bool8 IsDma3ManagerBusyWithBgCopy(void){return current_frame<=dma_busy_until;}
static void BattlePutTextOnWindow(const u8*s,u8 w){(void)s;(void)w;}
static void ActionSelectionDestroyCursorAt(u8 i){assert(i<4);}
static void ActionSelectionCreateCursorAt(u8 i,u8 x){assert(i<4&&x==0);}
static void BattleStringExpandPlaceholdersToDisplayedString(const u8*s){(void)s;}
static u8 GetMultiplayerId(void){fail_unadmitted();return 0;}
static void PrepareBufferDataTransferLink(u8 a,u8 b,const u8*p){(void)a;(void)b;(void)p;fail_unadmitted();}
static void (*const sSafariBufferCommands[CONTROLLER_CMDS_COUNT])(void)={[CONTROLLER_CHOOSEACTION]=SafariHandleChooseAction,[CONTROLLER_PRINTSTRINGPLAYERONLY]=SafariHandlePrintSelectionString,[CONTROLLER_LINKSTANDBYMSG]=HostLinkStandby};
static void (*const sOpponentBufferCommands[CONTROLLER_CMDS_COUNT])(void)={[CONTROLLER_CHOOSEACTION]=OpponentHandleChooseAction,[CONTROLLER_CHOOSEMOVE]=OpponentHandleChooseMove,[CONTROLLER_LINKSTANDBYMSG]=HostLinkStandby};
static void (*const sBattleAICmdTable[0x48])(void)={[0x45]=Cmd_flee,[0x46]=Cmd_if_random_safari_flee,[0x47]=Cmd_watch};
static void (*const gBattleScriptingCommandsTable[256])(void)={[0x11]=Cmd_printselectionstring,[0x44]=Cmd_endselectionscript,[0x3e]=Cmd_end2,[0xf6]=Cmd_finishaction,[0xf7]=Cmd_finishturn,[0x2e]=Cmd_setbyte,[0xff]=BoundaryWaitScriptTail};
#include "original-functions.c"
static const char*scenario_name;
static const char*callback_entry="initial";
static unsigned af_count,selection_rounds;
static const char*main_name(void){if(gBattleMainFunc==HandleTurnActionSelectionState)return "Selection";if(gBattleMainFunc==SetActionsAndBattlersTurnOrder)return "SetOrder";if(gBattleMainFunc==CheckFocusPunch_ClearVarsBeforeTurnStarts)return "CheckFocusPunch";if(gBattleMainFunc==RunTurnActionsFunctions)return "RunActions";if(gBattleMainFunc==HandleEndTurn_ContinueBattle)return "ContinueBattle";if(gBattleMainFunc==BattleTurnPassed)return "BattleTurnPassed";if(gBattleMainFunc==TerminalRan)return "TerminalRan";if(gBattleMainFunc==TerminalFled)return "TerminalFled";if(gBattleMainFunc==TerminalCaught)return gBattleOutcome==8?"TerminalNoSafariBalls":"TerminalCaught";return "Other";}
static const char*controller_name(unsigned b){void(*fn)(void)=gBattlerControllerFuncs[b];if(fn==SafariBufferRunCommand)return "SafariRunCommand";if(fn==OpponentBufferRunCommand)return "OpponentRunCommand";if(fn==HandleChooseActionAfterDma3)return "SafariWaitDMA";if(fn==HandleInputChooseAction)return "SafariInput";if(fn==HostParagraph)return "FullBoxParagraph";if(fn==SetControllerToSafari)return "SetSafari";if(fn==SetControllerToOpponent)return "SetOpponent";return "Other";}
static void emit_draw(u16 v){printf("{\"row\":\"draw\",\"case\":\"%s\",\"clock\":%u,\"frame\":%u,\"domain\":\"%s\",\"callback_entry\":\"%s\",\"active_battler\":%u,\"native_attacker\":%u,\"returned\":%u,\"state\":%u,\"total_calls\":%u,\"engine_calls\":%u,\"vblank_calls\":%u,\"ai_flags\":%u,\"ai_state\":%u,\"ai_logic\":%u,\"moveset_index\":%u,\"native_main\":\"%s\",\"action_func\":%u}\n",scenario_name,clock_mode,current_frame,draw_domain,callback_entry,gActiveBattler,gBattlerAttacker,v,gRngValue,calls,ai_calls,clock_calls,ai.aiFlags,ai.aiState,ai.aiLogicId,ai.movesetIndex,main_name(),gCurrentActionFuncId);}
static void vec8(const u8*p,unsigned n){putchar('[');for(unsigned i=0;i<n;i++)printf("%s%u",i?",":"",p[i]);putchar(']');}
static void snapshot(const char*phase){printf("{\"row\":\"state\",\"case\":\"%s\",\"clock\":%u,\"frame\":%u,\"phase\":\"%s\",\"native_main\":\"%s\",\"new_keys\":%u,\"exec\":%u,\"selection_state\":",scenario_name,clock_mode,current_frame,phase,main_name(),gMain.newKeys,gBattleControllerExecFlags);vec8(gBattleCommunication,2);printf(",\"chosen\":");vec8(gChosenActionByBattler,2);printf(",\"returned\":[%u,%u],\"controllers\":[\"%s\",\"%s\"],\"rng_state\":%u,\"total_calls\":%u,\"engine_calls\":%u,\"vblank_calls\":%u,\"cursor\":%u,\"action_func\":%u,\"native_attacker\":%u,\"af_count\":%u,\"outcome\":%u,\"turn_counter\":%u,\"random_turn_number\":%u,\"ball_count\":%u,\"bait_counter\":%u,\"rock_counter\":%u,\"catch_factor\":%u,\"escape_factor\":%u,\"capacity_full\":%s,\"capacity_checks\":%u,\"refusals\":%u,\"last_selection_string\":%u,\"landed\":[%u,%u],\"last_type\":[%u,%u]}\n",gBattleBufferB[0][1],gBattleBufferB[1][1],controller_name(0),controller_name(1),gRngValue,calls,ai_calls,clock_calls,gCurrentTurnActionNumber,gCurrentActionFuncId,gBattlerAttacker,af_count,gBattleOutcome,gBattleResults.battleTurnCounter,gRandomTurnNumber,gNumSafariBalls,bs.safariBaitThrowCounter,bs.safariRockThrowCounter,bs.safariCatchFactor,bs.safariEscapeFactor,capacity_full?"true":"false",selections,refusals,last_selection_string,gLastLandedMoves[0],gLastLandedMoves[1],gLastHitByType[0],gLastHitByType[1]);}
struct Event{unsigned frame;u16 keys;};
struct Case{const char*name;u32 seed;bool8 full;u8 mode,ball_count,ball_tail;struct Event event[8];u8 declared_dma_busy_until;};
static const struct Case cases[]={
 {"earliest-ball-watch",29,0,0,30,0,{{3,A_BUTTON}}},
 {"DMA-busy-A3-ignored-A7-accepted",29,0,0,30,0,{{3,A_BUTTON},{7,A_BUTTON}},5},
 {"ignored-A1-then-legal-A3",29,0,0,30,0,{{1,A_BUTTON},{3,A_BUTTON}}},
 {"ignored-A2-then-legal-A4",29,0,0,30,0,{{2,A_BUTTON},{4,A_BUTTON}}},
 {"waiting-ball-watch",29,0,0,30,0,{{15,A_BUTTON}}},
 {"earliest-bait-watch",29,0,0,30,0,{{3,DPAD_RIGHT},{4,A_BUTTON}}},
 {"earliest-rock-retains-watch",29,0,0,30,0,{{3,DPAD_DOWN},{4,A_BUTTON}}},
 {"earliest-run-retains-enemy-choice",29,0,0,30,0,{{3,DPAD_RIGHT},{4,DPAD_DOWN},{5,A_BUTTON}}},
 {"full344-wait-A-retry-ball-twice",29,1,0,30,0,{{3,A_BUTTON},{18,A_BUTTON},{25,A_BUTTON},{40,A_BUTTON}}},
 {"full344-then-bait-same-enemy",29,1,0,30,0,{{3,A_BUTTON},{18,A_BUTTON},{24,DPAD_RIGHT},{25,A_BUTTON}}},
 {"full344-then-rock-same-enemy",29,1,0,30,0,{{3,A_BUTTON},{18,A_BUTTON},{24,DPAD_DOWN},{25,A_BUTTON}}},
 {"full344-then-run-same-enemy",29,1,0,30,0,{{3,A_BUTTON},{18,A_BUTTON},{24,DPAD_RIGHT},{25,DPAD_DOWN},{26,A_BUTTON}}},
 {"idle-no-player-choice",29,0,0,30,0,{{0,0}}},
 {"ball-fails-prefrozen-enemy-flees",202,0,0,30,0,{{15,A_BUTTON}}},
 {"bait-does-not-reroll-prefrozen-flee",202,0,0,30,0,{{14,DPAD_RIGHT},{15,A_BUTTON}}},
 {"rock-does-not-reroll-prefrozen-flee",202,0,0,30,0,{{14,DPAD_DOWN},{15,A_BUTTON}}},
 {"caught-declared-tail-retained-actor",29,0,0,30,7,{{3,A_BUTTON}}},
 {"last-ball-fails-declared-tail",29,0,0,1,8,{{3,A_BUTTON}}},
 {"old-bait-counter-read-at-choice",0,0,1,30,0,{{3,DPAD_DOWN},{4,A_BUTTON}}},
 {"old-rock-counter-read-at-choice",29,0,2,30,0,{{3,DPAD_RIGHT},{4,A_BUTTON}}}
};
static const u8 cmd_lastballs[]={0x2e,1,0,0,0,8,0xf6};
static void run_case(unsigned idx,unsigned clock){const struct Case*c=&cases[idx];scenario_index=idx;scenario_name=c->name;dma_busy_until=c->declared_dma_busy_until;clock_mode=clock;current_frame=0;draw_domain="engine";memset(&bs,0,sizeof bs);memset(gBattleMons,0,sizeof gBattleMons);memset(gBattleBufferA,0,sizeof gBattleBufferA);memset(gBattleBufferB,0,sizeof gBattleBufferB);memset(gBattleCommunication,0,sizeof gBattleCommunication);memset(gChosenActionByBattler,255,sizeof gChosenActionByBattler);memset(gChosenMoveByBattler,0,sizeof gChosenMoveByBattler);memset(&history,0,sizeof history);memset(&ai,0,sizeof ai);memset(gActionSelectionCursor,0,sizeof gActionSelectionCursor);memset(gLastMoves,0,sizeof gLastMoves);memset(gDisableStructs,0,sizeof gDisableStructs);memset(gProtectStructs,0,sizeof gProtectStructs);memset(&gBattleScripting,0,sizeof gBattleScripting);memset(&gBattleResults,0,sizeof gBattleResults);memset(gActionsByTurnOrder,0,sizeof gActionsByTurnOrder);memset(gBattlerByTurnOrder,0,sizeof gBattlerByTurnOrder);memset(&gMain,0,sizeof gMain);gBattlescriptCurrInstr=NULL;gRngValue=c->seed;calls=ai_calls=clock_calls=selections=refusals=last_selection_string=af_count=selection_rounds=0;capacity_full=c->full;gBattleTypeFlags=BATTLE_TYPE_SAFARI;gBattleControllerExecFlags=0;gHitMarker=0;gAbsentBattlerFlags=0;gBattleOutcome=gCurrentTurnActionNumber=gCurrentActionFuncId=0;gNumSafariBalls=c->ball_count;gRandomTurnNumber=0;gBattlerAttacker=0;gBattleStruct->safariEscapeFactor=7;bs.safariCatchFactor=10;bs.safariBaitThrowCounter=c->mode==1;bs.safariRockThrowCounter=c->mode==2;for(unsigned i=0;i<4;i++){gLastLandedMoves[i]=100+i;gLastHitByType[i]=20+i;for(unsigned j=0;j<4;j++){gBattleMons[i].moves[j]=MOVE_POUND;gBattleMons[i].pp[j]=35;}}InitSinglePlayerBtlControllers();snapshot("complete-original-config");for(gActiveBattler=0;gActiveBattler<gBattlersCount;gActiveBattler++)gBattlerControllerFuncs[gActiveBattler]();gBattleMainFunc=HandleTurnActionSelectionState;snapshot("declared-selection-entry");for(current_frame=1;current_frame<=80;current_frame++){gMain.newKeys=0;for(unsigned i=0;i<NELEMS(c->event);i++)if(c->event[i].frame==current_frame)gMain.newKeys=c->event[i].keys;if(clock==1){callback_entry="VBlankIntr";draw_domain="VBlank";VBlankIntr();draw_domain="engine";}if(gBattleMainFunc==RunTurnActionsFunctions&&(gBattleOutcome||gCurrentActionFuncId==B_ACTION_FINISHED))af_count++;callback_entry=main_name();BattleMainCB1();snapshot("after-original-CB1-before-clock");if(clock==2){callback_entry="VBlankIntr";draw_domain="VBlank";VBlankIntr();draw_domain="engine";snapshot("after-original-VBlank");}
 // The animation/text/capture script VM is NOT substituted. Explicit tail inputs admit only the original terminal command boundary after the native action entry has run.
 if(gBattleMainFunc==RunTurnActionsFunctions&&gCurrentActionFuncId==B_ACTION_EXEC_SCRIPT&&(gBattlescriptCurrInstr==safari_ball_entry||gBattlescriptCurrInstr==watch_entry||gBattlescriptCurrInstr==rock_entry||gBattlescriptCurrInstr==bait_entry)){
  snapshot("before-declared-original-script-tail-input");if(gBattlescriptCurrInstr==safari_ball_entry)gBattlescriptCurrInstr=c->ball_tail==7?cmd_caught:c->ball_tail==8?cmd_lastballs:cmd_finish;else gBattlescriptCurrInstr=cmd_end2;snapshot("after-declared-original-script-tail-input");}
 if(gBattleMainFunc==TerminalRan||gBattleMainFunc==TerminalFled||gBattleMainFunc==TerminalCaught){snapshot("original-terminal-dispatch-no-next-selection");break;}
 if(gBattleResults.battleTurnCounter&&gBattleMainFunc==HandleTurnActionSelectionState&&gBattleCommunication[1]==STATE_WAIT_ACTION_CONFIRMED){snapshot("second-selection-enemy-confirmed-no-new-player-input");break;}
 }assert(gBattlersCount==2);}

/* Compiler-only entry instrumentation; no original body edits or game-state writes. */
static void*const original_addresses[]={(void*)InitSinglePlayerBtlControllers,(void*)BattleMainCB1,(void*)HandleTurnActionSelectionState,(void*)SetControllerToSafari,(void*)SafariBufferRunCommand,(void*)HandleInputChooseAction,(void*)SafariBufferExecCompleted,(void*)HandleChooseActionAfterDma3,(void*)SafariHandleChooseAction,(void*)SafariHandlePrintSelectionString,(void*)SetControllerToOpponent,(void*)OpponentBufferRunCommand,(void*)OpponentBufferExecCompleted,(void*)OpponentHandleChooseAction,(void*)OpponentHandleChooseMove,(void*)AI_TrySwitchOrUseItem,(void*)BattleAI_SetupAIData,(void*)BattleAI_ChooseMoveOrAction,(void*)BattleAI_DoAIProcessing,(void*)RecordLastUsedMoveByTarget,(void*)Cmd_if_random_safari_flee,(void*)Cmd_flee,(void*)Cmd_watch,(void*)Cmd_printselectionstring,(void*)Cmd_endselectionscript,(void*)SetActionsAndBattlersTurnOrder,(void*)TurnValuesCleanUp,(void*)SpecialStatusesClear,(void*)CheckFocusPunch_ClearVarsBeforeTurnStarts,(void*)RunTurnActionsFunctions,(void*)HandleEndTurn_ContinueBattle,(void*)BattleTurnPassed,(void*)HandleAction_Run,(void*)HandleAction_WatchesCarefully,(void*)HandleAction_SafariZoneBallThrow,(void*)HandleAction_ThrowBait,(void*)HandleAction_ThrowRock,(void*)HandleAction_SafariZoneRun,(void*)HandleAction_TryFinish,(void*)HandleAction_ActionFinished,(void*)Cmd_end2,(void*)Cmd_finishaction,(void*)Cmd_setbyte,(void*)Cmd_finishturn,(void*)HandleAction_RunBattleScript,(void*)HandleFaintedMonActions,(void*)TryClearRageStatuses,(void*)VBlankIntr,(void*)OriginalRandom};
static const char*const original_names[]={"InitSinglePlayerBtlControllers","BattleMainCB1","HandleTurnActionSelectionState","SetControllerToSafari","SafariBufferRunCommand","HandleInputChooseAction","SafariBufferExecCompleted","HandleChooseActionAfterDma3","SafariHandleChooseAction","SafariHandlePrintSelectionString","SetControllerToOpponent","OpponentBufferRunCommand","OpponentBufferExecCompleted","OpponentHandleChooseAction","OpponentHandleChooseMove","AI_TrySwitchOrUseItem","BattleAI_SetupAIData","BattleAI_ChooseMoveOrAction","BattleAI_DoAIProcessing","RecordLastUsedMoveByTarget","Cmd_if_random_safari_flee","Cmd_flee","Cmd_watch","Cmd_printselectionstring","Cmd_endselectionscript","SetActionsAndBattlersTurnOrder","TurnValuesCleanUp","SpecialStatusesClear","CheckFocusPunch_ClearVarsBeforeTurnStarts","RunTurnActionsFunctions","HandleEndTurn_ContinueBattle","BattleTurnPassed","HandleAction_Run","HandleAction_WatchesCarefully","HandleAction_SafariZoneBallThrow","HandleAction_ThrowBait","HandleAction_ThrowRock","HandleAction_SafariZoneRun","HandleAction_TryFinish","HandleAction_ActionFinished","Cmd_end2","Cmd_finishaction","Cmd_setbyte","Cmd_finishturn","HandleAction_RunBattleScript","HandleFaintedMonActions","TryClearRageStatuses","VBlankIntr","Random"};
static unsigned original_calls[49];
void __cyg_profile_func_enter(void*fn,void*site) __attribute__((no_instrument_function));
void __cyg_profile_func_exit(void*fn,void*site) __attribute__((no_instrument_function));
void __cyg_profile_func_enter(void*fn,void*site){(void)site;for(unsigned i=0;i<49;i++)if(fn==original_addresses[i])original_calls[i]++;}
void __cyg_profile_func_exit(void*fn,void*site){(void)fn;(void)site;}
int main(void){for(unsigned i=0;i<NELEMS(cases);i++)for(unsigned c=0;c<3;c++)run_case(i,c);for(unsigned i=0;i<49;i++)printf("{\"row\":\"literal-function-entries\",\"name\":\"%s\",\"calls\":%u}\n",original_names[i],original_calls[i]);return 0;}
