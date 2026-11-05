// Original functions are unmodified in original.inc; services are explicit here.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define NUM_STATS 6
#define INHERITED_IV_COUNT 3
#define DAYCARE_MON_COUNT 2
#define NELEMS(a) (sizeof(a) / sizeof((a)[0]))
#define FLAG_PENDING_DAYCARE_EGG 1
#define EGG_HATCH_LEVEL 5
#define USE_RANDOM_IVS 32
#define MAX_IV_MASK 31
#define OT_ID_PLAYER_ID 0
#define OT_ID_PRESET 1
#define OT_ID_RANDOM_NO_SHINY 2
#define SHINY_ODDS 8
#define GET_SHINY_VALUE(ot, pid) (((ot) >> 16) ^ ((ot) & 65535) ^ ((pid) >> 16) ^ ((pid) & 65535))
#define ITEM_POKE_BALL 4
#define LANGUAGE_JAPANESE 1
#define POKEMON_NAME_LENGTH 10
#define MAIL_NONE 255
enum { MON_DATA_HP_IV, MON_DATA_ATK_IV, MON_DATA_DEF_IV, MON_DATA_SPEED_IV,
 MON_DATA_SPATK_IV, MON_DATA_SPDEF_IV, MON_DATA_STATUS, MON_DATA_LEVEL,
 MON_DATA_HP, MON_DATA_MAX_HP, MON_DATA_ATK, MON_DATA_DEF, MON_DATA_SPEED,
 MON_DATA_SPATK, MON_DATA_SPDEF, MON_DATA_MAIL, MON_DATA_PERSONALITY,
 MON_DATA_OT_ID, MON_DATA_CHECKSUM, MON_DATA_NICKNAME, MON_DATA_LANGUAGE,
 MON_DATA_OT_NAME, MON_DATA_SPECIES, MON_DATA_EXP, MON_DATA_FRIENDSHIP,
 MON_DATA_MET_LOCATION, MON_DATA_MET_LEVEL, MON_DATA_MET_GAME,
 MON_DATA_POKEBALL, MON_DATA_OT_GENDER, MON_DATA_ABILITY_NUM, MON_DATA_IS_EGG,
 MON_DATA_SANITY_HAS_SPECIES, MON_DATA_SANITY_IS_BAD_EGG };
struct BoxPokemon { u32 fields[40]; };
struct Pokemon { struct BoxPokemon box; };
struct DaycareMon { struct BoxPokemon mon; u32 steps; };
struct DayCare { struct DaycareMon mons[2]; u16 offspringPersonality; u8 stepCounter; };
static struct { struct DayCare daycare; } sb1, *gSaveBlock1Ptr = &sb1;
static struct { u8 playerTrainerId[4], playerName[8], playerGender; } sb2, *gSaveBlock2Ptr = &sb2;
static struct { u8 growthRate, friendship, eggCycles, abilities[2]; } gSpeciesInfo[500];
static u32 gExperienceTables[1][101];
static const u8 gGameLanguage = 2, gGameVersion = 4, sJapaneseEggNickname[] = {255};
static struct Pokemon gPlayerParty[6];
static u8 gPlayerPartyCount, score, pendingFlag;
static u16 gSpecialVar_0x8004;
static u32 gRngValue, calls, cachedIvs[6];
#define ISO_RANDOMIZE1(x) (calls++, (x) * UINT32_C(1103515245) + UINT32_C(24691))
static u32 Random32(void) { abort(); } // Fixed personality/player OT never calls this.
static u32 GetBoxMonData(struct BoxPokemon *mon, int field) { return mon->fields[field]; }
static u32 GetMonData(struct Pokemon *mon, int field) { return GetBoxMonData(&mon->box, field); }
static void SetBoxMonData(struct BoxPokemon *mon, int field, const void *value) {
    if (field == MON_DATA_NICKNAME || field == MON_DATA_OT_NAME) return;
    size_t size = 1;
    if (field == MON_DATA_PERSONALITY || field == MON_DATA_OT_ID || field == MON_DATA_EXP || field == MON_DATA_STATUS) size = 4;
    if (field == MON_DATA_SPECIES || field == MON_DATA_CHECKSUM || field == MON_DATA_POKEBALL) size = 2;
    mon->fields[field] = 0;
    memcpy(&mon->fields[field], value, size);
}
static void SetMonData(struct Pokemon *mon, int field, const void *value) { SetBoxMonData(&mon->box, field, value); }
static void ZeroBoxMonData(struct BoxPokemon *mon) { memset(mon, 0, sizeof(*mon)); }
static void ZeroMonData(struct Pokemon *mon) { memset(mon, 0, sizeof(*mon)); }
static u16 CalculateBoxMonChecksum(struct BoxPokemon *mon) { (void)mon; return 0; }
static void EncryptBoxMon(struct BoxPokemon *mon) { (void)mon; }
static void GetSpeciesName(u8 *name, u16 species) { (void)species; name[0] = 255; }
static u8 GetCurrentRegionMapSectionId(void) { return 15; }
static void GiveBoxMonInitialMoveset(struct BoxPokemon *mon) { (void)mon; }
static void CalculateMonStats(struct Pokemon *mon) { memcpy(cachedIvs, mon->box.fields, sizeof(cachedIvs)); }
static void FlagSet(u16 flag) { if (flag != FLAG_PENDING_DAYCARE_EGG) abort(); pendingFlag = 1; }
static u8 GetDaycareCompatibilityScore(struct DayCare *daycare) { (void)daycare; return score; }
#include "original.inc"

