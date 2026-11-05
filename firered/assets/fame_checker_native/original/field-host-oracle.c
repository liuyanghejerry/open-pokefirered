
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#define NDEBUG 1
#define REVISION 0
#define TRUE 1
#define FALSE 0
#define PLTT_SIZE 1024
#define PLTT_BUFFER_SIZE 512
#define PALETTES_ALL 0xFFFFFFFFu
#define PALETTE_FADE_STATUS_DONE 0
#define PALETTE_FADE_STATUS_ACTIVE 1
#define PALETTE_FADE_STATUS_LOADING 255
#define OBJ_PLTT_OFFSET 256
#define BG_PLTT_ID(n) ((n)*16)
#define PLTT_SIZE_4BPP 32
#define RGB_BLACK 0
#define NORMAL_FADE 0
#define FAST_FADE 1
#define HARDWARE_FADE 2
#define DMA3_32BIT 1
#define DMA3_16BIT 0
#define DMA_REQUEST_COPY32 1
#define DMA_REQUEST_FILL32 2
#define DMA_REQUEST_COPY16 3
#define DMA_REQUEST_FILL16 4
#define NELEMS(a) (sizeof(a)/sizeof((a)[0]))
#define FREE_AND_SET_NULL(p) do{free(p);p=NULL;}while(0)
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int8_t s8;typedef int16_t s16;typedef int32_t s32;typedef u8 bool8;typedef u32 bool32;
struct PlttData{u16 r:5,g:5,b:5,unused:1;};
struct PaletteFadeControl
{
    u32 multipurpose1;
    u8 delayCounter:6;
    u16 y:5; // blend coefficient
    u16 targetY:5; // target blend coefficient
    u16 blendColor:15;
    u16 active:1;
    u16 multipurpose2:6;
    u16 yDec:1; // whether blend coefficient is decreasing
    u16 bufferTransferDisabled:1;
    u16 mode:2;
    u16 shouldResetBlendRegisters:1;
    u16 hardwareFadeFinishing:1;
    u16 softwareFadeFinishingCounter:5;
    u16 softwareFadeFinishing:1;
    u16 objPaletteToggle:1;
    u8 deltaY:4; // rate of change of blend coefficient
    u32 unused;
};

#define gPaletteFade_selectedPalettes (gPaletteFade.multipurpose1)
#define gPaletteFade_delay (gPaletteFade.multipurpose2)
static struct PaletteFadeControl gPaletteFade;
static u32 sPlttBufferTransferPending;
static u16 gPlttBufferFaded[512],gPlttBufferUnfaded[512],h_pltt[512];
#define PLTT h_pltt
static u8 h_vcount;
#define REG_ADDR_VCOUNT (&h_vcount)
static unsigned h_sync,h_vblank_pal,h_dma_copies,h_tick,h_sprite_copies,h_oam,h_text,h_animate,h_build;
static char h_events[2048];
static void event(const char *s){if(h_events[0])strcat(h_events,">");strcat(h_events,s);}
static void CpuCopy16(const void*s,void*d,unsigned n){memcpy(d,s,n);}
static void CpuCopy32(const void*s,void*d,unsigned n){memcpy(d,s,n);h_sync++;event("ForcedPLTT");}
static void DmaCopy16(int c,const void*s,void*d,unsigned n){(void)c;memcpy(d,s,n);h_vblank_pal++;event("VBlankPLTT");}
static void Dma3CopyLarge32_(const void*s,void*d,unsigned n){memcpy(d,s,n);h_dma_copies++;event("DMA32");}
static void Dma3CopyLarge16_(const void*s,void*d,unsigned n){memcpy(d,s,n);h_dma_copies++;event("DMA16");}
static void Dma3FillLarge32_(u32 v,void*d,unsigned n){for(unsigned i=0;i<n/4;i++)((u32*)d)[i]=v;}
static void Dma3FillLarge16_(u32 v,void*d,unsigned n){for(unsigned i=0;i<n/2;i++)((u16*)d)[i]=v;}
static void UpdateBlendRegisters(void){}
static u8 UpdateFastPaletteFade(void){abort();}
static u8 UpdateHardwarePaletteFade(void){abort();}
static u8 UpdateNormalPaletteFade(void);
static bool8 IsSoftwarePaletteFadeFinishing(void);
void BlendPalette(u16,u16,u8,u16);

