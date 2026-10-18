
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
static void BlendPalette(u16,u16,u8,u16);
static void BlendPalette(u16 palOffset, u16 numEntries, u8 coeff, u16 blendColor)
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
void ResetPaletteFadeControl(void)
{
    gPaletteFade.multipurpose1 = 0;
    gPaletteFade.multipurpose2 = 0;
    gPaletteFade.delayCounter = 0;
    gPaletteFade.y = 0;
    gPaletteFade.targetY = 0;
    gPaletteFade.blendColor = 0;
    gPaletteFade.active = FALSE;
    gPaletteFade.multipurpose2 = 0; // assign same value twice
    gPaletteFade.yDec = FALSE;
    gPaletteFade.bufferTransferDisabled = FALSE;
    gPaletteFade.shouldResetBlendRegisters = FALSE;
    gPaletteFade.hardwareFadeFinishing = FALSE;
    gPaletteFade.softwareFadeFinishing = FALSE;
    gPaletteFade.softwareFadeFinishingCounter = 0;
    gPaletteFade.objPaletteToggle = 0;
    gPaletteFade.deltaY = 2;
}
void LoadPalette(const void *src, u16 offset, u16 size)
{
    CpuCopy16(src, &gPlttBufferUnfaded[offset], size);
    CpuCopy16(src, &gPlttBufferFaded[offset], size);
}

#define MAX_DMA_REQUESTS 128

static struct {
    /* 0x00 */ const u8 *src;
    /* 0x04 */ u8 *dest;
    /* 0x08 */ u16 size;
    /* 0x0A */ u16 mode;
    /* 0x0C */ u32 value;
} gDma3Requests[128];

static volatile bool8 gDma3ManagerLocked;
static u8 gDma3RequestCursor;

void ClearDma3Requests(void)
{
    int i;

    gDma3ManagerLocked = TRUE;
    gDma3RequestCursor = 0;

    for(i = 0; i < (u8)NELEMS(gDma3Requests); i++)
    {
        gDma3Requests[i].size = 0;
        gDma3Requests[i].src = 0;
        gDma3Requests[i].dest = 0;
    }

    gDma3ManagerLocked = FALSE;
}

void ProcessDma3Requests(void)
{
    u16 bytesTransferred;

    if (gDma3ManagerLocked)
        return;

    bytesTransferred = 0;

    // as long as there are DMA requests to process (unless size or vblank is an issue), do not exit
    while (gDma3Requests[gDma3RequestCursor].size != 0)
    {
        bytesTransferred += gDma3Requests[gDma3RequestCursor].size;

        if (bytesTransferred > 40 * 1024)
            return; // don't transfer more than 40 KiB
        if (*(u8 *)REG_ADDR_VCOUNT > 224)
            return; // we're about to leave vblank, stop

        switch (gDma3Requests[gDma3RequestCursor].mode)
        {
        case DMA_REQUEST_COPY32: // regular 32-bit copy
            Dma3CopyLarge32_(gDma3Requests[gDma3RequestCursor].src,
                             gDma3Requests[gDma3RequestCursor].dest,
                             gDma3Requests[gDma3RequestCursor].size);
            break;
        case DMA_REQUEST_FILL32: // repeat a single 32-bit value across RAM
            Dma3FillLarge32_(gDma3Requests[gDma3RequestCursor].value,
                             gDma3Requests[gDma3RequestCursor].dest,
                             gDma3Requests[gDma3RequestCursor].size);
            break;
        case DMA_REQUEST_COPY16:    // regular 16-bit copy
            Dma3CopyLarge16_(gDma3Requests[gDma3RequestCursor].src,
                             gDma3Requests[gDma3RequestCursor].dest,
                             gDma3Requests[gDma3RequestCursor].size);
            break;
        case DMA_REQUEST_FILL16: // repeat a single 16-bit value across RAM
            Dma3FillLarge16_(gDma3Requests[gDma3RequestCursor].value,
                             gDma3Requests[gDma3RequestCursor].dest,
                             gDma3Requests[gDma3RequestCursor].size);
            break;
        }

        // Free the request
        gDma3Requests[gDma3RequestCursor].src = NULL;
        gDma3Requests[gDma3RequestCursor].dest = NULL;
        gDma3Requests[gDma3RequestCursor].size = 0;
        gDma3Requests[gDma3RequestCursor].mode = 0;
        gDma3Requests[gDma3RequestCursor].value = 0;
        gDma3RequestCursor++;

        if (gDma3RequestCursor >= MAX_DMA_REQUESTS) // loop back to the first DMA request
            gDma3RequestCursor = 0;
    }
}

