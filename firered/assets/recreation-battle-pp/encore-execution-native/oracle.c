
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;typedef u32 bool32;
#define MOVE_NONE 0
#define EFFECT_HIT 0
#define TYPE_NORMAL         0
#define MOVE_TARGET_SELECTED            0
#define MOVE_TACKLE 33
#define FLAG_MAKES_CONTACT          (1 << 0)
#define FLAG_PROTECT_AFFECTED       (1 << 1)
#define FLAG_MIRROR_MOVE_AFFECTED   (1 << 4)
#define FLAG_KINGS_ROCK_AFFECTED    (1 << 5)
#define MOVE_GROWL 45
#define EFFECT_ATTACK_DOWN 18
#define MOVE_TARGET_BOTH                (1 << 3)
#define FLAG_MAGIC_COAT_AFFECTED    (1 << 2)
#define MOVE_RECOVER 105
#define EFFECT_RESTORE_HP 32
#define MOVE_TARGET_USER                (1 << 4)
#define FLAG_SNATCH_AFFECTED        (1 << 3)
#define MOVE_SPLASH 150
#define EFFECT_SPLASH 85
#define MOVE_ENCORE 227
#define EFFECT_ENCORE 90
#define MOVE_STRUGGLE 165
#define EFFECT_RECOIL 48
#define MOVE_MIRROR_MOVE 119
#define EFFECT_MIRROR_MOVE 9
#define TYPE_FLYING         2
#define MOVE_TARGET_DEPENDS             (1 << 0)
#define MOVE_HYPER_BEAM 63
#define EFFECT_RECHARGE 80
#define MOVE_SKULL_BASH 130
#define EFFECT_SKULL_BASH 145
#define MOVE_THRASH 37
#define EFFECT_RAMPAGE 27
#define MOVE_TARGET_RANDOM              (1 << 2)
#define MOVE_THUNDERBOLT 85
#define EFFECT_PARALYZE_HIT 6
#define TYPE_ELECTRIC       13
#define MOVE_PROTECT 182
#define EFFECT_PROTECT 111
#define MOVE_METRONOME 118
#define EFFECT_METRONOME 83
#define MOVES_COUNT 355
#define HITMARKER_ATTACKSTRING_PRINTED  (1 << 10)
#define MAX_BATTLERS_COUNT  4
#define MAX_MON_MOVES 4
#define B_ACTION_FINISHED                  12
#define B_ACTION_EXEC_SCRIPT               10
#define STATUS2_MULTIPLETURNS         (1 << 12)
#define STATUS2_RECHARGE              (1 << 22)
#define HITMARKER_NO_PPDEDUCT           (1 << 11)
#define NO_TARGET_OVERRIDE 0
#define B_SIDE_PLAYER     0
#define B_SIDE_OPPONENT   1
#define BIT_SIDE        1
#define BIT_FLANK       2
#define BATTLE_TYPE_DOUBLE             (1 << 0)
#define B_POSITION_PLAYER_LEFT        0
#define B_POSITION_PLAYER_RIGHT       2
#define B_POSITION_OPPONENT_LEFT      1
#define B_POSITION_OPPONENT_RIGHT     3
#define MOVE_TARGET_FOES_AND_ALLY       (1 << 5)
#define MOVE_TARGET_OPPONENTS_FIELD     (1 << 6)
#define MOVE_TARGET_USER_OR_SELECTED    (1 << 1)
#define ABILITY_LIGHTNING_ROD 31
#define ABILITYEFFECT_COUNT_OTHER_SIDE           16
#define MISS_TYPE 6
#define TRUE 1
#define FALSE 0
#define GET_BATTLER_SIDE2(id) (gBattlerPositions[(id)] & BIT_SIDE)
#define GET_BATTLER_POSITION(id) (gBattlerPositions[(id)])
#define ISO_RANDOMIZE1(val) (1103515245u * (val) + 24691u)
#define MOVE_SKETCH 166
#define MOVE_MIMIC 102
#define MIMIC_FORBIDDEN_END             0xFFFE
#define MOVE_COUNTER 68
#define MOVE_MIRROR_COAT 243
#define MOVE_DETECT 197
#define MOVE_ENDURE 203
#define MOVE_DESTINY_BOND 194
#define MOVE_SLEEP_TALK 214
#define MOVE_THIEF 168
#define MOVE_FOLLOW_ME 266
#define MOVE_SNATCH 289
#define MOVE_HELPING_HAND 270
#define MOVE_COVET 343
#define MOVE_TRICK 271
#define MOVE_FOCUS_PUNCH 264
#define METRONOME_FORBIDDEN_END         0xFFFF
struct DisableStruct
{
    /*0x00*/ u32 transformedMonPersonality;
    /*0x04*/ u16 disabledMove;
    /*0x06*/ u16 encoredMove;
    /*0x08*/ u8 protectUses;
    /*0x09*/ u8 stockpileCounter;
    /*0x0A*/ u8 substituteHP;
    /*0x0B*/ u8 disableTimer : 4;
    /*0x0B*/ u8 disableTimerStartValue : 4;
    /*0x0C*/ u8 encoredMovePos;
    /*0x0D*/ u8 unkD;
    /*0x0E*/ u8 encoreTimer : 4;
    /*0x0E*/ u8 encoreTimerStartValue : 4;
    /*0x0F*/ u8 perishSongTimer : 4;
    /*0x0F*/ u8 perishSongTimerStartValue : 4;
    /*0x10*/ u8 furyCutterCounter;
    /*0x11*/ u8 rolloutTimer : 4;
    /*0x11*/ u8 rolloutTimerStartValue : 4;
    /*0x12*/ u8 chargeTimer : 4;
    /*0x12*/ u8 chargeTimerStartValue : 4;
    /*0x13*/ u8 tauntTimer:4;
    /*0x13*/ u8 tauntTimer2:4;
    /*0x14*/ u8 battlerPreventingEscape;
    /*0x15*/ u8 battlerWithSureHit;
    /*0x16*/ u8 isFirstTurn;
    /*0x17*/ u8 unk17;
    /*0x18*/ u8 truantCounter : 1;
    /*0x18*/ u8 truantSwitchInHack : 1; // Unused here, but used in pokeemerald
    /*0x18*/ u8 unk18_a_2 : 2;
    /*0x18*/ u8 mimickedMoves : 4;
    /*0x19*/ u8 rechargeTimer;
    /*0x1A*/ u8 unk1A[2];
};
static struct DisableStruct gDisableStructs[4];
static struct {u16 moves[4];u8 pp[4];u32 status2;u16 hp;u8 ability;}gBattleMons[4];
static struct {u8 noValidMoves;}gProtectStructs[4];
static struct {u8 lightningRodRedirected;}gSpecialStatuses[4];
static struct {u8 absentBattlerFlags,atkCancellerTracker,chosenMovePositions[4],moveTarget[4];}h_battle,*gBattleStruct=&h_battle;
static struct {u8 dmgMultiplier;}gBattleScripting;
static struct {u16 lastUsedMovePlayer,lastUsedMoveOpponent;}gBattleResults;
static struct {u8 followmeTimer,followmeTarget;}gSideTimers[2];
static const struct {u8 effect,power,type,accuracy,pp,secondaryEffectChance,target;int8_t priority;u32 flags;}gBattleMoves[355]={
    [MOVE_NONE] =
    {
        .effect = EFFECT_HIT,
        .power = 0,
        .type = TYPE_NORMAL,
        .accuracy = 0,
        .pp = 0,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_SELECTED,
        .priority = 0,
        .flags = 0,
    },
    [MOVE_TACKLE] =
    {
        .effect = EFFECT_HIT,
        .power = 35,
        .type = TYPE_NORMAL,
        .accuracy = 95,
        .pp = 35,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_SELECTED,
        .priority = 0,
        .flags = FLAG_MAKES_CONTACT | FLAG_PROTECT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED | FLAG_KINGS_ROCK_AFFECTED,
    },
    [MOVE_GROWL] =
    {
        .effect = EFFECT_ATTACK_DOWN,
        .power = 0,
        .type = TYPE_NORMAL,
        .accuracy = 100,
        .pp = 40,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_BOTH,
        .priority = 0,
        .flags = FLAG_PROTECT_AFFECTED | FLAG_MAGIC_COAT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED,
    },
    [MOVE_RECOVER] =
    {
        .effect = EFFECT_RESTORE_HP,
        .power = 0,
        .type = TYPE_NORMAL,
        .accuracy = 0,
        .pp = 20,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_USER,
        .priority = 0,
        .flags = FLAG_SNATCH_AFFECTED,
    },
    [MOVE_SPLASH] =
    {
        .effect = EFFECT_SPLASH,
        .power = 0,
        .type = TYPE_NORMAL,
        .accuracy = 0,
        .pp = 40,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_USER,
        .priority = 0,
        .flags = 0,
    },
    [MOVE_ENCORE] =
    {
        .effect = EFFECT_ENCORE,
        .power = 0,
        .type = TYPE_NORMAL,
        .accuracy = 100,
        .pp = 5,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_SELECTED,
        .priority = 0,
        .flags = FLAG_PROTECT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED,
    },
    [MOVE_STRUGGLE] =
    {
        .effect = EFFECT_RECOIL,
        .power = 50,
        .type = TYPE_NORMAL,
        .accuracy = 100,
        .pp = 1,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_SELECTED,
        .priority = 0,
        .flags = FLAG_MAKES_CONTACT | FLAG_PROTECT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED | FLAG_KINGS_ROCK_AFFECTED,
    },
    [MOVE_MIRROR_MOVE] =
    {
        .effect = EFFECT_MIRROR_MOVE,
        .power = 0,
        .type = TYPE_FLYING,
        .accuracy = 0,
        .pp = 20,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_DEPENDS,
        .priority = 0,
        .flags = 0,
    },
    [MOVE_HYPER_BEAM] =
    {
        .effect = EFFECT_RECHARGE,
        .power = 150,
        .type = TYPE_NORMAL,
        .accuracy = 90,
        .pp = 5,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_SELECTED,
        .priority = 0,
        .flags = FLAG_PROTECT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED | FLAG_KINGS_ROCK_AFFECTED,
    },
    [MOVE_SKULL_BASH] =
    {
        .effect = EFFECT_SKULL_BASH,
        .power = 100,
        .type = TYPE_NORMAL,
        .accuracy = 100,
        .pp = 15,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_SELECTED,
        .priority = 0,
        .flags = FLAG_MAKES_CONTACT | FLAG_PROTECT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED | FLAG_KINGS_ROCK_AFFECTED,
    },
    [MOVE_THRASH] =
    {
        .effect = EFFECT_RAMPAGE,
        .power = 90,
        .type = TYPE_NORMAL,
        .accuracy = 100,
        .pp = 20,
        .secondaryEffectChance = 100,
        .target = MOVE_TARGET_RANDOM,
        .priority = 0,
        .flags = FLAG_MAKES_CONTACT | FLAG_PROTECT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED | FLAG_KINGS_ROCK_AFFECTED,
    },
    [MOVE_THUNDERBOLT] =
    {
        .effect = EFFECT_PARALYZE_HIT,
        .power = 95,
        .type = TYPE_ELECTRIC,
        .accuracy = 100,
        .pp = 15,
        .secondaryEffectChance = 10,
        .target = MOVE_TARGET_SELECTED,
        .priority = 0,
        .flags = FLAG_PROTECT_AFFECTED | FLAG_MIRROR_MOVE_AFFECTED,
    },
    [MOVE_PROTECT] =
    {
        .effect = EFFECT_PROTECT,
        .power = 0,
        .type = TYPE_NORMAL,
        .accuracy = 0,
        .pp = 10,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_USER,
        .priority = 3,
        .flags = 0,
    },
    [MOVE_METRONOME] =
    {
        .effect = EFFECT_METRONOME,
        .power = 0,
        .type = TYPE_NORMAL,
        .accuracy = 0,
        .pp = 10,
        .secondaryEffectChance = 0,
        .target = MOVE_TARGET_DEPENDS,
        .priority = 0,
        .flags = 0,
    },
};
static u8 gBattlerAttacker,gBattlerTarget,gActiveBattler,gBattlersCount,gCurrentTurnActionNumber,gCurrMovePos,gChosenMovePos,gCurrentActionFuncId;
static u8 gBattlerByTurnOrder[4],gBattlerPositions[4],gAbsentBattlerFlags,gBattleCommunication[32],gCritMultiplier,gMoveResultFlags,gMultiHitCounter;
static u16 gCalledMove,gCurrentMove,gChosenMove,gChosenMoveByBattler[4],gLockedMoves[4],gLastMoves[4];
static u32 gHitMarker,gBattleTypeFlags,gRngValue;
static const u32 gBitTable[4]={1,2,4,8};
static u8 scripts[256][1],selection_script[8],fail_script[1];
static const u8 *gBattleScriptsForMoveEffects[256],*gBattlescriptCurrInstr;
static unsigned random_count,target_calls,ability_records,random_count_before_action,target_calls_before_action;
static u32 rng_before_action;
static u16 random_values[64];
static u32 target_seed_before,target_seed_after;
static u8 target_from_get;
#define T1_READ_PTR(p) (fail_script)
static void RecordAbilityBattle(u8 battler,u8 ability){(void)battler;(void)ability;ability_records++;}
u8 GetBattlerSide(u8);u8 GetBattlerPosition(u8);u8 GetBattlerAtPosition(u8);u8 GetBattlerTurnOrderNum(u8);
u16 Random(void)
{
    gRngValue = ISO_RANDOMIZE1(gRngValue);
    return gRngValue >> 16;
}

