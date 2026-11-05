#include <assert.h>
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
enum { BUFFER_A, MSG_DISPLAY=7, BS_OPPONENT1=12, B_ANIM_SILPH_SCOPED=25,
       B_ANIM_STATS_CHANGE=1, B_ANIM_SNATCH_MOVE=17, B_ANIM_SUBSTITUTE_FADE=2,
       B_ANIM_RAIN_CONTINUES=10, B_ANIM_SUN_CONTINUES=11, B_ANIM_SANDSTORM_CONTINUES=12, B_ANIM_HAIL_CONTINUES=13,
       HITMARKER_NO_ANIMATIONS=128, STATUS3_SEMI_INVULNERABLE=1, B_ACTION_TRY_FINISH=11, B_ACTION_FINISHED=12 };
static const u8 program[]={0x39,32,0,0x10,124,1,0x3a,0x45,BS_OPPONENT1,B_ANIM_SILPH_SCOPED,0,0,0,0,0x39,32,0,0x10,125,1,0x12,64,0,0x3d};
static const u8 *gBattlescriptCurrInstr=program;
static unsigned gPauseCounterBattle,gBattleControllerExecFlags,gActiveBattler,gBattlerAttacker,gCurrentActionFuncId,gHitMarker,gStatuses3[2];
static u8 gBattleCommunication[8];
static u16 argument;
static unsigned busy,command;
static void Returned(void) {}
static void (*gBattleMainFunc)(void);
struct Stack {unsigned size; void (*function[1])(void);};
static struct Stack stack;
static struct Resources {struct Stack *battleCallbackStack;} resources={&stack},*gBattleResources=&resources;
static const u8 BattleScript_Pausex20[]={0};
#define T2_READ_16(p) ((u16)((p)[0]|((p)[1]<<8)))
#define T2_READ_PTR(p) ((void)(p),&argument)
static void PrepareStringBattle(u16 id,u8 b) {assert(b==0&&(id==380||id==381));command=id;gBattleControllerExecFlags=1;busy=id==380?7:19;}
static u8 GetBattlerForBattleScript(u8 b) {assert(b==BS_OPPONENT1);return 1;}
static void BtlController_EmitBattleAnimation(u8 buffer,u8 anim,u16 arg) {assert(buffer==0&&anim==25&&arg==0);command=25;busy=100;}
static void MarkBattlerForControllerExec(u8 b) {gBattleControllerExecFlags|=1u<<b;}
static void BattleScriptPush(const u8 *p) {(void)p;assert(0);}
#include "commands.inc"
static void (*gBattleScriptingCommandsTable[256])(void)={
    [0x39]=Cmd_pause,[0x10]=Cmd_printstring,[0x3a]=Cmd_waitstate,[0x45]=Cmd_playanimation,[0x12]=Cmd_waitmessage,[0x3d]=Cmd_end2};
#include "callback.inc"
static unsigned pc(void) {
    if(gCurrentActionFuncId==B_ACTION_TRY_FINISH)return 8;
    static const unsigned offsets[]={0,3,6,7,14,17,20,23};
    for(unsigned i=0;i<8;i++)if(gBattlescriptCurrInstr-program==offsets[i])return i;
    assert(0);return 99;
}
int main(void) {
    for(unsigned no_animations=0;no_animations<2;no_animations++) {
        gHitMarker=no_animations?HITMARKER_NO_ANIMATIONS:0;gBattlescriptCurrInstr=program;gPauseCounterBattle=0;
        gCurrentActionFuncId=gBattlerAttacker=0;gBattleCommunication[MSG_DISPLAY]=0;
        gBattleControllerExecFlags=1;busy=10;stack=(struct Stack){.size=1,.function={Returned}};
        gBattleMainFunc=RunBattleScriptCommands_PopCallbacksStack;
        for(unsigned frame=0;frame<400;frame++) {
            command=0;gBattleMainFunc();
            printf("S,%u,%u,%u,%u,%u,%u,%u\n",no_animations,frame,pc(),gPauseCounterBattle,gBattleControllerExecFlags,command,gBattleMainFunc==Returned);
            if(gBattleMainFunc==Returned)break;
            if(busy&&!--busy)gBattleControllerExecFlags=0;
        }
        assert(gBattleMainFunc==Returned);
    }
}
