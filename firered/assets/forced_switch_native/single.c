/* Same unchanged commands as the doubles fixture, with single/wild operands. */
#define FORCED_SWITCH_NO_MAIN
#include "oracle.c"

int main(void) {
    static const unsigned rosters[][3] = {
        {1, 0, 0}, {3, 0, 0}, {11, 4, 0}, {63, 52, 0}, {63, 0, 52}, {63, 0, 0}
    };
    static const unsigned levels[][2] = {{50, 50}, {80, 20}, {5, 100}, {49, 50}};
    puts("seed,target,alive,eggs,empty,attacker_level,target_level,trainer,active,success,chosen,rng_state,draws");
    for (unsigned trainer = 0; trainer < 2; ++trainer)
    for (unsigned target = 0; target < 2; ++target)
    for (unsigned active = 0; active < 6; ++active)
    for (unsigned roster = 0; roster < 6; ++roster)
    for (unsigned level = 0; level < 4; ++level)
    for (unsigned seed = 0; seed < 6; ++seed) {
        memset(&battleStruct, 6, sizeof battleStruct);
        for (unsigned i = 0; i < 6; ++i) {
            struct Pokemon mon = {
                .species = (rosters[roster][2] & (1u << i)) ? 0 : 1,
                .hp = (rosters[roster][0] & (1u << i)) ? 100 : 0,
                .egg = !!(rosters[roster][1] & (1u << i))
            };
            gPlayerParty[i] = gEnemyParty[i] = mon;
        }
        gBattlerPartyIndexes[target] = active;
        gBattleTypeFlags = trainer ? BATTLE_TYPE_TRAINER : 0;
        gBattlerTarget = target; gBattlerAttacker = target ^ 1;
        gBattleMons[gBattlerAttacker].level = levels[level][0];
        gBattleMons[target].level = levels[level][1];
        gRngValue = seed; rng_calls = 0; gBattlescriptCurrInstr = entry;
        Cmd_forcerandomswitch();
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n", seed, target,
            rosters[roster][0], rosters[roster][1], rosters[roster][2],
            levels[level][0], levels[level][1], trainer, active,
            gBattlescriptCurrInstr == BattleScript_SuccessForceOut,
            battleStruct.monToSwitchIntoId[target], gRngValue, rng_calls);
    }
}
