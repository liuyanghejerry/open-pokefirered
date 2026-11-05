#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;typedef u32 bool32;
#define TRUE 1
#define FALSE 0
#define RGB_BLACK 0
#define RGB_WHITE 32767
#define ST_OAM_OBJ_BLEND 1
#define REG_OFFSET_BLDCNT 0
#define REG_OFFSET_BLDALPHA 1
#define BLDCNT_EFFECT_BLEND 0x40
#define BLDCNT_TGT2_ALL 0x3f00
#define BLDALPHA_BLEND(a,b) ((a)|((b)<<8))
#include "original-songs.h"
#include "original-macros.h"
struct Template{u16 paletteTag;};struct Sprite;typedef void(*Callback)(struct Sprite*);
struct Sprite{Callback callback;s16 x,y,x2,y2,data[8];bool8 invisible,inUse,animEnded,affineAnimEnded,affineAnimPaused,animPaused;struct{u8 paletteNum,objMode,matrixNum;}oam;const struct Template*template;};
struct Animation{u8 ballThrowCaseId;u16 ballSubpx;};struct Data{struct Animation*animationData;};
static struct Animation animation;static struct Data spriteData={&animation};static struct Data*gBattleSpritesDataPtr=&spriteData;
static struct Sprite gSprites[2];static u8 gBattleAnimTarget=1,gBattlerSpriteIds[4]={1,1,1,1};static bool8 gDoingBattleAnim;static struct{bool8 active;}gPaletteFade;
static u16 regs[2];static unsigned sounds,stars,palette_blends,normal_fades,matrix_frees,destroys,stops;static unsigned last_sound;
static void StartSpriteAffineAnim(struct Sprite*s,u8 n){(void)s;(void)n;}
static void ChangeSpriteAffineAnim(struct Sprite*s,u8 n){(void)s;(void)n;}
static void PlaySE(u16 n){sounds++;last_sound=n;}
static void BlendPalettes(u32 mask,u8 n,u16 color){assert(mask==(0x10000u<<5)&&n==6&&color==0);palette_blends++;}
static void CreateStarsWhenBallClicks(struct Sprite*s){assert(s==gSprites);stars+=3;}
static bool8 BeginNormalPaletteFade(u32 mask,s8 delay,u8 start,u8 end,u16 color){assert(mask==(0x10000u<<5));(void)delay;(void)start;(void)end;(void)color;normal_fades++;return TRUE;}
static void UpdateOamPriorityInAllHealthboxes(u8 n){assert(n==1);}
static void m4aMPlayAllStop(void){stops++;}
static void FreeOamMatrix(u8 n){assert(n==7);matrix_frees++;}
static void DestroySprite(struct Sprite*s){s->inUse=FALSE;destroys++;}
static void FreeSpriteOamMatrix(struct Sprite*s){assert(s==gSprites);matrix_frees++;}
static void SetGpuReg(u16 reg,u16 n){assert(reg<2);regs[reg]=n;}
static u8 IndexOfSpritePaletteTag(u16 tag){assert(tag==55004);return 5;}
static void SpriteCB_ThrowBall_BeginBreakOut(struct Sprite*s){(void)s;abort();}
#include "original-prototypes.h"
#include "original-sine-table.h"
#include "original-functions.c"
static const char*name(Callback p){
#define CB(c,n) if(p==c)return n;
CB(SpriteCB_ThrowBall_InitialFall,"Fall") CB(SpriteCB_ThrowBall_Bounce,"Bounce") CB(SpriteCB_ThrowBall_InitShake,"InitShake") CB(SpriteCB_ThrowBall_DoShake,"Shake") CB(SpriteCB_ThrowBall_DelayThenBreakOut,"DelayBreak") CB(SpriteCB_ThrowBall_BeginBreakOut,"BeginBreak") CB(SpriteCB_ThrowBall_InitClick,"InitClick") CB(SpriteCB_ThrowBall_DoClick,"Click") CB(SpriteCB_ThrowBall_FinishClick,"FinishClick") CB(BattleAnimObj_SignalEnd,"SignalEnd")
abort();}
static void emit(unsigned caseid,unsigned scenario,unsigned frame){struct Sprite*s=gSprites;printf("{\"case\":%u,\"scenario\":%u,\"frame\":%u,\"callback\":\"%s\",\"data\":[",caseid,scenario,frame,name(s->callback));for(int i=0;i<8;i++)printf("%s%d",i?",":"",s->data[i]);printf("],\"xy\":[%d,%d,%d,%d],\"affine_paused\":%u,\"image_paused\":%u,\"doing\":%u,\"ball_alive\":%u,\"target_alive\":%u,\"palette_active_input\":%u,\"subpx\":%u,\"regs\":[%u,%u],\"sounds\":%u,\"last_sound\":%u,\"stars\":%u,\"normal_fades\":%u,\"matrix_frees\":%u,\"destroys\":%u,\"stops\":%u}\n",s->x,s->y,s->x2,s->y2,s->affineAnimPaused,s->animPaused,gDoingBattleAnim,s->inUse,gSprites[1].inUse,gPaletteFade.active,animation.ballSubpx,regs[0],regs[1],sounds,last_sound,stars,normal_fades,matrix_frees,destroys,stops);}
int main(void){static const struct Template template={55004};for(unsigned scenario=0;scenario<2;scenario++)for(unsigned c=0;c<5;c++){
 memset(gSprites,0,sizeof gSprites);memset(&animation,0,sizeof animation);memset(regs,0,sizeof regs);sounds=stars=palette_blends=normal_fades=matrix_frees=destroys=stops=last_sound=0;
 animation.ballThrowCaseId=c;gDoingBattleAnim=TRUE;gSprites[0]=(struct Sprite){.callback=SpriteCB_ThrowBall_InitialFall,.x=176,.y=24,.inUse=TRUE,.animEnded=TRUE,.oam={.paletteNum=5},.template=&template};gSprites[1].inUse=TRUE;gSprites[1].oam.matrixNum=7;
 unsigned finish=0;for(unsigned f=0;f<1800;f++){
  struct Sprite*s=gSprites;
  if(s->callback==SpriteCB_ThrowBall_FinishClick)finish++;
  gPaletteFade.active=scenario&&finish>0&&finish<60;
  emit(c,scenario,f);
  if(!s->inUse||s->callback==SpriteCB_ThrowBall_BeginBreakOut)break;
  s->callback(s);
  if(f==1799)abort();
 }
}return 0;}