void BlendPalette(u16 palOffset, u16 numEntries, u8 coeff, u16 blendColor)
{
    u16 i;
    for (i = 0; i < numEntries; i++)
    {
        u16 index = i + palOffset;
        struct PlttData *data1 = (struct PlttData *)&gPlttBufferUnfaded[index];
        s8 r = data1->r;
        s8 g = data1->g;
        s8 b = data1->b;
        struct PlttData *data2 = (struct PlttData *)&blendColor;
        gPlttBufferFaded[index] = ((r + (((data2->r - r) * coeff) >> 4)) << 0)
                                | ((g + (((data2->g - g) * coeff) >> 4)) << 5)
                                | ((b + (((data2->b - b) * coeff) >> 4)) << 10);
    }
}

static bool8 IsSoftwarePaletteFadeFinishing(void)
{
    if (gPaletteFade.softwareFadeFinishing)
    {
        if (gPaletteFade.softwareFadeFinishingCounter == 4)
        {
            gPaletteFade.active = FALSE;
            gPaletteFade.softwareFadeFinishing = FALSE;
            gPaletteFade.softwareFadeFinishingCounter = 0;
        }
        else
        {
            gPaletteFade.softwareFadeFinishingCounter++;
        }
        return TRUE;
    }
    else
    {
        return FALSE;
    }
}

static u8 UpdateNormalPaletteFade(void)
{
    u16 paletteOffset;
    u16 selectedPalettes;

    if (!gPaletteFade.active)
        return PALETTE_FADE_STATUS_DONE;
    if (IsSoftwarePaletteFadeFinishing())
    {
        return gPaletteFade.active ? PALETTE_FADE_STATUS_ACTIVE : PALETTE_FADE_STATUS_DONE;
    }
    else
    {
        if (!gPaletteFade.objPaletteToggle)
        {
            if (gPaletteFade.delayCounter < gPaletteFade_delay)
            {
                gPaletteFade.delayCounter++;
                return 2;
            }
            gPaletteFade.delayCounter = 0;
        }
        paletteOffset = 0;
        if (!gPaletteFade.objPaletteToggle)
        {
            selectedPalettes = gPaletteFade_selectedPalettes;
        }
        else
        {
            selectedPalettes = gPaletteFade_selectedPalettes >> 16;
            paletteOffset = OBJ_PLTT_OFFSET;
        }
        while (selectedPalettes)
        {
            if (selectedPalettes & 1)
                BlendPalette(paletteOffset,
                             16,
                             gPaletteFade.y,
                             gPaletteFade.blendColor);
            selectedPalettes >>= 1;
            paletteOffset += 16;
        }
        gPaletteFade.objPaletteToggle ^= 1;
        if (!gPaletteFade.objPaletteToggle)
        {
            if (gPaletteFade.y == gPaletteFade.targetY)
            {
                gPaletteFade_selectedPalettes = 0;
                gPaletteFade.softwareFadeFinishing = TRUE;
            }
            else
            {
                s8 val;

                if (!gPaletteFade.yDec)
                {
                    val = gPaletteFade.y;
                    val += gPaletteFade.deltaY;
                    if (val > gPaletteFade.targetY)
                        val = gPaletteFade.targetY;
                    gPaletteFade.y = val;
                }
                else
                {
                    val = gPaletteFade.y;
                    val -= gPaletteFade.deltaY;
                    if (val < gPaletteFade.targetY)
                        val = gPaletteFade.targetY;
                    gPaletteFade.y = val;
                }
            }
        }
        // gPaletteFade.active cannot change since the last time it was checked. So this
        // is equivalent to `return PALETTE_FADE_STATUS_ACTIVE;`
        return gPaletteFade.active ? PALETTE_FADE_STATUS_ACTIVE : PALETTE_FADE_STATUS_DONE;
    }
}

u8 UpdatePaletteFade(void)
{
    u8 result;
    u8 dummy = 0;

    if (sPlttBufferTransferPending)
        return PALETTE_FADE_STATUS_LOADING;
    if (gPaletteFade.mode == NORMAL_FADE)
        result = UpdateNormalPaletteFade();
    else if (gPaletteFade.mode == FAST_FADE)
        result = UpdateFastPaletteFade();
    else
        result = UpdateHardwarePaletteFade();
    sPlttBufferTransferPending = gPaletteFade.multipurpose1 | dummy;
    return result;
}

