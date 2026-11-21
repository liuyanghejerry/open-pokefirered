#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

typedef uint8_t u8;
typedef int32_t s32;

static uint32_t rng, calls;
static uint16_t Random(void)
{
    ++calls;
    rng = rng * 1103515245u + 24691u;
    return rng >> 16;
}

static const u8 command[16], jump[16], failed[16], *gBattlescriptCurrInstr;
static const uint32_t gBitTable[8] = {1, 2, 4, 8, 16, 32, 64, 128};
static u8 gBattlerTarget, gBattlerAttacker, gBattlersCount = 4;
static u8 gAbsentBattlerFlags, gBattleTypeFlags = 1, gMultiHitCounter, gBattleTextBuff1;
static uint16_t gDynamicBasePower;
static unsigned gCurrentMove;
static struct { u8 power; } gBattleMoves[1] = {{150}};
static struct { uint16_t hp, maxHP, species; } gBattleMons[4];

#define BATTLE_TYPE_DOUBLE 1
#define T1_READ_PTR(address) ((address) == command + 5 ? failed : jump)
#define PREPARE_BYTE_NUMBER_BUFFER(dest, digits, value) (dest) = (value);
#define PREPARE_MON_NICK_WITH_PREFIX_BUFFER(dest, actor, index) (dest) = (index);

enum { MON_DATA_HP, MON_DATA_SPECIES_OR_EGG, MON_DATA_STATUS, MON_DATA_SPECIES, MON_DATA_LEVEL };
enum { B_SIDE_PLAYER, PARTY_SIZE = 6, SPECIES_EGG = 255 };
struct Pokemon { unsigned fields[5]; };
static struct Pokemon gPlayerParty[PARTY_SIZE], gEnemyParty[PARTY_SIZE];
static struct { unsigned helpingHand; } gProtectStructs[4];
static u8 gBattleCommunication[1];
static s32 gBattleMoveDamage;

static unsigned GetMonData(struct Pokemon *mon, unsigned field) { return mon->fields[field]; }
static unsigned GetBattlerSide(unsigned id) { return id & 1; }

#include "species.inc"
#include "commands.inc"

static uint64_t digest;
static const uint64_t fnv_start = UINT64_C(0xcbf29ce484222325);

static void add_bytes(uint32_t value, unsigned count)
{
    for (unsigned i = 0; i < count; ++i) {
        digest ^= value & 255;
        digest *= UINT64_C(0x100000001b3);
        value >>= 8;
    }
}

static uint64_t power_and_count(void)
{
    digest = fnv_start;
    for (unsigned seed = 0; seed < 65536; ++seed) {
        rng = seed;
        calls = 0;
        gBattlescriptCurrInstr = command;
        Cmd_magnitudedamagecalculation();
        Cmd_setmultihitcounter();
        add_bytes(gDynamicBasePower, 2);
        add_bytes(gBattleTextBuff1, 1);
        add_bytes(gMultiHitCounter, 1);
        add_bytes(rng, 4);
        add_bytes(calls, 1);
    }
    return digest;
}

static uint64_t target_order(void)
{
    digest = fnv_start;
    for (gBattlerAttacker = 0; gBattlerAttacker < 4; ++gBattlerAttacker) {
        for (gAbsentBattlerFlags = 0; gAbsentBattlerFlags < 16; ++gAbsentBattlerFlags) {
            gBattlescriptCurrInstr = command;
            Cmd_selectfirstvalidtarget();
            while (gBattlerTarget < 4) {
                add_bytes(gBattlerTarget, 1);
                gBattlescriptCurrInstr = command;
                Cmd_jumpifnexttargetvalid();
            }
            add_bytes(255, 1);
        }
    }
    return digest;
}

static uint64_t hp_scaled_power(void)
{
    digest = fnv_start;
    gBattlerAttacker = 0;
    gBattleMoves[0].power = 150;
    for (unsigned max = 1; max <= 511; ++max) {
        for (unsigned hp = 0; hp <= max; ++hp) {
            gDynamicBasePower = 0;
            gBattleMons[0].hp = hp;
            gBattleMons[0].maxHP = max;
            gBattlescriptCurrInstr = command;
            Cmd_scaledamagebyhealthratio();
            add_bytes(gDynamicBasePower, 2);
        }
    }
    return digest;
}

static void populate_party(unsigned side, unsigned eligible_mask)
{
    struct Pokemon *party = side ? gEnemyParty : gPlayerParty;
    for (unsigned slot = 0; slot < PARTY_SIZE; ++slot) {
        unsigned species = side ? PARTY_SIZE - slot : slot + 1;
        unsigned eligible = eligible_mask & (1u << slot);
        unsigned *fields = party[slot].fields;
        fields[MON_DATA_HP] = eligible || slot % 3 != 0;
        fields[MON_DATA_SPECIES_OR_EGG] = eligible || slot % 3 != 1 ? species : SPECIES_EGG;
        fields[MON_DATA_STATUS] = !eligible && slot % 3 == 2 ? 16 : 0;
        fields[MON_DATA_SPECIES] = species;
        fields[MON_DATA_LEVEL] = 10 + slot * 17;
    }
}

static void run_party_attack(unsigned defender)
{
    gBattleMons[gBattlerTarget].species = defender;
    gBattleMons[gBattlerTarget].hp = 1;
    gBattleCommunication[0] = 0;
    for (;;) {
        gBattlescriptCurrInstr = command;
        Cmd_trydobeatup();
        if (gBattlescriptCurrInstr != command + 9)
            break;
        add_bytes(gBattleTextBuff1, 1);
        add_bytes(gBattleMoveDamage, 4);
    }
    add_bytes(gBattlescriptCurrInstr == failed ? 254 : 255, 1);
}

static uint64_t party_damage(void)
{
    digest = fnv_start;
    gBattleMoves[0].power = 10;
    for (unsigned side = 0; side < 2; ++side) {
        gBattlerAttacker = side;
        gBattlerTarget = side ^ 1;
        for (unsigned mask = 0; mask < 64; ++mask) {
            populate_party(side, mask);
            for (unsigned helping = 0; helping < 2; ++helping) {
                gProtectStructs[side].helpingHand = helping;
                for (unsigned defender = 1; defender <= PARTY_SIZE; ++defender)
                    run_party_attack(defender);
            }
        }
    }
    return digest;
}

int main(void)
{
    printf("{\"seed_cases\":65536,\"power_count_rng\":\"%016" PRIx64 "\",", power_and_count());
    printf("\"occupancy_cases\":64,\"bank_order\":\"%016" PRIx64 "\",", target_order());
    printf("\"hp_cases\":131327,\"hp_scaled\":\"%016" PRIx64 "\",", hp_scaled_power());
    printf("\"beat_up_cases\":1536,\"party_damage\":\"%016" PRIx64 "\"}\n", party_damage());
}
