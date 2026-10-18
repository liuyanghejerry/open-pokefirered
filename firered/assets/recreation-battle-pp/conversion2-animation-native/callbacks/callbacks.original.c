// Literal original callback bodies follow; host leaves are declared separately.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
typedef uint8_t u8;typedef int16_t s16;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define B_SIDE_PLAYER 0
#define BATTLER_COORD_X 0
#define BATTLER_COORD_Y 1
#define BATTLER_COORD_X_2 2
#define BATTLER_COORD_Y_PIC_OFFSET 3
#define REG_OFFSET_BLDALPHA 0x52
#define BLDALPHA_BLEND(a,b) ((a)|((b)<<8))
#define sTransl_Speed data[0]
#define sTransl_InitX data[1]
#define sTransl_DestX data[2]
#define sTransl_InitY data[3]
#define sTransl_DestY data[4]
struct Sprite;typedef void (*SpriteCallback)(struct Sprite *);
struct Sprite {s16 x,y,x2,y2,data[8];bool8 animPaused,alive;unsigned matrix_frees;SpriteCallback callback;};
struct Task {s16 data[16];bool8 alive;};
static struct Task gTasks[8];static s16 gBattleAnimArgs[8];static u8 gBattleAnimAttacker,gBattleAnimTarget;static unsigned gAnimVisualTaskCount;static u16 alpha;
static const u8 xy[4][4]={{32,96,36,80},{200,48,196,32},{90,104,94,88},{152,40,148,24}};
// Admitted geometry leaves: values are controlled inputs, NOT an original Pokemon picture-position computation.
static u8 GetBattlerSpriteCoord(u8 id,u8 coord){return xy[id][coord];}
static u8 GetBattlerSpriteCoord2(u8 id,u8 coord){return xy[id][coord];}
static u8 GetBattlerSide(u8 id){return id&1;}
// Engine side effects are observed counts; actual OAM allocator/render/image/affine callbacks are NOT executed here.
static void FreeSpriteOamMatrix(struct Sprite*s){s->matrix_frees++;}
static void DestroySprite(struct Sprite*s){s->alive=0;}
static void DestroyTask(u8 id){gTasks[id].alive=0;}
static void SetGpuReg(u16 id,u16 value){assert(id==REG_OFFSET_BLDALPHA);alpha=value;}
void InitSpritePosToAnimTarget(struct Sprite*,bool8);
static void AnimConversion2(struct Sprite*);static void AnimConversion2_Step(struct Sprite*);
void InitAnimLinearTranslation(struct Sprite*);void StartAnimLinearTranslation(struct Sprite*);bool8 AnimTranslateLinear(struct Sprite*);
void AnimTranslateLinear_WithFollowup(struct Sprite*);void StoreSpriteCallbackInData6(struct Sprite*,SpriteCallback);
static void SetCallbackToStoredInData6(struct Sprite*);void DestroyAnimSprite(struct Sprite*);void DestroyAnimVisualTask(u8);
static void AnimConversion2(struct Sprite* sprite)
{
    InitSpritePosToAnimTarget(sprite, FALSE);
    sprite->animPaused = TRUE;
    sprite->data[0] = gBattleAnimArgs[2];
    sprite->callback = AnimConversion2_Step;
}


static void AnimConversion2_Step(struct Sprite* sprite)
{
    if (sprite->data[0])
    {
        sprite->data[0]--;
    }
    else
    {
        sprite->animPaused = FALSE;
        sprite->data[0] = 30;
        sprite->data[2] = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_X_2);
        sprite->data[4] = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_Y_PIC_OFFSET);
        sprite->callback = StartAnimLinearTranslation;
        StoreSpriteCallbackInData6(sprite, DestroyAnimSprite);
    }
}


void AnimTask_Conversion2AlphaBlend(u8 taskId)
{
    if (++gTasks[taskId].data[0] == 4)
    {
        gTasks[taskId].data[0] = 0;
        gTasks[taskId].data[1]++;
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(gTasks[taskId].data[1], 16 - gTasks[taskId].data[1]));
        if (gTasks[taskId].data[1] == 16)
            DestroyAnimVisualTask(taskId);
    }
}


void SetAnimSpriteInitialXOffset(struct Sprite *sprite, s16 xOffset)
{
    u16 attackerX = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_X);
    u16 targetX = GetBattlerSpriteCoord(gBattleAnimTarget, BATTLER_COORD_X);

    if (attackerX > targetX)
    {
        sprite->x -= xOffset;
    }
    else if (attackerX < targetX)
    {
        sprite->x += xOffset;
    }
    else
    {
        if (GetBattlerSide(gBattleAnimAttacker) != B_SIDE_PLAYER)
            sprite->x -= xOffset;
        else
            sprite->x += xOffset;
    }
}


void InitSpritePosToAnimTarget(struct Sprite *sprite, bool8 respectMonPicOffsets)
{
    // Battle anim sprites are automatically created at the anim target's center, which
    // is why there is no else clause for the "respectMonPicOffsets" check.
    if (!respectMonPicOffsets)
    {
        sprite->x = GetBattlerSpriteCoord2(gBattleAnimTarget, BATTLER_COORD_X);
        sprite->y = GetBattlerSpriteCoord2(gBattleAnimTarget, BATTLER_COORD_Y);
    }
    SetAnimSpriteInitialXOffset(sprite, gBattleAnimArgs[0]);
    sprite->y += gBattleAnimArgs[1];
}


