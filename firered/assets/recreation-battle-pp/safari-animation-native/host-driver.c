/* Declared bounded host: literal GBA callbacks and image/arc scheduler bodies
 * execute unchanged. GPU copy, allocation/resource leaves record requests. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef uint8_t bool8;
#define Q_8_8(x) ((s16)((x)*256))
#define FALSE 0
#define TRUE 1
#define MAX_SPRITES 4
#define MAX_BATTLERS_COUNT 4
#define B_SIDE_PLAYER 0
#define B_POSITION_PLAYER_LEFT 0
#define B_POSITION_OPPONENT_LEFT 1
#define BATTLER_COORD_X 0
#define BATTLER_COORD_Y 1
#define BATTLER_COORD_X_2 2
#define BATTLER_COORD_Y_PIC_OFFSET 3
#define ST_OAM_AFFINE_ON_MASK 1
#define ANIM_SPRITES_START 10000
#define ANIM_TAG_SAFARI_BAIT (ANIM_SPRITES_START+269)
#define MULTISTRING_CHOOSER 5
#define NUM_SAFARI_REACTIONS 3
struct UCoords8 {u8 x,y;};
#include "original-tables.h"
struct Sprite {s16 x,y,x2,y2,data[8];s8 centerToCornerVecX;void(*callback)(struct Sprite*);bool8 inUse,invisible,animBeginning,animEnded,animPaused,affineAnimBeginning;u8 animCmdIndex,animLoopCounter,animNum,animDelayCounter;struct{u8 affineMode;u16 tileNum;}oam;bool8 usingSheet;u16 sheetTileStart;void*images;const union AnimCmd *const*anims;s16 frameCopied;};
struct Task {s16 data[16];void(*func)(u8);bool8 active;};
static struct Sprite gSprites[MAX_SPRITES];static struct Task gTasks[1];
static u8 gBattleAnimAttacker,gBattleAnimTarget,gBattlerSpriteIds[4],gBattleCommunication[8];static s16 gBattleAnimArgs[16];
static bool8 gAffineAnimsDisabled=TRUE;static u32 loads,palette_loads,frees,palette_frees,task_destroys,sprite_destroys;
static u8 player_id,projectile_id;static s16 pic_y[4]={80,40,40,80};
static const u8 gBattleAnimPicTable[300]={0},gBattleAnimPaletteTable[300]={0};
#include "original-prototypes.h"
static void(*sAnimCmdFuncs[])(struct Sprite*)={AnimCmd_loop,AnimCmd_jump,AnimCmd_end,AnimCmd_frame};
static void(*sAnimFuncs[])(struct Sprite*)={ContinueAnim,BeginAnim};
static void affine_unadmitted(struct Sprite*s){(void)s;abort();}
static void(*sAffineAnimFuncs[])(struct Sprite*)={affine_unadmitted,affine_unadmitted};
/* Exact battler x/y from literal sBattlerCoords Single row. Pic-offset Y is
 * a declared host input; species-form/contest geometry is not executed. */
