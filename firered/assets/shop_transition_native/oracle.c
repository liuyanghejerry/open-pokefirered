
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
// Host-only services. No palette/transition decisions live in these shims.
typedef void (*Callback)(void);
static void CB2_InitBuyMenu(void), CB2_BuyMenu(void), VBlankCB_BuyMenu(void);
static void Task_GoToBuyOrSellMenu(u8), Task_ExitBuyMenu(u8), Task_BuyMenu(u8);
static void ExitBuyMenu(u8);
static struct {u8 state;} gMain;
static struct {void (*func)(u8);s16 data[16];} gTasks[1];
static struct {u8 martType,selectedRow,scrollOffset;u16 itemPrice;} sShopData;
static int gMultiuseListMenuTemplate, h_windows=1,h_resources,h_input,h_exit,h_loads,h_frees,h_oam_memory[256];
static u8 sShopData_memory[32];
static Callback h_main,h_vblank,gFieldCallback;
static uintptr_t h_task_arg;
#define OAM h_oam_memory
#define tListTaskId data[0]
#define tItemId data[1]
#define LIST_NOTHING_CHOSEN -1
#define LIST_CANCEL -2
#define SE_SELECT 5
#define FADE_TO_BLACK 1
static void CB2_Field(void);
static void CB2_ReturnToField(void){}
static void CB2_GoToSellMenu(void){}
static void MapPostLoadHook_ReturnToShopMenu(void){}
static void SetWordTaskArg(u8 id,u8 offset,uintptr_t v){h_task_arg=v;}
static uintptr_t GetWordTaskArg(u8 id,u8 offset){return h_task_arg;}
static void SetMainCallback2(Callback cb){h_main=cb;gMain.state=0;}
static void SetVBlankCallback(Callback cb){h_vblank=cb;}
static void SetVBlankHBlankCallbacksToNull(void){h_vblank=NULL;}
static void CpuFastFill(int value,void *d,unsigned n){memset(d,value,n);}
static void ScanlineEffect_Stop(void){}
static void ResetTempTileDataBuffers(void){}
static void FreeAllSpritePalettes(void){}
static void ResetPaletteFade(void){memset(&gPaletteFade,0,sizeof(gPaletteFade));sPlttBufferTransferPending=0;}
static void ResetSpriteData(void){}
static void ResetTasks(void){gTasks[0].func=NULL;}
static void ClearScheduledBgCopiesToVram(void){}
static void ResetItemMenuIconState(void){}
static int InitShopData(void){h_resources=1;h_loads++;return TRUE;}
static int BuyMenuBuildListMenuTemplate(void){return TRUE;}
static void BuyMenuInitBgs(void){}
static void FillBgTilemapBufferRect_Palette0(int a,int b,int c,int d,int e,int f){}
static void BuyMenuInitWindows(int type){h_windows=1;}
static void BuyMenuDecompressBgGraphics(void){}
// Immediate host copy, equivalent to no remaining DMA request next callback.
static int FreeTempTileDataBuffersIfPossible(void){return FALSE;}
static void BuyMenuDrawGraphics(void){}
static void BuyMenuAddScrollIndicatorArrows(void){}
static u8 CreateTask(void (*func)(u8),u8 priority){gTasks[0].func=func;return 0;}
static int ListMenuInit(void *p,int a,int b){return 0;}
static void FreeAllWindowBuffers(void){h_windows=0;h_frees++;}
static void DestroyTask(u8 id){gTasks[id].func=NULL;}
static void DestroyListMenuTask(int id,void *a,void *b){}
static void BuyMenuFreeMemory(void){h_resources=0;FreeAllWindowBuffers();}
static void AnimateSprites(void){}
static void BuildOamBuffer(void){}
static void DoScheduledBgTilemapCopiesToVram(void){}
static void LoadOam(void){}
static void ProcessSpriteCopyRequests(void){}
static void RunTasks(void){if(gTasks[0].func)gTasks[0].func(0);}
static void FadeScreen(u8 mode,s8 delay){BeginNormalPaletteFade(PALETTES_ALL,delay,0,16,RGB_BLACK);}
static int ListMenu_ProcessInput(int id){h_input++;return h_exit?LIST_CANCEL:LIST_NOTHING_CHOSEN;}
static void ListMenuGetScrollAndRow(int id,u8 *scroll,u8 *row){}
static void PlaySE(int se){}
static void ClearWindowTilemap(int win){}
static void BuyMenuRemoveScrollIndicatorArrows(void){}
static void BuyMenuPrintCursor(int id,int mode){}
static void RecolorItemDescriptionBox(int mode){}
static int ItemId_GetPrice(int id){abort();}
static struct {u32 money;} h_save, *gSaveBlock1Ptr=&h_save;
static int IsEnoughMoney(void *p,int price){abort();}
static void BuyMenuReturnToItemList(u8 id){}
static void Task_BuyHowManyDialogueInit(u8 id){}
static const u8 gText_YouDontHaveMoney[1],gText_Var1CertainlyHowMany[1];
static u8 gStringVar1[1];
static void BuyMenuDisplayMessage(u8 id,const u8 *s,void (*cb)(u8)){abort();}
static void CopyItemName(int id,void *s){abort();}
static void Task_HandleShopMenuBuy(u8 taskId)
{
    SetWordTaskArg(taskId, 0xE, (uintptr_t)CB2_InitBuyMenu);
    FadeScreen(FADE_TO_BLACK, 0);
    gTasks[taskId].func = Task_GoToBuyOrSellMenu;
}

static void Task_HandleShopMenuSell(u8 taskId)
{
    SetWordTaskArg(taskId, 0xE, (uintptr_t)CB2_GoToSellMenu);
    FadeScreen(FADE_TO_BLACK, 0);
    gTasks[taskId].func = Task_GoToBuyOrSellMenu;
}

