#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
typedef uint8_t u8; typedef uint16_t u16; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define SCRIPT_MODE_STOPPED 0
#define SCRIPT_MODE_BYTECODE 1
#define SCRIPT_MODE_NATIVE 2
#define LOCALID_NONE 0
#define asm(...) abort()
struct ScriptContext; typedef bool8 (*ScrCmdFunc)(struct ScriptContext *);
struct ScriptContext {u8 mode; bool8 (*nativePtr)(void); const u8 *scriptPtr; ScrCmdFunc *cmdTable; ScrCmdFunc *cmdTableEnd;};
static const u8 sentinel[]={255}; const u8 *gNullScriptPtr=sentinel;
static struct SaveBlock {struct {u8 mapGroup,mapNum;}location;} save, *gSaveBlock1Ptr=&save;
static u16 sMovingNpcId;static u8 sMovingNpcMapNum,sMovingNpcMapGroup;
static unsigned opcodes,queries;static bool8 finished;
static u16 ScriptReadHalfword(struct ScriptContext *ctx){u16 v=ctx->scriptPtr[0]|ctx->scriptPtr[1]<<8;ctx->scriptPtr+=2;return v;}
static u16 VarGet(u16 value){return value;}
static bool8 ScriptMovement_IsObjectMovementFinished(u8 id,u8 num,u8 group){
 ++queries;if(id!=(u8)sMovingNpcId||num!=7||group!=3)abort();return finished;
}
static bool8 opcode(struct ScriptContext *ctx){(void)ctx;++opcodes;return TRUE;}
#include "original-setup.c"
#include "original-waitmovement.c"
#include "original-run.c"
int main(void){
 ScrCmdFunc table[]={opcode};
 for(unsigned id=0;id<2;++id){
  u8 bytecode[]={id,0,0,0};queries=opcodes=0;finished=FALSE;
  sMovingNpcId=19;save.location.mapGroup=3;save.location.mapNum=7;
  struct ScriptContext c={SCRIPT_MODE_BYTECODE,0,bytecode,table,table+1};
  if(!ScrCmd_waitmovement(&c)||c.mode!=SCRIPT_MODE_NATIVE)return 1;
  if(sMovingNpcId!=(id?id:19))return 2;
  for(unsigned call=0;call<3;++call){
   finished=call!=0;bool8 active=RunScriptCommand(&c);
   printf("{\"operand\":%u,\"call\":%u,\"active\":%u,\"mode\":%u,\"queries\":%u,\"opcodes\":%u,\"moving_id\":%u,\"pc\":%ld}\n",id,call,active,c.mode,queries,opcodes,sMovingNpcId,(long)(c.scriptPtr-bytecode));
   if(opcodes!=(call==2?1u:0u))return 3;
  }
 }
 return 0;
}
