// Only services are supplied here; the tested C function bodies are unchanged.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int16_t s16;
typedef int32_t s32;
enum { FALSE, TRUE };
enum { BATTLE_TYPE_TRAINER=8, BATTLE_TYPE_MULTI=0x40, BATTLE_TYPE_SAFARI=0x80,
       BATTLE_TYPE_EREADER_TRAINER=0x800, BATTLE_TYPE_POKEDUDE=0x10000,
       BATTLE_TYPE_LINK=2, BATTLE_TYPE_GHOST=0x8000,
       BATTLE_TYPE_OLD_MAN_TUTORIAL=0x200, BATTLE_TYPE_LEGENDARY=0x2000,
       BATTLE_TYPE_GHOST_UNVEILED=0x2000 };
#define IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE(f) (((f)&0xa000)==0x8000)
#define IS_BATTLE_TYPE_GHOST_WITH_SCOPE(f) (((f)&0xa000)==0xa000)
struct {u8 battler;} gBattleScripting;
static const u8 BattleScript_SilphScopeUnveiled[]={0};
static void BattleScriptExecute(const u8 *script) {(void)script;assert(0);}
enum { B_SIDE_PLAYER, B_SIDE_OPPONENT };
enum { B_POSITION_PLAYER_LEFT, B_POSITION_OPPONENT_LEFT, B_POSITION_PLAYER_RIGHT, B_POSITION_OPPONENT_RIGHT };
enum { BUFFER_A, STRINGID_INTROMSG=0, STRINGID_INTROSENDOUT=1, FLAG_SET_SEEN=2 };
enum { PARTY_SIZE=6, NUM_BATTLE_STATS=8, DEFAULT_STAT_STAGE=6, SPECIES_NONE=0, SPECIES_EGG=412, HP_EMPTY_SLOT=0xffff, PARTY_SUMM_SKIP_DRAW_DELAY=0x80 };
enum { MON_DATA_SPECIES_OR_EGG, MON_DATA_HP, MON_DATA_STATUS };
struct BattlePokemon { u16 species, hp; u8 type1,type2,ability,abilityNum,statStages[8]; u32 status2,personality; };
struct Pokemon { u16 species,hp; u32 status; };
struct HpAndStatus { u16 hp; u32 status; };
struct { u8 types[2]; } gSpeciesInfo[8];
struct BattlePokemon gBattleMons[4];
u8 gBattleBufferB[4][4+sizeof(struct BattlePokemon)];
struct { u16 hpOnSwitchout[2]; u8 switchInAbilitiesCounter,switchInItemsCounter,overworldWeatherDone; } storage, *gBattleStruct=&storage;
struct Pokemon gEnemyParty[6],gPlayerParty[6];
u8 gActiveBattler,gBattlersCount=4;
enum { MULTIUSE_STATE, SPRITES_INIT_STATE1 };
u8 gBattleTerrain=9,gBattleCommunication[2];
u32 gBattleTypeFlags=9,gBattleControllerExecFlags;
static void (*gBattleMainFunc)(void);
static unsigned events;
static u8 GetBattlerPosition(u8 b) { return b; }
static u8 GetBattlerAtPosition(u8 b) { return b; }
static u8 GetBattlerSide(u8 b) { return b&1; }
static u16 SpeciesToNationalPokedexNum(u16 s) { return s; }
static u8 GetAbilityBySpecies(u16 s, u8 n) { (void)s; return n; }
static void event(const char *name, unsigned a, unsigned b) { printf("E,%s,%u,%u\n",name,a,b); events++; }
static void HandleSetPokedexFlag(u16 species,u8 flag,u32 personality) { assert(flag==FLAG_SET_SEEN); event("seen",species,personality); }
static void MarkBattlerForControllerExec(u8 b) { gBattleControllerExecFlags |= 1u<<b; }
static void BtlController_EmitDrawTrainerPic(u8 buffer) { assert(buffer==0); event("trainer",gActiveBattler,0); }
static void BtlController_EmitIntroSlide(u8 buffer,u8 terrain) { assert(buffer==0);event("slide",gActiveBattler,terrain); }
static void BtlController_EmitLoadMonSprite(u8 buffer) { assert(buffer==0); event("load_mon",gActiveBattler,0); }
static u32 GetMonData(const struct Pokemon *p,u8 field) { return field==MON_DATA_SPECIES_OR_EGG?p->species:field==MON_DATA_HP?p->hp:p->status; }
static void BtlController_EmitDrawPartyStatusSummary(u8 buffer,const struct HpAndStatus *party,u8 flags) {
    assert(buffer==0 && flags==0x80);
    assert(party[0].hp==100 && party[1].hp==0 && party[2].hp==0xffff && party[2].status==0 && party[3].hp==30 && party[3].status==8 && party[4].hp==0xffff);
    event("summary",gActiveBattler,flags);
}
static void PrepareStringBattle(u16 id,u8 b) { event("text",b,id); MarkBattlerForControllerExec(b); }
static void BtlController_EmitIntroTrainerBallThrow(u8 buffer) { assert(buffer==0); event("throw",gActiveBattler,0); }
static void BattleIntroDrawTrainersOrMonsSprites(void);
static void BattleIntroDrawPartySummaryScreens(void);
static void BattleIntroPrintTrainerWantsToBattle(void);
static void BattleIntroPrintOpponentSendsOut(void);
static void BattleIntroOpponentSendsOutMonAnimation(void);
static void BattleIntroRecordMonsToDex(void);
static void BattleIntroPrintPlayerSendsOut(void);
static void BattleIntroPlayerSendsOutMonAnimation(void);
static void BattleIntroPrintWildMonAttacked(void);
static void TryDoEventsBeforeFirstTurn(void) { assert(gBattleControllerExecFlags==0); }
#include "director.inc"

