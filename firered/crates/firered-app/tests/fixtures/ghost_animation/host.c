#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;
typedef int16_t s16;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define RGB(r,g,b) ((r)|((g)<<5)|((b)<<10))
#define BG_PLTT_ID(n) ((n)*16)
#define OBJ_PLTT_ID2(n) (256+(n)*16)
#define Q_8_8(n) ((s16)((n)*256))
#define FREE_AND_SET_NULL(p) do{free(p);p=NULL;}while(0)
#define BLDALPHA_BLEND(a,b) ((a)|((b)<<8))
#define BLDCNT_TGT1_BG1 2
#define BLDCNT_TGT1_BG2 4
#define BLDCNT_EFFECT_BLEND 0x40
#define BLDCNT_TGT2_ALL 0x3f00
#define BLDCNT_EFFECT_NONE 0
#define DISPCNT_BG1_ON 0x200
#define DISPCNT_BG2_ON 0x400
#define RGB_BLACK 0
#define PLTT_SIZE_4BPP 32
#define MAX_BATTLERS_COUNT 4
#define SPRITE_NONE 64
#define ST_OAM_HFLIP 8
#define ST_OAM_OBJ_BLEND 1
#define ST_OAM_OBJ_NORMAL 0
#define REG_ADDR_BG0HOFS 0x4000010
#define SCANLINE_EFFECT_DMACNT_16BIT 0
#define SCANLINE_EFFECT_REG_BG0HOFS 0
#define SCANLINE_EFFECT_REG_BG0VOFS 2
#define SCANLINE_EFFECT_REG_BG1HOFS 4
#define SCANLINE_EFFECT_REG_BG1VOFS 6
#define SCANLINE_EFFECT_REG_BG2HOFS 8
#define SCANLINE_EFFECT_REG_BG2VOFS 10
#define SCANLINE_EFFECT_REG_BG3HOFS 12
#define SCANLINE_EFFECT_REG_BG3VOFS 14
enum{ANIM_ATTACKER,ANIM_TARGET};enum{BATTLER_COORD_X,BATTLER_COORD_Y};
enum{B_POSITION_PLAYER_LEFT,B_POSITION_OPPONENT_LEFT,B_POSITION_PLAYER_RIGHT,B_POSITION_OPPONENT_RIGHT};
enum{BG_ANIM_PRIORITY,BG_ANIM_CHAR_BASE_BLOCK,BG_ANIM_SCREEN_SIZE};
enum{REG_OFFSET_BLDCNT,REG_OFFSET_BLDALPHA,REG_OFFSET_DISPCNT,REG_OFFSET_BG2HOFS,REG_OFFSET_BG2VOFS};
struct Sprite{struct{s16 matrixNum,paletteNum,priority,objMode;}oam;s16 x,y,x2,y2,data[8];void(*callback)(struct Sprite*);u8 active;};
struct Task{void(*func)(u8);s16 data[16];u8 active;};
static struct Sprite gSprites[64];static struct Task gTasks[16];
static u8 gBattleAnimAttacker=1,gBattleAnimTarget=0,gBattlerSpriteIds[4]={0,1,2,3};
static s16 gBattleAnimArgs[8];
static s16 gBattle_BG0_X,gBattle_BG0_Y,gBattle_BG1_X,gBattle_BG1_Y,gBattle_BG2_X,gBattle_BG2_Y,gBattle_BG3_X,gBattle_BG3_Y;
static u16 gpu[5],attributes[3][3],palette_base[512],palette_faded[512];
static struct{void*multiUseBuffer;}mon_storage,*gMonSpritesGfxPtr=&mon_storage;
static const u8 gBattleAnim_ScaryFaceGfx[1],gBattleAnim_ScaryFacePal[1],gBattleAnimBgTilemap_ScaryFacePlayer[1];
struct BattleAnimBgData{u8 bgId,paletteId;u16 tilesOffset;};
struct ScanlineEffectParams{void*dmaDest;u32 dmaControl;u8 initState,unused9;};
static struct{u8 state,srcBuffer,waveTaskId;}gScanlineEffect;
static bool8 sShouldStopWaveTask;
static u16 gScanlineEffectRegBuffers[2][960];
#include "sine.inc"
static void DestroyTask(u8 id){gTasks[id].active=0;}
static void DestroyAnimVisualTask(u8 id){DestroyTask(id);}
static void DestroyAnimSprite(struct Sprite*s){*s=(struct Sprite){.x=304,.y=160};}
static u8 CreateTask(void(*fn)(u8),u8 priority){(void)priority;for(u8 i=0;i<16;i++)if(!gTasks[i].active){gTasks[i]=(struct Task){.func=fn,.active=1};return i;}assert(0);return 0;}
static void SetGpuReg(u8 reg,u16 value){gpu[reg]=value;}
static void SetGpuRegBits(u8 reg,u16 value){gpu[reg]|=value;}
static void ClearGpuRegBits(u8 reg,u16 value){gpu[reg]&=~value;}
static void SetAnimBgAttribute(u8 bg,u8 attr,u16 value){attributes[bg][attr]=value;}
static u8 GetBattlerSpriteBGPriorityRank(u8 b){assert(b==1);return 1;}
static u8 GetAnimBattlerSpriteId(u8 b){assert(b<2);return b==ANIM_ATTACKER?gBattleAnimAttacker:gBattleAnimTarget;}
static u8 GetBattlerAtPosition(u8 b){return b;}
static bool8 IsBattlerSpriteVisible(u8 b){return b<2;}
static s16 GetBattlerSpriteCoord(u8 b,u8 coord){return coord==BATTLER_COORD_X?(b==0?72:176):(b==0?80:40);}
static void BlendPalette(u16 offset,u16 count,u8 coeff,u16 color){for(unsigned i=offset;i<offset+count;i++){u16 out=0;for(unsigned j=0;j<15;j+=5){int from=(palette_base[i]>>j)&31,to=(color>>j)&31;out|=((from+(((to-from)*coeff)>>4))&31)<<j;}palette_faded[i]=out;}}
static void GetBattleAnimBgData(struct BattleAnimBgData*d,u32 bg){assert(bg==2);*d=(struct BattleAnimBgData){2,9,0x300};}
static void AnimLoadCompressedBgGfx(u8 bg,const u8*src,u16 at){assert(bg==2&&src==gBattleAnim_ScaryFaceGfx&&at==0x300);}
static void LoadCompressedPalette(const u8*src,u16 at,u16 size){assert(src==gBattleAnim_ScaryFacePal&&at==144&&size==32);}
static void*AllocZeroed(unsigned n){return calloc(1,n);}
static void LZDecompressWram(const u8*src,void*dst){assert(src==gBattleAnimBgTilemap_ScaryFacePlayer);(void)dst;}
static void RelocateBattleBgPal(u8 pal,void*map,u16 offset,u8 unused){assert(pal==9&&offset==256);(void)map;(void)unused;}
static void CopyToBgTilemapBufferRect_ChangePalette(u8 bg,void*src,int x,int y,int w,int h,int p){assert(bg==2&&x==0&&y==0&&w==32&&h==32&&p==17);(void)src;}
static void CopyBgTilemapBufferToVram(u8 bg){assert(bg==2);}
static void InitBattleAnimBg(u8 bg){assert(bg==2);}
static void FillPalette(u16 color,u16 offset,u16 size){assert(offset==144&&size==32);for(unsigned i=offset;i<offset+size/2;i++)palette_faded[i]=palette_base[i]=color;}
static void ScanlineEffect_Clear(void){memset(gScanlineEffectRegBuffers,0,sizeof(gScanlineEffectRegBuffers));memset(&gScanlineEffect,0,sizeof(gScanlineEffect));}
static void ScanlineEffect_SetParams(struct ScanlineEffectParams p){gScanlineEffect.state=p.initState;}
#include "wave.inc"
static void AnimTask_GhostGetOut_Step1(u8);static void AnimTask_GhostGetOut_Step2(u8);static void AnimTask_GhostGetOut_Step3(u8);
#include "ghost.inc"
static void AnimTask_ShakeMon2Step(u8);
#include "fear.inc"
static u32 rng;static unsigned draws;
static u16 Random(void){rng=rng*0x41c64e6d+0x6073;draws++;return rng>>16;}
static void AnimSprayWaterDroplet_Step(struct Sprite*);
#include "sweat.inc"
static u32 hash_rows(const u16*rows){u32 h=2166136261u;for(unsigned i=0;i<160;i++)h=(h^rows[i])*16777619u;return h;}
static void reset(void){memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));memset(attributes,0,sizeof(attributes));memset(gpu,0,sizeof(gpu));ScanlineEffect_Clear();sShouldStopWaveTask=0;for(unsigned i=0;i<512;i++)palette_faded[i]=palette_base[i]=(i*17)&0x7fff;gSprites[0].active=gSprites[1].active=1;gSprites[1].x=176;gSprites[1].y=40;gSprites[1].oam.priority=2;gSprites[1].oam.paletteNum=1;gBattle_BG1_X=-144;gBattle_BG1_Y=-8;gBattle_BG2_X=gBattle_BG2_Y=0;gpu[REG_OFFSET_DISPCNT]=0x1f40;attributes[1][0]=2;attributes[2][0]=1;attributes[1][2]=attributes[2][2]=1;}
int main(void){
 reset();gTasks[0].active=1;AnimTask_GhostGetOut(0);
 for(unsigned frame=0;frame<1000;frame++){
  if(frame){if(gScanlineEffect.state==3){gScanlineEffect.state=0;sShouldStopWaveTask=1;}else if(gScanlineEffect.state)gScanlineEffect.srcBuffer^=1;if(gTasks[1].active)gTasks[1].func(1);gTasks[0].func(0);}
  printf("G,%u,%u",frame,gTasks[0].active);for(unsigned i=0;i<16;i++)printf(",%d",gTasks[0].data[i]);
  printf(",%u,%u,%u,%u,%u,%u,%u,%d,%d,%u,%u,%u,%u,%u",attributes[1][0],attributes[2][0],attributes[2][1],attributes[2][2],gpu[0],gpu[1],!!(gpu[2]&0x200),gSprites[1].oam.priority,gSprites[1].oam.objMode,palette_faded[272],palette_faded[128],gScanlineEffect.state,gScanlineEffect.srcBuffer,gTasks[1].active);
  for(unsigned i=0;i<8;i++){printf(",%d",gTasks[1].data[i]);}
  printf(",%u,%u\n",hash_rows(gScanlineEffectRegBuffers[0]),hash_rows(gScanlineEffectRegBuffers[1]));
  if(!gTasks[0].active)break;
 }
 for(unsigned amp=2;amp<=4;amp+=2){reset();gTasks[0].active=1;gBattleAnimArgs[0]=ANIM_TARGET;gBattleAnimArgs[1]=amp;gBattleAnimArgs[2]=0;gBattleAnimArgs[3]=amp==2?10:5;gBattleAnimArgs[4]=1;AnimTask_ShakeMon2(0);
  for(unsigned frame=0;frame<100;frame++){if(frame)gTasks[0].func(0);printf("S,%u,%u,%u,%d,%d",amp,frame,gTasks[0].active,gSprites[0].x2,gSprites[0].y2);for(unsigned i=0;i<6;i++)printf(",%d",gTasks[0].data[i]);putchar('\n');if(!gTasks[0].active)break;}
 }
 for(unsigned seed=0;seed<8;seed++)for(unsigned side=0;side<2;side++){reset();rng=seed;draws=0;gBattleAnimArgs[0]=side;gBattleAnimArgs[1]=1;struct Sprite*s=&gSprites[2];s->active=1;AnimSprayWaterDroplet(s);
  for(unsigned frame=0;frame<32;frame++){if(frame)s->callback(s);printf("D,%u,%u,%u,%u,%u,%u,%d,%d,%d,%d,%d",seed,side,frame,s->active,rng,draws,s->x,s->y,s->x2,s->y2,s->oam.matrixNum);for(unsigned i=0;i<4;i++)printf(",%d",s->data[i]);putchar('\n');}
 }
}
