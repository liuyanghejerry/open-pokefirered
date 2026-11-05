// The script/graphics/controller services below only describe the boundary.
// The production test separately executes actual actions and end-turn effects.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
#define TRUE 1
#define FALSE 0
#define BUFFER_A 0
#define REQUEST_STATUS_BATTLE 40
#include "constants.inc"

enum {
    None,
    BattleScript_MoveUsedWokeUp, BattleScript_MoveUsedIsAsleep,
    BattleScript_MoveUsedIsFrozen, BattleScript_MoveUsedUnfroze,
    BattleScript_MoveUsedLoafingAround, BattleScript_MoveUsedMustRecharge,
    BattleScript_MoveUsedFlinched, BattleScript_MoveUsedIsDisabled,
    BattleScript_MoveUsedIsTaunted, BattleScript_MoveUsedIsImprisoned,
    BattleScript_MoveUsedIsConfused, BattleScript_MoveUsedIsConfusedNoMore,
    BattleScript_MoveUsedIsParalyzed, BattleScript_TooScaredToMove,
    BattleScript_GhostGetOutGetOut, BattleScript_MoveUsedIsInLoveCantAttack,
    BattleScript_MoveUsedIsInLove, BattleScript_BideStoringEnergy,
    BattleScript_BideAttack, BattleScript_BideNoEnergyToAttack
};
struct Mon {u32 status1, status2; u8 ability;} gBattleMons[4];
struct {u8 truantCounter, rechargeTimer, tauntTimer; u16 disabledMove;} gDisableStructs[4];
struct {u8 flinchImmobility, usedDisabledMove, usedTauntedMove, usedImprisonedMove, confusionSelfDmg, prlzImmobility, loveImmobility;} gProtectStructs[4];
struct {u8 effect, power;} gBattleMoves[512];
struct {s32 bideDmg; u8 battler;} gBattleScripting;
struct BattleStruct {u8 atkCancellerTracker;} battleStruct, *gBattleStruct = &battleStruct;
u8 gBattlerAttacker, gBattlerTarget, gActiveBattler, gBattleCommunication[8], gMoveResultFlags, gAbsentBattlerFlags, gTakenDmgByBattler[4];
u16 gCurrentMove;
u32 gStatuses3[4], gBattleTypeFlags, gHitMarker, gTakenDmg[4], gBitTable[4]={1,2,4,8}, gRngValue;
s32 gBattleMoveDamage;
int gBattlescriptCurrInstr, pushed, imprisoned, uproar, rngCalls, cancelled, writes;
#include "random.inc"
static u16 counted_random(void) {rngCalls++; return Random();}
#define Random counted_random
static int UproarWakeUpCheck(u8 b) {return uproar;}
static void BattleScriptPushCursor(void) {pushed=1;}
static void BattleScriptPush(int script) {assert(!"untested love script service");}
static void CancelMultiTurnMoves(u8 b) {cancelled++; gBattleMons[b].status2 &= ~STATUS2_MULTIPLETURNS;}
static int GetImprisonedMovesCount(u8 b, u16 move) {return imprisoned;}
static s32 CalculateBaseDamage(struct Mon *a, struct Mon *b, u16 move, int t, int power, int flags, u8 attacker, u8 target) {return 20;}
static u8 GetBattlerSide(u8 b) {return b&1;}
static int CountTrailingZeroBits(u32 n) {return __builtin_ctz(n);}
static u8 GetMoveTarget(u16 move, u8 target) {return gBattlerAttacker^1;}
static void BtlController_EmitSetMonData(u8 buffer, u8 request, u8 mask, u8 size, const u32 *value) {assert(request==40 && size==4); writes++;}
static void MarkBattlerForControllerExec(u8 b) {}
#include "canceller.inc"

static void setup(unsigned side, unsigned profile, u32 seed) {
    memset(gBattleMons,0,sizeof(gBattleMons));
    memset(gDisableStructs,0,sizeof(gDisableStructs));
    memset(gProtectStructs,0,sizeof(gProtectStructs));
    memset(gBattleCommunication,0,sizeof(gBattleCommunication));
    memset(gStatuses3,0,sizeof(gStatuses3));
    gBattleStruct->atkCancellerTracker=0;
    gHitMarker=gMoveResultFlags=0; gBattlerAttacker=side;gBattlerTarget=side^1;
    gCurrentMove=MOVE_TACKLE;gBattleMoves[MOVE_TACKLE].power=35;
    gBattleTypeFlags=BATTLE_TYPE_GHOST;
    imprisoned=uproar=cancelled=writes=rngCalls=0;gRngValue=seed;
    struct Mon *mon=&gBattleMons[side];
    switch(profile) {
    case 0:break;
    case 1:mon->status1=2;break;
    case 2:mon->status1=1;break;
    case 3:mon->status1=3;mon->ability=ABILITY_EARLY_BIRD;break;
    case 4:mon->status1=2;gCurrentMove=MOVE_SNORE;break;
    case 5:mon->status1=2;gCurrentMove=MOVE_SLEEP_TALK;break;
    case 6:mon->status1=STATUS1_FREEZE;break;
    case 7:mon->status1=STATUS1_FREEZE;gCurrentMove=MOVE_FLAME_WHEEL;gBattleMoves[gCurrentMove].effect=EFFECT_THAW_HIT;break;
    case 8:mon->ability=ABILITY_TRUANT;gDisableStructs[side].truantCounter=1;break;
    case 9:mon->status2=STATUS2_RECHARGE;gDisableStructs[side].rechargeTimer=1;break;
    case 10:mon->status2=STATUS2_FLINCHED;break;
    case 11:gDisableStructs[side].disabledMove=gCurrentMove;break;
    case 12:gCurrentMove=MOVE_GROWL;gDisableStructs[side].tauntTimer=1;break;
    case 13:imprisoned=1;break;
    case 14:mon->status2=STATUS2_CONFUSION_TURN(2);break;
    case 15:mon->status2=STATUS2_CONFUSION_TURN(1);break;
    case 16:mon->status1=STATUS1_PARALYSIS;break;
    case 17:mon->status1=STATUS1_PARALYSIS;mon->status2=STATUS2_CONFUSION_TURN(2);break;
    case 18:mon->status2=(1u<<16);break; // ghost prevents the later love RNG
    case 19:mon->status1=STATUS1_FREEZE;mon->status2=STATUS2_CONFUSION_TURN(2)|(1u<<16);break;
    case 20:mon->status1=2;uproar=1;break;
    case 21:mon->status1=2;mon->ability=ABILITY_EARLY_BIRD;break;
    }
}
int main(void) {
    for(unsigned side=0;side<2;side++)for(unsigned profile=0;profile<22;profile++)for(unsigned seed=0;seed<32;seed++) {
        setup(side,profile,seed);
        unsigned sequence=0;
        for(int i=0;i<16;i++) {
            pushed=0;gBattlescriptCurrInstr=None;
            AtkCanceller_UnableToUseMove();
            assert(gBattlescriptCurrInstr!=None);
            sequence=sequence*32+gBattlescriptCurrInstr;
            if(!pushed)break;
        }
        printf("%u,%u,%u,%u,%u,%u,%u,%d,%u,%d,%d\n",side,profile,seed,sequence,gBattleMons[side].status1,gBattleMons[side].status2&STATUS2_CONFUSION,gRngValue,rngCalls,gProtectStructs[side].confusionSelfDmg,cancelled,writes);
    }
}
