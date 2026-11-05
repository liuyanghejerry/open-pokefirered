#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
typedef u32 bool32;
#include "constants.h"
static u8 gBattlerAttacker, gBattlerTarget, gActiveBattler, gBattlersCount = 4;
static u8 gAbsentBattlerFlags, gMoveResultFlags;
static u32 gHitMarker, gBattleTypeFlags = BATTLE_TYPE_DOUBLE;
static u16 gCurrentMove, gChosenMove;
static const u32 gBitTable[4] = {1,2,4,8};
static struct {u8 moveendState;} gBattleScripting;
static struct {u16 hp,item,moves[MAX_MON_MOVES];u32 status1,status2;u8 statStages[8];} gBattleMons[4];
static struct {u16 physicalDmg,specialDmg;u8 restoredBattlerSprite;} gSpecialStatuses[4];
static struct {u8 chargingTurn;} gProtectStructs[4];
static u32 gStatuses3[4];
static struct {u8 holdEffect;} gEnigmaBerries[4];
static struct {u8 absentBattlerFlags,dynamicMoveType;u16 choicedMove[4],changedItems[4];u8 lastTakenMove[8],lastTakenMoveFrom[32];} state;
static typeof(state) *gBattleStruct = &state;
static struct {u16 substituteHP;} gDisableStructs[4];
static u16 gLastPrintedMoves[4],gLastMoves[4],gLastResultingMoves[4],gLastLandedMoves[4];
static u8 gLastHitBy[4],gLastHitByType[4];
static const struct {u8 flags,effect,power,type,target;} gBattleMoves[355] = {
#include "moves.inc"
};
static u8 code[4];
static const u8 *gBattlescriptCurrInstr;
static const u8 BattleScript_RageIsBuilding[1],BattleScript_DefrostedViaFireMove[1],BattleScript_FlushMessageBox[1];
static const u8 *gBattleScriptsForMoveEffects[256];
static u32 visibility;
static u8 GetBattlerSide(u8 b) {return b&1;}
static u8 GetBattlerPosition(u8 b) {return b;}
static u8 GetBattlerAtPosition(u8 b) {return b;}
static u8 ItemId_GetHoldEffect(u16 item) {(void)item;return 0;}
static bool32 AbilityBattleEffects(u8 c,u8 b,u8 a,u8 s,u16 m) {(void)c;(void)b;(void)a;(void)s;(void)m;return 0;}
static bool32 ItemBattleEffects(u8 c,u8 b,u8 m) {(void)c;(void)b;(void)m;return 0;}
static void BattleScriptPushCursor(void) {abort();}
static void BattleScriptPush(const u8 *p) {(void)p;abort();}
static void MoveValuesCleanUp(void) {abort();}
static u8 WasUnableToUseMove(u8 b) {(void)b;return 0;}
static void BtlController_EmitSetMonData(u8 a,u8 b,u8 c,u8 d,void *p) {(void)a;(void)b;(void)c;(void)d;(void)p;abort();}
static void BtlController_EmitSpriteInvisibility(u8 buffer,u8 invisible) {(void)buffer;if(invisible)abort();visibility=visibility*5+gActiveBattler+1;}
static void MarkBattlerForControllerExec(u8 b) {(void)b;}
#include "command.inc"

static void run(u8 start,u8 mode) {
    gBattleScripting.moveendState=start;code[1]=mode;code[2]=0;gBattlescriptCurrInstr=code;
    for(int i=0;gBattlescriptCurrInstr==code;i++) {if(i>32)abort();Cmd_moveend();}
}
static u16 read16(const u8 *p) {return p[0]|(p[1]<<8);}
int main(void) {
    for(int actor=0;actor<4;actor++) for(int target=0;target<4;target++)
    for(int full=0;full<2;full++) for(int profile=0;profile<9;profile++) {
        memset(&state,0,sizeof state);memset(gBattleMons,0,sizeof gBattleMons);
        memset(gSpecialStatuses,0,sizeof gSpecialStatuses);memset(gStatuses3,0,sizeof gStatuses3);
        memset(gDisableStructs,0,sizeof gDisableStructs);
        gBattlerAttacker=actor;gBattlerTarget=target;gCurrentMove=MOVE_NONE;gChosenMove=MOVE_POUND;
        gAbsentBattlerFlags=0;gMoveResultFlags=0;gHitMarker=0;visibility=0;
        for(int i=0;i<4;i++) {
            gBattleMons[i].hp=100;gLastMoves[i]=MOVE_GROWL;gLastResultingMoves[i]=MOVE_GROWL;
            gLastPrintedMoves[i]=MOVE_GROWL;gLastLandedMoves[i]=MOVE_WATER_PULSE;
            gLastHitBy[i]=0xFF;gLastHitByType[i]=11;
        }
        if(full) {gBattleMons[actor].hp=0;gHitMarker|=HITMARKER_FAINTED(actor);}
        if(profile==1 || profile>=3) gHitMarker|=HITMARKER_OBEYS;
        if(profile>=2) gHitMarker|=HITMARKER_ATTACKSTRING_PRINTED;
        if(profile==4) gAbsentBattlerFlags=1<<actor;
        if(profile==5) state.absentBattlerFlags=1<<actor;
        if(profile==6) gHitMarker|=HITMARKER_FAINTED(target);
        if(profile==7) gChosenMove=MOVE_BATON_PASS;
        if(profile==8) gChosenMove=MOVE_UNAVAILABLE;
        if(full) run(0,0);else {run(MOVEEND_IMMUNITY_ABILITIES,1);run(MOVEEND_MIRROR_MOVE,1);}
        printf("%d,%d,%d,%d,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",actor,target,full,profile,
            gLastMoves[actor],gLastResultingMoves[actor],gLastPrintedMoves[actor],
            gLastLandedMoves[target],gLastHitBy[target],gLastHitByType[target],
            read16(state.lastTakenMove+2*target),read16(state.lastTakenMoveFrom+8*target+2*actor),visibility);
    }
}
