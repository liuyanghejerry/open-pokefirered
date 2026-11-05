/* Only command admission/stack/PP effects; no animation or full-ROM scheduler. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "constants.h"
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;

#define BUFFER_A 0
#define T1_READ_PTR(p) ((const u8 *)0)
#define PREPARE_MOVE_BUFFER(buffer, move) { (buffer)[0] = (move); }
enum { REQUEST_PPMOVE1_BATTLE = 9 };
static const u32 gBitTable[4] = {1, 2, 4, 8};
static const u8 BattleScript_FaintAttacker[8] = {1};
static const u8 BattleScript_FaintTarget[8] = {2};
static const u8 BattleScript_DestinyBondTakesLife[8] = {3};
static const u8 BattleScript_GrudgeTakesPp[8] = {4};
static const u8 *gBattlescriptCurrInstr, *stack[8];
static u8 stack_size, gActiveBattler, gBattlerAttacker, gBattlerTarget;
static u8 gAbsentBattlerFlags, gBattlerPartyIndexes[4];
static u16 gCurrentMove, gBattleTextBuff1[1];
static u32 gStatuses3[4], gHitMarker, gSideStatuses[2];
static int gBattleMoveDamage, gEnemyParty[6];
static struct { u16 hp, moves[4]; u8 pp[4]; u32 status2; } gBattleMons[4];
static struct { u8 chosenMovePositions[4], lastAttackerToFaintOpponent; } data;
static typeof(data) *gBattleStruct = &data;
static struct { u8 playerFaintCounter, opponentFaintCounter; u16 lastOpponentSpecies; } gBattleResults;
static int request_actor, request_slot, request_value;
static u8 GetBattlerSide(u8 id) { return id & 1; }
static u8 GetBattlerForBattleScript(u8 which) { return which == BS_ATTACKER ? gBattlerAttacker : gBattlerTarget; }
static void BattleScriptPush(const u8 *p) { stack[stack_size++] = p; }
static void BattleScriptPop(void) { gBattlescriptCurrInstr = stack[--stack_size]; }
static void MarkBattlerForControllerExec(u8 id) { (void)id; }
static void AdjustFriendshipOnBattleFaint(u8 id) { (void)id; }
static u16 GetMonData(int *mon, int field) { (void)mon; (void)field; return 1; }
static void BtlController_EmitSetMonData(u8 buffer, u8 request, u8 count, u8 size, void *value) {
    (void)buffer; (void)count; (void)size;
    request_actor = gActiveBattler;
    request_slot = request - REQUEST_PPMOVE1_BATTLE;
    request_value = *(u8 *)value;
}

#include "commands.inc"

int main(void) {
    /* Every pair and selected cell, with independent status/HP/absence gates. */
    for (int actor = 0; actor < 4; actor++) {
        for (int target = 0; target < 4; target++) {
            if (actor == target) continue;
            for (int profile = 0; profile < 12; profile++) {
                int cell = (actor + target + profile) % 4;
                const u8 command[8] = {0, BS_TARGET, 0};
                memset(gBattleMons, 0, sizeof gBattleMons);
                memset(gStatuses3, 0, sizeof gStatuses3);
                memset(&gBattleResults, 0, sizeof gBattleResults);
                gHitMarker = 0;
                gAbsentBattlerFlags = 0;
                stack_size = 0;
                request_actor = request_slot = request_value = -1;
                gBattleTextBuff1[0] = 0;
                gBattleMoveDamage = -1;
                gBattlerAttacker = actor;
                gBattlerTarget = target;
                gCurrentMove = profile == 8 ? MOVE_STRUGGLE : 1;
                for (int i = 0; i < 4; i++) {
                    gBattleMons[i].hp = 83;
                    for (int j = 0; j < 4; j++) {
                        gBattleMons[i].pp[j] = 9 + j;
                        gBattleMons[i].moves[j] = 100 + j;
                    }
                }
                gBattleMons[target].hp = 0;
                gStatuses3[target] = STATUS3_GRUDGE;
                gBattleMons[target].status2 = STATUS2_DESTINY_BOND;
                data.chosenMovePositions[actor] = cell;
                if (profile == 1 || profile == 3) gStatuses3[target] = 0;
                if (profile == 2 || profile == 3) gBattleMons[target].status2 = 0;
                if (profile == 4) gBattleMons[actor].hp = 0;
                if (profile == 5) gBattleMons[target].hp = 1;
                if (profile == 6 || profile == 11) gAbsentBattlerFlags |= gBitTable[target];
                if (profile == 7 || profile == 11) gAbsentBattlerFlags |= gBitTable[actor];
                if (profile == 9) gBattleMons[actor].pp[cell] = 0;
                // Additional attacker substitute does not veto either child.
                if (profile == 10) gBattleMons[actor].status2 |= STATUS2_SUBSTITUTE;
                gBattlescriptCurrInstr = command;
                TrySetDestinyBondToHappen();
                Cmd_tryfaintmon();
                int bond = gBattlescriptCurrInstr == BattleScript_DestinyBondTakesLife;
                for (int i = 0; i < stack_size; i++) bond |= stack[i] == BattleScript_DestinyBondTakesLife;
                printf("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n",
                    actor, target, profile, cell,
                    (gHitMarker & HITMARKER_FAINTED(target)) != 0,
                    bond, gBattlescriptCurrInstr == BattleScript_GrudgeTakesPp,
                    request_actor, request_slot, request_value, gBattleTextBuff1[0],
                    gBattleMons[actor].pp[0], gBattleMons[actor].pp[1],
                    gBattleMons[actor].pp[2], gBattleMons[actor].pp[3], gBattleMoveDamage);
            }
        }
    }
}
