#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint8_t bool8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
#define TRUE 1
#define FALSE 0
#include "constants.h"
static u8 command[16], failure[1], checks;
static const u8 *gBattlescriptCurrInstr;
#define T1_READ_PTR(p) ((void)(p), failure)
#define T2_READ_PTR(p) T1_READ_PTR(p)
#define T2_READ_16(p) ((u16)((p)[0] | ((u16)(p)[1] << 8)))
#define T2_READ_32(p) ((u32)T2_READ_16(p) | ((u32)T2_READ_16((p)+2) << 16))
#define GET_BATTLER_SIDE(id) (id)
static struct {u32 status1,status2;u8 ability;u16 hp;} gBattleMons[2];
static struct {u8 flags;} gBattleMoves[1]={{FLAG_PROTECT_AFFECTED}};
static struct {u8 protected;} gProtectStructs[2];
static struct {u8 battlerWithSureHit;} gDisableStructs[2];
static struct {u8 battler,battlerWithAbility;} gBattleScripting;
static u32 gStatuses3[2];
static u16 gSideStatuses[2],gLastLandedMoves[2],gLastHitByType[2],gCurrentMove;
static u8 gBattlersCount=2,gBattlerAttacker,gBattlerTarget,gMoveResultFlags,gLastUsedAbility;
static u8 gBattleCommunication[8];
static u8 GetBattlerForBattleScript(u8 role) {return role==BS_ATTACKER?gBattlerAttacker:gBattlerTarget;}
static u8 AbilityBattleEffects(u8 effect,u8 battler,u8 ability,u8 special,u16 move) {
    (void)effect;(void)battler;(void)ability;(void)special;(void)move;return 0;
}
static void RecordAbilityBattle(u8 id,u8 ability) {(void)id;(void)ability;}
static void TrySetDestinyBondToHappen(void) {}
#include "commands.inc"
static void reset_command(void) {memset(command,0,sizeof(command));gBattlescriptCurrInstr=command;}
static void put32(u8 *p,u32 value) {for(u8 i=0;i<4;i++)p[i]=value>>(8*i);}
static bool8 failed(void) {return gBattlescriptCurrInstr==failure;}
static u16 but_failed(void) {gMoveResultFlags|=MOVE_RESULT_FAILED;return gMoveResultFlags&MOVE_RESULT_MISSED?24:229;}
static u16 prefix(void) {
#include "sequence.inc"
}
int main(void) {
    for(u8 actor=0;actor<2;actor++)for(u8 profile=0;profile<14;profile++)
    for(u8 protect=0;protect<2;protect++)for(u8 lock=0;lock<2;lock++)
    for(u8 semi=0;semi<4;semi++)for(u8 alive=0;alive<2;alive++) {
        memset(gBattleMons,0,sizeof(gBattleMons));memset(gStatuses3,0,sizeof(gStatuses3));
        memset(gProtectStructs,0,sizeof(gProtectStructs));memset(gSideStatuses,0,sizeof(gSideStatuses));
        memset(gBattleCommunication,0,sizeof(gBattleCommunication));
        gBattlerAttacker=actor;gBattlerTarget=actor^1;u8 target=gBattlerTarget;
        gLastUsedAbility=77;gMoveResultFlags=protect?MOVE_RESULT_MISSED:0;
        gLastLandedMoves[target]=protect?0:33;gLastHitByType[target]=protect?0:10;
        gBattleCommunication[MISS_TYPE]=protect?B_MSG_PROTECTED:0;
        gProtectStructs[target].protected=protect;gDisableStructs[target].battlerWithSureHit=actor;
        if(lock)gStatuses3[target]|=STATUS3_ALWAYS_HITS;
        if(semi)gStatuses3[target]|=semi==1?STATUS3_ON_AIR:semi==2?STATUS3_UNDERGROUND:STATUS3_UNDERWATER;
        gBattleMons[target].hp=alive?100:0;
        switch(profile) {
        case 1:gBattleMons[target].ability=ABILITY_VITAL_SPIRIT;break;
        case 2:gBattleMons[target].ability=ABILITY_INSOMNIA;break;
        case 7:gBattleMons[target].ability=ABILITY_SOUNDPROOF;break;
        }
        if(profile>=1&&profile<=3)gBattleMons[target].status2|=STATUS2_SUBSTITUTE;
        if(profile>=1&&profile<=4)gSideStatuses[target]|=SIDE_STATUS_SAFEGUARD;
        if(profile>=1&&profile<=5)gBattleMons[0].status2|=STATUS2_UPROAR;
        if(profile==6||profile==7)gBattleMons[1].status2|=STATUS2_UPROAR;
        if(profile==7)gBattleMons[0].status2|=STATUS2_UPROAR;
        if((profile>=1&&profile<=4)||profile==8)gBattleMons[target].status1=STATUS1_BURN;
        if(profile==9)gBattleMons[target].status1=3;
        if(profile==10)gBattleMons[target].status1=STATUS1_TOXIC_POISON;
        if(profile==11)gBattleMons[target].status1=0x100;
        if(profile==12||profile==13)gStatuses3[target]|=STATUS3_YAWN_TURN(profile==12?1:3);
        u16 message=prefix();
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",actor,profile,protect,lock,semi,alive,
            message,checks,gMoveResultFlags,(gStatuses3[target]&STATUS3_YAWN)/STATUS3_YAWN_TURN(1),
            gLastUsedAbility,gLastLandedMoves[target],gLastHitByType[target]);
    }
}
