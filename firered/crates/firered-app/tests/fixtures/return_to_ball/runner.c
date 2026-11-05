/* Original function bodies are included verbatim. Services record the actual
 * requested state, without replacing a callback with an elapsed-frame gate. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
typedef uint32_t bool32;
enum { FALSE, TRUE, B_ANIM_SUBSTITUTE_TO_MON, B_ANIM_SWITCH_OUT_PLAYER_MON,
       B_ANIM_SWITCH_OUT_OPPONENT_MON, B_SIDE_PLAYER = 0, ST_OAM_OBJ_NORMAL = 0,
       MON_PIC_HEIGHT = 64 };
#define SAFE_DIV(a,b) ((b) ? (a)/(b) : 0)
struct Sprite { int16_t x,y,x2,y2,data[8]; u8 invisible,inUse,dbl,paused; struct {u8 matrixNum;} oam; };
struct Sprite gSprites[4];
struct { int16_t a,b,c,d; } gOamMatrices[4];
struct { int16_t data[16]; u8 isActive; } gTasks[1];
struct { struct {u8 animationState,specialAnimActive;} healthBoxesData[4];
         struct {u8 behindSubstitute;} battlerData[4]; } info, *gBattleSpritesDataPtr = &info;
u8 gActiveBattler, gBattleAnimAttacker, gBattlerSpriteIds[4] = {0,1,2,3};
u8 gHealthboxSpriteIds[4] = {0,1,2,3}, gBattleBufferA[4][4];
int16_t gBattleAnimArgs[8];
void (*gBattlerControllerFuncs[4])(void);
static int offset, posOffset, loaded, healthHidden, matrixFreed, shadowHidden, launch;
static const int xs[4] = {32,200,90,152}, ys[4] = {80,40,88,32};
static void Idle(void) {}
static u8 GetBattlerSide(u8 b) {return b&1;}
static void FreeSpriteOamMatrix(struct Sprite *s) {(void)s; matrixFreed=1;}
static void DestroySprite(struct Sprite *s) {s->inUse=0;}
static void SetHealthboxSpriteInvisible(u8 id) {(void)id; healthHidden=1;}
static void HideBattlerShadowSprite(u8 b) {(void)b; shadowHidden=1;}
static void PlayerBufferExecCompleted(void) {gBattlerControllerFuncs[gActiveBattler]=Idle;}
static void OpponentBufferExecCompleted(void) {PlayerBufferExecCompleted();}
static void InitAndLaunchSpecialAnimation(u8 b,u8 atk,u8 def,u8 kind) {
    (void)atk;(void)def; launch=kind; info.healthBoxesData[b].specialAnimActive=1;
}
static void PlayerDo(void); static void PlayerFree(void);
#define DoSwitchOutAnimation PlayerDo
#define FreeMonSpriteAfterSwitchOutAnim PlayerFree
#include "player.inc"
#undef DoSwitchOutAnimation
#undef FreeMonSpriteAfterSwitchOutAnim
static void OpponentDo(void); static void OpponentFree(void);
#define DoSwitchOutAnimation OpponentDo
#define FreeMonSpriteAfterSwitchOutAnim OpponentFree
#include "opponent.inc"
#undef DoSwitchOutAnimation
#undef FreeMonSpriteAfterSwitchOutAnim
static void PrepareBattlerSpriteForRotScale(u8 id,u8 mode) {
    (void)mode; gSprites[id].invisible=0; gSprites[id].dbl=1; gSprites[id].paused=1;
}
static void SetSpriteRotScale(u8 id,int16_t x,int16_t y,u16 rot) {
    (void)rot; gOamMatrices[id].a=x; gOamMatrices[id].d=y;
}
static void ResetSpriteRotScale(u8 id) {
    SetSpriteRotScale(id,256,256,0); gSprites[id].dbl=0; gSprites[id].paused=0;
}
static int GetBattlerYDeltaFromSpriteId(u8 id) {(void)id; return offset;}
#include "offset.inc"
static void DestroyAnimVisualTask(u8 id) {gTasks[id].isActive=0;}
static void LoadBattleMonGfxAndAnimate(u8 b,u8 real,u8 id) {
    loaded++; gSprites[id].y=ys[b]+(real ? posOffset : (b&1 ? 16 : 17));
}
#include "visual.inc"
#include "coordinates.h"
static void reset(int b) {
    memset(gSprites,0,sizeof(gSprites)); memset(gTasks,0,sizeof(gTasks));
    memset(&info,0,sizeof(info)); memset(gBattleBufferA,0,sizeof(gBattleBufferA));
    loaded=healthHidden=matrixFreed=shadowHidden=launch=0;
    gActiveBattler=gBattleAnimAttacker=b; gBattleAnimArgs[0]=TRUE;
    gSprites[b].x=xs[b];gSprites[b].y=ys[b];gSprites[b].inUse=1;
    gSprites[b].oam.matrixNum=b;gOamMatrices[b].d=256;
    gBattlerControllerFuncs[b]=Idle;gTasks[0].isActive=1;
}
int main(void) {
    for(int b=0;b<4;b++) for(int c=0;c<4;c++) for(int kind=0;kind<2;kind++) {
        reset(b);offset=offsets[b&1][c];posOffset=positions[b&1][c];
        gSprites[b].y=ys[b]+(kind?(b&1?16:17):posOffset);
        for(int frame=0;gTasks[0].isActive&&frame<100;frame++) {
            if(kind==0) AnimTask_SwitchOutShrinkMon(0); else AnimTask_SwapMonSpriteToFromSubstitute(0);
            struct Sprite *s=&gSprites[b];
            printf("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n",
                kind,b,c,frame,gTasks[0].isActive,gTasks[0].data[kind?10:0],gTasks[0].data[kind?11:10],
                s->x2,s->y2,s->invisible,gOamMatrices[b].d,s->dbl,s->paused,loaded,s->y);
        }
    }
    for(int b=0;b<4;b++) for(int sub=0;sub<2;sub++) for(int active=0;active<2;active++) for(int mode=0;mode<5;mode++) {
        reset(b); info.battlerData[b].behindSubstitute=sub; info.healthBoxesData[b].specialAnimActive=active;
        void (*step)(void) = b&1 ? OpponentDo : PlayerDo;
        void (*release)(void) = b&1 ? OpponentFree : PlayerFree;
        if(mode==0||mode==4) {
            gBattleBufferA[b][1]=mode==4;
            if(b&1) OpponentHandleReturnMonToBall(); else PlayerHandleReturnMonToBall();
        } else {
            info.healthBoxesData[b].animationState=mode==2;
            gBattlerControllerFuncs[b]=mode==3?release:step;gBattlerControllerFuncs[b]();
        }
        int phase=gBattlerControllerFuncs[b]==Idle?3:(gBattlerControllerFuncs[b]==release?2:info.healthBoxesData[b].animationState);
        printf("2,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n",b,sub,active,mode,phase,
            info.healthBoxesData[b].specialAnimActive,healthHidden,matrixFreed,shadowHidden,launch);
    }
    return 0;
}