static void Task_GoToBuyOrSellMenu(u8 taskId)
{
    if (gPaletteFade.active)
        return;

    SetMainCallback2((void *)GetWordTaskArg(taskId, 0xE));
    FreeAllWindowBuffers();
    DestroyTask(taskId);
}

static void CB2_InitBuyMenu(void)
{
    u8 taskId;

    switch (gMain.state)
    {
    case 0:
        SetVBlankHBlankCallbacksToNull();
        CpuFastFill(0, (void *)OAM, 0x400);
        ScanlineEffect_Stop();
        ResetTempTileDataBuffers();
        FreeAllSpritePalettes();
        ResetPaletteFade();
        ResetSpriteData();
        ResetTasks();
        ClearScheduledBgCopiesToVram();
        ResetItemMenuIconState();
        if (!(InitShopData()) || !(BuyMenuBuildListMenuTemplate()))
            return;
        BuyMenuInitBgs();
        FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 0x20, 0x20);
        FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 0x20, 0x20);
        FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, 0x20, 0x20);
        FillBgTilemapBufferRect_Palette0(3, 0, 0, 0, 0x20, 0x20);
        BuyMenuInitWindows(sShopData.martType);
        BuyMenuDecompressBgGraphics();
        gMain.state++;
        break;
    case 1:
        if (FreeTempTileDataBuffersIfPossible())
            return;
        gMain.state++;
        break;
    default:
        sShopData.selectedRow = 0;
        sShopData.scrollOffset = 0;
        BuyMenuDrawGraphics();
        BuyMenuAddScrollIndicatorArrows();
        taskId = CreateTask(Task_BuyMenu, 8);
        gTasks[taskId].tListTaskId = ListMenuInit(&gMultiuseListMenuTemplate, 0, 0);
        BlendPalettes(PALETTES_ALL, 0x10, RGB_BLACK);
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, RGB_BLACK);
        SetVBlankCallback(VBlankCB_BuyMenu);
        SetMainCallback2(CB2_BuyMenu);
        break;
    }
}

static void CB2_BuyMenu(void)
{
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
    DoScheduledBgTilemapCopiesToVram();
}

static void VBlankCB_BuyMenu(void)
{
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}

static void Task_BuyMenu(u8 taskId)
{
    s16 *data = gTasks[taskId].data;

    if (!gPaletteFade.active)
    {
        s32 itemId = ListMenu_ProcessInput(tListTaskId);
        ListMenuGetScrollAndRow(tListTaskId, &sShopData.scrollOffset, &sShopData.selectedRow);
        switch (itemId)
        {
        case LIST_NOTHING_CHOSEN:
            break;
        case LIST_CANCEL:
            PlaySE(SE_SELECT);
            ExitBuyMenu(taskId);
            break;
        default:
            PlaySE(SE_SELECT);
            tItemId = itemId;
            ClearWindowTilemap(5);
            BuyMenuRemoveScrollIndicatorArrows();
            BuyMenuPrintCursor(tListTaskId, 2);
            RecolorItemDescriptionBox(1);
            sShopData.itemPrice = ItemId_GetPrice(itemId);
            if (!IsEnoughMoney(&gSaveBlock1Ptr->money, sShopData.itemPrice))
            {
                BuyMenuDisplayMessage(taskId, gText_YouDontHaveMoney, BuyMenuReturnToItemList);
            }
            else
            {
                CopyItemName(itemId, gStringVar1);
                BuyMenuDisplayMessage(taskId, gText_Var1CertainlyHowMany, Task_BuyHowManyDialogueInit);
            }
            break;
        }
    }
}

static void ExitBuyMenu(u8 taskId)
{
    gFieldCallback = MapPostLoadHook_ReturnToShopMenu;
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK);
    gTasks[taskId].func = Task_ExitBuyMenu;
}

static void Task_ExitBuyMenu(u8 taskId)
{
    s16 *data = gTasks[taskId].data;

    if (!gPaletteFade.active)
    {
        DestroyListMenuTask(tListTaskId, NULL, NULL);
        BuyMenuFreeMemory();
        SetMainCallback2(CB2_ReturnToField);
        DestroyTask(taskId);
    }
}
static void CB2_Field(void){RunTasks();AnimateSprites();BuildOamBuffer();UpdatePaletteFade();}
static int phase(void) {
    if(h_main==CB2_Field)return 1;
    if(h_main==CB2_InitBuyMenu)return 2;
    if(h_main==CB2_BuyMenu)return gTasks[0].func==Task_ExitBuyMenu?4:3;
    return 5;
}
int main(void) {
    puts("frame,phase,init,active,cpu_bg,cpu_obj,visible_bg,visible_obj,resources,input_reads,window_frees");
    for(unsigned i=0;i<512;i++)gPlttBufferUnfaded[i]=gPlttBufferFaded[i]=h_pltt[i]=32767;
    h_main=CB2_Field;h_vblank=TransferPlttBuffer;gTasks[0].func=Task_HandleShopMenuBuy;
    for(unsigned frame=0;frame<120;frame++) {
        if(h_vblank)h_vblank();
        h_main();
        printf("%u,%d,%u,%u,%u,%u,%u,%u,%d,%d,%d\n",frame,phase(),gMain.state,
            gPaletteFade.active,gPlttBufferFaded[0]&31,gPlttBufferFaded[256]&31,
            h_pltt[0]&31,h_pltt[256]&31,h_resources,h_input,h_frees);
        if(h_input)h_exit=1;
        if(h_main==CB2_ReturnToField)break;
    }
    return 0;
}
