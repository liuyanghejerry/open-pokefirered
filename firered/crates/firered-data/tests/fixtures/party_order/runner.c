#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef int32_t s32;
typedef uint32_t bool32;
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
#define B_SIDE_PLAYER 0
#define B_POSITION_PLAYER_LEFT 0
#define B_POSITION_OPPONENT_LEFT 1
#define B_POSITION_PLAYER_RIGHT 2
#define B_POSITION_OPPONENT_RIGHT 3
#define BATTLE_TYPE_DOUBLE 1
#define BATTLE_PARTNER(id) ((id) ^ 2)
#define NELEMS(a) (sizeof(a) / sizeof((a)[0]))
static u8 IsMultiBattle(void) { return FALSE; }
static u8 IsDoubleBattle(void) { return TRUE; }
static u8 GetBattlerSide(u8 id) { return id & 1; }
static u8 GetBattlerAtPosition(u8 id) { return id; }
static u8 gBattlePartyCurrentOrder[3], gBattlerPartyIndexes[4];
static uint32_t gBattleTypeFlags = BATTLE_TYPE_DOUBLE;
static struct {
    u8 battlerPartyOrders[4][3];
    u8 monToSwitchIntoId[4];
} state, *gBattleStruct = &state;
#include "native.inc"

static uint32_t mix(uint32_t hash, u8 value) {
    return (hash ^ value) * UINT32_C(16777619);
}

int main(void) {
    for (u8 left = 0; left < 6; left++) {
        for (u8 right = 0; right < 6; right++) {
            if (left == right) continue;
            gBattlerPartyIndexes[0] = left;
            gBattlerPartyIndexes[2] = right;
            BufferBattlePartyOrderBySide(gBattlePartyCurrentOrder, 0, 0);
            printf("I,%u,%u,%u,%u,%u\n", left, right, gBattlePartyCurrentOrder[0],
                   gBattlePartyCurrentOrder[1], gBattlePartyCurrentOrder[2]);
        }
    }
    for (unsigned code = 0; code < 46656; code++) {
        unsigned digits = code, seen = 0;
        u8 ids[6], packed[3];
        for (unsigned i = 0; i < 6; i++, digits /= 6) {
            ids[i] = digits % 6;
            seen |= 1u << ids[i];
        }
        if (seen != 63) continue;
        for (unsigned i = 0; i < 3; i++) packed[i] = (ids[2*i] << 4) | ids[2*i+1];
        uint32_t hash = UINT32_C(2166136261);
        for (u8 actor = 0; actor < 4; actor++) {
            for (u8 outgoing = 0; outgoing < 6; outgoing++) {
                for (u8 incoming = 0; incoming < 6; incoming++) {
                    for (unsigned id = 0; id < 4; id++) {
                        const u8 other[3] = {0x54, 0x32, 0x10};
                        memcpy(state.battlerPartyOrders[id], ((id & 1) == (actor & 1)) ? packed : other, 3);
                    }
                    gBattlerPartyIndexes[actor] = outgoing;
                    state.monToSwitchIntoId[actor] = incoming;
                    UpdatePartyOwnerOnSwitch_NonMulti(actor);
                    for (unsigned i = 0; i < 3; i++) hash = mix(hash, gBattlePartyCurrentOrder[i]);
                    for (unsigned id = 0; id < 4; id++)
                        for (unsigned i = 0; i < 3; i++) hash = mix(hash, state.battlerPartyOrders[id][i]);
                }
            }
        }
        printf("P,%u,%u\n", code, hash);
    }
}
