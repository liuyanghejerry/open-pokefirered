#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int16_t s16;
#define TRUE 1
#define FALSE 0
#define RGB(r,g,b) ((r)|((g)<<5)|((b)<<10))
#define ANIM_TAG_GOLD_STARS 10233
#define sBattler data[0]
struct Sprite {s16 x2,data[8]; u8 animEnded; struct {u8 paletteNum;} oam; void (*callback)(struct Sprite*);};
static struct Sprite gSprites[1];
static u8 gBattlerSpriteIds[2]={0,0},gHealthboxSpriteIds[2]={0,1},gIntroSlideFlags,gActiveBattler=1;
static unsigned gBattleControllerExecFlags,healthbox,cry,fade_start,fade_target;
struct Pokemon {int unused;};
static struct Pokemon gEnemyParty[1];
static u8 gBattlerPartyIndexes[2];
static struct {struct {u8 triedShinyMonAnim,finishedShinyMonAnim;} healthBoxesData[2];} storage,*gBattleSpritesDataPtr=&storage;
static void RunCommand(void) {}
static void (*controller)(void);
static void (*gBattlerControllerFuncs[2])(void);
static void OpponentBufferExecCompleted(void) {gBattleControllerExecFlags=0;controller=RunCommand;}
static void StartSpriteAnimIfDifferent(struct Sprite *s,unsigned n) {(void)s;assert(n==0);}
static void BeginNormalPaletteFade(unsigned mask,int delay,int start,int target,unsigned color) {
    assert(mask==0x20000 && delay==0 && color==RGB(8,8,8));fade_start=start;fade_target=target;
}
static void PlayCry_Normal(unsigned species,int pan) {assert(species==1 && pan==25);cry++;}
static void StartHealthboxSlideIn(unsigned b) {assert(b==1);healthbox++;}
static void SetHealthboxSpriteVisible(unsigned b) {assert(b==1);}
static void SpriteCallbackDummy_2(struct Sprite *s) {(void)s;}
static void FreeSpriteTilesByTag(unsigned tag) {assert(tag==ANIM_TAG_GOLD_STARS);}
static void FreeSpritePaletteByTag(unsigned tag) {assert(tag==ANIM_TAG_GOLD_STARS);}
static void TryShinyAnimation(unsigned b,struct Pokemon *p) {
    (void)p;assert(b==1);
    storage.healthBoxesData[b].triedShinyMonAnim=TRUE;
    storage.healthBoxesData[b].finishedShinyMonAnim=TRUE; // non-shiny fixture
}
static void SpriteCB_MoveWildMonToRight(struct Sprite *sprite);
static void SpriteCB_WildMonShowHealthbox(struct Sprite *sprite);
#include "wild_sprite.inc"
#include "wild_controller.inc"
// LoadMon uses original branch logic. The picture/coordinate services below
// record requests; their actual sprite art and geometry are checked in Rust.
enum { MON_DATA_SPECIES, BATTLE_TYPE_GHOST=0x8000, BATTLER_COORD_X_2=2, DISPLAY_WIDTH=240 };
static unsigned gBattleTypeFlags,picture,ghost_y,shadow;
static u8 gBattleMonForms[2];
static int gMultiuseSpriteTemplate;
static u16 GetMonData(struct Pokemon *p,unsigned field) {(void)p;assert(field==MON_DATA_SPECIES);return 1;}
static void DecompressGhostFrontPic(struct Pokemon *p,u8 b) {(void)p;assert(b==1);picture=1;}
static void BattleLoadOpponentMonSpriteGfx(struct Pokemon *p,u8 b) {(void)p;assert(b==1);picture=0;}
static unsigned GetGhostSpriteDefault_Y(u8 b) {assert(b==1);ghost_y++;return 40;}
static unsigned GetBattlerSpriteDefault_Y(u8 b) {assert(b==1);return 52;}
static u8 GetBattlerPosition(u8 b) {return b;}
static void SetMultiuseSpriteTemplateToPokemon(u16 s,u8 b) {assert(s==1&&b==1);}
static unsigned GetBattlerSpriteCoord(u8 b,unsigned coord) {assert(b==1&&coord==2);return 176;}
static unsigned GetBattlerSpriteSubpriority(u8 b) {assert(b==1);return 40;}
static u8 CreateSprite(int *template,unsigned x,unsigned y,unsigned priority) {
    (void)template;assert(x==176&&priority==40);assert(y==(gBattleTypeFlags?40:52));
    gSprites[0]=(struct Sprite){.callback=SpriteCB_EnemyMon};return 0;
}
static void StartSpriteAnim(struct Sprite *s,unsigned form) {(void)s;assert(form==0);}
static void SetBattlerShadowSpriteCallback(u8 b,u16 species) {assert(b==1&&species==1);shadow++;}
#include "wild_load.inc"
int main(void) {
    for (unsigned profile=0;profile<4;profile++) {
        memset(&storage,0,sizeof(storage));healthbox=cry=fade_start=fade_target=0;
        picture=ghost_y=shadow=0;gBattleTypeFlags=profile>=2?BATTLE_TYPE_GHOST:0;
        OpponentHandleLoadMonSprite();controller=gBattlerControllerFuncs[1];gBattleControllerExecFlags=2;
        printf("L,%u,%u,%u,%u,%u,%u\n",profile,picture,ghost_y,shadow,
               storage.healthBoxesData[1].triedShinyMonAnim,storage.healthBoxesData[1].finishedShinyMonAnim);
        for(unsigned frame=0;frame<150;frame++) {
            gIntroSlideFlags=(profile&1) && (frame<7 || (frame>=25 && frame<30));
            controller();gSprites[0].callback(&gSprites[0]);
            if(frame==2)gSprites[0].animEnded=TRUE;
            unsigned callback=gSprites[0].callback==SpriteCB_MoveWildMonToRight?1:gSprites[0].callback==SpriteCB_WildMonShowHealthbox?2:3;
            printf("W,%u,%u,%d,%u,%u,%u,%u,%u,%u,%u,%u\n",profile,frame,gSprites[0].x2,callback,
                   gBattleControllerExecFlags,storage.healthBoxesData[1].triedShinyMonAnim,
                   storage.healthBoxesData[1].finishedShinyMonAnim,healthbox,cry,fade_start,fade_target);
        }
    }
}