static s16 GetBattlerSpriteCoord(u8 b,u8 n){assert(b<4&&n<4);return n==0||n==2?sBattlerCoords[0][b].x:n==1?sBattlerCoords[0][b].y:pic_y[b];}
static s16 GetBattlerSpriteCoord2(u8 b,u8 n){return GetBattlerSpriteCoord(b,n);}
static u8 GetBattlerSide(u8 b){assert(b<4);return b&1;}
static u8 GetBattlerAtPosition(u8 p){assert(p<4);return p;}
static u8 GetAnimBattlerSpriteId(u8 role){assert(role<=1);return gBattlerSpriteIds[role?gBattleAnimTarget:gBattleAnimAttacker];}
static void SetSpriteOamFlipBits(struct Sprite*s,u8 h,u8 v){(void)s;assert(!h&&!v);}
static void RequestSpriteFrameImageCopy(s16 frame,u16 tile,void*images){(void)tile;struct Sprite*s=images;assert(s>=gSprites&&s<gSprites+MAX_SPRITES);s->frameCopied=frame;}
static void DestroyAnimSprite(struct Sprite*s){s->inUse=FALSE;sprite_destroys++;}
static void DestroyAnimVisualTask(u8 id){assert(id==0);gTasks[0].active=FALSE;task_destroys++;}
static void LoadCompressedSpriteSheetUsingHeap(const u8*p){assert(p==&gBattleAnimPicTable[269]);loads++;}
static void LoadCompressedSpritePaletteUsingHeap(const u8*p){assert(p==&gBattleAnimPaletteTable[269]);palette_loads++;}
static u8 IndexOfSpritePaletteTag(u16 tag){assert(tag==ANIM_TAG_SAFARI_BAIT);return 7;}
static void FreeSpriteTilesByTag(u16 tag){assert(tag==ANIM_TAG_SAFARI_BAIT);frees++;}
static void FreeSpritePaletteByTag(u16 tag){assert(tag==ANIM_TAG_SAFARI_BAIT);palette_frees++;}
#include "original-functions.c"
static const union AnimCmd*dummy_table[]={sAnim_GeneralFrame0};static const union AnimCmd*rock_table[]={sSpriteAnim_SafariRock_0};
static const char*cb(void(*f)(struct Sprite*)){if(f==SpriteCB_Idle)return"Idle";if(f==SpriteCB_PlayerThrowInit)return"PlayerThrowInit";if(f==SpriteCB_PlayerThrowUpdate)return"PlayerThrowUpdate";if(f==SpriteCB_SafariBaitOrRock_Init)return"Init";if(f==SpriteCB_SafariBaitOrRock_WaitPlayerThrow)return"WaitPlayerThrow";if(f==SpriteCB_SafariBaitOrRock_ArcFlight)return"ArcFlight";if(f==SpriteCB_SafariBaitOrRock_Finish)return"Finish";return"Unknown";}
static void vec(const s16*d,unsigned n){putchar('[');for(unsigned i=0;i<n;i++)printf("%s%d",i?",":"",d[i]);putchar(']');}
static void sprite(struct Sprite*s){printf("{\"xy\":[%d,%d],\"xy2\":[%d,%d],\"data\":",s->x,s->y,s->x2,s->y2);vec(s->data,8);printf(",\"hidden\":%u,\"in_use\":%u,\"callback\":\"%s\",\"anim_num\":%u,\"anim_command\":%u,\"anim_delay\":%u,\"anim_ended\":%u,\"frame\":%d,\"corner_x\":%d}",s->invisible,s->inUse,cb(s->callback),s->animNum,s->animCmdIndex,s->animDelayCounter,s->animEnded,s->usingSheet?s->oam.tileNum:s->frameCopied,s->centerToCornerVecX);}
static void emit(const char*kind,unsigned gender,unsigned order,unsigned frame){printf("{\"suite\":\"projectile-player-image\",\"kind\":\"%s\",\"gender\":\"%s\",\"sprite_order\":\"%s\",\"frame\":%u,\"player_id\":%u,\"projectile_id\":%u,\"attacker\":%u,\"target\":%u,\"player\":",kind,gender?"Leaf":"Red",order?"projectile-first":"player-first",frame,player_id,projectile_id,gBattleAnimAttacker,gBattleAnimTarget);sprite(&gSprites[player_id]);printf(",\"projectile\":");sprite(&gSprites[projectile_id]);printf(",\"sprite_destroys\":%u}\n",sprite_destroys);}
int main(void){
 assert(sizeof(union AnimCmd)==4);
 for(unsigned gender=0;gender<2;gender++)for(unsigned order=0;order<2;order++)for(unsigned rock=0;rock<2;rock++){
  memset(gSprites,0,sizeof gSprites);memset(gBattleAnimArgs,0,sizeof gBattleAnimArgs);memset(gTasks,0,sizeof gTasks);sprite_destroys=0;player_id=order?1:0;projectile_id=order?0:1;gBattlerSpriteIds[0]=player_id;gBattlerSpriteIds[1]=2;gBattleAnimAttacker=0;gBattleAnimTarget=1;
  struct Sprite*p=&gSprites[player_id],*s=&gSprites[projectile_id];*p=(struct Sprite){.x=72,.y=80,.centerToCornerVecX=-32,.callback=SpriteCB_Idle,.inUse=TRUE,.anims=gender?sBackAnims_Leaf:sBackAnims_Red,.images=p};StartSpriteAnim(p,0);BeginAnim(p);
  *s=(struct Sprite){.x=176,.y=40,.callback=SpriteCB_SafariBaitOrRock_Init,.inUse=TRUE,.animBeginning=TRUE,.usingSheet=TRUE,.anims=rock?rock_table:dummy_table};gBattleAnimArgs[0]=rock?-17:-18;gBattleAnimArgs[1]=rock?14:12;gBattleAnimArgs[2]=rock?8:0;gBattleAnimArgs[3]=rock?0:32;
  emit(rock?"rock":"bait",gender,order,0);
  unsigned frame;for(frame=1;frame<200;frame++){AnimateSprites();emit(rock?"rock":"bait",gender,order,frame);if(!s->inUse&&p->callback==SpriteCB_Idle&&!p->animBeginning)break;}
  assert(frame<200&&sprite_destroys==1);
 }
 loads=palette_loads=frees=palette_frees=task_destroys=0;AnimTask_LoadBaitGfx(0);AnimTask_FreeBaitGfx(0);printf("{\"suite\":\"bait-resource-leaves\",\"loads\":%u,\"palette_loads\":%u,\"frees\":%u,\"palette_frees\":%u,\"destroy_tasks\":%u}\n",loads,palette_loads,frees,palette_frees,task_destroys);
 for(unsigned arg=0;arg<3;arg++){gBattleAnimAttacker=2;gBattleAnimTarget=3;gBattleAnimArgs[0]=arg;AnimTask_SafariOrGhost_DecideAnimSides(0);printf("{\"suite\":\"decide-sides\",\"arg\":%u,\"attacker\":%u,\"target\":%u}\n",arg,gBattleAnimAttacker,gBattleAnimTarget);}
 for(unsigned choice=0;choice<6;choice++){gBattleCommunication[MULTISTRING_CHOOSER]=choice;gBattleAnimArgs[7]=-99;AnimTask_SafariGetReaction(0);printf("{\"suite\":\"reaction-query\",\"chooser\":%u,\"result\":%d}\n",choice,gBattleAnimArgs[7]);}
 /* Real Bait args plus broad declared role/side/axis inputs. */
 for(unsigned actor=0;actor<4;actor++)for(unsigned role=0;role<2;role++)for(unsigned axis=0;axis<2;axis++){
  memset(gSprites,0,sizeof gSprites);memset(gTasks,0,sizeof gTasks);memset(gBattleAnimArgs,0,sizeof gBattleAnimArgs);for(unsigned i=0;i<4;i++)gBattlerSpriteIds[i]=i;gBattleAnimAttacker=actor;gBattleAnimTarget=actor^1;gBattleAnimArgs[0]=axis;gBattleAnimArgs[1]=8;gBattleAnimArgs[2]=1536;gBattleAnimArgs[3]=2;gBattleAnimArgs[4]=role;gTasks[0].active=TRUE;AnimTask_SwayMon(0);
  for(unsigned f=0;f<300;f++){printf("{\"suite\":\"sway-task\",\"actor\":%u,\"role\":%u,\"axis\":%u,\"frame\":%u,\"active\":%u,\"data\":",actor,role,axis,f,gTasks[0].active);vec(gTasks[0].data,16);unsigned id=gTasks[0].data[4];printf(",\"offset\":[%d,%d]}\n",gSprites[id].x2,gSprites[id].y2);if(!gTasks[0].active)break;gTasks[0].func(0);assert(f<299);}
 }
 return 0;
}