int main(void) {
    const u8 scores[] = {0, 20, 50, 70};
    const u32 steps[] = {0, 253, 254, 255, UINT32_MAX};
    const u8 counters[] = {0, 253, 254, 255};
    const u32 boundarySeeds[] = {586113441, 240411041, 2664456609, 2318754209, 2733597089, 2387894689, 862675361, 516972961};
    const u8 boundaryScores[] = {20, 20, 50, 50, 70, 70, 70, 70};
    for (u32 sample = 0; sample < 24; sample++) for (u32 c = 0; c < 4; c++)
    for (u32 m = 0; m < 4; m++) for (u32 n = 0; n < 5; n++) {
        u32 seed = sample < 16 ? sample : boundarySeeds[sample - 16];
        score = sample < 16 ? scores[sample % 4] : boundaryScores[sample - 16];
        memset(&sb1, 0, sizeof(sb1)); memset(gPlayerParty, 0, sizeof(gPlayerParty));
        struct DayCare *d = &sb1.daycare;
        d->mons[0].mon.fields[MON_DATA_SANITY_HAS_SPECIES] = m != 1;
        d->mons[1].mon.fields[MON_DATA_SANITY_HAS_SPECIES] = m != 2;
        d->mons[0].steps = UINT32_MAX; d->mons[1].steps = steps[n];
        d->stepCounter = counters[c]; d->offspringPersonality = m == 3 ? 12345 : 0;
        gRngValue = seed; calls = 0; pendingFlag = 0; gSpecialVar_0x8004 = 999;
        gPlayerPartyCount = 5;
        for (u32 i = 0; i < 5; i++) {
            gPlayerParty[i].box.fields[MON_DATA_IS_EGG] = i != 0;
            gPlayerParty[i].box.fields[MON_DATA_SANITY_IS_BAD_EGG] = i == 1;
            gPlayerParty[i].box.fields[MON_DATA_FRIENDSHIP] = i == 2 || i == 4 ? 1 : 0;
        }
        bool8 ready = TryProduceOrHatchEgg(d);
        printf("S,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n", seed, score, m, steps[n], counters[c], d->offspringPersonality, d->stepCounter, d->mons[0].steps, d->mons[1].steps, gRngValue, calls, pendingFlag, ready, gSpecialVar_0x8004, gPlayerParty[2].box.fields[MON_DATA_FRIENDSHIP], gPlayerParty[4].box.fields[MON_DATA_FRIENDSHIP]);
        RemoveEggFromDayCare(d);
        if (d->offspringPersonality || d->stepCounter) abort();
    }
    for (u32 seed = 0; seed < 128; seed++) {
        struct DayCare d = {0}; struct Pokemon egg;
        d.offspringPersonality = seed & 1 ? 0xfffe : 1;
        for (u32 i = 0; i < 6; i++) { d.mons[0].mon.fields[i] = i + 1; d.mons[1].mon.fields[i] = i + 21; }
        gSpeciesInfo[19].eggCycles = 15;
        gRngValue = seed; calls = 0;
        SetInitialEggData(&egg, 19, &d);
        InheritIVs(&egg, &d);
        printf("E,%u,%u,%u,%u,%u", seed, d.offspringPersonality, egg.box.fields[MON_DATA_PERSONALITY], gRngValue, calls);
        for (u32 i = 0; i < 6; i++) printf(",%u", cachedIvs[i]);
        for (u32 i = 0; i < 6; i++) printf(",%u", egg.box.fields[i]);
        puts("");
    }
}
