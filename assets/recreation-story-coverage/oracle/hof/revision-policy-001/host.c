/* Controlled original-C entry leaves; no game save or port code is used. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef u8 bool8;
typedef u32 bool32;
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
enum { GAME_STAT_ENTERED_HOF, GAME_STAT_FIRST_HOF_PLAY_TIME,
       GAME_STAT_RECEIVED_RIBBONS, GAME_STAT_SAVED_GAME };
enum { FLAG_SYS_GAME_CLEAR, FLAG_SYS_RIBBON_GET,
       FLAG_ENABLE_SHIP_BIRTH_ISLAND, FLAG_RECEIVED_AURORA_TICKET,
       FLAG_ENABLE_SHIP_NAVEL_ROCK, FLAG_RECEIVED_MYSTIC_TICKET };
enum { MON_DATA_SANITY_HAS_SPECIES, MON_DATA_SANITY_IS_EGG,
       MON_DATA_CHAMPION_RIBBON };
enum { ITEM_AURORA_TICKET, ITEM_MYSTIC_TICKET,
       HEAL_LOCATION_PALLET_TOWN = 9 };
struct Pokemon { u8 species, egg, ribbon, hp; };
struct SaveBlock2 { u16 playTimeHours; u8 playTimeMinutes, playTimeSeconds, playTimeVBlanks; };
static struct Pokemon gPlayerParty[6];
static struct SaveBlock2 saveBlock, *gSaveBlock2Ptr = &saveBlock;
static bool32 gHasHallOfFameRecords;
static u32 stats[4];
static u8 flags[8], items[2];
static int healCalls, continueWarp, mainId;
static void HealPlayerParty(void) {
    healCalls++;
    for (int i = 0; i < 6; i++) gPlayerParty[i].hp = 100;
}
static bool8 FlagGet(int id) { return flags[id]; }
static void FlagSet(int id) { flags[id] = 1; }
static u32 GetGameStat(int id) { return stats[id]; }
static void SetGameStat(int id, u32 value) { stats[id] = value; }
static void IncrementGameStat(int id) { if (stats[id] < 999999) stats[id]++; }
static void SetContinueGameWarpStatus(void) { continueWarp = 1; }
static void SetContinueGameWarpToHealLocation(int id) { assert(id == 9); continueWarp = 2; }
static u32 GetMonData(struct Pokemon *mon, int field) {
    return field == MON_DATA_SANITY_HAS_SPECIES ? mon->species
         : field == MON_DATA_SANITY_IS_EGG ? mon->egg : mon->ribbon;
}
static void SetMonData(struct Pokemon *mon, int field, void *value) {
    assert(field == MON_DATA_CHAMPION_RIBBON);
    mon->ribbon = *(bool8 *)value;
}
static bool8 CheckBagHasItem(int item, int count) { return items[item] >= count; }
static void AddBagItem(int item, int count) { items[item] += count; }
static void CB2_DoHallOfFameScreen(void) { mainId = 1; }
static void SetMainCallback2(void (*callback)(void)) { callback(); }

/* Complete original function, including its untouched revision conditional. */
#include "EnterHallOfFame.c"

int main(void) {
    puts("case,species_mask,egg_mask,ribbon_before,clear_before,first_before,aurora_before,has_records,ribbon_after,ribbon_stat,flag_bits,aurora,mystic,healed,continuewarp,callback,first_after");
    int id = 0;
    for (int pattern = 0; pattern < 9; pattern++)
    for (int old = 0; old < 2; old++)
    for (int stamp = 0; stamp < 2; stamp++)
    for (int bag = 0; bag < 2; bag++) {
        memset(stats, 0, sizeof stats);
        memset(flags, 0, sizeof flags);
        memset(items, 0, sizeof items);
        memset(gPlayerParty, 0, sizeof gPlayerParty);
        healCalls = continueWarp = mainId = 0;
        gHasHallOfFameRecords = FALSE;
        int species = pattern == 8 ? 0x2d : pattern == 0 ? 0 : 63;
        int eggs = pattern == 8 ? 0x24 : pattern == 1 ? 63 : 0;
        int ribbons = pattern == 8 ? 9 : pattern == 2 ? 63 : 0;
        if (pattern >= 3 && pattern < 8) {
            species = 1 << (pattern - 3);
            eggs = pattern & 1 ? ribbons : 0;
            ribbons = 0;
        }
        for (int i = 0; i < 6; i++) {
            gPlayerParty[i] = (struct Pokemon) {
                (species >> i) & 1, (eggs >> i) & 1, (ribbons >> i) & 1, 0
            };
        }
        flags[FLAG_SYS_GAME_CLEAR] = old;
        stats[GAME_STAT_FIRST_HOF_PLAY_TIME] = stamp ? 123 : 0;
        items[ITEM_AURORA_TICKET] = bag;
        saveBlock = (struct SaveBlock2) {12, 34, 56, 59};
        assert(EnterHallOfFame() == FALSE);
        int after = 0, bits = 0;
        for (int i = 0; i < 6; i++) after |= gPlayerParty[i].ribbon << i;
        for (int i = 0; i < 8; i++) bits |= flags[i] << i;
        printf("%d,%d,%d,%d,%d,%d,%d,%u,%d,%u,%d,%d,%d,%d,%d,%d,%u\n",
            id++, species, eggs, ribbons, old, stamp ? 123 : 0, bag,
            gHasHallOfFameRecords, after, stats[2], bits,
            items[0], items[1], healCalls, continueWarp, mainId, stats[1]);
    }
    assert(id == 72);
    return 0;
}
