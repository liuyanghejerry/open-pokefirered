/* Original OAK warning controller and frame writes. Printer/fade busy periods
 * are service inputs, not a simulation of the whole native renderer. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
#define RGB_BLACK 0
#define B_WIN_OAK_OLD_MAN 24
#define B_SIDE_PLAYER 0
#define MSG_DISPLAY 7
#define BG_TILE_V_FLIP(n) ((n)|0x800)
static struct {u8 simulatedInputState[4];} state, *gBattleStruct=&state;
static struct {u8 active;} gPaletteFade;
static u8 gActiveBattler, gBattleCommunication[8], gDisplayedStringBattle[1];
static const u8 gText_OakNoRunningFromATrainer[]={0xff};
static unsigned message_busy,voice_busy,fade_busy,fade_duration,voice_duration,event;
static u16 tilemap[0x800];
static unsigned IsTextPrinterActive(unsigned id) {assert(id==0||id==24);return id?voice_busy:message_busy;}
static void BeginNormalPaletteFade(u32 mask, int delay, unsigned start, unsigned target, unsigned color) {
 assert(mask==0xffffff7e&&delay==4&&color==0);
 assert((start==0&&target==8)||(start==8&&target==0));
 event|=start?8:1;fade_busy=fade_duration;gPaletteFade.active=fade_busy!=0;
}
static void BattleStringExpandPlaceholdersToDisplayedString(const u8 *text) {assert(text==gText_OakNoRunningFromATrainer);}
static void BattlePutTextOnWindow(const u8 *text,unsigned window) {
 assert(text==gDisplayedStringBattle&&window==24);event|=4;voice_busy=voice_duration;
 // PutWindowTilemap uses the original [0,2,15,26,4,7,144] template.
 for(unsigned y=0;y<4;y++)for(unsigned x=0;x<26;x++)tilemap[(15+y)*32+2+x]=(144+y*26+x)|0x7000;
}
static unsigned GetBattlerSide(unsigned b){return b&1;}
static void OakOldManBufferExecCompleted(void){assert(gActiveBattler==0);event|=32;}
static void OpponentBufferExecCompleted(void){assert(gActiveBattler==1);event|=32;}
static void FillBgTilemapBufferRect(unsigned bg,u16 tile,unsigned x,unsigned y,unsigned w,unsigned h,unsigned pal){
 assert(bg==0);
 // Record draw/remove without rewriting their actual original functions.
 event|=(pal==7)?2:16;
 for(unsigned yy=y;yy<y+h;yy++)for(unsigned xx=x;xx<x+w;xx++)tilemap[yy*32+xx]=tile|(pal<<12);
}
void BtlCtrl_DrawVoiceoverMessageFrame(void);
void BtlCtrl_RemoveVoiceoverMessageFrame(void);
#include "oak.inc"
static u32 hash(void){u32 h=2166136261u;for(unsigned i=0;i<0x800;i++)h=(h^tilemap[i])*16777619u;return h;}
int main(void){
 for(unsigned profile=0;profile<16;profile++){
  memset(&state,0,sizeof state);memset(tilemap,0,sizeof tilemap);
  gActiveBattler=profile&1;message_busy=profile&2?3:0;
  fade_duration=profile&4?5:0;voice_duration=profile&8?9:2;
  fade_busy=voice_busy=0;gPaletteFade.active=0;
  for(unsigned frame=0;frame<100;frame++){
   unsigned mb=message_busy!=0,fb=fade_busy!=0,vb=voice_busy!=0;
   event=0;PrintOakText_OakNoRunningFromATrainer();
   printf("%u,%u,%u,%u,%u,%u,%u,%u,%u\n",profile,frame,mb,fb,vb,state.simulatedInputState[0],state.simulatedInputState[3],event,hash());
   if(event&32)break;
   if(message_busy)--message_busy;
   if(voice_busy)--voice_busy;
   if(fade_busy)--fade_busy;
   gPaletteFade.active=fade_busy!=0;
   assert(frame<99);
  }
 }
}
