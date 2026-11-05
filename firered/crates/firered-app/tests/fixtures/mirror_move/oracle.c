#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "constants.h"
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
#define T1_READ_16(p) ((u16)((p)[0] | ((p)[1] << 8)))
static u32 gRngValue, gHitMarker;
static u8 gBattlerAttacker, gBattlerTarget, gBattlersCount = 4;
static u8 gAbsentBattlerFlags, gMoveResultFlags;
static u16 gChosenMove, gCurrentMove;
static const u32 gBitTable[4] = {1,2,4,8};
static struct {u8 absentBattlerFlags, lastTakenMove[8], lastTakenMoveFrom[32];} data;
static typeof(data) *gBattleStruct = &data;
static struct {u8 moveendState;} gBattleScripting;
static struct {u8 ppNotAffectedByPressure;} gSpecialStatuses[4];
static const u8 script[8] = {0};
static const u8 *gBattlescriptCurrInstr;
static const u8 *gBattleScriptsForMoveEffects[1] = {script};
static const struct {u8 flags, effect;} gBattleMoves[355] = {
#include "moves.inc"
};
static u8 GetMoveTarget(u16 move, u8 override) {(void)move;(void)override;return 3;}
#include "random.inc"
#include "chooser.inc"
static void moveend_mirror(void) {
    u16 originallyUsedMove = gChosenMove == MOVE_UNAVAILABLE ? MOVE_NONE : gChosenMove;
    switch (15) {
#include "writer.inc"
    }
}
static void put(u8 *p, u16 move) {p[0]=move;p[1]=move>>8;}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    if (!strcmp(argv[1],"choose") || !strcmp(argv[1],"choose_single")) {
        gBattlersCount = !strcmp(argv[1],"choose_single") ? 2 : 4;
        for (int actor=0;actor<gBattlersCount;actor++) for (int profile=0;profile<8;profile++) for (int seed=0;seed<8;seed++) {
            memset(&data,0,sizeof data);memset(gSpecialStatuses,0,sizeof gSpecialStatuses);
            gBattlerAttacker=actor;gRngValue=seed;gCurrentMove=MOVE_NONE;
            gBattlescriptCurrInstr=script;gHitMarker=HITMARKER_ATTACKSTRING_PRINTED;
            int next=0;
            for (int i=0;i<gBattlersCount;i++) if (i!=actor) {
                u16 move=MOVE_NONE;
                if (profile==1 && next==0) move=MOVE_GROWL;
                if (profile==2 || profile==7) move=next<2?MOVE_POUND:MOVE_GROWL;
                if (profile==5) move=next==1?MOVE_WATER_PULSE:MOVE_UNAVAILABLE;
                if (profile==6) move=MOVE_POUND;
                put(data.lastTakenMoveFrom+actor*8+i*2,move);next++;
            }
            if (profile==0) put(data.lastTakenMove+actor*2,MOVE_POUND);
            if (profile==2) put(data.lastTakenMove+actor*2,MOVE_UNAVAILABLE);
            if (profile==4) put(data.lastTakenMoveFrom+actor*8+actor*2,MOVE_GROWL);
            if (profile==6) put(data.lastTakenMove+actor*2,MOVE_MIRROR_MOVE);
            Cmd_trymirrormove();
            printf("%d,%d,%d,%u,%u,%u,%u\n",actor,profile,seed,gCurrentMove,gRngValue,
                gSpecialStatuses[actor].ppNotAffectedByPressure,(gHitMarker&HITMARKER_ATTACKSTRING_PRINTED)!=0);
        }
    } else if (!strcmp(argv[1],"write")) {
        for (int actor=0;actor<4;actor++) for (int target=0;target<4;target++) for (int profile=0;profile<15;profile++) {
            memset(&data,0,sizeof data);gBattleScripting.moveendState=15;
            gBattlerAttacker=actor;gBattlerTarget=target;gChosenMove=MOVE_POUND;
            gAbsentBattlerFlags=0;gMoveResultFlags=0;gHitMarker=HITMARKER_OBEYS;
            if (profile==1) gAbsentBattlerFlags=gBitTable[actor];
            if (profile==2) data.absentBattlerFlags=gBitTable[actor];
            if (profile==3) gHitMarker=0;
            if (profile==4) gMoveResultFlags=MOVE_RESULT_MISSED;
            if (profile==5) gMoveResultFlags=MOVE_RESULT_DOESNT_AFFECT_FOE;
            if (profile==6) gMoveResultFlags=MOVE_RESULT_FAILED;
            if (profile==7) gMoveResultFlags=2;
            if (profile==8) gMoveResultFlags=4;
            if (profile==9) gHitMarker|=HITMARKER_FAINTED(target);
            if (profile==10) gHitMarker|=HITMARKER_FAINTED(actor);
            if (profile==11) gChosenMove=MOVE_MIRROR_MOVE;
            if (profile==12) gChosenMove=MOVE_UNAVAILABLE;
            if (profile==13) gChosenMove=MOVE_WATER_PULSE;
            if (profile==14) gChosenMove=MOVE_GROWL;
            moveend_mirror();
            printf("%d,%d,%d,%u,%u,%u\n",actor,target,profile,
                T1_READ_16(data.lastTakenMove+target*2),T1_READ_16(data.lastTakenMoveFrom+target*8+actor*2),gBattleScripting.moveendState);
        }
    } else return 2;
}