s16 RequestDma3Copy(const void *src, void *dest, u16 size, u8 mode)
{
    int cursor;
    int var = 0;

    gDma3ManagerLocked = 1;

    cursor = gDma3RequestCursor;
    while(1)
    {
        if(!gDma3Requests[cursor].size) // an empty copy was found and the current cursor will be returned.
        {
            gDma3Requests[cursor].src = src;
            gDma3Requests[cursor].dest = dest;
            gDma3Requests[cursor].size = size;

            if(mode == DMA3_32BIT)
                gDma3Requests[cursor].mode = DMA_REQUEST_COPY32;
            else
                gDma3Requests[cursor].mode = DMA_REQUEST_COPY16;

            gDma3ManagerLocked = FALSE;
            return (s16)cursor;
        }
        if(++cursor >= 0x80) // loop back to start.
        {
            cursor = 0;
        }
        if(++var >= 0x80) // max checks were made. all resulted in failure.
        {
            break;
        }
    }
    gDma3ManagerLocked = FALSE;
    return -1;
}

s16 RequestDma3Fill(s32 value, void *dest, u16 size, u8 mode)
{
    int cursor;
    int var = 0;

    cursor = gDma3RequestCursor;
    gDma3ManagerLocked = 1;

    while(1)
    {
        if(!gDma3Requests[cursor].size)
        {
            gDma3Requests[cursor].dest = dest;
            gDma3Requests[cursor].size = size;
            gDma3Requests[cursor].mode = mode;
            gDma3Requests[cursor].value = value;

            if(mode == DMA3_32BIT)
                gDma3Requests[cursor].mode = DMA_REQUEST_FILL32;
            else
                gDma3Requests[cursor].mode = DMA_REQUEST_FILL16;

            gDma3ManagerLocked = FALSE;
            return (s16)cursor;
        }
        if(++cursor >= 0x80) // loop back to start.
        {
            cursor = 0;
        }
        if(++var >= 0x80) // max checks were made. all resulted in failure.
        {
            break;
        }
    }
    gDma3ManagerLocked = FALSE;
    return -1;
}

s16 WaitDma3Request(s16 index)
{
    int current = 0;

    if (index == -1)
    {
        for (; current < 0x80; current ++)
            if (gDma3Requests[current].size)
                return -1;

        return 0;
    }

    if (gDma3Requests[index].size)
        return -1;

    return 0;
}

static u32 sDmaBusyBitfield[4];
static void *sTempTileDataBuffers[16];static int sTempTileDataBufferCursor;
bool8 IsDma3ManagerBusyWithBgCopy(void)
{
    int i;

    for (i = 0; i < 0x80; i++)
    {
        u8 div = i / 0x20;
        u8 mod = i % 0x20;

        if ((sDmaBusyBitfield[div] & (1 << mod)))
        {
            s8 reqSpace = WaitDma3Request(i);
            if (reqSpace == -1)
                return TRUE;
            sDmaBusyBitfield[div] &= ~(1 << mod);
        }
    }
    return FALSE;
}
bool8 FreeTempTileDataBuffersIfPossible(void)
{
    int i;

    if (!IsDma3ManagerBusyWithBgCopy())
    {
        if (sTempTileDataBufferCursor)
        {
            for (i = 0; i < sTempTileDataBufferCursor; i++)
            {
                FREE_AND_SET_NULL(sTempTileDataBuffers[i]);
            }
            sTempTileDataBufferCursor = 0;
        }
        return FALSE;
    }
    else
    {
        return TRUE;
    }
}

