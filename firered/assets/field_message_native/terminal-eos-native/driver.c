#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "text.h"
#include "quest_log_constants.h"
#define A_BUTTON 1
#define B_BUTTON 2
static u16 new_keys,held_keys;
#define JOY_NEW(k) (new_keys & (k))
#define JOY_HELD(k) (held_keys & (k))
#define PIXEL_FILL(v) ((v)*17)
#define COPYWIN_GFX 2
#define SE_SELECT 5
u8 gQuestLogState;
TextFlags gTextFlags;
struct GlyphInfo gGlyphInfo;
static struct FontInfo fonts[8]={[2]={.maxLetterHeight=14}};
const struct FontInfo *gFonts=fonts;
struct Save2 {u8 optionsTextSpeed;} save2,*gSaveBlock2Ptr=&save2;
static const u8 sWindowVerticalScrollSpeeds[3]={1,2,4};
static int gMPlayInfo_BGM,glyphs,arrows,sounds,scrolls,clears;
static void leafglyph(u16 c,bool32 j){gGlyphInfo.width=6;gGlyphInfo.height=14;glyphs++;}
void DecompressGlyph_Small(u16 c,bool32 j){leafglyph(c,j);}
void DecompressGlyph_NormalCopy1(u16 c,bool32 j){leafglyph(c,j);}
void DecompressGlyph_Normal(u16 c,bool32 j){leafglyph(c,j);}
void DecompressGlyph_NormalCopy2(u16 c,bool32 j){leafglyph(c,j);}
void DecompressGlyph_Male(u16 c,bool32 j){leafglyph(c,j);}
void DecompressGlyph_Female(u16 c,bool32 j){leafglyph(c,j);}
void TextPrinterDrawDownArrow(struct TextPrinter*p){arrows++;}
void TextPrinterClearDownArrow(struct TextPrinter*p){clears++;}
void GenerateFontHalfRowLookupTable(u8 a,u8 b,u8 c){}
void PlayBGM(u16 n){} void PlaySE(u16 n){sounds++;}
void m4aMPlayStop(void*p){} void m4aMPlayContinue(void*p){}
void FillWindowPixelBuffer(u8 a,u8 b){} void CopyWindowToVram(u8 a,u8 b){}
void ScrollWindow(u8 a,u8 b,u8 c,u8 d){scrolls++;}
void ClearTextSpan(struct TextPrinter*p,u32 width){}
u8 DrawKeypadIcon(u8 a,u8 b,u16 c,u16 d){return 6;}
void CopyGlyphToWindow(struct TextPrinter*p){}
bool8 IsSEPlaying(void){return FALSE;}

#include "script.h"
/* Literal RunScriptCommand contains ARM HALT for gNullScriptPtr. This host
 * disables ONLY the never-entered sentinel instruction, and rejects any test
 * input alias to that sentinel; no script control path is reimplemented. */
