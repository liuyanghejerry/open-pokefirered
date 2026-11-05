
#include <stdint.h>
#include <stdio.h>
#include <limits.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16; typedef int32_t s32;
static u16 tilemap[2048];static int copies;
#include "original-tile-entry.c"
static void FillBgTilemapBufferRect(u8 bg,u16 tile,u8 x,u8 y,u8 w,u8 h,u8 pal){
 for(int yy=y;yy<y+h;yy++)for(int xx=x;xx<x+w;xx++)
  CopyTileMapEntry(&tile,&tilemap[(xx/32)*1024+yy*32+xx%32],pal,0,0);
}
static void CopyBgTilemapBufferToVram(u8 bg){copies++;}
#include "original-info-box.c"
int main(void){puts("[");for(int state=-1;state<=6;state++){
 for(int i=0;i<2048;i++)tilemap[i]=0x5a5a;copies=0;UpdateInfoBoxTilemap(1,state);
 printf("{\"state\":%d,\"copies\":%d,\"map\":[",state,copies);
 for(int i=0;i<2048;i++)printf("%s%u",i?",":"",tilemap[i]);
 printf("]}%s\n",state==6?"":",");}puts("]");}
