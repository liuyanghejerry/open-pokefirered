#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;typedef uint32_t bool32;
#define TRUE 1
#define FALSE 0
#define PALETTES_ALL 0xffffffffu
#define RGB_BLACK 0
#define BG_PLTT_ID(x) (x)
#define PLTT_SIZE_4BPP 32
#define WIN_HEADER 0
#define WIN_BODY 1
#define WIN_FOOTER 2
struct PaletteState {u8 bufferTransferDisabled;} gPaletteFade;
struct Gfx {const u8 *tiles,*pal,*map;};struct Card {u8 enterExitState;const struct Gfx *gfx;u16 windowIds[3];u8 bgTilemapBuffer[4096];};
static struct Card card;static struct Card *sWonderCardData=&card;static u8 sWindowTemplates[3]={0,1,2};static u8 gGiftIsFromEReader=0;static int fade_busy=0,dma_busy=0,bg[4]={1,0,0,1},windows=0,sprites=0;static unsigned frame=0;
static void event(const char *name,int a,int b){printf("event %u %s %d %d\n",frame,name,a,b);}
static int UpdatePaletteFade(void){event("UpdatePaletteFade",fade_busy,0);return fade_busy;}
static void BeginNormalPaletteFade(u32 mask,int delay,int start,int target,int color){(void)mask;(void)delay;(void)color;event("BeginNormalPaletteFade",start,target);UpdatePaletteFade();}
#define FillBgTilemapBufferRect_Palette0(bg,...) event("FillBg",bg,0)
#define CopyBgTilemapBufferToVram(bg) event("CopyBg",bg,0)
#define DecompressAndCopyTileDataToVram(bg,...) event("DecompressTiles",bg,0)
static int AddWindow(u8 *p){++windows;event("AddWindow",*p,windows);return *p;}
static int FreeTempTileDataBuffersIfPossible(void){event("DmaBusy",dma_busy,0);return dma_busy;}
#define LoadPalette(p,pal,size) event("LoadPalette",pal,size)
#define LZ77UnCompWram(a,b) event("DecompressMap",0,0)
#define CopyRectToBgTilemapBufferRect(bg,...) event("CopyRectMap",bg,0)
static void BufferCardText(void){event("BufferCardText",0,0);}
static void DrawCardWindow(u8 win){event("DrawCardWindow",win,0);}
static void LoadMonIconPalettes(void){event("LoadMonIconPalettes",0,0);}
static void ShowBg(int i){bg[i]=1;event("ShowBg",i,0);}
static void HideBg(int i){bg[i]=0;event("HideBg",i,0);}
static void CreateCardSprites(void){sprites=1;event("CreateCardSprites",0,0);}
static void DestroyCardSprites(void){sprites=0;event("DestroyCardSprites",0,0);}
static void FreeMonIconPalettes(void){event("FreeMonIconPalettes",0,0);}
static void RemoveWindow(u16 id){--windows;event("RemoveWindow",id,windows);}
static void PrintMysteryGiftOrEReaderTopMenu(int er,int cancel){event("TopMenu",er,cancel);}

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
int main(void){static const struct Gfx gfx={0};card.gfx=&gfx;for(int direction=0;direction<2;direction++){int dark_wait=0,dma_wait=0,light_wait=0;for(int i=0;i<128;i++,frame++){u8 before=card.enterExitState;fade_busy=0;dma_busy=0;if(before==1&&dark_wait++<2)fade_busy=1;if(direction==0&&before==3&&dma_wait++<2)dma_busy=1;if(before==(direction?7:8)&&light_wait++<2)fade_busy=1;int result=direction?WonderCard_Exit(1):WonderCard_Enter();printf("state %u %d %u %u %d %d %d %d %d %d %d\n",frame,direction,before,card.enterExitState,result,gPaletteFade.bufferTransferDisabled,bg[0],bg[1],bg[2],windows,sprites);if(result==1){frame++;break;}}}return 0;}
