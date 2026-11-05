
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;
#define DLG_WINDOW_PALETTE_NUM 15
#define DLG_WINDOW_BASE_TILE_NUM 0x200
#define BG_TILE_V_FLIP(n) ((n)|0x800)
#define QL_STATE_PLAYBACK 2
static int gQuestLogState;
static int IsMsgSignpost(void){return 0;}
static u16 map[1024];
static void FillBgTilemapBufferRect(u8 bg,u16 tile,u8 x,u8 y,u8 w,u8 h,u8 pal){
 for(int yy=y;yy<y+h;yy++)for(int xx=x;xx<x+w;xx++)map[yy*32+xx]=(tile&0xfff)|(pal<<12);
}
#include "original-message-frame.c"
int main(void){for(int i=0;i<1024;i++)map[i]=0x5a5a;
 WindowFunc_DrawDialogueFrame(0,2,15,26,4,15);puts("[");
 for(int i=0;i<1024;i++)printf("%s%u",i?",":"",map[i]);puts("]");}
