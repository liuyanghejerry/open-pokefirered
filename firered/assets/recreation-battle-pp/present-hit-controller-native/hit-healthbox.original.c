#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef int16_t s16;
struct Sprite {s16 data[8],x2,y2; void (*callback)(struct Sprite *); int destroyed;};
static struct Sprite gSprites[16];static u8 gHealthboxSpriteIds[4]={4,5,6,7};
static void SpriteCB_HitAnimHealthoxEffect(struct Sprite *sprite);
/* Admitted CreateInvisibleSprite allocates slot0. Scheduler ordering and
 * allocator/PPU are outside this literal callback execution. */
static u8 CreateInvisibleSpriteWithCallback(void (*cb)(struct Sprite *)){gSprites[0].callback=cb;return 0;}
static void DestroySprite(struct Sprite *sprite){sprite->destroyed=1;}
void DoHitAnimHealthboxEffect(u8 battlerId)
{
    u8 spriteId;

    spriteId = CreateInvisibleSpriteWithCallback(SpriteCB_HitAnimHealthoxEffect);
    gSprites[spriteId].data[0] = 1;
    gSprites[spriteId].data[1] = gHealthboxSpriteIds[battlerId];
    gSprites[spriteId].callback = SpriteCB_HitAnimHealthoxEffect;
}

static void SpriteCB_HitAnimHealthoxEffect(struct Sprite *sprite)
{
    u8 r1 = sprite->data[1];

    gSprites[r1].y2 = sprite->data[0];
    sprite->data[0] = -sprite->data[0];
    sprite->data[2]++;
    if (sprite->data[2] == 21)
    {
        gSprites[r1].x2 = 0;
        gSprites[r1].y2 = 0;
        DestroySprite(sprite);
    }
}

static void emit(unsigned actor,unsigned frame){struct Sprite *s=&gSprites[0],*h=&gSprites[gHealthboxSpriteIds[actor]];printf("{\"actor\":%u,\"frame\":%u,\"target_sprite\":%u,\"next_offset\":%d,\"counter\":%d,\"x2\":%d,\"y2\":%d,\"destroyed\":%d}\n",actor,frame,gHealthboxSpriteIds[actor],s->data[0],s->data[2],h->x2,h->y2,s->destroyed);}
int main(void){for(unsigned actor=0;actor<4;actor++){memset(gSprites,0,sizeof gSprites);DoHitAnimHealthboxEffect(actor);emit(actor,0);for(unsigned frame=1;frame<=21;frame++){gSprites[0].callback(&gSprites[0]);emit(actor,frame);}}return 0;}
