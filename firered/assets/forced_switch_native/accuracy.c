/* Reuse the frozen original accuracy commands and their host leaves.
 * The host's PRESENT table slot carries Roar's Normal/zero-power/100-accuracy
 * operands. This checks arithmetic, not soundproof, script entry or animation. */
#define main previous_accuracy_fixture_main
#include "../recreation-battle-pp/present-double-accuracy-native/present-accuracy.original.c"
#undef main

static void status_setup(u8 actor, u8 ability, u8 veil, u16 item, int acc, int eva, u32 seed) {
    setup(actor, actor ^ 1, ability, veil, item, acc, eva, seed);
    gBattleMoves[MOVE_PRESENT].accuracy = 100;
    gBattleMoves[MOVE_PRESENT].power = 0;
    gBattleMoves[MOVE_PRESENT].effect = EFFECT_ROAR;
}

int main(void) {
    u32 seeds[101] = {0}; u8 found[101] = {0}; unsigned remaining = 100;
    for (u32 seed = 0; remaining; ++seed) {
        assert(seed < 100000); gRngValue = seed;
        unsigned roll = Random() % 100 + 1;
        if (!found[roll]) { found[roll] = 1; seeds[roll] = seed; --remaining; }
    }
    const u8 abilities[] = {ABILITY_NONE, ABILITY_COMPOUND_EYES, ABILITY_HUSTLE};
    const u16 items[] = {0, 179, 221};
    const int stages[] = {-6, -3, 0, 3, 6};
    puts("actor,target,ability,veil,item,accuracy,evasion,seed,miss,rng_state,draws");
    for (u8 actor = 0; actor < 4; ++actor)
    for (unsigned ai = 0; ai < 3; ++ai)
    for (u8 veil = 0; veil < 2; ++veil)
    for (unsigned item = 0; item < 3; ++item)
    for (unsigned acc = 0; acc < 5; ++acc)
    for (int eva = 0; eva < 2; ++eva) {
        unsigned cutoff = 0;
        for (unsigned roll = 1; roll <= 100; ++roll) {
            status_setup(actor, abilities[ai], veil, items[item], stages[acc], eva, seeds[roll]);
            Cmd_accuracycheck(); assert(rng_calls == 1);
            if (gBattlescriptCurrInstr != fail_script) { assert(cutoff == roll - 1); cutoff = roll; }
        }
        unsigned boundary[2] = {cutoff, cutoff + 1};
        for (unsigned i = 0; i < 2; ++i) {
            unsigned roll = boundary[i]; if (!roll || roll > 100) continue;
            status_setup(actor, abilities[ai], veil, items[item], stages[acc], eva, seeds[roll]);
            Cmd_accuracycheck();
            printf("%u,%u,%u,%u,%u,%d,%d,%u,%u,%u,%u\n", actor, actor ^ 1,
                abilities[ai], veil, items[item], stages[acc], eva, seeds[roll],
                gBattlescriptCurrInstr == fail_script, gRngValue, rng_calls);
        }
    }
}
