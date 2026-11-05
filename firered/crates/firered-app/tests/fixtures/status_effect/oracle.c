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
#define WEATHER_HAS_EFFECT weatherHasEffect
#define GET_BATTLER_SIDE(id) ((id) & 1)
#define GetBattlerSide(id) GET_BATTLER_SIDE(id)
#define IS_BATTLER_OF_TYPE(id, type) (gBattleMons[id].type1 == (type) || gBattleMons[id].type2 == (type))
#include "constants.h"

struct Mon { u8 ability, type1, type2; u16 hp; u32 status1, status2; } gBattleMons[2];
u8 gBattlerAttacker, gBattlerTarget, gEffectBattler, gActiveBattler, gLastUsedAbility, gBattlersCount = 2;
u8 gBattleCommunication[8];
u32 gBattleTypeFlags, gHitMarker, gBattleWeather, gSideStatuses[2], gMoveResultFlags, gRngValue;
bool8 weatherHasEffect;
struct { u8 battler; } gBattleScripting;
struct { u8 synchronizeMoveEffect; } battleStruct, *gBattleStruct = &battleStruct;
const u8 startScript[8] = {0};
const u8 BattleScript_PSNPrevention[1] = {0}, BattleScript_BRNPrevention[1] = {0}, BattleScript_PRLZPrevention[1] = {0};
const u8 scripts[7][1] = {{0}};
const u8 *const sMoveEffectBS_Ptrs[7] = {scripts[0],scripts[1],scripts[2],scripts[3],scripts[4],scripts[5],scripts[6]};
const u32 sStatusFlagsForMoveEffects[10] = {0, STATUS1_SLEEP, STATUS1_POISON, STATUS1_BURN, STATUS1_FREEZE, STATUS1_PARALYSIS, STATUS1_TOXIC_POISON};
const u8 *gBattlescriptCurrInstr;
u8 dataMask, randomCalls, cancelled;
static void BattleScriptPush(const u8 *p) { (void)p; }
static void RecordAbilityBattle(u8 id, u8 ability) { (void)id;(void)ability; }
static void CancelMultiTurnMoves(u8 id) { cancelled |= 1 << id; }
static u16 Random(void) { randomCalls++; gRngValue = ISO_RANDOMIZE1(gRngValue); return gRngValue >> 16; }
static void BtlController_EmitSetMonData(u8 a,u8 b,u8 c,u8 d,const void *p) { (void)a;(void)b;(void)c;(void)d;(void)p; }
static void MarkBattlerForControllerExec(u8 id) { dataMask |= 1 << id; }
#include "command.inc"