#define asm(...) do {} while(0)
enum { SCRIPT_MODE_STOPPED, SCRIPT_MODE_BYTECODE, SCRIPT_MODE_NATIVE };
struct Task {s16 data[16];} gTasks[1];
#define FIELD_MESSAGE_BOX_HIDDEN 0
#define FIELD_MESSAGE_BOX_NORMAL 1
static u8 sMessageBoxType;static bool8 task_live;
static struct TextPrinter sTextPrinters[NUM_TEXT_PRINTERS];
static u8 sentinel;void *gNullScriptPtr=&sentinel;
static void LoadQuestLogWindowTiles(int a,int b){}
static void LoadStdWindowFrameGfx(void){}
bool8 IsMsgSignpost(void){return FALSE;}
static void LoadSignpostWindowFrameGfx(void){}
static void DrawDialogueFrame(int a,int b){}
static void DestroyTask(u8 id){task_live=FALSE;}
#include "original-functions.c"
#include "original-tail-functions.c"
static int marker;static u16 last_render;
static u16 traced_font(struct TextPrinter*p){last_render=FontFunc_Normal(p);return last_render;}
static bool8 host_observed_successor(struct ScriptContext*c){marker++;c->mode=SCRIPT_MODE_STOPPED;return TRUE;}
static void run_case(const char*name,int kind,u8 automatic,u8 qstate,u8 speed,int press){
 static const u8 terminal[]={CHAR_A,EXT_CTRL_CODE_BEGIN,EXT_CTRL_CODE_PAUSE_UNTIL_PRESS,EOS};
 static const u8 empty_terminal[]={EXT_CTRL_CODE_BEGIN,EXT_CTRL_CODE_PAUSE_UNTIL_PRESS,EOS};
 static const u8 eos[]={EOS};static const u8 bytecode[]={0};
 static const u8 glyph_eos[]={CHAR_A,EOS};
 const u8*bytes=kind==0?terminal:kind==1?empty_terminal:kind==3?glyph_eos:eos;
 memset(sTextPrinters,0,sizeof(sTextPrinters));memset(gTasks,0,sizeof(gTasks));
 struct TextPrinter*p=&sTextPrinters[0];p->printerTemplate.currentChar=bytes;p->printerTemplate.fontId=2;p->active=TRUE;p->textSpeed=speed;
 fonts[2].fontFunction=traced_font;gQuestLogState=qstate;gTextFlags.autoScroll=automatic;gTasks[0].data[0]=2;task_live=TRUE;sMessageBoxType=FIELD_MESSAGE_BOX_NORMAL;
 ScrCmdFunc commands[]={host_observed_successor};struct ScriptContext ctx={0};ctx.scriptPtr=bytecode;ctx.cmdTable=commands;ctx.cmdTableEnd=commands+1;ScrCmd_waitmessage(&ctx);
 marker=glyphs=arrows=sounds=scrolls=clears=0;
 for(int frame=1;frame<=205;frame++){
  new_keys=frame==press?A_BUTTON:0;u8 before_state=p->state,before_active=p->active,before_mode=ctx.mode;long before_offset=p->printerTemplate.currentChar-bytes;u8 before_delay=p->delayCounter;
  bool8 ran=RunScriptCommand(&ctx);u8 after_script_mode=ctx.mode;int after_script_marker=marker;last_render=65535;
  if(task_live)Task_DrawFieldMessageBox(0);
  printf("{\"case\":\"%s\",\"frame\":%d,\"before_state\":%u,\"before_active\":%u,\"before_offset\":%ld,\"before_delay\":%u,\"before_script_mode\":%u,\"after_script_mode\":%u,\"after_script_marker\":%d,\"script_return\":%u,\"last_render\":%u,\"state\":%u,\"active\":%u,\"offset\":%ld,\"delay\":%u,\"auto_delay\":%u,\"field_hidden\":%u,\"task_live\":%u,\"glyphs\":%d,\"arrows\":%d,\"sounds\":%d}\n",name,frame,before_state,before_active,before_offset,before_delay,before_mode,after_script_mode,after_script_marker,ran,last_render,p->state,p->active,p->printerTemplate.currentChar-bytes,p->delayCounter,p->subUnion.sub.autoScrollDelay,IsFieldMessageBoxHidden(),task_live,glyphs,arrows,sounds);
  if(marker)break;
 }
}
int main(void){
 run_case("QL_terminal_pause_EOS_fast",0,1,2,0,0);
 run_case("QL_terminal_pause_EOS_speed1",0,1,2,1,0);
 run_case("QL_terminal_pause_EOS_mid",0,1,2,3,0);
 run_case("QL_terminal_pause_EOS_speed7",0,1,2,7,0);
 run_case("QL_final_glyph_EOS_fast",3,1,2,0,0);
 run_case("QL_final_glyph_EOS_mid",3,1,2,3,0);
 run_case("QL_empty_pause_EOS_fast",1,1,2,0,0);
 run_case("ordinary_terminal_pause_actual_A",0,0,0,0,70);
 run_case("ordinary_terminal_pause_auto120",0,1,0,0,0);
 run_case("QL_EOS_only_no_wait",2,1,2,0,0);
 return 0;
}
