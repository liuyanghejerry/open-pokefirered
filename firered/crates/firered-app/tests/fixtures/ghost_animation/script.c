#include <assert.h>
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;
enum{BUFFER_A,MSG_DISPLAY=7,BS_ATTACKER=1,B_ANIM_MON_SCARED=23,B_ANIM_GHOST_GET_OUT=24,
B_ANIM_STATS_CHANGE=1,B_ANIM_SNATCH_MOVE=17,B_ANIM_SUBSTITUTE_FADE=2,B_ANIM_SILPH_SCOPED=25,
B_ANIM_RAIN_CONTINUES=10,B_ANIM_SUN_CONTINUES=11,B_ANIM_SANDSTORM_CONTINUES=12,B_ANIM_HAIL_CONTINUES=13,
HITMARKER_NO_ANIMATIONS=128,STATUS3_SEMI_INVULNERABLE=1};
static const u8 scared[]={0x10,122,1,0x12,64,0,0x45,1,23,1,0,0,0,0x28,2,0,0,0};
static const u8 getout[]={0x10,123,1,0x45,1,24,1,0,0,0,0x28,2,0,0,0};
static const u8 BattleScript_Pausex20[]={0x39,32,0,0x3c},BattleScript_MoveEnd[]={0};
static const u8 *gBattlescriptCurrInstr,*saved;
static unsigned gPauseCounterBattle,gBattleControllerExecFlags,gActiveBattler,gBattlerAttacker,gHitMarker,gStatuses3[2],busy,command;
static u8 gBattleCommunication[8];static u16 argument;
#define T2_READ_16(p) ((u16)((p)[0]|((p)[1]<<8)))
static const void*read_pointer(const u8*p){assert(p[0]==1||p[0]==2);return p[0]==1?(const void*)&argument:(const void*)BattleScript_MoveEnd;}
#define T2_READ_PTR(p) read_pointer(p)
static void PrepareStringBattle(u16 id,u8 b){assert(b==gBattlerAttacker&&(id==378||id==379));command=id;gBattleControllerExecFlags=1u<<b;busy=7;}
static u8 GetBattlerForBattleScript(u8 b){assert(b==BS_ATTACKER);return gBattlerAttacker;}
static void BtlController_EmitBattleAnimation(u8 b,u8 anim,u16 arg){assert(b==BUFFER_A&&arg==0&&(anim==23||anim==24));command=anim;busy=30;}
static void MarkBattlerForControllerExec(u8 b){gBattleControllerExecFlags|=1u<<b;}
static void BattleScriptPush(const u8*p){saved=p;}
static void BattleScriptPop(void){gBattlescriptCurrInstr=saved;}
#include "commands.inc"
static void(*gBattleScriptingCommandsTable[256])(void)={[0x10]=Cmd_printstring,[0x12]=Cmd_waitmessage,[0x45]=Cmd_playanimation,[0x39]=Cmd_pause,[0x3c]=Cmd_return,[0x28]=Cmd_goto};
#include "dispatch.inc"
static unsigned pc(void){if(gBattlescriptCurrInstr==BattleScript_MoveEnd)return 6;switch(*gBattlescriptCurrInstr){case 0x10:return 0;case 0x12:return 1;case 0x45:return 2;case 0x39:return 3;case 0x3c:return 4;case 0x28:return 5;}assert(0);return 99;}
int main(void){for(unsigned player=0;player<2;player++)for(unsigned off=0;off<2;off++)for(unsigned semi=0;semi<2;semi++){
 gBattlescriptCurrInstr=player?scared:getout;gPauseCounterBattle=gBattleControllerExecFlags=busy=0;gBattlerAttacker=1-player;gHitMarker=off?HITMARKER_NO_ANIMATIONS:0;gStatuses3[gBattlerAttacker]=semi?STATUS3_SEMI_INVULNERABLE:0;gBattleCommunication[MSG_DISPLAY]=0;
 for(unsigned frame=0;frame<200;frame++){command=0;RunBattleScriptCommands();unsigned done=gBattlescriptCurrInstr==BattleScript_MoveEnd;
 printf("%u,%u,%u,%u,%u,%u,%u,%u,%u\n",player,off,semi,frame,pc(),gPauseCounterBattle,gBattleControllerExecFlags,command,done);
 if(done)break;
 if(busy&&!--busy)gBattleControllerExecFlags=0;
 }
 assert(gBattlescriptCurrInstr==BattleScript_MoveEnd);
}}
