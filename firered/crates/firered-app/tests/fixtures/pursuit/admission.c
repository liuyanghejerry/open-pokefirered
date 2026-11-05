#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef int32_t s32;
enum {B_SIDE_PLAYER=0,B_POSITION_PLAYER_LEFT=0,B_POSITION_OPPONENT_LEFT=1,
      B_POSITION_PLAYER_RIGHT=2,B_POSITION_OPPONENT_RIGHT=3,
      B_ACTION_USE_MOVE=0,B_ACTION_USE_ITEM=1,B_ACTION_SWITCH=2,B_ACTION_TRY_FINISH=11,
      MOVE_PURSUIT=228,STATUS1_SLEEP=7,STATUS1_FREEZE=32,HITMARKER_ATTACKSTRING_PRINTED=1024};
static u8 gMultiHitCounter,gBattlerAttacker,gBattlerTarget,gCurrMovePos,gChosenMovePos;
static u8 gChosenActionByBattler[4],gBattlerByTurnOrder[4],gActionsByTurnOrder[4],gBattlersCount=4;
static u16 gChosenMoveByBattler[4],gCurrentMove;
static u32 gHitMarker;
static struct {u32 status1;u16 hp;} gBattleMons[4];
static struct {u8 truantCounter;} gDisableStructs[4];
static struct {u8 moveTarget[4],chosenMovePositions[4];} state,*gBattleStruct=&state;
static struct {u8 animTurn;} gBattleScripting;
static const u8 script[8]={0},jump[1]={0},*gBattlescriptCurrInstr;
#define T1_READ_PTR(p) jump
static u8 GetBattlerSide(u8 b){return b&1;}
static u8 GetBattlerAtPosition(u8 p){return p;}
#include "admission.inc"
int main(void){
 for(int actor=0;actor<4;actor++)for(int test=0;test<16;test++){
  memset(&state,0,sizeof(state));memset(gDisableStructs,0,sizeof(gDisableStructs));
  const u8 order[4]={2,0,3,1};memcpy(gBattlerByTurnOrder,order,4);
  gBattlerAttacker=actor;gCurrMovePos=gChosenMovePos=7;gCurrentMove=1;gHitMarker=1024|32;gBattleScripting.animTurn=9;
  for(int i=0;i<4;i++){
   gChosenActionByBattler[i]=gActionsByTurnOrder[i]=0;gChosenMoveByBattler[i]=MOVE_PURSUIT;
   state.moveTarget[i]=actor;state.chosenMovePositions[i]=3-i;gBattleMons[i].status1=0;gBattleMons[i].hp=100;
  }
  int right=(actor&1)?2:3,left=right^2;
  switch(test){
   case 1:gBattleMons[right].status1=3;break;
   case 2:gBattleMons[right].status1=32;break;
   case 3:gBattleMons[right].status1=64;break;
   case 4:gDisableStructs[right].truantCounter=1;break;
   case 5:state.moveTarget[right]=actor^2;break;
   case 6:gChosenMoveByBattler[right]=33;break;
   case 7:gChosenActionByBattler[right]=B_ACTION_SWITCH;break;
   case 8:gChosenActionByBattler[right]=B_ACTION_USE_ITEM;break;
   case 9:gBattleMons[actor].hp=0;break;
   case 10:gBattleMons[right].hp=0;break;
   /* 11: zero PP; 12: confusion/flinch have no tested register here. */
   case 13:gBattleMons[left].status1=1;break;
   case 14:gBattleMons[left].status1=1;gBattleMons[right].status1=1;break;
  }
  int sequence=0;
  for(gMultiHitCounter=2;gMultiHitCounter;gMultiHitCounter--){
   gBattlescriptCurrInstr=script;Cmd_jumpifnopursuitswitchdmg();
   if(gBattlescriptCurrInstr==script+5){sequence=sequence*10+gBattlerTarget+1;if(test==15)gBattleMons[actor].hp=0;}
  }
  int mask=0;for(int i=0;i<4;i++)if(gActionsByTurnOrder[i]==B_ACTION_TRY_FINISH)mask|=1<<order[i];
  printf("%d,%d,%d,%d,%u,%u,%u,%u\n",actor,test,sequence,mask,gBattlerTarget,gCurrMovePos,gCurrentMove,gHitMarker);
 }
}