static u16 h_bg[4][1024],h_vram[4][1024],h_tiles[1024],h_tilevram[1024];
static unsigned h_windows,h_visible,h_icons,h_buffered,h_drawn;
static void mark(s16 cursor){if(cursor<0)abort();sDmaBusyBitfield[cursor/32]|=1u<<(cursor%32);}
static void FillBgTilemapBufferRect_Palette0(int bg,int tile,int x,int y,int w,int h){(void)x;(void)y;for(int i=0;i<w*h;i++)h_bg[bg][i]=tile;}
static void CopyBgTilemapBufferToVram(int bg){mark(RequestDma3Copy(h_bg[bg],h_vram[bg],2048,DMA3_16BIT));event("QueueMap");}
static void *DecompressAndCopyTileDataToVram(int bg,const void*src,u32 size,u16 offset,u8 mode){(void)bg;(void)src;(void)size;(void)offset;(void)mode;void *p=malloc(512);memcpy(p,h_tiles,512);sTempTileDataBuffers[sTempTileDataBufferCursor++]=p;mark(RequestDma3Copy(p,h_tilevram,512,DMA3_16BIT));event("QueueTiles");return p;}
static u8 AddWindow(const int*t){(void)t;return h_windows++;}
static void RemoveWindow(int id){(void)id;h_windows--;}
static void LZ77UnCompWram(const void*s,void*d){(void)s;memset(d,0,1200);}
static void CopyRectToBgTilemapBufferRect(int bg,const void*src,int a,int b,int c,int d,int e,int f,int g,int h,int i,int j,int k){(void)src;(void)bg;(void)a;(void)b;(void)c;(void)d;(void)e;(void)f;(void)g;(void)h;(void)i;(void)j;(void)k;}
static void BufferCardText(void){h_buffered++;event("BufferText");}
static void DrawCardWindow(int win){(void)win;h_drawn++;event("DrawWindow");}
static void LoadMonIconPalettes(void){u16 p[16];for(int i=0;i<16;i++)p[i]=0x03E0;LoadPalette(p,256,32);event("LoadIconPal");}
static void FreeMonIconPalettes(void){event("FreeIconPal");}
static void ShowBg(int bg){h_visible|=1u<<bg;}
static void HideBg(int bg){h_visible&=~(1u<<bg);}
static void CreateCardSprites(void){h_icons=1;event("CreateSprites");}
static void DestroyCardSprites(void){h_icons=0;event("DestroySprites");}
static void PrintMysteryGiftOrEReaderTopMenu(int a,int b){(void)a;(void)b;event("PrintTopMenu");}
enum{WIN_HEADER,WIN_BODY,WIN_FOOTER};
static int sWindowTemplates[3];
struct WonderGraphics{const void*tiles;const void*map;const u16*pal;};
static u16 h_cardpal[16];
static struct WonderGraphics h_gfx={h_tiles,h_tiles,h_cardpal};
struct CardData{unsigned enterExitState;u8 windowIds[3];u16 bgTilemapBuffer[600];const struct WonderGraphics*gfx;};
static struct CardData h_card,*sWonderCardData=&h_card;
static int gGiftIsFromEReader;
s32 WonderCard_Enter(void)
{
    if (sWonderCardData == NULL)
        return -1;
    switch(sWonderCardData->enterExitState)
    {
        case 0:
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK);
            break;
        case 1:
            if (UpdatePaletteFade())
                return 0;
            break;
        case 2:
            FillBgTilemapBufferRect_Palette0(0, 0x000, 0, 0, 30, 20);
            FillBgTilemapBufferRect_Palette0(1, 0x000, 0, 0, 30, 20);
            FillBgTilemapBufferRect_Palette0(2, 0x000, 0, 0, 30, 20);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            DecompressAndCopyTileDataToVram(2, sWonderCardData->gfx->tiles, 0, 0x008, 0);
            sWonderCardData->windowIds[WIN_HEADER] = AddWindow(&sWindowTemplates[WIN_HEADER]);
            sWonderCardData->windowIds[WIN_BODY] = AddWindow(&sWindowTemplates[WIN_BODY]);
            sWonderCardData->windowIds[WIN_FOOTER] = AddWindow(&sWindowTemplates[WIN_FOOTER]);
            break;
        case 3:
            if (FreeTempTileDataBuffersIfPossible())
                return 0;
            gPaletteFade.bufferTransferDisabled = TRUE;
            LoadPalette(sWonderCardData->gfx->pal, BG_PLTT_ID(1), PLTT_SIZE_4BPP);
            LZ77UnCompWram(sWonderCardData->gfx->map, sWonderCardData->bgTilemapBuffer);
            CopyRectToBgTilemapBufferRect(2, sWonderCardData->bgTilemapBuffer, 0, 0, 30, 20, 0, 0, 30, 20, 1, 0x008, 0);
            CopyBgTilemapBufferToVram(2);
            break;
        case 4:
            BufferCardText();
            break;
        case 5:
            DrawCardWindow(WIN_HEADER);
            DrawCardWindow(WIN_BODY);
            DrawCardWindow(WIN_FOOTER);
            CopyBgTilemapBufferToVram(1);
            break;
        case 6:
            LoadMonIconPalettes();
            break;
        case 7:
            ShowBg(1);
            ShowBg(2);
            gPaletteFade.bufferTransferDisabled = FALSE;
            CreateCardSprites();
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK);
            UpdatePaletteFade();
            break;
        default:
            if (UpdatePaletteFade())
                return 0;
            sWonderCardData->enterExitState = 0;
            return 1;
    }
    sWonderCardData->enterExitState++;
    return 0;
}
s32 WonderCard_Exit(bool32 useCancel)
{
    if (sWonderCardData == NULL)
        return -1;
    switch (sWonderCardData->enterExitState)
    {
        case 0:
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK);
            break;
        case 1:
            if (UpdatePaletteFade())
                return 0;
            break;
        case 2:
            FillBgTilemapBufferRect_Palette0(0, 0x000, 0, 0, 30, 20);
            FillBgTilemapBufferRect_Palette0(1, 0x000, 0, 0, 30, 20);
            FillBgTilemapBufferRect_Palette0(2, 0x000, 0, 0, 30, 20);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            break;
        case 3:
            HideBg(1);
            HideBg(2);
            RemoveWindow(sWonderCardData->windowIds[WIN_FOOTER]);
            RemoveWindow(sWonderCardData->windowIds[WIN_BODY]);
            RemoveWindow(sWonderCardData->windowIds[WIN_HEADER]);
            break;
        case 4:
            DestroyCardSprites();
            FreeMonIconPalettes();
            break;
        case 5:
            PrintMysteryGiftOrEReaderTopMenu(gGiftIsFromEReader, useCancel);
            break;
        case 6:
            CopyBgTilemapBufferToVram(0);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK);
            break;
        default:
            if (UpdatePaletteFade())
                return 0;
            sWonderCardData->enterExitState = 0;
            return 1;
    }
    sWonderCardData->enterExitState++;
    return 0;
}

