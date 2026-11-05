#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
#define ANIM_ATTACKER 0
#define BATTLER_COORD_X_2 2
#define BATTLER_COORD_Y_PIC_OFFSET 3
#define ST_OAM_OBJ_NORMAL 0
#define TRUE 1
struct Sprite {int16_t x, y, y2, data[8]; u8 invisible, alive;};
static struct Sprite gSprites[4];
static u8 gBattleAnimAttacker;
static int16_t sx, sy, coord_y;
static u8 matrix;
static u8 GetAnimBattlerSpriteId(u8 role) {(void)role; return gBattleAnimAttacker;}
static int16_t GetBattlerSpriteCoord(u8 b, u8 kind) {(void)b; return kind == BATTLER_COORD_X_2 ? 90 : coord_y;}
static void PrepareBattlerSpriteForRotScale(u8 b, u8 mode) {(void)b; (void)mode; matrix=1; sx=sy=256;}
static void SetSpriteRotScale(u8 b, int16_t x, int16_t y, int16_t rot) {(void)b; (void)rot; sx=x; sy=y;}
static void ResetSpriteRotScale(u8 b) {(void)b; matrix=0; sx=sy=256;}
static void DestroyAnimSprite(struct Sprite *s) {s->alive=0;}
#include "callback.inc"
int main(void) {
    const int16_t ys[4]={88,48,96,40};
    for (u8 b=0; b<4; b++) {
        gBattleAnimAttacker=b; coord_y=ys[b];
        memset(gSprites,0,sizeof(gSprites));
        struct Sprite ball={.alive=1}; matrix=0; sx=sy=256;
        for (int step=0; ball.alive && step<128; step++) {
            AnimBatonPassPokeball(&ball);
            printf("%u,%d,%d,%d,%d,%d,%d,%d,%u,%u,%d,%d,%u\n",b,coord_y,step,
                ball.data[0],ball.data[1],ball.data[2],ball.data[3],ball.y2,
                gSprites[b].invisible,matrix,sx,sy,ball.alive);
        }
    }
}
