/* Literal native switch-in callbacks; the host records their service calls.
 * This fixture does not simulate the ball, shiny tasks, sprites or audio. */
#include <assert.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
typedef unsigned char u8;
typedef void (*Callback)(void);
enum { FALSE=0, TRUE=1, ANIM_TAG_GOLD_STARS=10233, HEALTHBOX_ALL=0,
       B_ANIM_MON_TO_SUBSTITUTE=6, TRACKS_ALL=65535, MON_DATA_SPECIES=11 };
struct Sprite { Callback callback; } gSprites[16];
struct Health { unsigned triedShinyMonAnim, ballAnimActive, finishedShinyMonAnim, specialAnimActive; };
struct Battler { unsigned behindSubstitute; };
struct Data { struct Health healthBoxesData[4]; struct Battler battlerData[4]; } data;
static struct Data *gBattleSpritesDataPtr=&data;
static u8 gActiveBattler, gBattleControllerData[4]={4,5,6,7};
static u8 gHealthboxSpriteIds[4]={8,9,10,11},gBattlerSpriteIds[4]={0,1,2,3};
static u8 gBattlerPartyIndexes[4]={0,0,1,1};
static int gPlayerParty[6],gEnemyParty[6],gMPlayInfo_BGM;
static Callback gBattlerControllerFuncs[4];
static unsigned cry;
static uint64_t events;
static void event(unsigned id) { events=(events<<4)|id; }
static void SpriteCallbackDummy(void) {}
static void Busy(void) {}
static void TryShinyAnimation(u8 b,int *mon) { (void)mon; assert(b==gActiveBattler);event(1);data.healthBoxesData[b].triedShinyMonAnim=1; }
static void DestroySprite(struct Sprite *s) { assert(s==&gSprites[gBattleControllerData[gActiveBattler]]);event(2); }
static void UpdateHealthboxAttribute(u8 id,int *mon,int which) { (void)mon; assert(id==gHealthboxSpriteIds[gActiveBattler]&&which==HEALTHBOX_ALL);event(3); }
static void StartHealthboxSlideIn(u8 b) { assert(b==gActiveBattler);event(4); }
static void SetHealthboxSpriteVisible(u8 id) { assert(id==gHealthboxSpriteIds[gActiveBattler]);event(5); }
static void CopyBattleSpriteInvisibility(u8 b) { assert(b==gActiveBattler);event(6); }
static void FreeSpriteTilesByTag(int tag) { assert(tag==ANIM_TAG_GOLD_STARS);event(7); }
static void FreeSpritePaletteByTag(int tag) { assert(tag==ANIM_TAG_GOLD_STARS);event(8); }
static void InitAndLaunchSpecialAnimation(u8 a,u8 b,u8 c,int anim) { assert(a==gActiveBattler&&a==b&&b==c&&anim==B_ANIM_MON_TO_SUBSTITUTE);event(9); }
static void m4aMPlayVolumeControl(int *bgm,int tracks,int volume) { assert(bgm==&gMPlayInfo_BGM&&tracks==TRACKS_ALL&&volume==256);event(10); }
static void HandleLowHpMusicChange(int *mon,u8 b) { (void)mon;assert(b==gActiveBattler);event(11); }
static void PlayerBufferExecCompleted(void) { event(12);gBattlerControllerFuncs[gActiveBattler]=NULL; }
static void OpponentBufferExecCompleted(void) { event(12);gBattlerControllerFuncs[gActiveBattler]=NULL; }
static int GetMonData(int *mon,int field) { (void)mon;assert(field==MON_DATA_SPECIES);return 25; }
static void SetBattlerShadowSpriteCallback(u8 b,int species) { assert(b==gActiveBattler&&species==25);event(13); }
static void StartSpriteAnim(struct Sprite *s,int anim) { assert(s==&gSprites[gBattlerSpriteIds[gActiveBattler]]&&anim==0);event(14); }
static unsigned IsCryPlayingOrClearCrySongs(void) { event(15);return cry; }

#define SwitchIn_TryShinyAnimShowHealthbox PlayerTry
#define SwitchIn_CleanShinyAnimShowSubstitute PlayerBox
#define SwitchIn_HandleSoundAndEnd PlayerSound
static void PlayerTry(void),PlayerBox(void),PlayerSound(void);
#include "player_switch_in.inc"
#undef SwitchIn_TryShinyAnimShowHealthbox
#undef SwitchIn_CleanShinyAnimShowSubstitute
#undef SwitchIn_HandleSoundAndEnd
#define SwitchIn_TryShinyAnim OpponentTry
#define SwitchIn_ShowHealthbox OpponentBox
#define SwitchIn_ShowSubstitute OpponentSubstitute
#define SwitchIn_HandleSoundAndEnd OpponentSound
static void OpponentTry(void),OpponentBox(void),OpponentSubstitute(void),OpponentSound(void);
#include "opponent_switch_in.inc"
#undef SwitchIn_TryShinyAnim
#undef SwitchIn_ShowHealthbox
#undef SwitchIn_ShowSubstitute
#undef SwitchIn_HandleSoundAndEnd

int main(void) {
    puts("battler,phase,flags,next,tried,finished,events");
    for(unsigned b=0;b<4;b++) for(unsigned phase=0;phase<4;phase++) {
        if(!(b&1)&&phase==2)continue;
        Callback functions[4];
        if(b&1) { functions[0]=OpponentTry;functions[1]=OpponentBox;functions[2]=OpponentSubstitute;functions[3]=OpponentSound; }
        else { functions[0]=PlayerTry;functions[1]=PlayerBox;functions[2]=NULL;functions[3]=PlayerSound; }
        for(unsigned flags=0;flags<256;flags++) {
            memset(&data,0,sizeof(data));events=0;gActiveBattler=b;
            struct Health *h=&data.healthBoxesData[b];
            h->triedShinyMonAnim=!!(flags&1);h->ballAnimActive=!!(flags&2);h->finishedShinyMonAnim=!!(flags&16);
            gSprites[gBattleControllerData[b]].callback=flags&4?SpriteCallbackDummy:Busy;
            gSprites[gHealthboxSpriteIds[b]].callback=flags&8?SpriteCallbackDummy:Busy;
            data.battlerData[b].behindSubstitute=!!(flags&32);h->specialAnimActive=!!(flags&64);cry=!!(flags&128);
            gBattlerControllerFuncs[b]=functions[phase];functions[phase]();
            unsigned next=4;
            for(unsigned i=0;i<4;i++)if(functions[i]&&functions[i]==gBattlerControllerFuncs[b])next=i;
            printf("%u,%u,%u,%u,%u,%u,%" PRIu64 "\n",b,phase,flags,next,h->triedShinyMonAnim,h->finishedShinyMonAnim,events);
        }
    }
}
