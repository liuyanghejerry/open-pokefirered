#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int16_t s16;
#define TRUE 1
#define FALSE 0
#define BATTLER_COORD_X 0
#define BATTLER_COORD_Y 1
#define RAND_MULT 1103515245
#define ISO_RANDOMIZE1(val)(RAND_MULT*(val)+24691)
struct Sprite {s16 x,y,x2,y2,data[8];u8 subpriority,invisible,variant;void(*callback)(struct Sprite*);};
struct SpriteTemplate {int ignored;};
static struct Sprite gSprites[64];static u8 live[64];static struct SpriteTemplate gGreenStarSpriteTemplate;
static s16 gBattleAnimArgs[8];static u8 gBattleAnimAttacker;static u32 gRngValue;static unsigned calls;
static void AnimGreenStar(struct Sprite*);static void AnimGreenStar_Step1(struct Sprite*);static void AnimGreenStar_Step2(struct Sprite*);static void AnimGreenStar_Callback(struct Sprite*);
static void SpriteCallbackDummy(struct Sprite*s){(void)s;}
static s16 GetBattlerSpriteCoord(u8 b,int c){(void)b;return c==BATTLER_COORD_X?120:80;}
static u8 CreateSprite(const struct SpriteTemplate*t,s16 x,s16 y,u8 rank){(void)t;u8 i=0;while(live[i])i++;live[i]=1;gSprites[i].x=x;gSprites[i].y=y;gSprites[i].subpriority=rank;gSprites[i].callback=AnimGreenStar;return i;}
static void StartSpriteAnim(struct Sprite*s,u8 variant){s->variant=variant;}
static void DestroySprite(struct Sprite*s){live[s-gSprites]=0;}
static void DestroyAnimSprite(struct Sprite*s){DestroySprite(s);}
#define Random OriginalRandom
u16 Random(void)
{
    gRngValue = ISO_RANDOMIZE1(gRngValue);
    return gRngValue >> 16;
}
#undef Random
static u16 Random(void){calls++;return OriginalRandom();}
static void AnimGreenStar(struct Sprite *sprite)
{
    s16 xOffset;
    u8 spriteId1;
    u8 spriteId2;

    xOffset = Random();
    xOffset &= 0x3F;
    if (xOffset > 31)
        xOffset = 32 - xOffset;

    sprite->x = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_X) + xOffset;
    sprite->y = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_Y) + 32;
    sprite->data[1] = gBattleAnimArgs[0];
    sprite->data[2] = gBattleAnimArgs[1];

    spriteId1 = CreateSprite(&gGreenStarSpriteTemplate, sprite->x, sprite->y, sprite->subpriority + 1);
    spriteId2 = CreateSprite(&gGreenStarSpriteTemplate, sprite->x, sprite->y, sprite->subpriority + 1);
    StartSpriteAnim(&gSprites[spriteId1], 1);
    StartSpriteAnim(&gSprites[spriteId2], 2);

    gSprites[spriteId1].data[1] = gBattleAnimArgs[0];
    gSprites[spriteId1].data[2] = gBattleAnimArgs[1];
    gSprites[spriteId2].data[1] = gBattleAnimArgs[0];
    gSprites[spriteId2].data[2] = gBattleAnimArgs[1];
    gSprites[spriteId1].data[7] = -1;
    gSprites[spriteId2].data[7] = -1;
    gSprites[spriteId1].invisible = TRUE;
    gSprites[spriteId2].invisible = TRUE;
    gSprites[spriteId1].callback = AnimGreenStar_Callback;
    gSprites[spriteId2].callback = AnimGreenStar_Callback;

    sprite->data[6] = spriteId1;
    sprite->data[7] = spriteId2;
    sprite->callback = AnimGreenStar_Step1;
}

static void AnimGreenStar_Step1(struct Sprite *sprite)
{
    s16 delta = sprite->data[3] + sprite->data[2];
    
    sprite->y2 -= delta >> 8;
    sprite->data[3] += sprite->data[2];
    sprite->data[3] &= 0xFF;
    if (sprite->data[4] == 0 && sprite->y2 < -8)
    {
        gSprites[sprite->data[6]].invisible = FALSE;
        sprite->data[4]++;
    }

    if (sprite->data[4] == 1 && sprite->y2 < -16)
    {
        gSprites[sprite->data[7]].invisible = FALSE;
        sprite->data[4]++;
    }

    if (--sprite->data[1] == -1)
    {
        sprite->invisible = TRUE;
        sprite->callback = AnimGreenStar_Step2;
    }
}

static void AnimGreenStar_Step2(struct Sprite *sprite)
{
    if (gSprites[sprite->data[6]].callback == SpriteCallbackDummy
     && gSprites[sprite->data[7]].callback == SpriteCallbackDummy)
    {
        DestroySprite(&gSprites[sprite->data[6]]);
        DestroySprite(&gSprites[sprite->data[7]]);
        DestroyAnimSprite(sprite);
    }
}

static void AnimGreenStar_Callback(struct Sprite *sprite)
{
    if (!sprite->invisible)
    {
        s16 delta = sprite->data[3] + sprite->data[2];
        sprite->y2 -= delta >> 8;
        sprite->data[3] += sprite->data[2];
        sprite->data[3] &= 0xFF;
        if (--sprite->data[1] == -1)
        {
            sprite->invisible = TRUE;
            sprite->callback = SpriteCallbackDummy;
        }
    }
}

static void print(unsigned side,unsigned frame){
 printf("{\"side\":%u,\"frame\":%u,\"rng_calls\":%u,\"rng_state\":%u,\"sprites\":[",side,frame,calls,gRngValue);
 for(unsigned i=0;i<3;i++){struct Sprite*s=&gSprites[i];if(i)putchar(',');printf("[%u,%d,%d,%d,%d,%d,%d,%u,%u,%u]",live[i],s->x,s->y,s->y2,s->data[1],s->data[3],s->data[4],s->invisible,s->callback==SpriteCallbackDummy,s->variant);}
 puts("]}");
}
int main(void){for(u8 side=0;side<2;side++){
 memset(gSprites,0,sizeof gSprites);memset(live,0,sizeof live);live[0]=1;gSprites[0].subpriority=2;
 gBattleAnimAttacker=side;gRngValue=41;calls=0;gBattleAnimArgs[0]=30;gBattleAnimArgs[1]=640;
 AnimGreenStar(&gSprites[0]);print(side,0);
 for(unsigned frame=1;frame<=38;frame++){for(unsigned i=0;i<64;i++)if(live[i])gSprites[i].callback(&gSprites[i]);print(side,frame);}
}}
