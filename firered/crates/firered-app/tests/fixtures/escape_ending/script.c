#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;
enum{BUFFER_A,MSG_DISPLAY=7,BS_ATTACKER=1,B_ANIM_SMOKEBALL_ESCAPE=8,
B_ANIM_STATS_CHANGE=1,B_ANIM_SNATCH_MOVE=17,B_ANIM_SUBSTITUTE_FADE=2,B_ANIM_SILPH_SCOPED=25,
B_ANIM_RAIN_CONTINUES=10,B_ANIM_SUN_CONTINUES=11,B_ANIM_SANDSTORM_CONTINUES=12,B_ANIM_HAIL_CONTINUES=13,
HITMARKER_NO_ANIMATIONS=128,STATUS3_SEMI_INVULNERABLE=1,B_ACTION_TRY_FINISH=9,B_ACTION_FINISHED=12,
B_SIDE_PLAYER=0,SPECIES_NONE=0,BATTLE_TYPE_TRAINER_TOWER=1,BATTLE_TYPE_EREADER_TRAINER=2,
BATTLE_TYPE_OLD_MAN_TUTORIAL=4,BATTLE_TYPE_BATTLE_TOWER=8,BATTLE_TYPE_SAFARI=16,
BATTLE_TYPE_FIRST_BATTLE=32,BATTLE_TYPE_LINK=64,BATTLE_TYPE_TRAINER=128};
static const u8 BattleScript_SmokeBallEscape[]={0x45,1,8,1,0,0,0,0x10,82,1,0x12,64,0,0x3e};
static const u8 BattleScript_RanAwayUsingMonAbility[]={0x10,83,1,0x12,64,0,0x3e};
static const u8 BattleScript_GotAwaySafely[]={0x10,223,0,0x12,64,0,0x3e};
static const u8 BattleScript_Pausex20[]={0x39,32,0,0x3c};
static const u8 *gBattlescriptCurrInstr,*saved;
static unsigned gPauseCounterBattle,gBattleControllerExecFlags,gActiveBattler,gBattlerAttacker,gHitMarker,gStatuses3[2],busy,command;
static unsigned gCurrentActionFuncId,gBattlersCount=2,gBattleTypeFlags,fade,music;
static u8 gBattleCommunication[8];static u16 argument;
static struct{unsigned fleeType;}gProtectStructs[2];
static struct{unsigned species;char nickname[12];}gBattleMons[2];
static struct{unsigned playerMon1Species,playerMon2Species;char playerMon1Name[12],playerMon2Name[12];}gBattleResults;
static void(*gBattleMainFunc)(void),(*gCB2_AfterEvolution)(void);
static void HandleEndTurn_FinishBattle(void);
static void FreeResetData_ReturnToOvOrDoEvolutions(void){}
static void BattleMainCB2(void){}
static unsigned GetBattlerSide(unsigned b){return b&1;}
static void StringCopy(char*d,const char*s){strcpy(d,s);}
static void TrySetQuestLogBattleEvent(void){}
static void ClearRematchStateByTrainerId(void){}
static void BeginFastPaletteFade(unsigned n){fade=n;}
static void FadeOutMapMusic(unsigned n){music=n;}
#define T2_READ_16(p) ((u16)((p)[0]|((p)[1]<<8)))
#define T2_READ_PTR(p) (&argument)
static void PrepareStringBattle(u16 id,u8 b){assert(b==gBattlerAttacker&&(id==223||id==338||id==339));command=id;gBattleControllerExecFlags=1u<<b;busy=7;}
static u8 GetBattlerForBattleScript(u8 b){assert(b==BS_ATTACKER);return gBattlerAttacker;}
static void BtlController_EmitBattleAnimation(u8 b,u8 anim,u16 arg){assert(b==BUFFER_A&&arg==0&&anim==8);command=anim;busy=30;}
static void MarkBattlerForControllerExec(u8 b){gBattleControllerExecFlags|=1u<<b;}
static void BattleScriptPush(const u8*p){saved=p;}
static void BattleScriptPop(void){gBattlescriptCurrInstr=saved;}
#include "commands.inc"
static void(*gBattleScriptingCommandsTable[256])(void)={[0x10]=Cmd_printstring,[0x12]=Cmd_waitmessage,[0x45]=Cmd_playanimation,[0x39]=Cmd_pause,[0x3c]=Cmd_return,[0x3e]=Cmd_end2};
#include "ending.inc"
static unsigned phase(void){if(gCurrentActionFuncId==B_ACTION_TRY_FINISH)return 6;switch(*gBattlescriptCurrInstr){case 0x45:return 0;case 0x39:return 1;case 0x3c:return 2;case 0x10:return 3;case 0x12:return 4;case 0x3e:return 5;}assert(0);return 99;}
int main(void){for(unsigned actor=0;actor<2;actor++)for(unsigned method=0;method<3;method++)for(unsigned off=0;off<2;off++)for(unsigned semi=0;semi<2;semi++){
 gPauseCounterBattle=gBattleControllerExecFlags=busy=fade=music=0;gBattlerAttacker=actor;
 gProtectStructs[0].fleeType=method;gProtectStructs[1].fleeType=0;
 gHitMarker=off?HITMARKER_NO_ANIMATIONS:0;gStatuses3[actor]=semi?STATUS3_SEMI_INVULNERABLE:0;gBattleCommunication[MSG_DISPLAY]=0;
 HandleEndTurn_RanFromBattle();assert(gBattleMainFunc==HandleEndTurn_FinishBattle);
 for(unsigned frame=0;frame<300;frame++){
  command=0;HandleEndTurn_FinishBattle();
  printf("%u,%u,%u,%u,%u,%u,%u,%u,%u\n",actor,method,off,semi,frame,phase(),gPauseCounterBattle,gBattleControllerExecFlags,command);
  if(gCurrentActionFuncId==B_ACTION_TRY_FINISH)break;
  if(busy&&!--busy)gBattleControllerExecFlags=0;
 }
 assert(gCurrentActionFuncId==B_ACTION_TRY_FINISH);HandleEndTurn_FinishBattle();assert(fade==3&&music==5&&gBattleMainFunc==FreeResetData_ReturnToOvOrDoEvolutions&&gCB2_AfterEvolution==BattleMainCB2);
}}
