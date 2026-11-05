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
struct {u32 status1,status2;u8 ability;} gBattleMons[2];
u8 gBattlersCount=2,gActiveBattler,gBattlerTarget,gEffectBattler,gBattleCommunication[8];
u32 gStatuses3[2],rng,draws,exec;
struct {u8 battler;} gBattleScripting;
struct BattleStruct {u8 turnEffectsTracker;} battleStruct,*gBattleStruct=&battleStruct;
u8 cancelled,emitted,script;
static const u8 BattleScript_YawnMakesAsleep[1]={1};
static u16 Random(void) {draws++;rng=rng*0x41c64e6dU+0x6073;return rng>>16;}
static void CancelMultiTurnMoves(u8 id) {cancelled=1+id;}
static void BtlController_EmitSetMonData(u8 buffer,u8 request,u8 index,u8 size,const void *data) {
    (void)buffer;(void)request;(void)index;(void)size;(void)data;emitted=1+gActiveBattler;
}
static void MarkBattlerForControllerExec(u8 id) {exec|=1U<<id;}
static void BattleScriptExecute(const u8 *p) {script=*p;}
#include "uproar.inc"
static u8 yawn(void) {
    u8 effect=0;
    switch (ENDTURN_YAWN) {
#include "case.inc"
    }
    return effect;
}
int main(void) {
    for(u8 actor=0;actor<2;actor++) for(u8 ticks=0;ticks<4;ticks++)
    for(u8 profile=0;profile<11;profile++) for(u32 seed=0;seed<16;seed++) {
        memset(gBattleMons,0,sizeof(gBattleMons));memset(gStatuses3,0,sizeof(gStatuses3));
        memset(gBattleCommunication,0,sizeof(gBattleCommunication));
        gActiveBattler=actor;gBattlerTarget=actor^1;gEffectBattler=255;gBattleScripting.battler=255;
        gStatuses3[actor]=STATUS3_YAWN_TURN(ticks);battleStruct.turnEffectsTracker=ENDTURN_YAWN;
        switch(profile) {
        case 1:gBattleMons[actor].status1=STATUS1_POISON;break;
        case 2:gBattleMons[actor].ability=ABILITY_VITAL_SPIRIT;break;
        case 3:gBattleMons[actor].ability=ABILITY_INSOMNIA;break;
        case 4:gBattleMons[actor^1].status2=STATUS2_UPROAR;break;
        case 5:gBattleMons[actor].status2=STATUS2_UPROAR;break;
        case 6:gBattleMons[actor].ability=ABILITY_SOUNDPROOF;gBattleMons[0].status2=gBattleMons[1].status2=STATUS2_UPROAR;break;
        case 7:gBattleMons[actor].status2=STATUS2_SUBSTITUTE;break;
        case 8:gBattleMons[actor].status1=STATUS1_SLEEP_TURN(3);break;
        case 9:gBattleMons[actor].status1=STATUS1_TOXIC_POISON;break;
        case 10:gBattleMons[actor].status1=STATUS1_FREEZE;break;
        }
        rng=seed;draws=exec=0;cancelled=emitted=script=0;
        u8 result=yawn();
        printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",actor,ticks,profile,seed,result,
            (gStatuses3[actor]&STATUS3_YAWN)/STATUS3_YAWN_TURN(1),gBattleMons[actor].status1,
            cancelled,emitted,exec,script,battleStruct.turnEffectsTracker,draws,rng,gEffectBattler);
    }
}
