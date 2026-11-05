#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;
#include "constants.h"
static u8 sTrainerBattleMode;static u16 gTrainerBattleOpponent_A;
static u8 spec, mapvars, ql;static unsigned events[8],count;
static const u8 sOrdinaryNoIntroBattleParams[]={1},sDoubleBattleParams[]={2},sContinueScriptBattleParams[]={3},sContinueScriptDoubleBattleParams[]={4},sOrdinaryBattleParams[]={5},sEarlyRivalBattleParams[]={6};
static const u8 EventScript_DoNoIntroTrainerBattle[]={1},EventScript_TryDoDoubleTrainerBattle[]={2},EventScript_TryDoNormalTrainerBattle[]={3},EventScript_TryDoDoubleRematchBattle[]={4},EventScript_TryDoRematchBattle[]={5};
static void InitTrainerBattleVariables(void){events[count++]=1;gTrainerBattleOpponent_A=0;}
static u8 TrainerBattleLoadArg8(const u8 *data){return data[0];}
static void TrainerBattleLoadArgs(const u8 *params,const u8 *data){(void)data;events[count++]=2;spec=params[0];gTrainerBattleOpponent_A=42;}
static void SetMapVarsToTrainer(void){events[count++]=3;++mapvars;}
static void QL_FinishRecordingScene(void){events[count++]=4;++ql;}
static u16 GetRematchTrainerId(u16 id){events[count++]=5;return id+1000;}
#include "original-configure.c"
int main(void){for(unsigned mode=0;mode<11;++mode){u8 data[]={mode==10?255:mode};count=spec=mapvars=ql=0;const u8 *entry=BattleSetup_ConfigureTrainerBattle(data);printf("{\"mode\":%u,\"entry\":%u,\"parameter_spec\":%u,\"mapvars\":%u,\"quest_log_finish\":%u,\"opponent\":%u,\"calls\":[",data[0],entry[0],spec,mapvars,ql,gTrainerBattleOpponent_A);for(unsigned i=0;i<count;++i)printf("%s%u",i?",":"",events[i]);puts("]}");}return 0;}
