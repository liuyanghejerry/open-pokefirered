#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
typedef uint8_t u8; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define SCRIPT_MODE_STOPPED 0
#define SCRIPT_MODE_BYTECODE 1
#define SCRIPT_MODE_NATIVE 2
/* Only the unreachable null-script ARM HALT leaf is a host stub. */
#define asm(...) abort()
struct ScriptContext; typedef bool8 (*ScrCmdFunc)(struct ScriptContext *);
struct ScriptContext {u8 mode; bool8 (*nativePtr)(void); const u8 *scriptPtr; ScrCmdFunc *cmdTable; ScrCmdFunc *cmdTableEnd;};
static const u8 sentinel[]={255}; const u8 *gNullScriptPtr=sentinel;
static unsigned predicates,opcodes; static bool8 ready;
static bool8 predicate(void){++predicates;return ready;}
static bool8 opcode(struct ScriptContext *ctx){(void)ctx;++opcodes;return TRUE;}
#include "original-function.c"
int main(void){
 const u8 bytecode[]={0,0,0}; ScrCmdFunc table[]={opcode};
 for(unsigned result=0;result<2;++result){
  predicates=opcodes=0;ready=result;
  struct ScriptContext c={SCRIPT_MODE_NATIVE,predicate,bytecode,table,table+1};
  for(unsigned call=0;call<2;++call){
   bool8 active=RunScriptCommand(&c);
   printf("{\"predicate_result\":%u,\"call\":%u,\"active\":%u,\"mode\":%u,\"predicates\":%u,\"opcodes\":%u,\"pc\":%ld}\n",result,call,active,c.mode,predicates,opcodes,(long)(c.scriptPtr-bytecode));
   if(call==0 && opcodes!=0)return 1;
   if(result && call==1 && opcodes!=1)return 2;
   if(!result && opcodes!=0)return 3;
  }
 }
 return 0;
}