int main(void) {
    const u8 effects[] = {MOVE_EFFECT_SLEEP,MOVE_EFFECT_POISON,MOVE_EFFECT_BURN,MOVE_EFFECT_FREEZE,MOVE_EFFECT_PARALYSIS,MOVE_EFFECT_TOXIC,MOVE_EFFECT_TRI_ATTACK};
    for(u8 actor=0;actor<2;actor++) for(u8 e=0;e<7;e++)
    for(u8 profile=0;profile<35;profile++) for(u8 sample=0;sample<8;sample++) {
        memset(gBattleMons,0,sizeof(gBattleMons));memset(gBattleCommunication,0,sizeof(gBattleCommunication));
        gBattlerAttacker=actor;gBattlerTarget=actor^1;
        const u8 dest=profile==32?actor:gBattlerTarget;
        gBattleMons[0].hp=gBattleMons[1].hp=100;
        gSideStatuses[0]=gSideStatuses[1]=0;gBattleTypeFlags=gHitMarker=gBattleWeather=gMoveResultFlags=0;
        gLastUsedAbility=99;gBattleStruct->synchronizeMoveEffect=99;weatherHasEffect=TRUE;
        gBattleCommunication[MOVE_EFFECT_BYTE]=effects[e];
        gBattleCommunication[MULTISTRING_CHOOSER]=99;
        bool8 primary=FALSE;u8 certain=0;
        switch(profile) {
        case 1:gBattleMons[dest].hp=0;break;
        case 2:gBattleMons[dest].status2=STATUS2_SUBSTITUTE;break;
        case 3:gBattleMons[dest].status1=STATUS1_BURN;break;
        case 4:gBattleMons[dest].ability=ABILITY_SHIELD_DUST;break;
        case 5:gSideStatuses[dest]=SIDE_STATUS_SAFEGUARD;break;
        case 6:gBattleMons[dest].ability=ABILITY_IMMUNITY;break;
        case 7:gBattleMons[dest].ability=ABILITY_WATER_VEIL;break;
        case 8:gBattleMons[dest].ability=ABILITY_LIMBER;break;
        case 9:gBattleMons[dest].ability=ABILITY_MAGMA_ARMOR;break;
        case 10:gBattleMons[dest].ability=ABILITY_INSOMNIA;break;
        case 11:gBattleMons[dest].ability=ABILITY_VITAL_SPIRIT;break;
        case 12:gBattleMons[dest].type1=TYPE_POISON;break;
        case 13:gBattleMons[dest].type1=TYPE_STEEL;break;
        case 14:gBattleMons[dest].type1=TYPE_FIRE;break;
        case 15:gBattleMons[dest].type1=TYPE_ICE;break;
        case 16:gBattleMons[dest].type1=TYPE_GROUND;break;
        case 17:gBattleMons[dest].type1=TYPE_ELECTRIC;break;
        case 18:gBattleWeather=B_WEATHER_SUN;break;
        case 19:gBattleWeather=B_WEATHER_SUN;weatherHasEffect=FALSE;break;
        case 20:gBattleMons[actor].status2=STATUS2_UPROAR;break;
        case 21:gBattleMons[actor].status2=STATUS2_UPROAR;gBattleMons[dest].ability=ABILITY_SOUNDPROOF;break;
        case 22:gBattleMons[dest].status1=3<<8;break;
        case 23:gHitMarker=HITMARKER_STATUS_ABILITY_EFFECT;gSideStatuses[dest]=SIDE_STATUS_SAFEGUARD;gBattleMons[dest].ability=ABILITY_SHIELD_DUST;break;
        case 24:gHitMarker=HITMARKER_STATUS_ABILITY_EFFECT;gBattleMons[dest].ability=ABILITY_IMMUNITY;break;
        case 25:certain=MOVE_EFFECT_CERTAIN;gBattleMons[dest].ability=ABILITY_IMMUNITY;break;
        case 26:certain=MOVE_EFFECT_CERTAIN;gBattleMons[dest].ability=ABILITY_WATER_VEIL;break;
        case 27:certain=MOVE_EFFECT_CERTAIN;gBattleMons[dest].ability=ABILITY_LIMBER;break;
        case 28:primary=TRUE;gSideStatuses[dest]=SIDE_STATUS_SAFEGUARD;gBattleMons[dest].ability=ABILITY_SHIELD_DUST;break;
        case 29:primary=TRUE;gBattleMons[dest].ability=ABILITY_IMMUNITY;break;
        case 30:gBattleTypeFlags=BATTLE_TYPE_POKEDUDE;break;
        case 31:gBattleMons[actor].hp=0;break;
        case 32:gBattleCommunication[MOVE_EFFECT_BYTE]|=MOVE_EFFECT_AFFECTS_USER;gBattleMons[dest].status2=STATUS2_SUBSTITUTE;break;
        case 33:primary=TRUE;gHitMarker=HITMARKER_STATUS_ABILITY_EFFECT;gBattleMons[dest].type1=TYPE_POISON;break;
        case 34:primary=TRUE;gBattleMons[dest].status2=STATUS2_SUBSTITUTE;break;
        }
        gRngValue=sample*0x9e3779b9u;
        gBattlescriptCurrInstr=startScript;dataMask=randomCalls=cancelled=0;
        SetMoveEffect(primary,certain);
        u8 child=0;
        for(u8 i=1;i<7;i++) if(gBattlescriptCurrInstr==scripts[i]) child=i;
        if(gBattlescriptCurrInstr==BattleScript_PSNPrevention) child=7;
        if(gBattlescriptCurrInstr==BattleScript_BRNPrevention) child=8;
        if(gBattlescriptCurrInstr==BattleScript_PRLZPrevention) child=9;
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",actor,effects[e],profile,sample,
            gBattleMons[0].status1,gBattleMons[1].status1,gHitMarker,gBattleStruct->synchronizeMoveEffect,
            gMoveResultFlags,gLastUsedAbility,dataMask,child,gBattleCommunication[MULTISTRING_CHOOSER],
            randomCalls,gRngValue,cancelled);
    }
}
