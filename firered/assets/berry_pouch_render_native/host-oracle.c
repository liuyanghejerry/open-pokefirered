
#include <stdio.h>
#include <stdint.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int32_t s32;
struct WindowTemplate {unsigned bg,tilemapLeft,tilemapTop,width,height,paletteNum,baseBlock;};
union AffineAnimCmd {struct {int x,y,angle,duration;} frame;};
#define DUMMY_WIN_TEMPLATE {0}
#define AFFINEANIMCMD_FRAME(x,y,a,n) {{x,y,a,n}}
#define AFFINEANIMCMD_END {{0,0,0,-1}}
#define FONT_NORMAL 2
#define POCKET_BERRY_POUCH 5
#define PIXEL_FILL(n) ((n)|((n)<<4))
static struct {unsigned listMenuNumItems;} resources={43}, *sResources=&resources;
static const int sSpriteTemplate_BerryPouch=0;
static u8 sBerryPouchSpriteId;
static const u8 gText_TheBerryPouchWillBePutAway[]={255};
static u8 descriptions[375][1];
static unsigned selected, fill_window, fill_value;
static u16 BagGetItemIdByPocketPosition(int pocket,int index){(void)pocket;return 133+index;}
static const u8 *ItemId_GetDescription(u16 item){selected=item;return descriptions[item];}
static void FillWindowPixelBuffer(unsigned w,unsigned f){fill_window=w;fill_value=f;}
static void AddTextPrinterParameterized4(unsigned w,unsigned font,unsigned x,unsigned y,
 unsigned letter,unsigned line,const u8 *colors,unsigned speed,const u8 *str){
 printf("[%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u]",w,font,x,y,letter,line,
  speed,colors[0],colors[1],colors[2],fill_window,fill_value,str==gText_TheBerryPouchWillBePutAway?375:selected);
}
static u8 CreateSprite(const int *t,int x,int y,unsigned priority){
 (void)t;printf("[%d,%d,%u]",x,y,priority);return 19;
}

#include "original-functions.c"

static void windows(const struct WindowTemplate *w,unsigned count){
 putchar('[');for(unsigned i=0;i<count;i++){
 if(i)putchar(',');printf("[%u,%u,%u,%u,%u,%u,%u]",w[i].bg,w[i].tilemapLeft,
 w[i].tilemapTop,w[i].width,w[i].height,w[i].paletteNum,w[i].baseBlock);}
 putchar(']');
}
int main(void){
 printf("{\"main_windows\":");windows(sWindowTemplates_Main,3);
 printf(",\"variable_windows\":");windows(sWindowTemplates_Variable,14);
 printf(",\"sprite\":");CreateBerryPouchSprite();
 printf(",\"description_calls\":[");for(int i=0;i<=43;i++){
 if(i)putchar(',');PrintSelectedBerryDescription(i);}putchar(']');
 printf(",\"wobble_program\":[");for(unsigned i=0;i<5;i++){
 if(i)putchar(',');printf("[%d,%d,%d,%d]",sSpriteAffineAnim_Wobble[i].frame.x,
 sSpriteAffineAnim_Wobble[i].frame.y,sSpriteAffineAnim_Wobble[i].frame.angle,sSpriteAffineAnim_Wobble[i].frame.duration);}
 puts("]}");return 0;
}
