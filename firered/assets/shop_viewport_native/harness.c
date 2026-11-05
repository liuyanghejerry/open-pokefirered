
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef int16_t s16;typedef uint8_t bool8;
#define OBJECT_EVENTS_COUNT 16
#define NUM_METATILES_IN_PRIMARY 512
#define NUM_TILES_PER_METATILE 8
#define METATILE_LAYER_TYPE_NORMAL 0
#define METATILE_LAYER_TYPE_COVERED 1
#define METATILE_LAYER_TYPE_SPLIT 2
#define DIR_SOUTH 1
#define DIR_NORTH 2
#define DIR_WEST 3
#define DIR_EAST 4
#define OBJECT_EVENT_ID 0
#define X_COORD 1
#define Y_COORD 2
#define ANIM_NUM 3
static void BuyMenuDrawMapMetatile(s16,s16,const u16*,u8);
static void BuyMenuDrawMapMetatileLayer(u16*,s16,s16,const u16*);
struct Tileset{u16*metatiles;};struct MapLayout{struct Tileset*primaryTileset,*secondaryTileset;};
struct Header{struct MapLayout*mapLayout;}gMapHeader;
struct ObjectEvent{u8 active;struct{s16 x,y;}currentCoords;u8 currentElevation,facingDirection,graphicsId;}gObjectEvents[16];
struct ObjectEventGraphicsInfo{u16 height;};struct ObjectEventGraphicsInfo graphics[16];
u16 a[1024],b[1024],c[1024];u16(*gShopTilemapBuffer2)[1024]=&a,(*gShopTilemapBuffer3)[1024]=&b,(*gShopTilemapBuffer4)[1024]=&c;
u8 sViewportObjectEvents[16][4];static s16 frontX,frontY;static u8 elev;
void GetXYCoordsOneStepInFrontOfPlayer(s16*x,s16*y){*x=frontX;*y=frontY;}
u8 PlayerGetElevation(void){return elev;}
u16 MapGridGetMetatileIdAt(s16 x,s16 y){return (x+5*y)&1023;}
u8 MapGridGetMetatileLayerTypeAt(s16 x,s16 y){return ((x+5*y)&1023)%3;}
u8 GetObjectEventIdByPosition(u16,u16,u8);
static bool8 ObjectEventDoesElevationMatch(struct ObjectEvent*,u8);
#define FALSE 0
#define TRUE 1

const struct ObjectEventGraphicsInfo*GetObjectEventGraphicsInfo(u16 id){return &graphics[id];}
void SpriteCallbackDummy(void){}
static u8 records[16][9],recordCount;
u8 CreateObjectGraphicsSprite(u16 id,void(*cb)(void),s16 x,s16 y,u8 sub){u8 n=recordCount++;records[n][0]=id;records[n][1]=sub;records[n][3]=x&255;records[n][4]=(u16)x>>8;records[n][5]=y&255;records[n][6]=(u16)y>>8;return n;}
void StartSpriteAnim(void*s,u8 anim){}
struct DummySprite{u8 id;}gSprites[16];
#undef StartSpriteAnim
#define StartSpriteAnim(p,anim) (records[(p)->id][2]=(anim))
#include "original.c"
int main(int argc,char**argv){
 u16 primary[512*8],secondary[512*8];struct Tileset p={primary},s={secondary};struct MapLayout map={&p,&s};gMapHeader.mapLayout=&map;
 for(int i=0;i<1024;i++)for(int q=0;q<8;q++)(i<512?primary:secondary)[(i%512)*8+q]=i*8+q+1;
 for(int i=0;i<16;i++){graphics[i].height=16+(i%3)*16;gSprites[i].id=i;}
 FILE*maps=fopen(argv[1],"wb"),*objects=fopen(argv[2],"wb");
 for(int n=0;n<32;n++){
  frontX=10+n%4;frontY=15+n/4;elev=n%3;
  memset(a,0,sizeof(a));memset(b,0,sizeof(b));memset(c,0,sizeof(c));BuyMenuDrawMapBg();
  fwrite(a,2,1024,maps);fwrite(c,2,1024,maps);fwrite(b,2,1024,maps);
  for(int i=0;i<16;i++){int slot=i==15?0:i;gObjectEvents[i]=(struct ObjectEvent){.active=(i+n)%5!=0,.currentCoords={frontX-3+slot%7,frontY-2+slot/7},.currentElevation=(i+n)%3,.facingDirection=(i+n)%5,.graphicsId=i};}
  memset(records,255,sizeof(records));recordCount=0;BuyMenuCollectObjectEventData();BuyMenuDrawObjectEvents();
  fputc(n,objects);fputc(recordCount,objects);fwrite(records,9,16,objects);
 }fclose(maps);fclose(objects);return 0;
}
