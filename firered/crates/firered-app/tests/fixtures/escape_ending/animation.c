#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef int16_t s16;typedef int32_t s32;
enum{TRUE=1,B_SIDE_PLAYER=0,BATTLER_COORD_X_2=0,BATTLER_COORD_Y_PIC_OFFSET=1,ST_OAM_AFFINE_ON_MASK=1,ST_OAM_AFFINE_OFF=0,
REG_OFFSET_BLDALPHA=0,REG_OFFSET_BLDCNT=1,BLDCNT_TGT2_ALL=0x3f00,BLDCNT_EFFECT_BLEND=0x40,BLDCNT_TGT1_BG1=2,BLDCNT_TGT1_BG2=4};
#define BLDALPHA_BLEND(a,b) ((a)|((b)<<8))
struct Sprite{ s16 data[8],x,y;u8 invisible,inUse;struct{unsigned affineMode,matrixNum;}oam;void(*callback)(struct Sprite*);};
static struct Sprite gSprites[2];
static struct{ s16 data[16];void(*func)(u8);unsigned active;}gTasks[1];
static u8 gBattleAnimAttacker,gBattleAnimTarget,gBattlerSpriteIds[2]={0,1};
static s16 gBattleAnimArgs[8];static unsigned gAnimVisualTaskCount,variant,freed,gpu[2];
static u8 GetBattlerSide(u8 b){return b&1;}
static u8 GetBattlerSpriteBGPriorityRank(u8 b){return b==0?2:1;}
static s16 GetBattlerSpriteCoord(u8 b,u8 c){return c==0?(b==0?48:176):(b==0?80:40);}
static void StartSpriteAffineAnim(struct Sprite*s,unsigned n){variant=n;}
static void FreeOamMatrix(unsigned n){freed++;}
static void DestroySprite(struct Sprite*s){memset(s,0,sizeof(*s));s->x=304;s->y=160;}
static void SetGpuReg(unsigned r,unsigned v){gpu[r]=v;}
static void DestroyAnimVisualTask(u8 t){gTasks[t].active=0;gAnimVisualTaskCount--;}
static void AnimTask_AttackerFadeToInvisible_Step(u8 t);
#include "timer.inc"
#include "cloud.inc"
#include "fade.inc"
int main(void){const s16 clouds[][4]={{0,32,28,30},{2,12,20,30},{2,-28,4,30},{2,14,-20,30},{3,4,4,30},{3,-14,18,46},{3,14,-14,46},{3,-12,-10,46},{3,14,14,46},{3,0,0,46}};
 for(unsigned side=0;side<2;side++)for(unsigned c=0;c<10;c++){
  memset(gSprites,0,sizeof(gSprites));struct Sprite*s=&gSprites[0];s->inUse=1;s->oam.affineMode=3;
  for(unsigned i=0;i<4;i++){gBattleAnimArgs[i]=clouds[c][i];}
  gBattleAnimAttacker=gBattleAnimTarget=side;gAnimVisualTaskCount=1;freed=0;
  AnimSmokeBallEscapeCloud(s);
  for(unsigned f=0;f<50;f++){
   if(f)DestroyAnimSpriteAfterTimer(s);
   printf("0,%u,%u,%u,%d,%d,%d,%u,%u,%u,%u\n",side,c,f,s->x,s->y,s->data[0],s->inUse,variant,freed,gAnimVisualTaskCount);
   if(!s->inUse)break;
  }assert(freed==1&&gAnimVisualTaskCount==0);
 }
 for(unsigned side=0;side<2;side++){
  memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));gTasks[0].active=1;gBattleAnimAttacker=side;gBattleAnimArgs[0]=2;gAnimVisualTaskCount=1;
  AnimTask_AttackerFadeToInvisible(0);
  for(unsigned f=0;f<60;f++){
   if(f)AnimTask_AttackerFadeToInvisible_Step(0);
   printf("1,%u,%u,%u,%u,%u,%d,%d,%d,%u\n",side,f,gpu[0],gpu[1],gTasks[0].active,gTasks[0].data[0],gTasks[0].data[1],gTasks[0].data[2],gSprites[side].invisible);
   if(!gTasks[0].active)break;
  }assert(!gTasks[0].active&&gAnimVisualTaskCount==0);
 }
}