static u16 TraceRandom(void){u16 value=Random();if(random_count>=64)abort();random_values[random_count++]=value;return value;}
#define Random TraceRandom
u8 GetBattlerSide(u8 battlerId)
{
    return GET_BATTLER_SIDE2(battlerId);
}
u8 GetBattlerPosition(u8 battlerId)
{
    return GET_BATTLER_POSITION(battlerId);
}
u8 GetBattlerAtPosition(u8 position)
{
    u8 i;

    for (i = 0; i < gBattlersCount; ++i)
        if (gBattlerPositions[i] == position)
            break;
    return i;
}
u8 GetBattlerTurnOrderNum(u8 battlerId)
{
    s32 i;
    for (i = 0; i < gBattlersCount; i++)
    {
        if (gBattlerByTurnOrder[i] == battlerId)
            break;
    }
    return i;
}

static u8 AbilityBattleEffects(u8 caseID,u8 battler,u8 ability,u8 special,u16 moveArg){
    u8 side,i,effect=0,gLastUsedAbility=0;(void)special;(void)moveArg;(void)gLastUsedAbility;
    if(caseID!=ABILITYEFFECT_COUNT_OTHER_SIDE)abort();
    side = GetBattlerSide(battler);
    for (i = 0; i < gBattlersCount; i++)
    {
        if (GetBattlerSide(i) != side && gBattleMons[i].ability == ability)
        {
            gLastUsedAbility = ability;
            effect++;
        }
    }
    return effect;
}
#define GetMoveTarget Original_GetMoveTarget
u8 GetMoveTarget(u16 move, u8 setTarget)
{
    u8 targetBattler = 0;
    u8 moveTarget;
    u8 side;

    if (setTarget != NO_TARGET_OVERRIDE)
        moveTarget = setTarget - 1;
    else
        moveTarget = gBattleMoves[move].target;

    switch (moveTarget)
    {
    case MOVE_TARGET_SELECTED:
        side = GetBattlerSide(gBattlerAttacker) ^ BIT_SIDE;
        if (gSideTimers[side].followmeTimer && gBattleMons[gSideTimers[side].followmeTarget].hp)
            targetBattler = gSideTimers[side].followmeTarget;
        else
        {
            side = GetBattlerSide(gBattlerAttacker);
            do
            {
                targetBattler = Random() % gBattlersCount;
            } while (targetBattler == gBattlerAttacker || side == GetBattlerSide(targetBattler) || gAbsentBattlerFlags & gBitTable[targetBattler]);
            if (gBattleMoves[move].type == TYPE_ELECTRIC
                && AbilityBattleEffects(ABILITYEFFECT_COUNT_OTHER_SIDE, gBattlerAttacker, ABILITY_LIGHTNING_ROD, 0, 0)
                && gBattleMons[targetBattler].ability != ABILITY_LIGHTNING_ROD)
            {
                targetBattler ^= BIT_FLANK;
                RecordAbilityBattle(targetBattler, gBattleMons[targetBattler].ability);
                gSpecialStatuses[targetBattler].lightningRodRedirected = 1;
            }
        }
        break;
    case MOVE_TARGET_DEPENDS:
    case MOVE_TARGET_BOTH:
    case MOVE_TARGET_FOES_AND_ALLY:
    case MOVE_TARGET_OPPONENTS_FIELD:
        targetBattler = GetBattlerAtPosition((GetBattlerPosition(gBattlerAttacker) & BIT_SIDE) ^ BIT_SIDE);
        if (gAbsentBattlerFlags & gBitTable[targetBattler])
            targetBattler ^= BIT_FLANK;
        break;
    case MOVE_TARGET_RANDOM:
        side = GetBattlerSide(gBattlerAttacker) ^ BIT_SIDE;
        if (gSideTimers[side].followmeTimer && gBattleMons[gSideTimers[side].followmeTarget].hp)
            targetBattler = gSideTimers[side].followmeTarget;
        else if (gBattleTypeFlags & BATTLE_TYPE_DOUBLE && moveTarget & MOVE_TARGET_RANDOM)
        {
            if (GetBattlerSide(gBattlerAttacker) == B_SIDE_PLAYER)
            {
                if (Random() & 1)
                    targetBattler = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
                else
                    targetBattler = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
            }
            else
            {
                if (Random() & 1)
                    targetBattler = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
                else
                    targetBattler = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
            }
            if (gAbsentBattlerFlags & gBitTable[targetBattler])
                targetBattler ^= BIT_FLANK;
        }
        else
            targetBattler = GetBattlerAtPosition((GetBattlerPosition(gBattlerAttacker) & BIT_SIDE) ^ BIT_SIDE);
        break;
    case MOVE_TARGET_USER_OR_SELECTED:
    case MOVE_TARGET_USER:
        targetBattler = gBattlerAttacker;
        break;
    }

    *(gBattleStruct->moveTarget + gBattlerAttacker) = targetBattler;

    return targetBattler;
}

