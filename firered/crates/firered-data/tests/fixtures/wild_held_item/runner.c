#include <stdint.h>
#include <stdio.h>
typedef uint16_t u16;
typedef uint32_t u32;
#include "constants.h"
static u32 gBattleTypeFlags;
static struct { u16 species, item; } gEnemyParty[1];
static struct { u16 itemCommon, itemRare; } gSpeciesInfo[1];
static u16 draw, calls;
static u16 Random(void) { ++calls; return draw; }
static u16 GetMonData(const void *mon, int field, void *unused) {
    (void)mon; (void)unused;
    return field == MON_DATA_SPECIES ? gEnemyParty[0].species : gEnemyParty[0].item;
}
static void SetMonData(void *mon, int field, const u16 *item) {
    (void)mon; (void)field; gEnemyParty[0].item = *item;
}
#include "original.inc"
int main(void) {
    const u32 flags[] = {0, BATTLE_TYPE_TRAINER, BATTLE_TYPE_LEGENDARY,
        BATTLE_TYPE_POKEDUDE, BATTLE_TYPE_LINK, BATTLE_TYPE_OLD_MAN_TUTORIAL,
        BATTLE_TYPE_SAFARI, BATTLE_TYPE_ROAMER, BATTLE_TYPE_GHOST,
        BATTLE_TYPE_GHOST | BATTLE_TYPE_GHOST_UNVEILED, BATTLE_TYPE_LEGENDARY_FRLG};
    const u16 pairs[][2] = {{0,0},{1,1},{1,2},{0,2},{1,0}};
    const u16 draws[] = {0,44,45,94,95,99,100,144,145,194,195,199,65535};
    puts("flags,common,rare,initial,draw,result,calls");
    for (unsigned f=0;f<sizeof flags/sizeof *flags;f++)
    for (unsigned p=0;p<sizeof pairs/sizeof *pairs;p++)
    for (u16 initial=0;initial<=9;initial+=9)
    for (unsigned r=0;r<sizeof draws/sizeof *draws;r++) {
        gBattleTypeFlags=flags[f];gEnemyParty[0].species=0;gEnemyParty[0].item=initial;
        gSpeciesInfo[0].itemCommon=pairs[p][0];gSpeciesInfo[0].itemRare=pairs[p][1];
        calls=0;draw=draws[r];
        /* Exact non-link caller gate in CB2_InitBattleInternal. */
        if (!(gBattleTypeFlags & BATTLE_TYPE_LINK)) SetWildMonHeldItem();
        printf("%u,%u,%u,%u,%u,%u,%u\n",flags[f],pairs[p][0],pairs[p][1],
               initial,draw,gEnemyParty[0].item,calls);
    }
}
