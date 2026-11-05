#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define MAX_BATTLERS_COUNT 4
#define Q_8_8(x) ((s16)((x)*256))
#define ST_OAM_AFFINE_ON_MASK 1
#define BATTLE_TYPE_OLD_MAN_TUTORIAL 0x200
#define FEMALE 1
#define B_POSITION_PLAYER_LEFT 0
#define B_POSITION_OPPONENT_LEFT 1
#define SE_BALL_THROW 54
struct UCoords8{u8 x,y;};
#include "original-tables.h"
#include "original-items.h"
#include "original-macros.h"
struct Sprite;typedef void(*Callback)(struct Sprite*);
struct Sprite{Callback callback;s16 x,y,x2,y2,data[8];s8 centerToCornerVecX;bool8 inUse,invisible,animBeginning,animEnded,animPaused;u8 animCmdIndex,animLoopCounter,animNum,animDelayCounter;struct{u8 affineMode;u16 tileNum;}oam;bool8 usingSheet;u16 sheetTileStart;void*images;const union AnimCmd*const*anims;s16 copied;u8 subpriority;};
struct Task{void(*func)(u8);s16 data[16];bool8 active;};
struct SpriteTemplate{u8 ball;};static const struct SpriteTemplate gBallSpriteTemplates[12]={{0},{1},{2},{3},{4},{5},{6},{7},{8},{9},{10},{11}};
static struct Sprite gSprites[4];static struct Task gTasks[3];static u8 gBattlerSpriteIds[4]={0,1,0,0},gBattleAnimTarget=1;static u16 gLastUsedItem=ITEM_SAFARI_BALL;static u32 gBattleTypeFlags;static struct{u8 playerGender;}save;static __typeof__(save)*gSaveBlock2Ptr=&save;static u8 throws,resets,destroys,created_ball;
#include "original-prototypes.h"
static void bad_sprite(struct Sprite*s){(void)s;abort();}
static void(*sAnimCmdFuncs[])(struct Sprite*)={bad_sprite,bad_sprite,AnimCmd_end,AnimCmd_frame};
static void SpriteCallbackDummy(struct Sprite*s){(void)s;}
static void SpriteCB_Idle(struct Sprite*s){(void)s;}
static void SpriteCB_ThrowBall_Init(struct Sprite*s){(void)s;abort();}
static u8 GetBattlerAtPosition(u8 pos){assert(pos<=1);return pos;}
static u8 GetBattlerSpriteSubpriority(u8 b){assert(b==1);return 40;}
static u8 GetBattlerSpriteCoord(u8 b,u8 c){assert(b==1&&(c==BATTLER_COORD_X||c==BATTLER_COORD_Y));return c==BATTLER_COORD_X?176:40;}
static u8 CreateSprite(const struct SpriteTemplate*t,s16 x,s16 y,u8 sub){assert(!gSprites[2].inUse);created_ball=t->ball;gSprites[2]=(struct Sprite){.x=x,.y=y,.subpriority=sub,.inUse=TRUE};return 2;}
static u8 CreateTask(void(*func)(u8),u8 priority){assert(priority==10&&!gTasks[1].active);gTasks[1]=(struct Task){.func=func,.active=TRUE};resets++;return 1;}
static void DestroyTask(u8 id){assert(id==1&&gTasks[id].active);gTasks[id].active=FALSE;destroys++;}
static void DestroyAnimVisualTask(u8 id){(void)id;abort();}
static void PlaySE12WithPanning(u16 id,s8 pan){assert(id==SE_BALL_THROW&&pan==0);throws++;}
static void SetSpriteOamFlipBits(struct Sprite*s,u8 h,u8 v){(void)s;assert(!h&&!v);}
static void RequestSpriteFrameImageCopy(s16 frame,u16 tile,void*images){(void)tile;struct Sprite*s=images;assert(s==gSprites);s->copied=frame;}
#include "original-functions.c"
static const char*pcb(Callback c){if(c==SpriteCB_PlayerThrowInit)return "Init";if(c==SpriteCB_PlayerThrowUpdate)return "Update";if(c==SpriteCB_Idle)return "Idle";abort();}
static void emit(u8 gender,u8 frame){struct Sprite*p=gSprites,*b=&gSprites[2];printf("{\"gender\":%u,\"frame\":%u,\"player\":{\"callback\":\"%s\",\"cmd\":%u,\"delay\":%u,\"beginning\":%u,\"ended\":%u,\"image\":%d,\"corner\":%d},\"ball\":{\"x\":%d,\"y\":%d,\"subpriority\":%u,\"kind\":%u,\"data\":[",gender,frame,pcb(p->callback),p->animCmdIndex,p->animDelayCounter,p->animBeginning,p->animEnded,p->copied,p->centerToCornerVecX,b->x,b->y,b->subpriority,created_ball);for(int i=0;i<8;i++)printf("%s%d",i?",":"",b->data[i]);printf("]},\"release_wait\":%u,\"reset_active\":%u,\"throws\":%u,\"resets\":%u,\"destroys\":%u}\n",gTasks[0].func==AnimTask_ThrowBallSpecial_PlaySfx,gTasks[1].active,throws,resets,destroys);}
int main(void){assert(sizeof(union AnimCmd)==4);for(u8 gender=0;gender<2;gender++){
 memset(gSprites,0,sizeof gSprites);memset(gTasks,0,sizeof gTasks);save.playerGender=gender;throws=resets=destroys=created_ball=0;
 gSprites[0]=(struct Sprite){.x=80,.y=80,.centerToCornerVecX=-32,.inUse=TRUE,.callback=SpriteCB_Idle,.anims=gender?sBackAnims_Leaf:sBackAnims_Red,.animBeginning=TRUE,.images=gSprites};
 BeginAnim(gSprites);ContinueAnim(gSprites);gSprites[1].inUse=TRUE;gTasks[0].active=TRUE;AnimTask_ThrowBallSpecial(0);emit(gender,0);
 for(u8 f=1;f<=85;f++){
  struct Sprite*p=gSprites;p->callback(p);if(p->animBeginning)BeginAnim(p);else ContinueAnim(p);
  /* Projectile is deliberately not dispatched in this entry/reset witness. */
  for(u8 id=0;id<3;id++)if(gTasks[id].active)gTasks[id].func(id);
  emit(gender,f);
 }
 assert(throws==1&&resets==1&&destroys==1);
}return 0;}
