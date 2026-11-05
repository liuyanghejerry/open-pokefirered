#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef int16_t s16;
#define ANIM_ATTACKER 0
#define B_SIDE_PLAYER 0
struct Task {s16 data[16];void(*func)(u8);int active;}gTasks[16];
s16 gBattleAnimArgs[8];u8 gBattleAnimAttacker,gBattleAnimTarget;
static int prepared,reset,rot,offset_calls;
static u8 GetAnimBattlerSpriteId(u8 b){assert(b==0);return 3;}
static u8 GetBattlerSide(u8 b){return b&1;}
static void PrepareBattlerSpriteForRotScale(u8 s,u8 mode){assert(s==3&&mode==0);prepared++;}
static void SetSpriteRotScale(u8 s,s16 x,s16 y,uint16_t r){assert(s==3&&x==256&&y==256);rot=(s16)r;}
static void SetBattlerSpriteYOffsetFromRotation(u8 s){assert(s==3);offset_calls++;}
static void ResetSpriteRotScale(u8 s){assert(s==3);rot=0;reset++;}
static void DestroyAnimVisualTask(u8 t){gTasks[t].active=0;}
static void AnimTask_RotateMonSpriteToSide_Step(u8);
#include "original-functions.c"
static void dump(int actor,int frames,int delta,int mode,int frame){printf("{\"actor\":%d,\"frames\":%d,\"delta\":%d,\"mode\":%d,\"frame\":%d,\"active\":%d,\"rotation\":%d,\"prepared\":%d,\"reset\":%d,\"offset_calls\":%d,\"data\":[",actor,frames,delta,mode,frame,gTasks[0].active,rot,prepared,reset,offset_calls);for(int i=0;i<16;i++)printf("%s%d",i?",":"",gTasks[0].data[i]);puts("]}");}
int main(void){for(int actor=0;actor<2;actor++)for(int n=0;n<3;n++)for(int mode=0;mode<3;mode++){int frames=n==2?8:16,delta=n==0?96:n==1?-96:136;memset(gTasks,0,sizeof gTasks);memset(gBattleAnimArgs,0,sizeof gBattleAnimArgs);prepared=reset=rot=offset_calls=0;gBattleAnimAttacker=gBattleAnimTarget=actor;gBattleAnimArgs[0]=frames;gBattleAnimArgs[1]=delta;gBattleAnimArgs[3]=mode;gTasks[0].active=1;AnimTask_RotateMonToSideAndRestore(0);dump(actor,frames,delta,mode,0);for(int f=1;gTasks[0].active;f++){assert(f<100);gTasks[0].func(0);dump(actor,frames,delta,mode,f);}}return 0;}
