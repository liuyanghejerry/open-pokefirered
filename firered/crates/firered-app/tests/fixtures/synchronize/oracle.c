#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int bool32;
typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define BUFFER_A 0
#define REQUEST_STATUS_BATTLE 0
#define WEATHER_HAS_EFFECT 1
#define GET_BATTLER_SIDE(id) ((id) & 1)
#define GetBattlerSide(id) GET_BATTLER_SIDE(id)
#define IS_BATTLER_OF_TYPE(id, type) (gBattleMons[id].type1 == (type) || gBattleMons[id].type2 == (type))
#include "constants.h"

struct Mon { u8 ability, type1, type2; u16 hp; u32 status1, status2; } gBattleMons[2];
u8 gBattlerAttacker, gBattlerTarget, gEffectBattler, gActiveBattler, gLastUsedAbility, gBattlersCount = 2;
u8 gBattleCommunication[8];
u32 gBattleTypeFlags, gHitMarker, gBattleWeather, gSideStatuses[2], gMoveResultFlags;
struct { u8 battler; } gBattleScripting;
struct { u8 synchronizeMoveEffect; } battleStruct, *gBattleStruct = &battleStruct;
const u8 startScript[8] = {0}, BattleScript_SynchronizeActivates[1] = {0};
const u8 BattleScript_PSNPrevention[1] = {0}, BattleScript_BRNPrevention[1] = {0}, BattleScript_PRLZPrevention[1] = {0};
const u8 scripts[7][1] = {{0}};
const u8 *const sMoveEffectBS_Ptrs[7] = {scripts[0],scripts[1],scripts[2],scripts[3],scripts[4],scripts[5],scripts[6]};
const u32 sStatusFlagsForMoveEffects[7] = {0, STATUS1_SLEEP, STATUS1_POISON, STATUS1_BURN, STATUS1_FREEZE, STATUS1_PARALYSIS, STATUS1_TOXIC_POISON};
const u8 *gBattlescriptCurrInstr;
u8 dataMask, randomCalls, recorded;
static void BattleScriptPushCursor(void) {}
static void BattleScriptPush(const u8 *p) { (void)p; }
static void RecordAbilityBattle(u8 id, u8 ability) { (void)id; recorded = ability; }
static void CancelMultiTurnMoves(u8 id) { (void)id; }
static u16 Random(void) { randomCalls++; return 0; }
static void BtlController_EmitSetMonData(u8 a,u8 b,u8 c,u8 d,const void *p) { (void)a;(void)b;(void)c;(void)d;(void)p; }
static void MarkBattlerForControllerExec(u8 id) { dataMask |= 1 << id; }
#include "primary.inc"
static u8 synchronize(u8 caseID, u8 battler) {
    u8 effect = 0;
    if (!(gBattleTypeFlags & BATTLE_TYPE_SAFARI)) {
        gLastUsedAbility = gBattleMons[battler].ability;
        switch (caseID) {
#include "cases.inc"
        }
    }
    return effect;
}
int main(void) {
    const u8 effects[] = {MOVE_EFFECT_POISON, MOVE_EFFECT_BURN, MOVE_EFFECT_PARALYSIS, MOVE_EFFECT_TOXIC};
    for (u8 phase=0;phase<2;phase++) for (u8 actor=0;actor<2;actor++)
    for (u8 same=0;same<2;same++) for (u8 e=0;e<4;e++) for (u8 profile=0;profile<19;profile++) {
        memset(gBattleMons,0,sizeof(gBattleMons)); memset(gBattleCommunication,0,sizeof(gBattleCommunication));
        gSideStatuses[0]=gSideStatuses[1]=0; gBattleWeather=0; gMoveResultFlags=0;
        gBattleTypeFlags=0; gBattlerAttacker=actor; gBattlerTarget=same?actor:(actor^1);
        const u8 source=phase?actor:gBattlerTarget, dest=phase?gBattlerTarget:actor;
        gBattleMons[0].hp=gBattleMons[1].hp=100;
        gBattleMons[source].ability=ABILITY_SYNCHRONIZE;
        gBattleMons[source].status1=sStatusFlagsForMoveEffects[effects[e]];
        gHitMarker=HITMARKER_SYNCHRONISE_EFFECT; gLastUsedAbility=99;
        gBattleStruct->synchronizeMoveEffect=effects[e];
        switch(profile) {
        case 1:gBattleMons[dest].hp=0;break;
        case 2:gBattleMons[dest].status2=STATUS2_SUBSTITUTE;break;
        case 3:gBattleMons[dest].status1=STATUS1_BURN;break;
        case 4:gBattleMons[dest].ability=ABILITY_IMMUNITY;break;
        case 5:gBattleMons[dest].ability=ABILITY_WATER_VEIL;break;
        case 6:gBattleMons[dest].ability=ABILITY_LIMBER;break;
        case 7:gBattleMons[dest].type1=TYPE_POISON;break;
        case 8:gBattleMons[dest].type1=TYPE_STEEL;break;
        case 9:gBattleMons[dest].type1=TYPE_FIRE;break;
        case 10:gBattleMons[dest].ability=ABILITY_SHIELD_DUST;gSideStatuses[dest]=SIDE_STATUS_SAFEGUARD;break;
        case 11:gHitMarker=0;break;
        case 12:gBattleMons[source].ability=ABILITY_NONE;break;
        case 13:gBattleMons[source].hp=0;break;
        case 14:gBattleTypeFlags=BATTLE_TYPE_SAFARI;break;
        case 15:gBattleMons[dest].type1=TYPE_ELECTRIC;break;
        case 16:gBattleMons[dest].type1=TYPE_GROUND;break;
        case 17:gBattleMons[source].status1=0;break;
        case 18:gBattleMons[dest].status1=(3<<8);break;
        }
        gBattlescriptCurrInstr=startScript;dataMask=randomCalls=recorded=0;
        u8 active=synchronize(phase?ABILITYEFFECT_ATK_SYNCHRONIZE:ABILITYEFFECT_SYNCHRONIZE,source);
        if(active) SetMoveEffect(TRUE,0);
        u8 child=0;
        for(u8 i=1;i<7;i++) if(gBattlescriptCurrInstr==scripts[i]) child=i;
        if(gBattlescriptCurrInstr==BattleScript_PSNPrevention) child=7;
        if(gBattlescriptCurrInstr==BattleScript_BRNPrevention) child=8;
        if(gBattlescriptCurrInstr==BattleScript_PRLZPrevention) child=9;
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",phase,actor,same,effects[e],profile,
            active,gHitMarker,gBattleStruct->synchronizeMoveEffect,gBattleMons[0].status1,gBattleMons[1].status1,
            gLastUsedAbility,dataMask,child,gBattleCommunication[MULTISTRING_CHOOSER],randomCalls,recorded);
    }
}
