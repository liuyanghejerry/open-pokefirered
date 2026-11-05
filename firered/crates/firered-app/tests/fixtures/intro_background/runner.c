// Services only: the original .inc files own every slide state transition.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef int32_t s32; typedef volatile u16 vu16;
#define TRUE 1
#define Q_4_12(n) ((s16)((n)*4096))
#define BATTLE_TYPE_LINK 2
#define BATTLE_TYPE_KYOGRE_GROUDON 0x1000
#define VERSION_RUBY 2
#define BATTLE_TERRAIN_UNDERWATER 3
#define BG_SCREEN_SIZE 0x800
#define BG_SCREEN_ADDR(n) (vram+(n)*0x800)
#define BGCNT_PRIORITY(n) (n)
#define BGCNT_CHARBASE(n) ((n)<<2)
#define BGCNT_SCREENBASE(n) ((n)<<8)
#define BGCNT_16COLOR 0
#define BGCNT_TXT256x512 0x8000
#define BGCNT_TXT512x256 0x4000
#define WININ_WIN0_BG_ALL 15
#define WININ_WIN0_OBJ 16
#define WININ_WIN0_CLR 32
#define WININ_WIN1_BG_ALL 0xf00
#define WININ_WIN1_OBJ 0x1000
#define WININ_WIN1_CLR 0x2000
#define WINOUT_WIN01_BG_ALL 15
#define WINOUT_WIN01_OBJ 16
#define WINOUT_WIN01_CLR 32
#define WINOUT_WINOBJ_BG_ALL 0xf00
#define WINOUT_WINOBJ_OBJ 0x1000
#define WINOUT_WINOBJ_CLR 0x2000
#define BLDCNT_TGT1_BG1 2
#define BLDCNT_EFFECT_BLEND 0x40
#define BLDCNT_TGT2_BG3 0x800
#define BLDCNT_TGT2_OBJ 0x1000
#define BLDALPHA_BLEND(a,b) ((a)|((b)<<8))
enum { REG_OFFSET_BG1CNT, REG_OFFSET_BG2CNT, REG_OFFSET_BLDCNT,
       REG_OFFSET_BLDALPHA, REG_OFFSET_BLDY, REG_OFFSET_WININ, REG_OFFSET_WINOUT };
enum { BG_ATTR_CHARBASEINDEX };
static u8 vram[0x10000],bgChar[4],sShouldStopWaveTask;
static u16 regs[7],bg3;
static u16 gBattle_BG1_X,gBattle_BG1_Y,gBattle_BG2_X,gBattle_BG2_Y,gBattle_WIN0V,gIntroSlideFlags;
static u32 gBattleTypeFlags=9;
static const u8 gGameVersion=4;
typedef void (*TaskFunc)(u8);
static struct { u8 active; s16 data[16]; TaskFunc func; } gTasks[1];
static u16 gScanlineEffectRegBuffers[2][160];
static struct {u8 state,srcBuffer; u16 *dmaSrcBuffers[2],*dmaDest; u32 dmaControl; void (*setFirstScanlineReg)(void);} gScanlineEffect;
static u16 *dma;
static void DmaStop(u8 id) {assert(id==0);dma=NULL;}
static void DmaSet(u8 id,u16 *src,u16 *dest,u32 control) {assert(id==0 && dest==&bg3);(void)control;dma=src;}
static void SetGpuReg(unsigned reg,u16 value) {assert(reg<7);regs[reg]=value;}
static void SetBgAttribute(u8 bg,u8 attr,u8 value) {assert(bg<4 && attr==BG_ATTR_CHARBASEINDEX);bgChar[bg]=value;}
static void CpuFill32(u32 value,void *dest,unsigned size) {assert(value==0);memset(dest,0,size);}
static u8 CreateTask(TaskFunc f,u8 priority) {assert(priority==0 && !gTasks[0].active);gTasks[0].active=1;gTasks[0].func=f;memset(gTasks[0].data,0,sizeof gTasks[0].data);return 0;}
static void DestroyTask(u8 id) {assert(id==0);gTasks[0].active=0;}
static void BattleIntroSlide1(u8),BattleIntroSlide2(u8),BattleIntroSlide3(u8);
static void BattleIntroSlideLink(u8 id) {(void)id;assert(0);}
static const TaskFunc sBattleIntroSlideFuncs[]={BattleIntroSlide1,BattleIntroSlide1,BattleIntroSlide2,BattleIntroSlide2,BattleIntroSlide2,BattleIntroSlide1,BattleIntroSlide1,BattleIntroSlide1,BattleIntroSlide3,BattleIntroSlide3};
#include "trig.inc"
#include "slide.inc"
#include "scanline.inc"
static void mix(u32 *hash,u32 value) {*hash=(*hash^value)*16777619u;}
int main(void) {
    for (u8 terrain=0;terrain<10;terrain++) {
        memset(gTasks,0,sizeof gTasks);memset(regs,0,sizeof regs);memset(bgChar,0,sizeof bgChar);
        memset(vram,0,sizeof vram);memset(vram+0xe000,0xa5,0x800);
        regs[0]=0x9c04;regs[1]=0x5e05;bgChar[1]=bgChar[2]=1;
        gBattle_BG1_X=gBattle_BG1_Y=gBattle_BG2_X=gBattle_BG2_Y=0;
        gBattle_WIN0V=0x5051;gIntroSlideFlags=0;sShouldStopWaveTask=0;dma=NULL;
        for (unsigned b=0;b<2;b++) for (unsigned y=0;y<160;y++) gScanlineEffectRegBuffers[b][y]=y<80?240:(u16)-240;
        gScanlineEffect=(__typeof__(gScanlineEffect)){.state=1,.dmaSrcBuffers={&gScanlineEffectRegBuffers[0][1],&gScanlineEffectRegBuffers[1][1]},.dmaDest=&bg3,.setFirstScanlineReg=CopyValue16Bit};
        HandleIntroSlide(terrain);gIntroSlideFlags|=1;
        for (unsigned frame=0;frame<160;frame++) {
            if (gTasks[0].active) gTasks[0].func(0);
            // VBlank publishes the scroll/window shadows before HBlank DMA.
            bg3=0;ScanlineEffect_InitHBlankDmaTransfer();
            u32 hash=2166136261u;
            for (unsigned i=0;i<7;i++) mix(&hash,(u16)gTasks[0].data[i]);
            mix(&hash,gTasks[0].active);mix(&hash,gIntroSlideFlags);
            mix(&hash,gBattle_BG1_X);mix(&hash,gBattle_BG1_Y);mix(&hash,gBattle_BG2_X);mix(&hash,gBattle_BG2_Y);mix(&hash,gBattle_WIN0V);
            for (unsigned i=0;i<7;i++) mix(&hash,regs[i]);
            mix(&hash,bgChar[1]);mix(&hash,bgChar[2]);mix(&hash,gScanlineEffect.srcBuffer);mix(&hash,gScanlineEffect.state);
            for (unsigned b=0;b<2;b++) for (unsigned y=0;y<160;y++) mix(&hash,gScanlineEffectRegBuffers[b][y]);
            for (unsigned y=0;y<160;y++) mix(&hash,dma?(y?dma[y-1]:bg3):0);
            for (unsigned i=0xe000;i<0xe800;i++) mix(&hash,vram[i]);
            printf("%u,%u,%u\n",terrain,frame,hash);
        }
        assert(!gTasks[0].active && !gIntroSlideFlags && sShouldStopWaveTask);
    }
    return 0;
}
