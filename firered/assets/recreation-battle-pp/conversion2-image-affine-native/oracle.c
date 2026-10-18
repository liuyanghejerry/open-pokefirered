#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define OAM_MATRIX_COUNT 32
#define sAnchorX data[6]
#define sAnchorY data[7]
#define SAFE_DIV(a, b) ((a) / (b))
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
#include "original-types.h"
typedef void (*AnimFunc)(struct Sprite *);
typedef void (*AnimCmdFunc)(struct Sprite *);
typedef void (*AffineAnimCmdFunc)(u8 matrixNum, struct Sprite *);
#include "original-prototypes.h"
static struct Sprite gSprites[MAX_SPRITES];static struct AffineAnimState sAffineAnimStates[OAM_MATRIX_COUNT];static struct OamMatrix gOamMatrices[OAM_MATRIX_COUNT];static bool8 gAffineAnimsDisabled;
static struct {s16 data[16];bool8 alive;}gTasks[8];static s16 gBattleAnimArgs[8];static u8 gBattleAnimAttacker,gBattleAnimTarget;static unsigned gAnimVisualTaskCount;static unsigned matrix_frees,bios_calls;static u16 alpha;
static const u8 xy[4][4]={{32,96,36,80},{200,48,196,32},{90,104,94,88},{152,40,148,24}};
/* Admitted position leaves, not original creature-picture geometry. */
static u8 GetBattlerSpriteCoord(u8 id,u8 coord){assert(id<4&&coord<4);return xy[id][coord];}
static u8 GetBattlerSpriteCoord2(u8 id,u8 coord){assert(id<4&&coord<4);return xy[id][coord];}
static u8 GetBattlerSide(u8 id){return id&1;}
/* Narrow side effects. No full allocator, GPU or task ABI claim. */
static void FreeSpriteOamMatrix(struct Sprite*s){assert(s==&gSprites[0]);matrix_frees++;}
static void DestroySprite(struct Sprite*s){assert(s==&gSprites[0]);s->inUse=FALSE;}
static void DestroyTask(u8 id){assert(id<8);gTasks[id].alive=FALSE;}
static void SetGpuReg(u16 id,u16 value){assert(id==REG_OFFSET_BLDALPHA);alpha=value;}
static void RequestSpriteFrameImageCopy(u16 index,u16 tile,const struct SpriteFrameImage*images){(void)index;(void)tile;(void)images;assert(!"uncovered non-sheet image-copy branch");}
static void UpdateSpriteMatrixAnchorPos(struct Sprite*s,s32 x,s32 y){(void)s;(void)x;(void)y;assert(!"uncovered anchored sprite branch");}
/* BIOS leaf: only the actual C2 zero-rotation 2x scale input domain. */
static void ObjAffineSet(struct ObjAffineSrcData *src,void *dest,s32 count,s32 offset){
 assert(count==1&&offset==2&&src->rotation==0&&src->xScale==128&&src->yScale==128);
 struct OamMatrix *m=dest;m->a=src->xScale;m->b=0;m->c=0;m->d=src->yScale;bios_calls++;
}
static void ObserveAnimateSprite(struct Sprite*);
#include "original-tables.h"
#include "compiled-original-functions.c"
#include "driver.c"
