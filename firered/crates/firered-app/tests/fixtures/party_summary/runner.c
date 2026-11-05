/* Service harness; .inc bodies are extracted unchanged from the pinned C. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int8_t s8; typedef int16_t s16; typedef int32_t s32; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
#define HP_EMPTY_SLOT 0xffff
#define B_SIDE_PLAYER 0
#define B_POSITION_OPPONENT_RIGHT 3
#define BATTLE_TYPE_MULTI 0x40
#define STATUS1_NONE 0
#define ST_OAM_HFLIP 8
#define ST_OAM_OBJ_BLEND 1
#define REG_OFFSET_BLDCNT 0
#define REG_OFFSET_BLDALPHA 1
#define BLDCNT_TGT2_ALL 0x3f00
#define BLDCNT_EFFECT_BLEND 0x40
#define BLDALPHA_BLEND(a,b) ((a) | ((b)<<8))
#define DISPLAY_WIDTH 240
#define SOUND_PAN_ATTACKER -64
#define SOUND_PAN_TARGET 63
#define SE_BALL_TRAY_ENTER 107
#define SE_BALL_TRAY_BALL 108
#define SE_BALL_TRAY_EXIT 109
struct HpAndStatus { u16 hp; u32 status; };
struct Sprite {
    bool8 inUse, invisible;
    struct { u16 tileNum; u8 matrixNum, objMode; } oam;
    s16 x,y,x2,y2,data[8];
    void (*callback)(struct Sprite *);
    u8 subsprites, bar;
};
struct Task { bool8 active; s16 data[16]; void (*func)(u8); };
struct Sprite gSprites[64]; struct Task gTasks[16];
struct Health { u8 partyStatusSummaryShown, partyStatusDelayTimer, opponentDrawPartyStatusSummaryDelay; };
struct BattleSpritesData { struct Health healthBoxesData[4]; } health;
struct BattleSpritesData *gBattleSpritesDataPtr=&health;
u8 gActiveBattler, gBattlerStatusSummaryTaskId[4];
u32 gBattleTypeFlags, exec;
/* Align the command payload exactly as the source's HpAndStatus cast. */
_Alignas(4) u8 gBattleBufferA[4][64];
void (*gBattlerControllerFuncs[4])(void);
static u16 regs[2];
static int sheets,palettes,sounds,pan_sum;
static const int sPartySummaryBarSpriteSheets[2]={0,1}, sPartySummaryBallSpriteSheets[2]={0,1};
static const int sPartySummaryBarSpritePals[2]={0,1}, sPartySummaryBallSpritePals[2]={0,1};
static const int sPartySummaryBarSpriteTemplates[2]={1,1}, sPartySummaryBallSpriteTemplates[2]={0,0};
static const int sStatusSummaryBar_SubspriteTable_Enter[]={4}, sStatusSummaryBar_SubspriteTable_Exit[]={6};
static void SpriteCB_PartySummaryBar(struct Sprite *);
static void SpriteCB_PartySummaryBar_Exit(struct Sprite *);
static void SpriteCB_PartySummaryBall_OnBattleStart(struct Sprite *);
static void SpriteCB_PartySummaryBall_Exit(struct Sprite *);
static void SpriteCB_PartySummaryBall_OnSwitchout(struct Sprite *);
static void Task_HidePartyStatusSummary_BattleStart_1(u8);
static void Task_HidePartyStatusSummary_BattleStart_2(u8);
static void Task_HidePartyStatusSummary_DuringBattle(u8);
static void SpriteCallbackDummy(struct Sprite *s) {(void)s;}
static void TaskDummy(u8 id) {(void)id;}
static u8 GetBattlerSide(u8 b) {return b&1;}
static u8 GetBattlerPosition(u8 b) {return b;}
static bool8 IsDoubleBattle(void) {return gBattleTypeFlags&1;}
static void LoadCompressedSpriteSheetUsingHeap(const int *p) {(void)p; sheets++;}
static void LoadSpriteSheet(const int *p) {(void)p; sheets++;}
static void LoadSpritePalette(const int *p) {(void)p; palettes++;}
static void SetSubspriteTables(struct Sprite *s,const int *p) {s->subsprites=*p;}
static u8 create(const int *p,s16 x,s16 y,u8 sub,bool8 end) {
    (void)sub;
    for(int k=0;k<64;k++) {int i=end?63-k:k; if(!gSprites[i].inUse) {
        struct Sprite *s=&gSprites[i]; memset(s,0,sizeof(*s));
        s->inUse=1; s->bar=*p; s->x=x; s->y=y; s->oam.tileNum=*p?0:16;
        s->callback=*p?SpriteCB_PartySummaryBar:SpriteCB_PartySummaryBall_OnBattleStart;
        return i;
    }} assert(0); return 64;
}
static u8 CreateSprite(const int *p,s16 x,s16 y,u8 sub) {return create(p,x,y,sub,0);}
static u8 CreateSpriteAtEnd(const int *p,s16 x,s16 y,u8 sub) {return create(p,x,y,sub,1);}
static void DestroySprite(struct Sprite *s) {s->inUse=0;}
static void DestroySpriteAndFreeResources(struct Sprite *s) {DestroySprite(s); sheets--; palettes--;}
static u8 CreateTask(void (*f)(u8),u8 priority) {
    (void)priority;
    for(int i=0;i<16;i++) if(!gTasks[i].active) {memset(&gTasks[i],0,sizeof(gTasks[i]));gTasks[i].active=1;gTasks[i].func=f;return i;}
    assert(0); return 0;
}
static void DestroyTask(u8 id) {gTasks[id].active=0;}
static void SetGpuReg(u16 reg,u16 value) {regs[reg]=value;}
static void sound(u16 id,s8 pan) {sounds+=id;pan_sum+=pan;}
#define PlaySE12WithPanning sound
#define PlaySE1WithPanning sound
#define PlaySE2WithPanning sound
static void ack(void) {exec &= ~(1u<<gActiveBattler);gBattlerControllerFuncs[gActiveBattler]=0;}
#define PlayerBufferExecCompleted ack
#define OpponentBufferExecCompleted ack
#include "interface.inc"
#define EndDrawPartyStatusSummary PlayerEnd
static void PlayerEnd(void);
#include "player.inc"
#undef EndDrawPartyStatusSummary
#define EndDrawPartyStatusSummary OpponentEnd
static void OpponentEnd(void);
#include "opponent.inc"
#undef EndDrawPartyStatusSummary

