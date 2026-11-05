// The original callback is compiled verbatim. Stubs deliberately stop the
// trace at PlayCry_Normal; later message/audio/naming services are not oracles.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16;
typedef int16_t s16; typedef uint32_t u32; typedef uint8_t bool8;
#define TRUE 1
#define FALSE 0
#define Q_8_8(x) ((s16)((x) * 256))
#define ISO_RANDOMIZE1(x) ((x) * 1103515245u + 24691u)
#define PALETTES_ALL 0xffffffffu
#define RGB_BLACK 0
#define NORMAL_FADE 0
#define HARDWARE_FADE 2
#define PALETTE_FADE_STATUS_DONE 0
#define PALETTE_FADE_STATUS_ACTIVE 1
#define OBJ_PLTT_OFFSET 256
#define PLTT_SIZE 1024
#define PLTT ((void *)0)
#define BG_PLTT_ID(x) ((x)*16)
#define FONT_NORMAL_COPY_2 3
#define COPYWIN_FULL 3
#define NAMING_SCREEN_NICKNAME 2
#define MON_DATA_SPECIES 11
#define MON_DATA_PERSONALITY 0
#define MUS_EVOLUTION_INTRO 263
#define MUS_EVOLUTION 264
#define MUS_EVOLVED 259
#define SE_BALL 23
#define SE_EGG_HATCH 106
struct Sprite { s16 data[8]; s16 x,y,x2,y2; u8 invisible,inUse,anim;
    void (*callback)(struct Sprite *); };
struct Task { s16 data[16]; u8 active; void (*func)(u8); };
struct EggHatchData { u8 eggSpriteID,pokeSpriteID,CB2_state,CB2_PalCounter,
    eggPartyID,eggShardVelocityID,windowId; u16 species; };
struct Palette { u8 active,softwareFadeFinishing,softwareFadeFinishingCounter,
    objPaletteToggle,delayCounter,deltaY,y,targetY,yDec,mode,bufferTransferDisabled;
    u16 blendColor; } gPaletteFade;
static struct Sprite gSprites[64]; static struct Task gTasks[16];
static struct EggHatchData hatch, *sEggHatchData = &hatch;
static struct { u8 y_offset; } gMonFrontPicCoords[2];
static int gPlayerParty[6], sSpriteTemplate_EggHatch, sSpriteTemplate_EggShard;
static int sYesNoWinTemplate;
static u8 gStringVar1[32],gStringVar3[32],gStringVar4[128];
static u8 gText_HatchedFromEgg[1],gText_NickHatchPrompt[1];
static u16 gPlttBufferFaded[512];
static u8 sPlttBufferTransferPending, gPaletteFade_delay;
static u32 gPaletteFade_selectedPalettes, gRngValue;
static int bg_coeff,obj_coeff,bgm,se,cry;
static void SpriteCB_Egg_0(struct Sprite *);
static void SpriteCB_Egg_1(struct Sprite *);
static void SpriteCB_Egg_2(struct Sprite *);
static void SpriteCB_Egg_3(struct Sprite *);
static void SpriteCB_Egg_4(struct Sprite *);
static void SpriteCB_Egg_5(struct Sprite *);
static void SpriteCB_EggShard(struct Sprite *);
static void CreateRandomEggShardSprite(void);
static void CreateEggShardSprite(u8,u8,s16,s16,s16,u8);
static void Task_EggHatchPlayBGM(u8);
static u8 UpdateNormalPaletteFade(void);
static void SpriteCallbackDummy(struct Sprite *s) {}
static u8 UpdatePaletteFade(void) { return UpdateNormalPaletteFade(); }
static void BlendPalette(u16 offset,u16 count,u8 coeff,u16 color) {
    if (offset < 256) bg_coeff=coeff; else obj_coeff=coeff;
}
static void CpuCopy32(const void *a,void *b,u32 n) {}
static void UpdateBlendRegisters(void) {}
static void StopMapMusic(void) {bgm=0;}
static void PlayBGM(u16 id) {bgm=id;}
static void PlaySE(u16 id) {se=id;}
static void PlayCry_Normal(u16 species,s8 pan) {cry=1;}
static void PlayFanfare(u16 id) {abort();}
static bool8 IsCryFinished(void) {abort();}
static bool8 IsFanfareTaskInactive(void) {abort();}
static bool8 IsTextPrinterActive(u8 id) {abort();}
static void ShowBg(u8 bg) {}
static void FillWindowPixelBuffer(u8 id,u8 value) {}
static void PutWindowTilemap(u8 id) {}
static void CopyWindowToVram(u8 id,u8 mode) {}
static void DayCare_GetMonNickname(void *mon,u8 *dest) {abort();}
static void StringExpandPlaceholders(u8 *dst,const u8 *src) {abort();}
static void EggHatchPrintMessage(u8 win,u8 *text,u8 x,u8 y,u8 speed) {abort();}
static void LoadUserWindowGfx2(u8 win,u16 base,u16 pal) {abort();}
static void CreateYesNoMenu(void *template,u8 font,u8 x,u8 y,u16 base,u8 pal,u8 pos) {abort();}
static int Menu_ProcessInputNoWrapClearOnChoose(void) {abort();}
static u32 GetMonData(void *mon,int field,...) {return 1;}
static u8 GetMonGender(void *mon) {return 0;}
static void EggHatchSetMonNickname(void) {abort();}
static void DoNamingScreen(u8 mode,u8 *text,u16 species,u8 gender,u32 pid,void (*cb)(void)) {abort();}
static void RemoveWindow(u8 id) {abort();}
static void UnsetBgTilemapBuffer(u8 id) {abort();}
static void Free(void *p) {abort();}
static void CB2_ReturnToField(void) {abort();}
static void SetMainCallback2(void (*cb)(void)) {abort();}
static void HelpSystem_Enable(void) {abort();}
static void StartSpriteAnim(struct Sprite *s,u8 anim) {s->anim=anim;}
static void StartSpriteAffineAnim(struct Sprite *s,u8 anim) {}
static u8 CreateSprite(void *template,s16 x,s16 y,u8 priority) {
    for (u8 i=0;i<64;i++) if (!gSprites[i].inUse) {
        gSprites[i]=(struct Sprite){.inUse=1,.x=x,.y=y,
            .callback=template==&sSpriteTemplate_EggHatch ? SpriteCallbackDummy : SpriteCB_EggShard};
        return i;
    } abort();
}
static void DestroySprite(struct Sprite *s) {s->inUse=0;}
static u8 CreateTask(void (*func)(u8),u8 priority) {
    gTasks[0]=(struct Task){.active=1,.func=func}; return 0;
}
static void DestroyTask(u8 id) {gTasks[id].active=0;}
static void RunTasks(void) {for (u8 i=0;i<16;i++) if(gTasks[i].active)gTasks[i].func(i);}
static void RunTextPrinters(void) {}
static void AnimateSprites(void) {for(u8 i=0;i<64;i++) if(gSprites[i].inUse)gSprites[i].callback(&gSprites[i]);}
static void BuildOamBuffer(void) {}
#include "tables.inc"
#include "original.inc"

