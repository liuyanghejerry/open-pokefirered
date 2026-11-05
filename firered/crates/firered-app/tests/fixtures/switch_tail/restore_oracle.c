// Unchanged ITEMEFFECT_MOVE_END branch. Child scripts and SetMonData are
// recorded leaves; their real presentation is covered by runtime tests.
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
#include "constants.h"
static struct { u16 item, hp; u32 status1, status2; u8 statStages[NUM_BATTLE_STATS]; } gBattleMons[2];
static struct { u8 holdEffect, holdEffectParam; } gEnigmaBerries[2];
static u8 gBattlersCount = 2, gActiveBattler, gPotentialItemEffectBattler;
static u16 gLastUsedItem;
static struct { u8 battler; } gBattleScripting;
static u8 gBattleCommunication[8], gBattleTextBuff1[1];
static const u8 gStatusConditionString_PoisonJpn[] = {1}, gStatusConditionString_SleepJpn[] = {2},
    gStatusConditionString_ParalysisJpn[] = {3}, gStatusConditionString_BurnJpn[] = {4},
    gStatusConditionString_IceJpn[] = {5}, gStatusConditionString_ConfusionJpn[] = {6},
    gStatusConditionString_LoveJpn[] = {7};
static const u16 BattleScript_BerryCureParRet[] = {291}, BattleScript_BerryCurePsnRet[] = {292},
    BattleScript_BerryCureBrnRet[] = {293}, BattleScript_BerryCureFrzRet[] = {294},
    BattleScript_BerryCureSlpRet[] = {295}, BattleScript_BerryCureConfusionRet[] = {296},
    BattleScript_BerryCureChosenStatusRet[] = {297}, BattleScript_WhiteHerbRet[] = {300};
static const u16 *gBattlescriptCurrInstr;
static unsigned writes, pushes, exec;
static void StringCopy(u8 *to, const u8 *from) { *to = *from; }
static void BattleScriptPushCursor(void) { pushes++; }
static void BtlController_EmitSetMonData(u8 a, u8 b, u8 c, u8 d, const void *p)
    { (void)a; (void)b; (void)c; (void)d; (void)p; writes++; }
static void MarkBattlerForControllerExec(u8 id) { exec |= 1u << id; }
static const u8 effects[] = {
    HOLD_EFFECT_CURE_PAR, HOLD_EFFECT_CURE_PSN, HOLD_EFFECT_CURE_BRN,
    HOLD_EFFECT_CURE_FRZ, HOLD_EFFECT_CURE_SLP, HOLD_EFFECT_CURE_CONFUSION,
    HOLD_EFFECT_CURE_ATTRACT, HOLD_EFFECT_CURE_STATUS, HOLD_EFFECT_RESTORE_STATS,
    HOLD_EFFECT_RESTORE_HP, HOLD_EFFECT_RESTORE_PP, HOLD_EFFECT_ATTACK_UP,
    HOLD_EFFECT_LEFTOVERS, HOLD_EFFECT_SHELL_BELL
};
// Synthetic item IDs only select the original hold effects; Enigma's
// event-specific dynamic data is outside this bounded matrix.
static u8 ItemId_GetHoldEffect(u16 item) { return item ? effects[item - 1] : 0; }
static u8 ItemId_GetHoldEffectParam(u16 item) { (void)item; return 0; }
static u8 restore(void) {
    int i = 0;
    u8 battlerId = 0, effect = 0, battlerHoldEffect, battlerHoldEffectParam;
    switch (ITEMEFFECT_MOVE_END) {
#include "restore.inc"
    }
    (void)battlerHoldEffectParam;
    return effect;
}
int main(void) {
    for (unsigned id=0; id<2; id++) for (unsigned item=0; item<14; item++)
    for (unsigned profile=0; profile<10; profile++) for (unsigned lower=0; lower<2; lower++)
    for (unsigned alive=0; alive<2; alive++) {
        memset(gBattleMons, 0, sizeof gBattleMons);
        gBattleMons[id].item = item + 1;
        gBattleMons[id].hp = alive ? 90 : 0;
        for (unsigned bank=0; bank<2; bank++) for (unsigned stat=0; stat<NUM_BATTLE_STATS; stat++)
            gBattleMons[bank].statStages[stat] = DEFAULT_STAT_STAGE;
        gBattleMons[id].statStages[STAT_ATK] = lower ? 3 : 6;
        gBattleMons[id].statStages[STAT_SPATK] = lower ? 1 : 6;
        gBattleMons[id].statStages[STAT_SPEED] = 8;
        const u32 status[] = {0, STATUS1_POISON, 3, STATUS1_PARALYSIS, STATUS1_BURN,
            STATUS1_FREEZE, 0, 0, 3, STATUS1_TOXIC_POISON | STATUS1_TOXIC_TURN(3)};
        gBattleMons[id].status1 = status[profile];
        gBattleMons[id].status2 = (profile==6 || profile==8 ? 4 : 0)
            | (profile==7 ? 1u << 16 : 0) | (profile==2 || profile==8 ? STATUS2_NIGHTMARE : 0);
        writes=pushes=exec=0; gBattleTextBuff1[0]=0; gBattlescriptCurrInstr=NULL;
        unsigned result=restore();
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",
            id,item,profile,lower,alive,result,gBattleMons[id].status1,gBattleMons[id].status2,
            gBattleMons[id].statStages[STAT_ATK],gBattleMons[id].statStages[STAT_SPATK],
            gBattleMons[id].statStages[STAT_SPEED],writes,pushes,exec,
            gBattlescriptCurrInstr ? *gBattlescriptCurrInstr : 0,gBattleTextBuff1[0]);
    }
}
