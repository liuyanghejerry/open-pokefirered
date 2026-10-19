#include <assert.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#include "original-items.h"
#include "original-macros.h"
struct Sprite;typedef void(*SpriteCallback)(struct Sprite*);
struct Sprite{SpriteCallback callback;s16 x,y,x2,y2;s16 data[8];bool8 invisible,inUse;};
struct Task{void(*func)(u8);s16 data[16];bool8 active;};
struct SpriteTemplate{u8 bounded_kind;};
struct AnimationData{u8 ballThrowCaseId;bool8 wildMonInvisible;};
struct SpriteData{struct AnimationData*animationData;};
static struct Sprite gSprites[4];static struct Task gTasks[1];
static struct AnimationData animation;static struct SpriteData spriteData={&animation};static struct SpriteData*gBattleSpritesDataPtr=&spriteData;
static const struct SpriteTemplate gBallSpriteTemplates[12]={{0},{1},{2},{3},{4},{5},{6},{7},{8},{9},{10},{11}};
static u16 gLastUsedItem;static u8 gBattleAnimTarget=1,gBattlerSpriteIds[4]={0,0,0,0},gAnimVisualTaskCount;static bool8 gDoingBattleAnim;
static u8 coord_x,coord_y;static unsigned created_kind,created_priority,oam_frees,sprite_destroys,task_destroys,oam_priority_updates;
static u8 CreateSprite(const struct SpriteTemplate*,s16,s16,u8);static u8 GetBattlerSpriteCoord(u8,u8);
static void DestroyTask(u8);static void FreeSpriteOamMatrix(struct Sprite*);static void DestroySprite(struct Sprite*);static void UpdateOamPriorityInAllHealthboxes(u8);
static void GhostBallDodge(struct Sprite*);static void SpriteCB_ThrowBall_TenFrameDelay(struct Sprite*);static void StartSpriteAnim(struct Sprite*,u8);static void AnimateBallOpenParticles(s16,s16,u8,u8,u8);static void LaunchBallFadeMonTask(u8,u8,u8,u8);
#include "original-prototypes.h"
