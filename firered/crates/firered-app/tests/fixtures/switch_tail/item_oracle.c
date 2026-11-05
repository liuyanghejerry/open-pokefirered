// Bounded original case 9 with real Random; script/controller dispatch is
// recorded, not executed. Current=NONE, so no flinch script can be reached.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
#include "constants.h"
static u32 gRngValue;
#include "random.inc"
static u8 gBattlerAttacker, gBattlerTarget, gMoveResultFlags;
static s32 gBattleMoveDamage;
static u16 gCurrentMove, gLastUsedItem;
static u8 gPotentialItemEffectBattler;
static struct { u8 battler; } gBattleScripting;
static struct { u16 hp, maxHP; } gBattleMons[4];
static struct { s32 dmg, physicalDmg, specialDmg; } gSpecialStatuses[4];
static const struct { u8 flags; } gBattleMoves[1] = {{0}};
static u8 gBattleCommunication[8];
static const u8 BattleScript_ItemHealHP_Ret[1];
static const u8 *gBattlescriptCurrInstr;
static unsigned pushes;
static void BattleScriptPushCursor(void) { pushes++; }
static void BattleScriptPop(void) { abort(); }
static void SetMoveEffect(u8 primary, u8 certain) { (void)primary; (void)certain; abort(); }
static u8 item_case(u8 atkHoldEffect, u8 battlerHoldEffectParam, u8 atkHoldEffectParam, u16 atkItem) {
    u8 effect = 0;
    switch (ITEMEFFECT_KINGSROCK_SHELLBELL) {
#include "item.inc"
    }
    return effect;
}
int main(void) {
    for (int actor=0; actor<4; actor++) for (int target=0; target<4; target++)
    for (int shell=0; shell<2; shell++) for (int profile=0; profile<9; profile++) {
        memset(gBattleMons, 0, sizeof gBattleMons);
        memset(gSpecialStatuses, 0, sizeof gSpecialStatuses);
        gRngValue=41; pushes=0; gBattlescriptCurrInstr=NULL;
        gBattlerAttacker=actor; gBattlerTarget=target; gCurrentMove=MOVE_NONE;
        gMoveResultFlags=profile==1 ? MOVE_RESULT_FAILED : 0;
        gBattleMoveDamage=profile==2 ? 0 : 20;
        gBattleMons[actor].hp=profile==3 ? 0 : profile==4 ? 100 : 90;
        gBattleMons[actor].maxHP=100;
        // Target remains fainted unless it is also the actor.
        gSpecialStatuses[target].dmg=profile==5 ? 0 : profile==6 ? 0xFFFF : profile==7 ? 1 : 160;
        gSpecialStatuses[target].physicalDmg=profile==8 ? 0 : 20;
        unsigned effect=item_case(shell ? HOLD_EFFECT_SHELL_BELL : HOLD_EFFECT_FLINCH, 10, 8, shell ? ITEM_SHELL_BELL : ITEM_KINGS_ROCK);
        printf("%d,%d,%d,%d,%u,%d,%d,%u,%u,%u\n", actor,target,shell,profile,
            gRngValue,gBattleMoveDamage,gSpecialStatuses[target].dmg,effect,pushes,
            gBattlescriptCurrInstr==BattleScript_ItemHealHP_Ret);
    }
}
