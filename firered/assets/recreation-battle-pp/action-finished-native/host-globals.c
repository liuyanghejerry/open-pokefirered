/* Field-address host declarations, not a claim of the full GBA struct ABI. */
static u32 gRngValue,rng_calls;static u16 random_values[8192];static unsigned random_len;
static jmp_buf domain_escape;static int strict_trap,domain_gap;
static struct {u16 hp,maxHP;u8 type1,type2;u32 status2;}gBattleMons[4];
static struct SpecialStatus gSpecialStatuses[4];
static u8 gActiveBattler,gBattlersCount,gBattlerAttacker,gBattlerTarget,gBattlerFainted;
static u16 gLastLandedMoves[4],gLastHitByType[4];static u8 gLastHitBy[4];
static u16 gCurrentMove,gChosenMove,gDynamicBasePower;static u8 gCurrMovePos,gChosenMovePos;
static s32 gBattleMoveDamage;static u8 gMoveResultFlags,gBattleCommunication[8],gBattleTextBuff1[16];
static u32 gHitMarker,gBattleTypeFlags;static u8 gAbsentBattlerFlags,gBattlerPartyIndexes[4],gBattleOutcome;
static const u32 gBitTable[32]={1u,2u,4u,8u,16u,32u,64u,128u,256u,512u,1024u,2048u,4096u,8192u,16384u,32768u,65536u,131072u,262144u,524288u,1048576u,2097152u,4194304u,8388608u,16777216u,33554432u,67108864u,134217728u,268435456u,536870912u,1073741824u,2147483648u};
static u32 gSentPokesToOpponent[2];
static struct {u8 animTurn,animTargetsHit,moveendState,multihitMoveEffect;}gBattleScripting;
static struct {u8 dynamicMoveType,faintedActionsState,faintedActionsBattlerId,givenExpMons,savedTurnActionNumber;}battleStruct,*gBattleStruct=&battleStruct;
typedef void(*Callback)(void);
struct ScriptStack {u8 size;const u8 *stack[8];};static struct ScriptStack scriptStack;
struct CallbackStack {u8 size;Callback function[8];};static struct CallbackStack callbackStack;
static struct {struct ScriptStack *battleScriptsStack;struct CallbackStack *battleCallbackStack;}battleResources={&scriptStack,&callbackStack},*gBattleResources=&battleResources;
static Callback gBattleMainFunc;
static const u8 *gBattlescriptCurrInstr;
static u8 script_entry[6],script_fail[1],BattleScript_GiveExp[1],BattleScript_HandleFaintedMon[1];
static u8 no_mons_to_switch[4],effect_once;static u8 leaf_calls[32];static unsigned leaf_len;
static unsigned table_read_count,one_past_read_count;static u16 table_read_offsets[8192];static u8 table_read_values[8192];
#ifdef ADDRESS_DOMAIN
/* Real BPRE0 EWRAM addresses recovered from original Thumb literal loads. */
static u8 ewram[0x40000];
#define gActionsByTurnOrder ((u8 *)&ewram[0x23bda])
#define gBattlerByTurnOrder ((u8 *)&ewram[0x23bde])
#define gCurrentTurnActionNumber ewram[0x23be2]
#define gCurrentActionFuncId ewram[0x23be3]
#else
/* These arrays intentionally keep the original bounds. The last-action UB
 * diagnostic is separate from defined-domain trace rows. */
static u8 gActionsByTurnOrder[4],gBattlerByTurnOrder[4],gCurrentTurnActionNumber,gCurrentActionFuncId;
#endif
static void HandleAction_ActionFinished(void);static void HandleAction_NothingIsFainted(void);static void HandleAction_TryFinish(void);static void SpecialStatusesClear(void);
static void BattleScriptExecute(const u8 *);static bool8 HandleFaintedMonActions(void);static void OpponentSwitchInResetSentPokesToOpponentValue(u8);
static u8 GetBattlerSide(u8 id);static bool8 HasNoMonsToSwitch(u8,u8,u8);static u8 AbilityBattleEffects(u8,u8,u8,u8,u16);static u8 ItemBattleEffects(u8,u8,bool8);
static void RunTurnActionsFunctions(void);
static void HandleEndTurn_ContinueBattle(void){}static void HandleEndTurn_BattleWon(void){}static void HandleEndTurn_BattleLost(void){}static void HandleEndTurn_RanFromBattle(void){}static void HandleEndTurn_FinishBattle(void){}static void HandleEndTurn_MonFled(void){}
static void RunBattleScriptCommands_PopCallbacksStack(void){} /* Opaque callback address token, never executed. */
static Callback sTurnActionsFuncsTable[14]={[11]=HandleAction_TryFinish,[12]=HandleAction_ActionFinished,[13]=HandleAction_NothingIsFainted};