bool8 BeginNormalPaletteFade(u32 selectedPalettes, s8 delay, u8 startY, u8 targetY, u16 blendColor)
{
    u8 temp;
    u16 color = blendColor;

    if (gPaletteFade.active)
    {
        return FALSE;
    }
    else
    {
        gPaletteFade.deltaY = 2;
        if (delay < 0)
        {
            gPaletteFade.deltaY += (delay * -1);
            delay = 0;
        }
        gPaletteFade_selectedPalettes = selectedPalettes;
        gPaletteFade.delayCounter = delay;
        gPaletteFade_delay = delay;
        gPaletteFade.y = startY;
        gPaletteFade.targetY = targetY;
        gPaletteFade.blendColor = color;
        gPaletteFade.active = TRUE;
        gPaletteFade.mode = NORMAL_FADE;
        if (startY < targetY)
            gPaletteFade.yDec = FALSE;
        else
            gPaletteFade.yDec = TRUE;
        UpdatePaletteFade();
        temp = gPaletteFade.bufferTransferDisabled;
        gPaletteFade.bufferTransferDisabled = FALSE;
        CpuCopy32(gPlttBufferFaded, (void *)PLTT, PLTT_SIZE);
        sPlttBufferTransferPending = FALSE;
        if (gPaletteFade.mode == HARDWARE_FADE && gPaletteFade.active)
            UpdateBlendRegisters();
        gPaletteFade.bufferTransferDisabled = temp;
        return TRUE;
    }
}

void TransferPlttBuffer(void)
{
    if (!gPaletteFade.bufferTransferDisabled)
    {
        void *src = gPlttBufferFaded;
        void *dest = (void *)PLTT;
        DmaCopy16(3, src, dest, PLTT_SIZE);
        sPlttBufferTransferPending = FALSE;
        if (gPaletteFade.mode == HARDWARE_FADE && gPaletteFade.active)
            UpdateBlendRegisters();
    }
}