struct Sprite { s16 x2,data[8]; void (*callback)(struct Sprite *); } gSprites[2];
u8 gBattlerSpriteIds[2]={0,1},gIntroSlideFlags;
static void SpriteCallbackDummy(struct Sprite *s) { (void)s; }
static void PlayerBufferExecCompleted(void) { gBattleControllerExecFlags &= ~(1u<<gActiveBattler); }
#include "slide.inc"
#include "controller.inc"

int main(void) {
#ifdef SINGLE_TRAINER
    gBattlersCount=2;
    gBattleTypeFlags=BATTLE_TYPE_TRAINER;
#endif
#ifdef WILD_SINGLE
    gBattlersCount=2;
    gBattleTypeFlags=WILD_SINGLE;
#endif
    for (int i=0;i<4;i++) {
        struct BattlePokemon p={.species=i+1,.hp=100,.personality=i+100};
        memcpy(&gBattleBufferB[i][4],&p,sizeof p);
    }
    gPlayerParty[0]=(struct Pokemon){1,100,0};
    gPlayerParty[1]=(struct Pokemon){2,0,0};
    gPlayerParty[2]=(struct Pokemon){SPECIES_EGG,100,1};
    gPlayerParty[3]=(struct Pokemon){3,30,8};
    memcpy(gEnemyParty,gPlayerParty,sizeof gEnemyParty);
#ifdef WILD_SINGLE
    void (*stages[])(void)={BattleIntroPrepareBackgroundSlide,BattleIntroDrawTrainersOrMonsSprites,BattleIntroDrawPartySummaryScreens,
        BattleIntroPrintWildMonAttacked,BattleIntroPrintPlayerSendsOut,BattleIntroPlayerSendsOutMonAnimation,TryDoEventsBeforeFirstTurn};
    const char *names[]={"PrepareSlide","DrawTrainers","DrawSummary","WildText","PlayerText","PlayerThrow","Finish"};
#else
    void (*stages[])(void)={BattleIntroPrepareBackgroundSlide,BattleIntroDrawTrainersOrMonsSprites,BattleIntroDrawPartySummaryScreens,
        BattleIntroPrintTrainerWantsToBattle,BattleIntroPrintOpponentSendsOut,
        BattleIntroOpponentSendsOutMonAnimation,BattleIntroRecordMonsToDex,
        BattleIntroPrintPlayerSendsOut,BattleIntroPlayerSendsOutMonAnimation,TryDoEventsBeforeFirstTurn};
    const char *names[]={"PrepareSlide","DrawTrainers","DrawSummary","Challenge","OpponentText","OpponentThrow","RecordSeen","PlayerText","PlayerThrow","Finish"};
#endif
    gBattleMainFunc=stages[0];
    for (unsigned i=0;i<sizeof(stages)/sizeof(stages[0]);i++) {
        assert(gBattleMainFunc==stages[i]);
        if (i+1<sizeof(stages)/sizeof(stages[0])) {
            // A busy controller must block every director, irrespective of key input.
            for (int hold=0;hold<7;hold++) {
                unsigned before=events;
                gBattleControllerExecFlags=1u<<(hold%4);
                gBattleMainFunc();
                assert(gBattleMainFunc==stages[i] && events==before);
            }
        }
        printf("D,%s\n",names[i]);
        gBattleControllerExecFlags=0;
        gBattleMainFunc();
    }
    for (int profile=0;profile<2;profile++) {
        for (int b=0;b<2;b++) gSprites[b]=(struct Sprite){.x2=b?-240:240,.data={b?2:-2},.callback=SpriteCB_TrainerSlideIn};
        gBattleControllerExecFlags=3;
        for (int frame=0;frame<145;frame++) {
            gIntroSlideFlags=profile && (frame<7 || (frame>=25 && frame<30));
            for (gActiveBattler=0;gActiveBattler<2;gActiveBattler++) CompleteOnBattlerSpriteCallbackDummy();
            for (int b=0;b<2;b++) gSprites[b].callback(&gSprites[b]);
            printf("S,%d,%d,%d,%d,%u,%d,%d\n",profile,frame,gSprites[0].x2,gSprites[1].x2,gBattleControllerExecFlags,
                   gSprites[0].callback==SpriteCallbackDummy,gSprites[1].callback==SpriteCallbackDummy);
        }
    }
    return 0;
}
