#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
const u32 gBitTable[2]={1,2};
#include "constants.h"
#define IS_BATTLER_OF_TYPE(id,t) (gBattleMons[id].type1==(t)||gBattleMons[id].type2==(t))
#define SET_BATTLER_TYPE(id,t) do {gBattleMons[id].type1=(t);gBattleMons[id].type2=(t);} while(0)
#define PREPARE_TYPE_BUFFER(buffer,t) do {buffer[0]=(t);} while(0)
struct Mon {u16 hp,maxHP;u8 ability,type1,type2;u32 status2;} gBattleMons[2];
struct {u8 confusionSelfDmg;} gProtectStructs[2];
struct {s32 physicalDmg,specialDmg;} gSpecialStatuses[2];
struct {u8 power;u32 flags;} gBattleMoves[512];
u8 gBattlerAttacker,gBattlerTarget,gLastUsedAbility,gBattleTextBuff1[8],gBattleCommunication[8];
u32 gMoveResultFlags,gHitMarker,rng,draws;
s32 gBattleMoveDamage;
const u8 startScript[1]={0}, BattleScript_ColorChangeActivates[1]={1}, BattleScript_RoughSkinActivates[1]={2},
    BattleScript_ApplySecondaryEffect[1]={3}, BattleScript_CuteCharmActivates[1]={4};
const u8 *gBattlescriptCurrInstr;
static void BattleScriptPushCursor(void) {}
static u8 GetGenderFromSpeciesAndPersonality(u16 species,u32 pid) {(void)species;return pid;}
static u16 Random(void) {draws++;rng=rng*0x41c64e6dU+0x6073;return rng>>16;}
static u8 contact(u16 move,u8 moveType,u32 pidAtk,u32 pidDef) {
    u8 effect=0,battler=gBattlerTarget;
    u16 speciesAtk=1,speciesDef=2;
    gLastUsedAbility=gBattleMons[battler].ability;
    switch (ABILITYEFFECT_ON_DAMAGE) {
#include "cases.inc"
    }
    return effect;
}
int main(void) {
    const u8 abilities[]={ABILITY_COLOR_CHANGE,ABILITY_ROUGH_SKIN,ABILITY_EFFECT_SPORE,
        ABILITY_POISON_POINT,ABILITY_STATIC,ABILITY_FLAME_BODY,ABILITY_CUTE_CHARM};
    for(u8 kind=0;kind<7;kind++) for(u8 actor=0;actor<2;actor++)
    for(u8 profile=0;profile<24;profile++) for(u32 seed=0;seed<16;seed++) {
        memset(gBattleMons,0,sizeof(gBattleMons));memset(gProtectStructs,0,sizeof(gProtectStructs));
        memset(gSpecialStatuses,0,sizeof(gSpecialStatuses));memset(gBattleMoves,0,sizeof(gBattleMoves));
        memset(gBattleCommunication,0,sizeof(gBattleCommunication));
        gBattlerAttacker=actor;gBattlerTarget=actor^1;u8 target=actor^1;
        gBattleMons[actor].hp=100;gBattleMons[actor].maxHP=500;
        gBattleMons[target].hp=100;gBattleMons[target].ability=abilities[kind];
        gSpecialStatuses[target].physicalDmg=20;
        u16 move=MOVE_POUND;u32 male=MON_MALE,female=MON_FEMALE;
        gBattleMoves[move].power=40;gBattleMoves[move].flags=FLAG_MAKES_CONTACT;
        gMoveResultFlags=0;gHitMarker=0;gBattleMoveDamage=47;
        switch(profile) {
        case 1:gMoveResultFlags=MOVE_RESULT_MISSED;break;
        case 2:gMoveResultFlags=MOVE_RESULT_FAILED;break;
        case 3:gMoveResultFlags=MOVE_RESULT_DOESNT_AFFECT_FOE;break;
        case 4:gBattleMons[actor].hp=0;break;
        case 5:gProtectStructs[actor].confusionSelfDmg=1;break;
        case 6:gSpecialStatuses[target].physicalDmg=0;break;
        case 7:gBattleMoves[move].flags=0;break;
        case 8:gBattleMons[target].hp=0;break;
        case 9:gBattleMons[target].status2=STATUS2_SUBSTITUTE;break;
        case 10:gBattleMons[target].type2=TYPE_FIGHTING;break;
        case 11:move=MOVE_STRUGGLE;gBattleMoves[move].power=50;gBattleMoves[move].flags=FLAG_MAKES_CONTACT;break;
        case 12:gBattleMoves[move].power=0;break;
        case 13:gBattleMons[actor].ability=ABILITY_OBLIVIOUS;break;
        case 14:gBattleMons[actor].status2=STATUS2_INFATUATED_WITH(target);break;
        case 15:female=MON_MALE;break;
        case 16:male=MON_GENDERLESS;break;
        case 17:female=MON_GENDERLESS;break;
        case 18:gSpecialStatuses[target].physicalDmg=0;gSpecialStatuses[target].specialDmg=1;break;
        case 19:gSpecialStatuses[target].physicalDmg=-1;break;
        case 20:gBattleMons[actor].maxHP=1;break;
        case 21:gBattleMons[actor].maxHP=15;break;
        case 22:gBattleMons[actor].maxHP=16;break;
        case 23:gBattleMons[actor].maxHP=65535;break;
        }
        rng=seed;draws=0;gBattlescriptCurrInstr=startScript;
        u8 effect=contact(move,TYPE_FIGHTING,male,female),script=*gBattlescriptCurrInstr;
        printf("%u,%u,%u,%u,%u,%u,%u,%d,%u,%u,%u,%u,%u,%u,%u\n",kind,actor,profile,seed,effect,
            gBattleCommunication[MOVE_EFFECT_BYTE],gHitMarker,gBattleMoveDamage,
            gBattleMons[target].type1,gBattleMons[target].type2,gBattleMons[actor].status2,
            script,rng,draws,gLastUsedAbility);
    }
}
