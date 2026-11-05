#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef u8 bool8;
#define FALSE 0
#define TRUE 1
#include "constants.h"
#define BATTLE_OPPOSITE(b) ((b) ^ 1)
struct { u16 item, speed; u8 ability; } gBattleMons[2];
struct { u8 runTries; } state, *gBattleStruct = &state;
struct { u8 fleeType; } gProtectStructs[2];
struct { u8 holdEffect; } gEnigmaBerries[2];
u8 gPotentialItemEffectBattler, gLastUsedAbility, gCurrentTurnActionNumber, gBattlersCount = 2, gBattleOutcome;
u16 gLastUsedItem;
u32 gBattleTypeFlags;
static u16 roll, calls;
static u8 GetBattlerSide(u8 b) { return b & 1; }
static u8 ItemId_GetHoldEffect(u16 item) { return item == ITEM_SMOKE_BALL ? HOLD_EFFECT_CAN_ALWAYS_RUN : 0; }
static u16 Random(void) { ++calls; return roll; }
#include "command.inc"
int main(void) {
    const u16 speeds[][2] = {{1,200},{9,19},{40,40},{200,1},{65535,65535}};
    const u8 tries[] = {0,1,7,8,9,255};
    const u16 rolls[] = {0,59,60,127,128,254,65535};
    for (u8 profile=0;profile<5;++profile) for (u8 s=0;s<5;++s)
    for (u8 t=0;t<6;++t) for (u8 r=0;r<7;++r) {
        gBattleMons[0].item = (profile==1 || profile==4) ? ITEM_SMOKE_BALL : 0;
        gBattleMons[0].ability = (profile==2 || profile==4) ? ABILITY_RUN_AWAY : 0;
        gBattleMons[0].speed = speeds[s][0]; gBattleMons[1].speed = speeds[s][1];
        gBattleTypeFlags = profile==3 ? BATTLE_TYPE_GHOST : 0;
        state.runTries = tries[t]; roll = rolls[r]; calls = 0;
        gProtectStructs[0].fleeType = 0;
        gCurrentTurnActionNumber = 0; gBattleOutcome = 0;
        const u8 success = TryRunFromBattle(0);
        if (success && (gCurrentTurnActionNumber!=2 || gBattleOutcome!=B_OUTCOME_RAN)) return 1;
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u\n",profile,speeds[s][0],speeds[s][1],tries[t],roll,success,state.runTries,calls,gProtectStructs[0].fleeType);
    }
    return 0;
}