void InitAnimLinearTranslation(struct Sprite *sprite)
{
    s32 x = sprite->sTransl_DestX - sprite->sTransl_InitX;
    s32 y = sprite->sTransl_DestY - sprite->sTransl_InitY;
    bool8 movingLeft = x < 0;
    bool8 movingUp = y < 0;
    u16 xDelta = abs(x) << 8;
    u16 yDelta = abs(y) << 8;

    xDelta = xDelta / sprite->sTransl_Speed;
    yDelta = yDelta / sprite->sTransl_Speed;

    if (movingLeft)
        xDelta |= 1;
    else
        xDelta &= ~1;

    if (movingUp)
        yDelta |= 1;
    else
        yDelta &= ~1;

    sprite->data[1] = xDelta;
    sprite->data[2] = yDelta;
    sprite->data[4] = 0;
    sprite->data[3] = 0;
}


void StartAnimLinearTranslation(struct Sprite *sprite)
{
    sprite->sTransl_InitX = sprite->x;
    sprite->sTransl_InitY = sprite->y;
    InitAnimLinearTranslation(sprite);
    sprite->callback = AnimTranslateLinear_WithFollowup;
    sprite->callback(sprite);
}


bool8 AnimTranslateLinear(struct Sprite *sprite)
{
    u16 v1, v2, x, y;

    if (!sprite->data[0])
        return TRUE;
    v1 = sprite->data[1];
    v2 = sprite->data[2];
    x = sprite->data[3];
    y = sprite->data[4];
    x += v1;
    y += v2;
    if (v1 & 1)
        sprite->x2 = -(x >> 8);
    else
        sprite->x2 = x >> 8;

    if (v2 & 1)
        sprite->y2 = -(y >> 8);
    else
        sprite->y2 = y >> 8;
    sprite->data[3] = x;
    sprite->data[4] = y;
    --sprite->data[0];
    return FALSE;
}


void AnimTranslateLinear_WithFollowup(struct Sprite *sprite)
{
    if (AnimTranslateLinear(sprite))
        SetCallbackToStoredInData6(sprite);
}


void StoreSpriteCallbackInData6(struct Sprite *sprite, SpriteCallback callback)
{
    sprite->data[6] = (u32)(callback) & 0xFFFF;
    sprite->data[7] = (u32)(callback) >> 16;
}


static void SetCallbackToStoredInData6(struct Sprite *sprite)
{
    u32 callback = (u16)sprite->data[6] | (sprite->data[7] << 16);
    
    sprite->callback = (SpriteCallback)callback;
}


void DestroyAnimSprite(struct Sprite *sprite)
{
    FreeSpriteOamMatrix(sprite);
    DestroySprite(sprite);
    gAnimVisualTaskCount--;
}


void DestroyAnimVisualTask(u8 taskId)
{
    DestroyTask(taskId);
    gAnimVisualTaskCount--;
}

static const char *cb(SpriteCallback f){if(f==AnimConversion2)return "init";if(f==AnimConversion2_Step)return "wait";if(f==StartAnimLinearTranslation)return "start";if(f==AnimTranslateLinear_WithFollowup)return "linear";if(f==DestroyAnimSprite)return "destroy";assert(0);return "?";}
static void row(unsigned actor,unsigned col,unsigned n,struct Sprite*s){printf("sprite\t%u\t%u\t%u\t%s\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t%u\t%d\t%d\t%d\t%d\t%d\t%d\n",actor,col,n,cb(s->callback),s->x,s->y,s->x2,s->y2,s->animPaused,s->alive,s->matrix_frees,gAnimVisualTaskCount,s->data[0],s->data[1],s->data[2],s->data[3],s->data[4],s->data[5]);}
int main(void){
 assert((uintptr_t)DestroyAnimSprite<=UINT32_MAX); // -no-pie admits the original u32 callback-storage ABI.
 const s16 off[4]={-24,-8,8,24};
 for(unsigned actor=0;actor<4;actor++)for(unsigned i=0;i<16;i++){
  gBattleAnimAttacker=gBattleAnimTarget=actor;gBattleAnimArgs[0]=off[i%4];gBattleAnimArgs[1]=off[i/4];gBattleAnimArgs[2]=60+i*5;gAnimVisualTaskCount=1;
  struct Sprite s={.x=xy[actor][2],.y=xy[actor][3],.alive=1,.callback=AnimConversion2};
  unsigned n=0;row(actor,i,n++,&s);
  while(s.alive){assert(n<250);s.callback(&s);row(actor,i,n++,&s);}
  assert(gAnimVisualTaskCount==0&&s.matrix_frees==1);
 }
 for(unsigned i=0;i<8;i++)gTasks[0].data[i]=0;
 gTasks[0].alive=1;gAnimVisualTaskCount=1;alpha=BLDALPHA_BLEND(0,16);
 printf("alpha\t0\t%d\t%d\t%u\t%u\t%u\n",gTasks[0].data[0],gTasks[0].data[1],alpha,gTasks[0].alive,gAnimVisualTaskCount);
 unsigned n=0;while(gTasks[0].alive){assert(++n<70);AnimTask_Conversion2AlphaBlend(0);printf("alpha\t%u\t%d\t%d\t%u\t%u\t%u\n",n,gTasks[0].data[0],gTasks[0].data[1],alpha,gTasks[0].alive,gAnimVisualTaskCount);}
}
