// The harness supplies native GetMonData views, not selection/admission rules.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
enum { PARTY_SIZE=6, BATTLE_TYPE_MULTI=0x40, B_SIDE_PLAYER=0, SPECIES_NONE=0, SPECIES_EGG=412 };
enum { MON_DATA_HP, MON_DATA_SPECIES, MON_DATA_SPECIES_OR_EGG, MON_DATA_IS_EGG, MON_DATA_LEVEL };
enum { PLAYER_HAS_TWO_USABLE_MONS=0, PLAYER_HAS_ONE_MON=1, PLAYER_HAS_ONE_USABLE_MON=2 };
struct Pokemon { u16 species,hp; u8 egg,bad,level,status; } gPlayerParty[6],gEnemyParty[6];
u32 gBattleTypeFlags=9;
u8 gBattlersCount=4,gPlayerPartyCount;
u16 gBattlerPartyIndexes[4],gSpecialVar_Result;
#define GET_BATTLER_SIDE2(b) ((b)&1)
static u32 GetMonData(const struct Pokemon *mon,u8 field,...) {
    switch(field) {
    case MON_DATA_HP: return mon->hp;
    case MON_DATA_SPECIES: return mon->bad?SPECIES_EGG:mon->species;
    case MON_DATA_SPECIES_OR_EGG: return mon->species&&(mon->bad||mon->egg)?SPECIES_EGG:mon->species;
    case MON_DATA_IS_EGG: return mon->egg;
    case MON_DATA_LEVEL: return mon->level;
    default: assert(0); return 0;
    }
}
#include "native.inc"
static void mix(u32 *hash,u32 value) { *hash=(*hash^value)*16777619u; }
static struct Pokemon input(unsigned kind,unsigned slot) {
    static const u8 levels[]={1,50,100,200,80,255};
    struct Pokemon mon={.species=1,.hp=100,.level=levels[slot]};
    switch(kind) {
    case 0: mon.species=SPECIES_NONE; break;
    case 1: break;
    case 2: mon.hp=0; break;
    case 3: mon.egg=1; break;
    case 4: mon.bad=1; break;
    case 5: mon.species=SPECIES_NONE; mon.bad=1; break;
    case 6: mon.species=SPECIES_EGG; break;
    case 7: mon.status=8; break;
    }
    return mon;
}
int main(void) {
    for (unsigned shard=0;shard<8;shard++) {
        u32 hash=2166136261u;
        for (unsigned code=shard*32768;code<(shard+1)*32768;code++) {
            unsigned digits=code;
            for (unsigned slot=0;slot<6;slot++) {
                gPlayerParty[slot]=input(digits&7,slot);
                gEnemyParty[5-slot]=gPlayerParty[slot];
                digits >>= 3;
            }
            for (unsigned i=0;i<4;i++) gBattlerPartyIndexes[i]=6;
            SetBattlePartyIds();
            mix(&hash,code);
            for (unsigned i=0;i<4;i++) mix(&hash,gBattlerPartyIndexes[i]);
            gSpecialVar_Result=0xffff;
            HasEnoughMonsForDoubleBattle();
            mix(&hash,gSpecialVar_Result);
            for (unsigned n=0;n<=6;n++) mix(&hash,GetSumOfPlayerPartyLevel(n));
            mix(&hash,GetPartyMaxLevel());
        }
        printf("%u,%u\n",shard,hash);
    }
    return 0;
}