void BlendPalettes(u32 selectedPalettes, u8 coeff, u16 color)
{
    u16 paletteOffset;

    for (paletteOffset = 0; selectedPalettes; paletteOffset += 16)
    {
        if (selectedPalettes & 1)
            BlendPalette(paletteOffset, 16, coeff, color);
        selectedPalettes >>= 1;
    }
}
typedef void (*MainCallback)(void);
static void Task_UseFameCheckerFromField(u8),UseFameCheckerFromBag(void),Task_ItemUseWaitForFade(u8);
static bool8 FieldCB2_UseItemFromField(void),RunFieldCallback(void);
static bool32 ReturnToFieldLocal(u8 *);
static void CB2_ReturnToFieldLocal(void),CB2_ReturnToField(void),CB2_Overworld(void);
static struct {u8 state;} gMain;
static struct {void (*func)(u8);s16 data[16];} gTasks[1];
static MainCallback h_main,h_vblank,gFieldCallback;
static bool8 (*gFieldCallback2)(void);
static int h_scene,h_locked,h_frozen,h_weather_ready,h_weather_init,h_cleanup,h_record,h_item,h_species,h_param,h_lighting;
static bool8 gExitStairsMovementDisabled;
static u16 gSpecialVar_ItemId=363;
#define QL_EVENT_USED_ITEM 4
#define FADE_FROM_BLACK 0
#define FADE_TO_BLACK 1
#define MON_DATA_SPECIES_OR_EGG 0
struct Pokemon {u16 species;};
struct QuestLogEvent_Item {u16 itemId,species,itemParam;};
static void *Alloc(unsigned n){return malloc(n);}
static void Free(void *p){free(p);}
static u16 GetMonData(struct Pokemon *p,int attr){return p->species;}
static void SetQuestLogEvent(u8 id,void *p){struct QuestLogEvent_Item *d=p;h_record++;h_item=d->itemId;h_species=d->species;h_param=d->itemParam;}
static void ItemUse_SetQuestLogEvent(u8,struct Pokemon*,u16,u16);
static void SetMainCallback2(MainCallback cb){h_main=cb;gMain.state=0;}
static void CB2_BagMenuFromStartMenu(void){}
static void ItemMenu_SetExitCallback(MainCallback cb){}
static void ItemMenu_StartFadeToExitCallback(u8 id){}
static void StopPokemonLeagueLightingEffectTask(void){h_lighting=0;}
static void CleanupOverworldWindowsAndTilemaps(void){h_cleanup++;}
static void UseFameChecker(MainCallback cb){h_scene=1;h_vblank=NULL;}
static void DestroyTask(u8 id){gTasks[id].func=NULL;}
static u8 CreateTask(void(*fn)(u8),u8 priority){gTasks[0].func=fn;return 0;}
static void FreezeObjectEvents(void){h_frozen=1;}
static void UnfreezeObjectEvents(void){h_frozen=0;}
static void LockPlayerFieldControls(void){h_locked=1;}
static void UnlockPlayerFieldControls(void){h_locked=0;}
static bool8 IsWeatherNotFadingIn(void){return h_weather_ready;}
static void FadeScreen(u8 mode,s8 delay){h_weather_ready=0;BeginNormalPaletteFade(PALETTES_ALL,delay,mode==FADE_TO_BLACK?0:16,mode==FADE_TO_BLACK?16:0,RGB_BLACK);}
static void CpuFastFill16(u16 v,void *d,unsigned n){for(unsigned i=0;i<n/2;i++)((u16*)d)[i]=v;}
static void FieldClearVBlankHBlankCallbacks(void){h_vblank=NULL;}
static bool8 IsUpdateLinkStateCBActive(void){return FALSE;}
static void CB2_ReturnToFieldLink(void){abort();}
static void SetFieldVBlankCallback(void){h_vblank=TransferPlttBuffer;}
static void InitOverworldBgs(void){}
static void QuestLog_InitPalettesBackup(void){}
static void ResumeMap(bool8 link){memset(&gPaletteFade,0,sizeof(gPaletteFade));sPlttBufferTransferPending=0;gTasks[0].func=NULL;h_weather_init=0;h_weather_ready=0;}
static void ReloadObjectsAndRunReturnToFieldMapScript(void){}
static void SetCameraToTrackPlayer(void){}
static void InitViewGraphics(void){}
static void SetHelpContextForMap(void){}
static void FieldCB_DefaultWarpExit(void){abort();}
#include "original-field-functions.c"
static void CB2_Overworld(void){
 if(gTasks[0].func)gTasks[0].func(0);
 // Task_WeatherInit runs once, then WeatherMain's normal indoor branch
 // observes gPaletteFade.active before the main callback's palette tail.
 if(!h_weather_init)h_weather_init=1;
 else if(!gPaletteFade.active)h_weather_ready=1;
 UpdatePaletteFade();
}
static void reset(void){
 memset(&gPaletteFade,0,sizeof(gPaletteFade));sPlttBufferTransferPending=0;
 h_events[0]=0;h_record=0;h_cleanup=0;h_scene=0;h_locked=h_frozen=1;
 for(unsigned i=0;i<512;i++)gPlttBufferUnfaded[i]=gPlttBufferFaded[i]=h_pltt[i]=32767;
}
int main(void){
 puts("route,frame,state,active,visible_bg,visible_obj,locked,frozen,records,item,species,param,cleanup");
 reset();h_lighting=1;h_vblank=TransferPlttBuffer;gTasks[0].data[3]=1;
 for(int frame=0;frame<100;frame++){
  if(h_vblank)h_vblank();
  if(frame==0)FieldUseFunc_FameChecker(0);else if(gTasks[0].func)gTasks[0].func(0);
  UpdatePaletteFade();
  printf("entry,%d,%d,%u,%u,%u,%d,%d,%d,%d,%d,%d,%d\n",frame,h_scene,gPaletteFade.active,h_pltt[0]&31,h_pltt[256]&31,h_locked,h_frozen,h_record,h_item,h_species,h_param,h_cleanup);
  if(h_scene)break;
 }
 reset();gFieldCallback2=FieldCB2_UseItemFromField;h_main=CB2_ReturnToField;h_vblank=NULL;
 for(unsigned i=0;i<512;i++)gPlttBufferFaded[i]=h_pltt[i]=0;
 for(int frame=0;frame<100;frame++){
  if(h_vblank)h_vblank();h_main();
  printf("return,%d,%d,%u,%u,%u,%d,%d,%d,%d,%d,%d,%d\n",frame,h_main==CB2_Overworld?5:gMain.state,gPaletteFade.active,h_pltt[0]&31,h_pltt[256]&31,h_locked,h_frozen,h_record,h_item,h_species,h_param,h_cleanup);
  if(!h_locked)break;
 }
}
