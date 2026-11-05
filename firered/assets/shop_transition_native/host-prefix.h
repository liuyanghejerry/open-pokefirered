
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
