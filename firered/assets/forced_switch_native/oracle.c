/* Host projection for the unchanged original forced-switch commands.
 * Party reads and controller bookkeeping are leaves; no animation/ROM is run. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#include "constants.h"

static u32 gRngValue, gBattleTypeFlags;
static unsigned rng_calls;
#define Random OriginalRandom
#include "random.inc"
#undef Random
static u16 Random(void) { ++rng_calls; return OriginalRandom(); }

struct Pokemon { u16 species, hp; u8 egg; };
static struct Pokemon gPlayerParty[6], gEnemyParty[6];
static struct { u8 level; } gBattleMons[4];
static struct { u8 battlerPartyIndexes[4], monToSwitchIntoId[4]; } battleStruct;
#define gBattleStruct (&battleStruct)
static u8 gBattlerAttacker, gBattlerTarget, gBattlerPartyIndexes[4];
static u8 entry[5], failure[1], BattleScript_SuccessForceOut[1];
static const u8 *gBattlescriptCurrInstr;
#define T1_READ_PTR(p) (failure)
static u32 GetMonData(const struct Pokemon *mon, unsigned field) {
    switch (field) {
    case MON_DATA_SPECIES: return mon->species;
    case MON_DATA_IS_EGG: return mon->egg;
    case MON_DATA_HP: return mon->hp;
    default: assert(0); return 0;
    }
}
static u8 GetBattlerSide(u8 battler) { return battler & 1; }
static u8 GetBattlerMultiplayerId(u8 battler) { assert(0); return battler; }
static u8 GetLinkTrainerFlankId(u8 battler) { assert(0); return battler; }
static bool8 IsMultiBattle(void) { return FALSE; }
static void UpdatePartyOwnerOnSwitch_NonMulti(u8 battler) { (void)battler; }
static void SwitchPartyOrderLinkMulti(u8 battler, u8 slot, u8 mode) {
    (void)battler; (void)slot; (void)mode;
}
#include "commands.inc"

#ifndef FORCED_SWITCH_NO_MAIN
int main(void) {
    /* HP, egg and absent-species masks. Active IDs stay 0/1 on both sides. */
    static const unsigned rosters[][3] = {
        {3, 0, 0}, {7, 0, 0}, {11, 4, 0}, {63, 52, 0}, {63, 0, 52}, {63, 0, 0}
    };
    static const unsigned levels[][2] = {{50, 50}, {80, 20}, {5, 100}, {49, 50}};
    puts("seed,target,alive,eggs,empty,attacker_level,target_level,success,chosen,rng_state,draws");
    for (unsigned target = 0; target < 4; ++target)
    for (unsigned roster = 0; roster < sizeof rosters / sizeof *rosters; ++roster)
    for (unsigned level = 0; level < sizeof levels / sizeof *levels; ++level)
    for (unsigned seed = 0; seed < 12; ++seed) {
        memset(&battleStruct, 6, sizeof battleStruct);
        for (unsigned i = 0; i < 6; ++i) {
            struct Pokemon mon = {
                .species = (rosters[roster][2] & (1u << i)) ? 0 : 1,
                .hp = (rosters[roster][0] & (1u << i)) ? 100 : 0,
                .egg = !!(rosters[roster][1] & (1u << i))
            };
            gPlayerParty[i] = gEnemyParty[i] = mon;
        }
        for (unsigned i = 0; i < 4; ++i) gBattlerPartyIndexes[i] = i / 2;
        gBattleTypeFlags = BATTLE_TYPE_TRAINER | BATTLE_TYPE_DOUBLE;
        gBattlerTarget = target; gBattlerAttacker = target ^ 1;
        gBattleMons[gBattlerAttacker].level = levels[level][0];
        gBattleMons[target].level = levels[level][1];
        gRngValue = seed; rng_calls = 0; gBattlescriptCurrInstr = entry;
        Cmd_forcerandomswitch();
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n", seed, target,
            rosters[roster][0], rosters[roster][1], rosters[roster][2],
            levels[level][0], levels[level][1],
            gBattlescriptCurrInstr == BattleScript_SuccessForceOut,
            battleStruct.monToSwitchIntoId[target], gRngValue, rng_calls);
    }
}
#endif