static int sprite_callback(struct Sprite *s) {
    if(s->callback==SpriteCallbackDummy)return 0;
    if(s->callback==SpriteCB_PartySummaryBar)return 1;
    if(s->callback==SpriteCB_PartySummaryBar_Exit)return 2;
    if(s->callback==SpriteCB_PartySummaryBall_OnBattleStart)return 3;
    if(s->callback==SpriteCB_PartySummaryBall_Exit)return 4;
    if(s->callback==SpriteCB_PartySummaryBall_OnSwitchout)return 5;
    assert(0);return -1;
}
static int task_function(struct Task *t) {
    if(!t->active)return -1;
    if(t->func==TaskDummy)return 0;
    if(t->func==Task_HidePartyStatusSummary)return 1;
    if(t->func==Task_HidePartyStatusSummary_BattleStart_1)return 2;
    if(t->func==Task_HidePartyStatusSummary_BattleStart_2)return 3;
    if(t->func==Task_HidePartyStatusSummary_DuringBattle)return 4;
    assert(0);return -2;
}
static void hash_value(u32 *h,s32 value) {*h=(*h^(u32)value)*16777619u;}
static void snapshot(int profile,int frame) {
    u32 hash=2166136261u;int count=0;
    for(int i=0;i<64;i++)if(gSprites[i].inUse) {
        struct Sprite *s=&gSprites[i];count++;
        int values[]={i,sprite_callback(s),s->x,s->y,s->x2,s->y2,s->oam.tileNum,s->oam.matrixNum!=0,s->oam.objMode,s->invisible,s->subsprites};
        for(unsigned j=0;j<sizeof(values)/sizeof(*values);j++) hash_value(&hash,values[j]);
        for(int j=0;j<8;j++)hash_value(&hash,s->data[j]);
    }
    struct Health *h=&health.healthBoxesData[gActiveBattler];
    struct Task *t=&gTasks[0];
    printf("%d,%d,%u,%u,%u,%u,%d,%d,%d,%d,%u,%u,%d,%d,%d,%d,%u\n",profile,frame,exec,h->partyStatusSummaryShown,h->partyStatusDelayTimer,h->opponentDrawPartyStatusSummaryDelay,task_function(t),t->data[10],t->data[11],t->data[15],regs[0],regs[1],sheets,palettes,sounds,pan_sum,hash);
}
int main(void) {
    for(int p=0;p<8;p++) {
        memset(gSprites,0,sizeof(gSprites));memset(gTasks,0,sizeof(gTasks));memset(&health,0,sizeof(health));
        memset(gBattleBufferA,0,sizeof(gBattleBufferA));memset(gBattlerControllerFuncs,0,sizeof(gBattlerControllerFuncs));
        memset(gBattlerStatusSummaryTaskId,0,sizeof(gBattlerStatusSummaryTaskId));
        sheets=palettes=sounds=pan_sum=0;regs[0]=regs[1]=0;
        gActiveBattler=p<4?p:(p==4||p==7?0:1);gBattleTypeFlags=p>=6?0x49:9;exec=1u<<gActiveBattler;
        gBattleBufferA[gActiveBattler][1]=p<4;gBattleBufferA[gActiveBattler][2]=p>=4;
        struct HpAndStatus rows[6]={{100,0},{0,0},{0xffff,0},{40,16},{30,0},{0xffff,0}};
        memcpy(&gBattleBufferA[gActiveBattler][4],rows,sizeof(rows));
        gBattlerControllerFuncs[gActiveBattler]=(gActiveBattler&1)?OpponentHandleDrawPartyStatusSummary:PlayerHandleDrawPartyStatusSummary;
        for(int f=0;f<160;f++) {
            if(f==120) {exec|=1u<<gActiveBattler;if(gActiveBattler&1)OpponentHandleHidePartyStatusSummary();else PlayerHandleHidePartyStatusSummary();}
            else if(gBattlerControllerFuncs[gActiveBattler])gBattlerControllerFuncs[gActiveBattler]();
            for(int i=0;i<64;i++)if(gSprites[i].inUse)gSprites[i].callback(&gSprites[i]);
            for(int i=0;i<16;i++)if(gTasks[i].active)gTasks[i].func(i);
            snapshot(p,f);
        }
        assert(sheets==0&&palettes==0);
    }
}