#undef GetMoveTarget
static u8 GetMoveTarget(u16 move,u8 target){target_calls++;target_seed_before=gRngValue;target_from_get=Original_GetMoveTarget(move,target);target_seed_after=gRngValue;return target_from_get;}
static const u16 sMovesForbiddenToCopy[] =
{
    MOVE_METRONOME,
    MOVE_STRUGGLE,
    MOVE_SKETCH,
    MOVE_MIMIC,
    MIMIC_FORBIDDEN_END,
    MOVE_COUNTER,
    MOVE_MIRROR_COAT,
    MOVE_PROTECT,
    MOVE_DETECT,
    MOVE_ENDURE,
    MOVE_DESTINY_BOND,
    MOVE_SLEEP_TALK,
    MOVE_THIEF,
    MOVE_FOLLOW_ME,
    MOVE_SNATCH,
    MOVE_HELPING_HAND,
    MOVE_COVET,
    MOVE_TRICK,
    MOVE_FOCUS_PUNCH,
    METRONOME_FORBIDDEN_END
};
static void Cmd_jumptocalledmove(void)
{
    if (gBattlescriptCurrInstr[1])
        gCurrentMove = gCalledMove;
    else
        gChosenMove = gCurrentMove = gCalledMove;

    gBattlescriptCurrInstr = gBattleScriptsForMoveEffects[gBattleMoves[gCurrentMove].effect];
}
static void Cmd_metronome(void)
{
    while (TRUE)
    {
        s32 i;

        gCurrentMove = (Random() & 0x1FF) + 1;
        if (gCurrentMove >= MOVES_COUNT)
            continue;

        for (i = 0; i < MAX_MON_MOVES; i++); // ?

        i = -1;
        while (TRUE)
        {
            i++;
            if (sMovesForbiddenToCopy[i] == gCurrentMove)
                break;
            if (sMovesForbiddenToCopy[i] == METRONOME_FORBIDDEN_END)
                break;
        }

        if (sMovesForbiddenToCopy[i] == METRONOME_FORBIDDEN_END)
        {
            gHitMarker &= ~HITMARKER_ATTACKSTRING_PRINTED;
            gBattlescriptCurrInstr = gBattleScriptsForMoveEffects[gBattleMoves[gCurrentMove].effect];
            gBattlerTarget = GetMoveTarget(gCurrentMove, NO_TARGET_OVERRIDE);
            return;
        }
    }
}
static void Cmd_trysetencore(void)
{
    s32 i;

    for (i = 0; i < MAX_MON_MOVES; i++)
    {
        if (gBattleMons[gBattlerTarget].moves[i] == gLastMoves[gBattlerTarget])
            break;
    }

    if (gLastMoves[gBattlerTarget] == MOVE_STRUGGLE
        || gLastMoves[gBattlerTarget] == MOVE_ENCORE
        || gLastMoves[gBattlerTarget] == MOVE_MIRROR_MOVE)
    {
        i = MAX_MON_MOVES;
    }

    if (gDisableStructs[gBattlerTarget].encoredMove == MOVE_NONE
        && i != MAX_MON_MOVES && gBattleMons[gBattlerTarget].pp[i] != 0)
    {
        gDisableStructs[gBattlerTarget].encoredMove = gBattleMons[gBattlerTarget].moves[i];
        gDisableStructs[gBattlerTarget].encoredMovePos = i;
        gDisableStructs[gBattlerTarget].encoreTimer = (Random() & 3) + 3;
        gDisableStructs[gBattlerTarget].encoreTimerStartValue = gDisableStructs[gBattlerTarget].encoreTimer;
        gBattlescriptCurrInstr += 5;
    }
    else
    {
        gBattlescriptCurrInstr = T1_READ_PTR(gBattlescriptCurrInstr + 1);
    }
}
static void HandleAction_UseMove(void)
{
    u8 side;
    u8 var = 4;

    gBattlerAttacker = gBattlerByTurnOrder[gCurrentTurnActionNumber];
    if (*(&gBattleStruct->absentBattlerFlags) & gBitTable[gBattlerAttacker])
    {
        gCurrentActionFuncId = B_ACTION_FINISHED;
        return;
    }
    gCritMultiplier = 1;
    gBattleScripting.dmgMultiplier = 1;
    gBattleStruct->atkCancellerTracker = 0;
    gMoveResultFlags = 0;
    gMultiHitCounter = 0;
    gBattleCommunication[MISS_TYPE] = 0;
    gCurrMovePos = gChosenMovePos = *(gBattleStruct->chosenMovePositions + gBattlerAttacker);
    // choose move
    if (gProtectStructs[gBattlerAttacker].noValidMoves)
    {
        gProtectStructs[gBattlerAttacker].noValidMoves = 0;
        gCurrentMove = gChosenMove = MOVE_STRUGGLE;
        gHitMarker |= HITMARKER_NO_PPDEDUCT;
        *(gBattleStruct->moveTarget + gBattlerAttacker) = GetMoveTarget(MOVE_STRUGGLE, NO_TARGET_OVERRIDE);
    }
    else if (gBattleMons[gBattlerAttacker].status2 & STATUS2_MULTIPLETURNS || gBattleMons[gBattlerAttacker].status2 & STATUS2_RECHARGE)
    {
        gCurrentMove = gChosenMove = gLockedMoves[gBattlerAttacker];
    }
    // encore forces you to use the same move
    else if (gDisableStructs[gBattlerAttacker].encoredMove != MOVE_NONE
          && gDisableStructs[gBattlerAttacker].encoredMove == gBattleMons[gBattlerAttacker].moves[gDisableStructs[gBattlerAttacker].encoredMovePos])
    {
        gCurrentMove = gChosenMove = gDisableStructs[gBattlerAttacker].encoredMove;
        gCurrMovePos = gChosenMovePos = gDisableStructs[gBattlerAttacker].encoredMovePos;
        *(gBattleStruct->moveTarget + gBattlerAttacker) = GetMoveTarget(gCurrentMove, NO_TARGET_OVERRIDE);
    }
    // check if the encored move wasn't overwritten
    else if (gDisableStructs[gBattlerAttacker].encoredMove != MOVE_NONE
          && gDisableStructs[gBattlerAttacker].encoredMove != gBattleMons[gBattlerAttacker].moves[gDisableStructs[gBattlerAttacker].encoredMovePos])
    {
        gCurrMovePos = gChosenMovePos = gDisableStructs[gBattlerAttacker].encoredMovePos;
        gCurrentMove = gChosenMove = gBattleMons[gBattlerAttacker].moves[gCurrMovePos];
        gDisableStructs[gBattlerAttacker].encoredMove = MOVE_NONE;
        gDisableStructs[gBattlerAttacker].encoredMovePos = 0;
        gDisableStructs[gBattlerAttacker].encoreTimer = 0;
        *(gBattleStruct->moveTarget + gBattlerAttacker) = GetMoveTarget(gCurrentMove, NO_TARGET_OVERRIDE);
    }
    else if (gBattleMons[gBattlerAttacker].moves[gCurrMovePos] != gChosenMoveByBattler[gBattlerAttacker])
    {
        gCurrentMove = gChosenMove = gBattleMons[gBattlerAttacker].moves[gCurrMovePos];
        *(gBattleStruct->moveTarget + gBattlerAttacker) = GetMoveTarget(gCurrentMove, NO_TARGET_OVERRIDE);
    }
    else
    {
        gCurrentMove = gChosenMove = gBattleMons[gBattlerAttacker].moves[gCurrMovePos];
    }
    if (GetBattlerSide(gBattlerAttacker) == B_SIDE_PLAYER)
        gBattleResults.lastUsedMovePlayer = gCurrentMove;
    else
        gBattleResults.lastUsedMoveOpponent = gCurrentMove;
    // choose target
    side = GetBattlerSide(gBattlerAttacker) ^ BIT_SIDE;
    if (gSideTimers[side].followmeTimer != 0
     && gBattleMoves[gCurrentMove].target == MOVE_TARGET_SELECTED
     && GetBattlerSide(gBattlerAttacker) != GetBattlerSide(gSideTimers[side].followmeTarget)
     && gBattleMons[gSideTimers[side].followmeTarget].hp != 0)
    {
        gBattlerTarget = gSideTimers[side].followmeTarget;
    }
    else if ((gBattleTypeFlags & BATTLE_TYPE_DOUBLE)
          && gSideTimers[side].followmeTimer == 0
          && (gBattleMoves[gCurrentMove].power != 0
             || gBattleMoves[gCurrentMove].target != MOVE_TARGET_USER)
          && gBattleMons[*(gBattleStruct->moveTarget + gBattlerAttacker)].ability != ABILITY_LIGHTNING_ROD
          && gBattleMoves[gCurrentMove].type == TYPE_ELECTRIC)
    {
        side = GetBattlerSide(gBattlerAttacker);
        for (gActiveBattler = 0; gActiveBattler < gBattlersCount; gActiveBattler++)
            if (side != GetBattlerSide(gActiveBattler)
             && *(gBattleStruct->moveTarget + gBattlerAttacker) != gActiveBattler
             && gBattleMons[gActiveBattler].ability == ABILITY_LIGHTNING_ROD
             && GetBattlerTurnOrderNum(gActiveBattler) < var)
                var = GetBattlerTurnOrderNum(gActiveBattler);
        if (var == 4)
        {
            if (gBattleMoves[gChosenMove].target & MOVE_TARGET_RANDOM)
            {
                if (GetBattlerSide(gBattlerAttacker) == B_SIDE_PLAYER)
                {
                    if (Random() & 1)
                        gBattlerTarget = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
                    else
                        gBattlerTarget = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
                }
                else
                {
                    if (Random() & 1)
                        gBattlerTarget = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
                    else
                        gBattlerTarget = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
                }
            }
            else
            {
                gBattlerTarget = *(gBattleStruct->moveTarget + gBattlerAttacker);
            }
            if (gAbsentBattlerFlags & gBitTable[gBattlerTarget])
            {
                if (GetBattlerSide(gBattlerAttacker) != GetBattlerSide(gBattlerTarget))
                {
                    gBattlerTarget = GetBattlerAtPosition(GetBattlerPosition(gBattlerTarget) ^ BIT_FLANK);
                }
                else
                {
                    gBattlerTarget = GetBattlerAtPosition(GetBattlerPosition(gBattlerAttacker) ^ BIT_SIDE);
                    if (gAbsentBattlerFlags & gBitTable[gBattlerTarget])
                        gBattlerTarget = GetBattlerAtPosition(GetBattlerPosition(gBattlerTarget) ^ BIT_FLANK);
                }
            }
        }
        else
        {
            gActiveBattler = gBattlerByTurnOrder[var];
            RecordAbilityBattle(gActiveBattler, gBattleMons[gActiveBattler].ability);
            gSpecialStatuses[gActiveBattler].lightningRodRedirected = 1;
            gBattlerTarget = gActiveBattler;
        }
    }
    else if (gBattleTypeFlags & BATTLE_TYPE_DOUBLE
          && gBattleMoves[gChosenMove].target & MOVE_TARGET_RANDOM)
    {
        if (GetBattlerSide(gBattlerAttacker) == B_SIDE_PLAYER)
        {
            if (Random() & 1)
                gBattlerTarget = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
            else
                gBattlerTarget = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
        }
        else
        {
            if (Random() & 1)
                gBattlerTarget = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            else
                gBattlerTarget = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
        }
        if (gAbsentBattlerFlags & gBitTable[gBattlerTarget]
         && GetBattlerSide(gBattlerAttacker) != GetBattlerSide(gBattlerTarget))
            gBattlerTarget = GetBattlerAtPosition(GetBattlerPosition(gBattlerTarget) ^ BIT_FLANK);
    }
    else
    {
        gBattlerTarget = *(gBattleStruct->moveTarget + gBattlerAttacker);
        if (gAbsentBattlerFlags & gBitTable[gBattlerTarget])
        {
            if (GetBattlerSide(gBattlerAttacker) != GetBattlerSide(gBattlerTarget))
            {
                gBattlerTarget = GetBattlerAtPosition(GetBattlerPosition(gBattlerTarget) ^ BIT_FLANK);
            }
            else
            {
                gBattlerTarget = GetBattlerAtPosition(GetBattlerPosition(gBattlerAttacker) ^ BIT_SIDE);
                if (gAbsentBattlerFlags & gBitTable[gBattlerTarget])
                    gBattlerTarget = GetBattlerAtPosition(GetBattlerPosition(gBattlerTarget) ^ BIT_FLANK);
            }
        }
    }
    gBattlescriptCurrInstr = gBattleScriptsForMoveEffects[gBattleMoves[gCurrentMove].effect];
    gCurrentActionFuncId = B_ACTION_EXEC_SCRIPT;
}