static int h_mode,h_result;
static void RunTasks(void){event("Tasks");h_result=h_mode?WonderCard_Exit(0):WonderCard_Enter();}
static void RunTextPrinters(void){h_text++;event("Text");}
static void AnimateSprites(void){h_animate++;event("Animate");}
static void BuildOamBuffer(void){h_build++;event("BuildOam");}
static void ProcessSpriteCopyRequests(void){h_sprite_copies++;event("SpriteCopies");}
static void LoadOam(void){h_oam++;event("LoadOam");}
void CB2_MysteryGiftEReader(void)
{
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
}
static void VBlankCB_MysteryGiftEReader(void)
{
    ProcessSpriteCopyRequests();
    LoadOam();
    TransferPlttBuffer();
}

static void reset(void){memset(&gPaletteFade,0,sizeof(gPaletteFade));ResetPaletteFadeControl();sPlttBufferTransferPending=0;ClearDma3Requests();memset(sDmaBusyBitfield,0,sizeof(sDmaBusyBitfield));memset(&h_card,0,sizeof(h_card));h_card.gfx=&h_gfx;for(int i=0;i<512;i++)gPlttBufferFaded[i]=gPlttBufferUnfaded[i]=h_pltt[i]=(i<256?0x001F:0x7C00);for(int i=0;i<16;i++)h_cardpal[i]=0x7FFF;h_sync=h_vblank_pal=h_dma_copies=h_tick=h_windows=h_visible=h_icons=h_buffered=h_drawn=0;h_sprite_copies=h_oam=h_text=h_animate=h_build=0;h_events[0]=0;h_mode=h_result=0;h_vcount=160;}
static unsigned queued(void){unsigned n=0;for(int i=0;i<128;i++)n+=gDma3Requests[i].size!=0;return n;}
static void row(const char*name,const char*stage,unsigned before){printf("%s,%u,%s,%u,%u,%d,%u,%u,%u,%u,%u,%08x,%u,%u,%04x,%04x,%04x,%04x,%u,%u,%u,%u,%u,%s\n",name,h_tick,stage,before,h_card.enterExitState,h_result,gPaletteFade.active,gPaletteFade.y,gPaletteFade.objPaletteToggle,gPaletteFade.softwareFadeFinishing,gPaletteFade.softwareFadeFinishingCounter,sPlttBufferTransferPending,gPaletteFade.bufferTransferDisabled,queued(),gPlttBufferFaded[16],gPlttBufferFaded[256],h_pltt[16],h_pltt[256],h_windows,h_visible,h_icons,h_sync,h_vblank_pal,h_events);}
static void frame(const char*name,int hold_dma){unsigned before=h_card.enterExitState;h_events[0]=0;CB2_MysteryGiftEReader();row(name,"callback",before);VBlankCB_MysteryGiftEReader();event("GpuRegs");h_vcount=hold_dma?225:160;ProcessDma3Requests();row(name,"vblank",before);h_tick++;}
int main(void){puts("case,frame,stage,before_state,after_state,result,active,y,obj,finishing,finish_count,pending,transfer_disabled,queued,buffer_bg,buffer_obj,pltt_bg,pltt_obj,windows,visible,icons,forced_copies,vblank_copies,events");reset();while(!h_result&&h_tick<200)frame("enter-normal",0);h_mode=1;h_result=0;while(!h_result&&h_tick<400)frame("exit-normal",0);reset();while(!h_result&&h_tick<200){int hold=h_card.enterExitState==2||(h_card.enterExitState==3&&h_tick<28);frame("enter-dma-held",hold);}reset();gPaletteFade.bufferTransferDisabled=1;h_events[0]=0;BeginNormalPaletteFade(PALETTES_ALL,0,0,16,0);row("begin-while-disabled","after-begin",0);h_events[0]=0;UpdatePaletteFade();row("begin-while-disabled","update1",0);UpdatePaletteFade();row("begin-while-disabled","update2-no-vblank",0);VBlankCB_MysteryGiftEReader();row("begin-while-disabled","disabled-vblank",0);gPaletteFade.bufferTransferDisabled=0;VBlankCB_MysteryGiftEReader();row("begin-while-disabled","enabled-vblank",0);return 0;}
