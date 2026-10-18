/* Declared scalar host input and JSON observation, not a whole script VM. */
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;
static u8 gMoveResultFlags,gActiveBattler,gCurrentActionFuncId,gCurrentTurnActionNumber,gBattlersCount;
#define B_ACTION_EXEC_SCRIPT               10
#define B_ACTION_TRY_FINISH                11
#define B_ACTION_FINISHED                  12

static void Cmd_end(void)
{
    gMoveResultFlags = 0;
    gActiveBattler = 0;
    gCurrentActionFuncId = B_ACTION_TRY_FINISH;
}

static void Cmd_end2(void)
{
    gActiveBattler = 0;
    gCurrentActionFuncId = B_ACTION_TRY_FINISH;
}

static void Cmd_finishaction(void)
{
    gCurrentActionFuncId = B_ACTION_FINISHED;
}

static void Cmd_finishturn(void)
{
    gCurrentActionFuncId = B_ACTION_FINISHED;
    gCurrentTurnActionNumber = gBattlersCount;
}
static void state(void) {
 printf("{\"flags\":%u,\"active\":%u,\"action\":%u,\"turn\":%u,\"count\":%u}",gMoveResultFlags,gActiveBattler,gCurrentActionFuncId,gCurrentTurnActionNumber,gBattlersCount);
}
int main(void) {
 const char *names[]={"end","end2","finishaction","finishturn"};
 void(*const commands[])(void)={Cmd_end,Cmd_end2,Cmd_finishaction,Cmd_finishturn};
 const u8 counts[]={1,2,4},flags[]={0,9,255};
 for(unsigned command=0;command<4;command++)for(unsigned actor=0;actor<4;actor++)for(unsigned f=0;f<3;f++)for(unsigned c=0;c<3;c++)for(unsigned turn=0;turn<=counts[c];turn++) {
  if(turn!=0&&turn!=counts[c]-1&&turn!=counts[c])continue;
  gMoveResultFlags=flags[f];gActiveBattler=actor;gCurrentActionFuncId=B_ACTION_EXEC_SCRIPT;gCurrentTurnActionNumber=turn;gBattlersCount=counts[c];
  printf("{\"command\":\"%s\",\"actor\":%u,\"before\":",names[command],actor);state();commands[command]();printf(",\"after\":");state();puts("}");
 }
 return 0;
}
