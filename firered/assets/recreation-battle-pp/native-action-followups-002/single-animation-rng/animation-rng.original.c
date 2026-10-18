#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef int8_t s8; typedef int16_t s16;
#define TRUE 1
#define DISPLAY_WIDTH 240
#define B_SIDE_PLAYER 0
#define BATTLER_COORD_X 0
#define BATTLER_COORD_Y 1
#define RAND_MULT 1103515245
#define ISO_RANDOMIZE1(val)(RAND_MULT * (val) + 24691)
struct Sprite {s16 x,y,x2,y2,data[8];u8 subpriority,invisible;struct {u16 tileNum;} oam;void (*callback)(struct Sprite *);};
struct SpriteTemplate {int ignored;};
static struct Sprite gSprites[64];
static struct SpriteTemplate gMiniTwinklingStarSpriteTemplate,gGreenStarSpriteTemplate;
static u8 gBattleAnimAttacker;static s16 gBattleAnimArgs[8];static u32 gRngValue;static unsigned calls,created,destroyed;
static void AnimWishStar(struct Sprite *);static void AnimWishStar_Step(struct Sprite *);
static void AnimMiniTwinklingStar(struct Sprite *);static void AnimGreenStar(struct Sprite *);
static void AnimMiniTwinklingStar_Step(struct Sprite *s){(void)s;} /* assigned only; not an RNG leaf */
static void AnimGreenStar_Callback(struct Sprite *s){(void)s;} /* assigned only; not an RNG leaf */
static void AnimGreenStar_Step1(struct Sprite *s){(void)s;} /* assigned only; not an RNG leaf */
static u8 GetBattlerSide(u8 b){return b;}
static s16 GetBattlerSpriteCoord(u8 b,int coord){(void)b;return coord==BATTLER_COORD_X?120:80;}
static void DestroyAnimSprite(struct Sprite *s){(void)s;destroyed=1;}
static void StartSpriteAnim(struct Sprite *s,u8 n){(void)s;(void)n;}
static u8 CreateSprite(const struct SpriteTemplate *t,s16 x,s16 y,u8 rank){(void)t;u8 id=++created;gSprites[id].x=x;gSprites[id].y=y;gSprites[id].subpriority=rank;return id;}
static u8 CreateSpriteAndAnimate(const struct SpriteTemplate *t,s16 x,s16 y,u8 rank){u8 id=CreateSprite(t,x,y,rank);AnimMiniTwinklingStar(&gSprites[id]);return id;}
#define Random OriginalRandom
u16 Random(void)
{
    gRngValue = ISO_RANDOMIZE1(gRngValue);
    return gRngValue >> 16;
}
#undef Random
static u16 Random(void){calls++;return OriginalRandom();}
static void AnimWishStar(struct Sprite *sprite)
{
    if (GetBattlerSide(gBattleAnimAttacker) != B_SIDE_PLAYER)
        sprite->x = -16;
    else
        sprite->x = DISPLAY_WIDTH + 16;

    sprite->y = 0;
    sprite->callback = AnimWishStar_Step;
}

static void AnimWishStar_Step(struct Sprite *sprite)
{
    u32 newX;

    sprite->data[0] += 72;
    if (GetBattlerSide(gBattleAnimAttacker) != B_SIDE_PLAYER)
        sprite->x2 = sprite->data[0] >> 4;
    else
        sprite->x2 = -(sprite->data[0] >> 4);

    sprite->data[1] += 16;
    sprite->y2 += sprite->data[1] >> 8;

    if (++sprite->data[2] % 3 == 0)
    {
        CreateSpriteAndAnimate(
            &gMiniTwinklingStarSpriteTemplate,
            sprite->x + sprite->x2,
            sprite->y + sprite->y2,
            sprite->subpriority + 1);
    }

    newX = sprite->x + sprite->x2 + 32;
    if (newX > DISPLAY_WIDTH + 64)
        DestroyAnimSprite(sprite);
}

static void AnimMiniTwinklingStar(struct Sprite *sprite)
{
    u8 rand;
    s8 y;

    rand = Random() & 3;
    if (rand == 0)
        sprite->oam.tileNum += 4;
    else
        sprite->oam.tileNum += 5;

    y = Random() & 7;
    if (y > 3)
        y = -y;

    sprite->y2 = y;
    sprite->callback = AnimMiniTwinklingStar_Step;
}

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

int main(void){
 for(u8 side=0;side<2;side++){
  memset(gSprites,0,sizeof gSprites);gBattleAnimAttacker=side;gRngValue=41;calls=created=destroyed=0;
  AnimWishStar(&gSprites[0]);unsigned frames=0;while(!destroyed&&frames<100){AnimWishStar_Step(&gSprites[0]);frames++;}
  printf("{\"move\":\"WISH\",\"side\":%u,\"seed\":41,\"parent_steps\":%u,\"children\":%u,\"rng_calls\":%u,\"rng_state\":%u}\n",side,frames,created,calls,gRngValue);
  memset(gSprites,0,sizeof gSprites);gRngValue=41;calls=created=destroyed=0;gBattleAnimArgs[0]=30;gBattleAnimArgs[1]=640;
  /* Move_MORNING_SUN calls MorningSunStar exactly 15 times; each call initializes its parent once. Child callbacks are reassigned before AnimateSprites. */
  for(int i=0;i<15;i++)AnimGreenStar(&gSprites[0]);
  printf("{\"move\":\"MORNING_SUN\",\"side\":%u,\"seed\":41,\"parents\":15,\"children\":%u,\"rng_calls\":%u,\"rng_state\":%u}\n",side,created,calls,gRngValue);
 }
}