int main(void) {
    const u32 seeds[]={0,1,0x12345678,0xffffffff};
    const u8 offsets[]={0,9,12,24};
    for(u8 test=0;test<4;test++) {
        memset(gSprites,0,sizeof(gSprites));memset(gTasks,0,sizeof(gTasks));
        memset(&gPaletteFade,0,sizeof(gPaletteFade));hatch=(struct EggHatchData){.species=1};
        gMonFrontPicCoords[1].y_offset=offsets[test];
        gSprites[0]=(struct Sprite){.inUse=1,.y=70,.invisible=1,.callback=SpriteCallbackDummy};
        gRngValue=seeds[test]; bg_coeff=obj_coeff=bgm=cry=0;
        for(unsigned frame=1;frame<500;frame++) {
            se=0;Random();CB2_EggHatch_1();
            struct Sprite *egg=&gSprites[hatch.eggSpriteID];
            int cb=6,count=0;u32 hash=2166136261u;
            void (*callbacks[])(struct Sprite *)={SpriteCB_Egg_0,SpriteCB_Egg_1,SpriteCB_Egg_2,SpriteCB_Egg_3,SpriteCB_Egg_4,SpriteCB_Egg_5};
            for(int i=0;i<6;i++) if(egg->callback==callbacks[i])cb=i;
            for(u8 i=2;i<64;i++) if(gSprites[i].inUse) {
                struct Sprite *s=&gSprites[i];count++;
                const s16 values[]={s->data[1],s->data[2],s->data[4],s->data[5],s->anim};
                for(int k=0;k<5;k++) hash=(hash^(u16)values[k])*16777619u;
            }
            printf("%u,%u,%u,%u,%d,%d,%d,%d,%d,%u,%u,%u,%d,%d,%d,%d,%u,%d,%d,%d,%d,%u,%u\n",
                test,frame,hatch.CB2_state,hatch.CB2_PalCounter,cb,egg->data[0],egg->data[1],egg->data[2],egg->x2,egg->anim,egg->invisible,hatch.eggShardVelocityID,
                gSprites[0].y,gSprites[0].y2,!gSprites[0].invisible,count,hash,bg_coeff,obj_coeff,bgm,se,gRngValue,gPaletteFade.active);
            if(cry)break;
        }
    }
    return 0;
}