static void run_action(void){rng_before_action=gRngValue;random_count_before_action=random_count;target_calls_before_action=target_calls;HandleAction_UseMove();}
static void reset(u8 count,u8 actor,u32 seed){
 memset(gDisableStructs,0,sizeof(gDisableStructs));memset(gBattleMons,0,sizeof(gBattleMons));memset(gProtectStructs,0,sizeof(gProtectStructs));memset(gSpecialStatuses,0,sizeof(gSpecialStatuses));memset(&h_battle,0,sizeof(h_battle));memset(gSideTimers,0,sizeof(gSideTimers));memset(&gBattleResults,0,sizeof(gBattleResults));memset(gChosenMoveByBattler,0,sizeof(gChosenMoveByBattler));memset(gLockedMoves,0,sizeof(gLockedMoves));memset(gLastMoves,0,sizeof(gLastMoves));
 gBattlersCount=count;gBattleTypeFlags=count==4?BATTLE_TYPE_DOUBLE:0;gRngValue=seed;random_count=target_calls=ability_records=random_count_before_action=target_calls_before_action=0;rng_before_action=0;target_seed_before=target_seed_after=target_from_get=0;gHitMarker=0;gAbsentBattlerFlags=0;gCurrentActionFuncId=255;gCurrentMove=gChosenMove=MOVE_NONE;gCurrMovePos=gChosenMovePos=255;gCurrentTurnActionNumber=actor;
 for(unsigned i=0;i<4;i++){gBattlerByTurnOrder[i]=gBattlerPositions[i]=i;gBattleMons[i].hp=100;for(unsigned j=0;j<4;j++)gBattleMons[i].pp[j]=10;}
 for(unsigned i=0;i<256;i++){scripts[i][0]=i;gBattleScriptsForMoveEffects[i]=scripts[i];}
 gBattlescriptCurrInstr=selection_script;gBattleMons[actor].moves[0]=MOVE_GROWL;gBattleMons[actor].moves[1]=MOVE_RECOVER;gBattleMons[actor].moves[2]=MOVE_SPLASH;gBattleMons[actor].moves[3]=MOVE_TACKLE;
 gBattleStruct->chosenMovePositions[actor]=2;gChosenMoveByBattler[actor]=MOVE_SPLASH;gBattleStruct->moveTarget[actor]=actor;gLastMoves[actor]=MOVE_RECOVER;
}
static int encore(u8 actor){gBattlerAttacker=actor^1;gBattlerTarget=actor;gBattlescriptCurrInstr=selection_script;Cmd_trysetencore();return gBattlescriptCurrInstr==selection_script+5;}
static void row(const char*name,u8 actor,int applied,u32 start){
 printf("{\"case\":\"%s\",\"actor\":%u,\"applied\":%s,\"current_move\":%u,\"chosen_move\":%u,\"curr_slot\":%u,\"chosen_slot\":%u,\"selection_move\":%u,\"selection_slot\":%u,\"stored_target\":%u,\"final_target\":%u,\"get_target_calls\":%u,\"action_target_calls\":%u,\"get_target_result\":%u,\"get_target_seed_before\":%u,\"get_target_seed_after\":%u,\"encore_move\":%u,\"encore_slot\":%u,\"encore_timer\":%u,\"timer_start\":%u,\"hit_marker\":%u,\"action\":%u,\"rng_before\":%u,\"rng_after\":%u,\"rng_state_before_action\":%u,\"rng_calls_before_action\":%u,\"rng_values\":[",name,actor,applied?"true":"false",gCurrentMove,gChosenMove,gCurrMovePos,gChosenMovePos,gChosenMoveByBattler[actor],gBattleStruct->chosenMovePositions[actor],gBattleStruct->moveTarget[actor],gBattlerTarget,target_calls,target_calls-target_calls_before_action,target_from_get,target_seed_before,target_seed_after,gDisableStructs[actor].encoredMove,gDisableStructs[actor].encoredMovePos,gDisableStructs[actor].encoreTimer,gDisableStructs[actor].encoreTimerStartValue,gHitMarker,gCurrentActionFuncId,start,gRngValue,rng_before_action,random_count_before_action);
 for(unsigned i=0;i<random_count;i++){printf("%s%u",i?",":"",random_values[i]);}printf("],\"pp\":[%u,%u,%u,%u],\"turn_order\":[%u,%u,%u,%u],\"lightning_rod\":[%u,%u,%u,%u],\"ability_records\":%u}\n",gBattleMons[actor].pp[0],gBattleMons[actor].pp[1],gBattleMons[actor].pp[2],gBattleMons[actor].pp[3],gBattlerByTurnOrder[0],gBattlerByTurnOrder[1],gBattlerByTurnOrder[2],gBattlerByTurnOrder[3],gSpecialStatuses[0].lightningRodRedirected,gSpecialStatuses[1].lightningRodRedirected,gSpecialStatuses[2].lightningRodRedirected,gSpecialStatuses[3].lightningRodRedirected,ability_records);
}
int main(void){
 u32 seed=0x12345678;int applied;u8 a=1;
 reset(2,a,seed);run_action();row("single-ordinary",a,0,seed);
 reset(2,a,seed);applied=encore(a);run_action();row("single-same-turn-recover",a,applied,seed);
 reset(2,a,seed);gLastMoves[a]=MOVE_GROWL;applied=encore(a);run_action();row("single-same-turn-growl",a,applied,seed);
 reset(2,a,seed);gLastMoves[a]=MOVE_TACKLE;applied=encore(a);run_action();row("single-same-turn-selected",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=MOVE_GROWL;gLastMoves[a]=MOVE_GROWL;applied=encore(a);run_action();row("single-duplicate-first-slot",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=MOVE_GROWL;gBattleMons[a].pp[0]=0;gLastMoves[a]=MOVE_GROWL;applied=encore(a);run_action();row("single-duplicate-first-zero-pp",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gBattleMons[a].moves[1]=MOVE_TACKLE;run_action();row("single-encore-slot-overwritten",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gBattleMons[a].moves[1]=MOVE_TACKLE;gBattleMons[a].moves[3]=MOVE_RECOVER;run_action();row("single-encore-moved-to-other-slot",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[2]=MOVE_TACKLE;run_action();row("single-pending-slot-overwritten",a,0,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_SKULL_BASH;applied=encore(a);gBattleMons[a].status2=STATUS2_MULTIPLETURNS;gLockedMoves[a]=MOVE_SKULL_BASH;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_SKULL_BASH;gBattleStruct->moveTarget[a]=0;run_action();row("single-natural-charge-priority",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_HYPER_BEAM;applied=encore(a);gBattleMons[a].status2=STATUS2_RECHARGE;gLockedMoves[a]=MOVE_HYPER_BEAM;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_HYPER_BEAM;gBattleStruct->moveTarget[a]=0;run_action();row("single-natural-recharge-priority",a,applied,seed);
 reset(2,a,seed);for(unsigned j=0;j<4;j++)gBattleMons[a].pp[j]=0;applied=encore(a);gProtectStructs[a].noValidMoves=1;run_action();row("single-all-pp-zero-struggle",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gProtectStructs[a].noValidMoves=1;gBattleMons[a].status2=STATUS2_MULTIPLETURNS;gLockedMoves[a]=MOVE_SKULL_BASH;run_action();row("structural-no-valid-wins-all",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gDisableStructs[a].encoreTimer=0;run_action();row("structural-encore-id-not-timer-guard",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].pp[1]=1;applied=encore(a);gBattleMons[a].pp[1]=0;run_action();row("single-encore-pp-depleted-before-execution",a,applied,seed);
 for(unsigned n=0;n<3;n++){reset(2,a,seed);gLastMoves[a]=n==0?MOVE_STRUGGLE:n==1?MOVE_ENCORE:MOVE_MIRROR_MOVE;applied=encore(a);run_action();row(n==0?"encore-excludes-struggle":n==1?"encore-excludes-encore":"encore-excludes-mirror-move",a,applied,seed);}
 reset(2,a,seed);gDisableStructs[a].encoredMove=MOVE_GROWL;gDisableStructs[a].encoredMovePos=0;gDisableStructs[a].encoreTimer=2;applied=encore(a);run_action();row("encore-already-present-fails-without-rng",a,applied,seed);
 a=0;
 for(unsigned s=1;s<=4;s++){char name[80];reset(4,a,s);gLastMoves[a]=MOVE_TACKLE;applied=encore(a);run_action();snprintf(name,sizeof(name),"double-selected-seed%u",s);row(name,a,applied,s);}
 for(unsigned s=1;s<=4;s++){char name[80];reset(4,a,s);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_THRASH;applied=encore(a);run_action();snprintf(name,sizeof(name),"double-random-two-stage-seed%u",s);row(name,a,applied,s);}
 reset(4,a,1);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_THRASH;gSideTimers[1].followmeTimer=1;gSideTimers[1].followmeTarget=3;applied=encore(a);run_action();row("double-random-follow-me-late-reroll",a,applied,1);
 reset(4,a,1);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_THUNDERBOLT;gBattleMons[3].ability=ABILITY_LIGHTNING_ROD;applied=encore(a);run_action();row("double-selected-lightning-rod",a,applied,1);
 reset(4,a,seed);gLastMoves[a]=MOVE_TACKLE;gSideTimers[1].followmeTimer=1;gSideTimers[1].followmeTarget=3;applied=encore(a);run_action();row("double-selected-follow-me-no-target-rng",a,applied,seed);
 reset(4,a,seed);gLastMoves[a]=MOVE_GROWL;gAbsentBattlerFlags=gBattleStruct->absentBattlerFlags=2;applied=encore(a);run_action();row("double-both-left-absent",a,applied,seed);
 reset(4,a,seed);gLastMoves[a]=MOVE_TACKLE;gAbsentBattlerFlags=gBattleStruct->absentBattlerFlags=2;applied=encore(a);run_action();row("double-selected-left-absent",a,applied,seed);
 reset(2,1,700);a=1;gBattleMons[a].moves[1]=MOVE_METRONOME;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_METRONOME;run_action();Cmd_metronome();row("metronome-calls-hyper-beam-identity",a,0,700);
 // Intermediate state is supplied at the source-proven SetMoveEffect/MoveEnd
 // boundary, not a claim that this host oracle runs the full damage/script VM.
 gLastMoves[a]=gChosenMove;gBattleMons[a].status2|=STATUS2_RECHARGE;gDisableStructs[a].rechargeTimer=2;gLockedMoves[a]=gCurrentMove;applied=encore(a);run_action();row("source-derived-metronome-encore-vs-hyper-lock",a,applied,700);
 reset(2,1,122);a=1;gBattleMons[a].moves[1]=MOVE_METRONOME;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_METRONOME;run_action();Cmd_metronome();row("metronome-calls-skull-bash-identity",a,0,122);
 gLastMoves[a]=gChosenMove;gBattleMons[a].status2|=STATUS2_MULTIPLETURNS;gLockedMoves[a]=gCurrentMove;applied=encore(a);run_action();row("source-derived-metronome-encore-vs-skull-lock",a,applied,122);
 reset(2,1,seed);a=1;gCurrentMove=gChosenMove=MOVE_METRONOME;gCalledMove=MOVE_HYPER_BEAM;selection_script[1]=1;Cmd_jumptocalledmove();row("jump-called-true-keeps-chosen",a,0,seed);
 reset(2,1,seed);a=1;gCurrentMove=gChosenMove=MOVE_METRONOME;gCalledMove=MOVE_HYPER_BEAM;selection_script[1]=0;Cmd_jumptocalledmove();row("jump-called-false-rewrites-chosen",a,0,seed);
 return 0;
}
