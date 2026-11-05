#include <assert.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16; typedef uint8_t bool8;
#define TRUE 1
#define FALSE 0
#define B_HEALTHBAR_NUM_PIXELS 48
enum {HP_BAR_EMPTY,HP_BAR_RED,HP_BAR_YELLOW,HP_BAR_GREEN,HP_BAR_FULL};
#define BG_PLTT_ID(n) ((n)*16)
#define PLTT_ID(n) ((n)*16)
#define PLTT_SIZEOF(n) ((n)*2)
#define PLTT_SIZE_4BPP 32
#define CpuCopy16(src,dst,size) memcpy(dst,src,size)
#define AllocZeroed(size) calloc(1,size)
#define Free(ptr) free(ptr)
#define WINDOW_PALETTE_NUM 0
#define COPYWIN_GFX 2
#define COPYWIN_FULL 3
#define PIXEL_FILL(n) ((n)*17)
#define PARTY_BOX_LEFT_COLUMN 0
#define PARTY_BOX_RIGHT_COLUMN 1
static u8 gfx[2048],sSlotTilemap_Main[70],sSlotTilemap_MainNoHP[70],sSlotTilemap_Wide[54],sSlotTilemap_WideNoHP[54],sSlotTilemap_WideEmpty[54];
static u16 sourcePalette[176],gPlttBufferUnfaded[256],gPlttBufferFaded[256];
static u8 buffer[112*32],windowWidth,windowHeight,windowPalette;
struct PartyMenuBoxInfoRects {void (*blitFunc)(u8,u8,u8,u8,u8,bool8);u8 dimensions[24];u8 descTextLeft,descTextTop,descTextWidth,descTextHeight;};
struct PartyMenuBox {const struct PartyMenuBoxInfoRects *infoRects;u8 windowId;};
static void BlitBitmapToPartyWindow_LeftColumn(u8,u8,u8,u8,u8,bool8);
static void BlitBitmapToPartyWindow_RightColumn(u8,u8,u8,u8,u8,bool8);
#include "tables.inc"
static u8 GetWindowAttribute(u8 window,u8 attr) {assert(window==0&&attr==WINDOW_PALETTE_NUM);return windowPalette;}
static const u16 *GetPartyMenuPalBufferPtr(u8 at) {return &sourcePalette[at];}
static const u8 *GetPartyMenuBgTile(u8 tile) {assert(tile<64);return &gfx[tile*32];}
static void LoadPalette(const u16 *src,u16 at,u16 size) {assert(at+size/2<=256);memcpy(&gPlttBufferUnfaded[at],src,size);memcpy(&gPlttBufferFaded[at],src,size);}
static void put(int x,int y,u8 color) {if(x<0||y<0||x>=windowWidth*8||y>=windowHeight*8)return;size_t at=(y/8*windowWidth+x/8)*32+y%8*4+x%8/2;unsigned shift=x%2*4;buffer[at]=(buffer[at]&~(15<<shift))|(color<<shift);}
static void BlitBitmapToWindow(u8 window,const u8 *src,u8 x,u8 y,u16 width,u16 height) {assert(window==0);for(unsigned yy=0;yy<height;yy++)for(unsigned xx=0;xx<width;xx++){size_t at=(yy/8*(width/8)+xx/8)*32+yy%8*4+xx%8/2;put(x+xx,y+yy,(src[at]>>(xx%2*4))&15);}}
static void FillWindowPixelRect(u8 window,u8 color,u8 x,u8 y,u8 width,u8 height) {assert(window==0);for(unsigned yy=0;yy<height;yy++)for(unsigned xx=0;xx<width;xx++)put(x+xx,y+yy,color);}
static void CopyWindowToVram(u8 window,u8 mode) {assert(window==0&&(mode==COPYWIN_GFX||mode==COPYWIN_FULL));}
static u16 tilemap[2048],sTileNum,windowBase;
static u8 sPaletteNum,windowLeft,windowTop;
static void FillBgTilemapBufferRect(u8 bg,u16 tile,u8 x,u8 y,u8 w,u8 h,u8 pal) {assert(bg==2);for(u8 yy=0;yy<h;yy++)for(u8 xx=0;xx<w;xx++)tilemap[(y+yy)*32+x+xx]=tile|(pal<<12);}
static void CallWindowFunction(u8 window,void (*fn)(u8,u8,u8,u8,u8,u8)) {assert(window==0);fn(2,windowLeft,windowTop,windowWidth,windowHeight,windowPalette);}
static void FillWindowPixelBuffer(u8 window,u8 color) {assert(window==0);memset(buffer,color,windowWidth*windowHeight*32);}
static void PutWindowTilemap(u8 window) {assert(window==0);for(u8 y=0;y<windowHeight;y++)for(u8 x=0;x<windowWidth;x++)tilemap[(windowTop+y)*32+windowLeft+x]=(windowBase+y*windowWidth+x)|(windowPalette<<12);}
static void ClearWindowTilemap(u8 window) {assert(window==0);FillBgTilemapBufferRect(2,0,windowLeft,windowTop,windowWidth,windowHeight,0);}
static void WindowFunc_DrawStdFrameWithCustomTileAndPalette(u8,u8,u8,u8,u8,u8);
static void WindowFunc_ClearStdWindowAndFrameToTransparent(u8,u8,u8,u8,u8,u8);
#include "menu.inc"
#include "hp.inc"
#include "party.inc"
static uint64_t hash(const u8 *bytes,size_t size) {uint64_t h=UINT64_C(14695981039346656037);for(size_t i=0;i<size;i++)h=(h^bytes[i])*UINT64_C(1099511628211);return h;}
static void read_asset(FILE *f,void *out,size_t size) {assert(fread(out,1,size,f)==size);}
int main(int argc,char **argv) {
    assert(argc==2);FILE *f=fopen(argv[1],"rb");assert(f);
    read_asset(f,gfx,sizeof(gfx));read_asset(f,sourcePalette,sizeof(sourcePalette));
    read_asset(f,sSlotTilemap_Main,sizeof(sSlotTilemap_Main));read_asset(f,sSlotTilemap_MainNoHP,sizeof(sSlotTilemap_MainNoHP));
    read_asset(f,sSlotTilemap_Wide,sizeof(sSlotTilemap_Wide));read_asset(f,sSlotTilemap_WideNoHP,sizeof(sSlotTilemap_WideNoHP));read_asset(f,sSlotTilemap_WideEmpty,sizeof(sSlotTilemap_WideEmpty));assert(fgetc(f)==EOF);fclose(f);
    for(u8 left=0;left<2;left++) {
        windowWidth=left?10:18;windowHeight=left?7:3;
        struct PartyMenuBox box={&sPartyBoxInfoRects[left?0:1],0};
        for(u8 kind=0;kind<3;kind++) {
            memset(buffer,0,sizeof(buffer));
            if(kind==2)DrawEmptySlot(0);else box.infoRects->blitFunc(0,0,0,0,0,kind==1);
            printf("B,%u,%u,%" PRIu64 "\n",left,kind,hash(buffer,windowWidth*windowHeight*32));
        }
        for(u16 max=1;max<=999;max+=(max<100?7:113))for(u16 hp=0;hp<=max;hp+=(hp==0?1:(hp<10?1:23))) {
            memset(buffer,0,sizeof(buffer));windowPalette=3;memcpy(gPlttBufferUnfaded,sourcePalette,sizeof(sourcePalette));memcpy(gPlttBufferFaded,sourcePalette,sizeof(sourcePalette));
            DisplayPartyPokemonHPBar(hp,max,&box);
            printf("H,%u,%u,%u,%" PRIu64 ",%u,%u\n",left,hp,max,hash(buffer,windowWidth*windowHeight*32),gPlttBufferFaded[57],gPlttBufferFaded[58]);
        }
    }
    for(u8 slot=0;slot<6;slot++)for(u8 flags=0;flags<4;flags++) {
        memcpy(gPlttBufferUnfaded,sourcePalette,sizeof(sourcePalette));memcpy(gPlttBufferFaded,sourcePalette,sizeof(sourcePalette));
        for(u8 i=4;i<=8;i++)PartyPaletteBufferCopy(i);
        windowPalette=slot+3;struct PartyMenuBox box={&sPartyBoxInfoRects[0],0};LoadPartyBoxPalette(&box,flags);
        printf("P,%u,%u",slot,flags);for(u8 i=0;i<16;i++)printf(",%u",gPlttBufferFaded[windowPalette*16+i]);puts("");
    }
    const u16 menus[][8]={{1,15,28,4,14,0x1df,0x4f,13},{1,17,21,2,15,0x24f,0x58,15},
        {1,17,16,2,15,0x279,0x58,15},{19,13,10,6,14,0x2bf,0x4f,13},{19,15,10,4,14,0x2bf,0x4f,13}};
    for(unsigned m=0;m<sizeof(menus)/sizeof(menus[0]);m++) {
        const u16 *row=menus[m];windowLeft=row[0];windowTop=row[1];windowWidth=row[2];windowHeight=row[3];windowPalette=row[4];windowBase=row[5];
        for(unsigned i=0;i<2048;i++)tilemap[i]=0x1234;
        for(u8 clear=0;clear<2;clear++) {
            if(clear)ClearStdWindowAndFrameToTransparent(0,FALSE);else DrawStdFrameWithCustomTileAndPalette(0,FALSE,row[6],row[7]);
            printf("M,%u",clear);for(u8 i=0;i<8;i++)printf(",%u",row[i]);
            printf(",%" PRIu64 ",%" PRIu64 "\n",hash((const u8 *)tilemap,sizeof(tilemap)),hash(buffer,windowWidth*windowHeight*32));
        }
    }
    return 0;
}
