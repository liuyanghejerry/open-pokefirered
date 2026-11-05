
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16;
#define FONT_NORMAL 2
#define TEXT_SKIP_DRAW 255
#define CHAR_SPACE 0
#define STR_CONV_MODE_LEFT_ALIGN 0
#define PIXEL_FILL(n) (n)
static int call;
static void FillWindowPixelBuffer(int w,int c){}
static void StringCopy(u8 *to,const u8 *from){while((*to++=*from++)!=255);}
// Decimal conversion is an explicit service facade, not extracted text engine.
static void ConvertIntToDecimalStringN(u8 *to,unsigned n,int mode,int digits){
 char s[16];snprintf(s,sizeof(s),"%u",n);int i=0;for(;s[i];i++)to[i]=0xa1+s[i]-'0';to[i]=255;
}
static void AddTextPrinterParameterized3(int w,int font,int x,int y,const u8 *colors,int speed,const u8 *s){
 printf("%s[%d,%d,[",call++?",":"",x,y);int i=0;do{printf("%s%d",i?",":"",s[i]);}while(s[i++]!=255);printf("]]");
}
static const u8 gText_LevelUp_MaxHP[]={252,6,0,199,187,210,173,252,6,2,0,194,202,255};
static const u8 gText_LevelUp_Attack[]={187,206,206,187,189,197,255};
static const u8 gText_LevelUp_Defense[]={190,191,192,191,200,205,191,255};
static const u8 gText_LevelUp_SpAtk[]={205,202,173,0,187,206,197,255};
static const u8 gText_LevelUp_SpDef[]={205,202,173,0,190,191,192,255};
static const u8 gText_LevelUp_Speed[]={205,202,191,191,190,255};
static const u8 gText_LevelUp_Plus[]={252,6,0,249,4,252,6,2,255};
static const u8 gText_LevelUp_Minus[]={252,6,0,174,252,6,2,255};
static const u8 *const sLevelUpWindowStatNames[]={gText_LevelUp_MaxHP,gText_LevelUp_Attack,gText_LevelUp_Defense,gText_LevelUp_SpAtk,gText_LevelUp_SpDef,gText_LevelUp_Speed};

#include "original-functions.c"
int main(void){u16 before[6],after[6];int diffs[]={0,1,-1,9,-9,10,-10,99,-99};int first=1;puts("[");
 for(int page=1;page<=2;page++)for(int v=1;v<=999;v+=1){
  for(int i=0;i<6;i++){after[i]=(v+i*7)%999+1;before[i]=after[i]-diffs[(v+i)%9];}
  printf("%s[%d,[",first?"":",\n",page);first=0;
  for(int i=0;i<6;i++)printf("%s%u",i?",":"",before[i]);printf("],[");
  for(int i=0;i<6;i++)printf("%s%u",i?",":"",after[i]);printf("],[");call=0;
  if(page==1)DrawLevelUpWindowPg1(0,before,after,1,2,3);else DrawLevelUpWindowPg2(0,after,1,2,3);printf("]]");
 }puts("\n]");}
