// Real callback bodies are included unchanged; only their services are supplied.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
typedef u8 bool8;
enum { FALSE, TRUE, MAX_BATTLERS_COUNT=4, PARTY_SIZE=6 };
enum { BATTLE_TYPE_DOUBLE=1, BATTLE_TYPE_LINK=2, BATTLE_TYPE_IS_MASTER=4,
       BATTLE_TYPE_TRAINER=8, BATTLE_TYPE_SAFARI=128, BATTLE_TYPE_LINK_IN_BATTLE=0x20 };
enum { MULTIUSE_STATE=0, SPRITES_INIT_STATE1=1, SPRITES_INIT_STATE2=2,
       BIT_SIDE=1, B_SIDE_PLAYER=0, HEALTHBOX_ALL=0, BUFFER_A=0, REQUEST_ALL_BATTLE=0 };
enum { TAG_HEALTHBOX_PLAYER1_TILE=55039, TAG_HEALTHBOX_PLAYER2_TILE=55040,
       TAG_HEALTHBOX_OPPONENT1_TILE=55041, TAG_HEALTHBOX_OPPONENT2_TILE=55042,
       TAG_HEALTHBOX_SAFARI_TILE=55051, TAG_HEALTHBOX_PAL=55039, TAG_HEALTHBAR_PAL=55044,
       TAG_HEALTHBAR_PLAYER1_TILE=55044, TAG_HEALTHBAR_OPPONENT1_TILE=55045,
       TAG_HEALTHBAR_PLAYER2_TILE=55046, TAG_HEALTHBAR_OPPONENT2_TILE=55047 };
static const u8 gHealthboxSinglesPlayerGfx[1],gHealthboxSinglesOpponentGfx[1],
 gHealthboxDoublesPlayerGfx[1],gHealthboxDoublesOpponentGfx[1],gHealthboxSafariGfx[1],
 gBlankGfxCompressed[1],gBattleInterface_Healthbox_Pal[1],gBattleInterface_Healthbar_Pal[1];
struct CompressedSpriteSheet { const void *data; u16 size,tag; };
struct SpritePalette { const void *data; u16 tag; };
#include "tables.inc"
struct Pokemon { u8 bytes[100]; };
struct Pokemon gPlayerParty[6],gEnemyParty[6];
struct {
    u8 multiplayerId;
    struct { struct { u8 versionSignatureLo,versionSignatureHi,vsScreenHealthFlagsLo,vsScreenHealthFlagsHi; } linkBattlerHeader; } multiBuffer;
} storage, *gBattleStruct=&storage;
static struct { int data[16]; } gTasks[16];
static u16 gBlockRecvBuffer[4][256];
static u8 gWirelessCommType,gReceivedRemoteLinkPlayers,gBattleCommunication[8];
static u8 gBattlerPositions[4]={0,1,2,3},gBattlerPartyIndexes[4]={2,1,4,3},gHealthboxSpriteIds[4];
static u8 gActiveBattler,gBattlersCount=4;
static u32 gBattleTypeFlags=9,gBattleControllerExecFlags;
static void (*gPreBattleCallback1)(void),(*gBattleMainFunc)(void),(*gBattlerControllerFuncs[4])(void),(*cb2)(void);
static struct { void (*callback1)(void); } gMain;
static unsigned busy_frames,frame,shown,pal_mask,tiles,health,coords,paint,shadows,controllers;
static unsigned runs,anim,oam,read_mask;
static int tile_by_battler[4],bar_by_battler[4];
static void BattleMainCB1(void);
static void BattleIntroGetMonsData(void);
static void BeginBattleIntro(void);
static void BattleIntroPrepareBackgroundSlide(void) { assert(0); }
static void BattleMainCB2(void) {}
static void RunTasks(void) { runs++; }
static void AnimateSprites(void) { anim++; }
static void BuildOamBuffer(void) { oam++; }
static u8 GetMultiplayerId(void) { return 0; }
static bool8 IsDma3ManagerBusyWithBgCopy(void) { return frame < busy_frames; }
static void ShowBg(u8 b) { shown|=1u<<b; }
static void BattleInterfaceSetWindowPals(void) { assert(shown==15); }
static void SetAllPlayersBerryData(void) {}
static bool8 IsDoubleBattle(void) { return gBattleTypeFlags&BATTLE_TYPE_DOUBLE; }
static u8 GetBattlerSide(u8 b) { return b&1; }
static void ClearSpritesBattlerHealthboxAnimData(void) { assert(!health); }
static void LoadSpritePalette(const struct SpritePalette *p) { pal_mask|=1u<<(p->tag==TAG_HEALTHBOX_PAL?0:1); }
static void LoadCompressedSpriteSheetUsingHeap(const struct CompressedSpriteSheet *p) {
    int id=-1;
    for (int i=0;i<4;i++) if (p->tag==(u16[]){55039,55041,55040,55042}[i]) id=i;
    if (id>=0) tile_by_battler[id]=tiles;
    else { id=p->tag-55044; assert(id>=0&&id<4); bar_by_battler[id]=tiles; }
    tiles+=p->size/32;
}
static u8 CreateBattlerHealthboxSprites(u8 b) { assert(tile_by_battler[b]>=0&&bar_by_battler[b]>=0);health|=1u<<b;return b; }
static u8 CreateSafariPlayerHealthboxSprites(void) { assert(0);return 0; }
static void InitBattlerHealthboxCoords(u8 b) { assert(health&(1u<<b));coords|=1u<<b; }
static void DummyBattleInterfaceFunc(u8 b,u8 side) { assert(side==(b>1)); }
static void UpdateHealthboxAttribute(u8 b,struct Pokemon *mon,u8 attr) {
    assert(attr==HEALTHBOX_ALL);assert(mon==(b&1?gEnemyParty:gPlayerParty)+gBattlerPartyIndexes[b]);paint|=1u<<b;
}
static void SetHealthboxSpriteInvisible(u8 b) { assert(paint&(1u<<b)); }
static void LoadAndCreateEnemyShadowSprites(void) { assert(paint==15);shadows=2; }
static void BufferBattlePartyCurrentOrder(void) { assert(shadows==2); }
static void SetMainCallback2(void (*value)(void)) { cb2=value; }
static void ControllerData(void) {
    if (gBattleControllerExecFlags&(1u<<gActiveBattler)) { read_mask|=1u<<gActiveBattler;gBattleControllerExecFlags&=~(1u<<gActiveBattler); }
}
static void ControllerInit(void) { gBattlerControllerFuncs[gActiveBattler]=ControllerData; }
static void InitBattleControllers(void) {
    controllers=15;gBattleMainFunc=BeginBattleIntro;
    for(int b=0;b<4;b++) gBattlerControllerFuncs[b]=ControllerInit;
}
static void BattleStartClearSetData(void) { memset(gBattleCommunication,0,sizeof gBattleCommunication);gBattleControllerExecFlags=0; }
static void BtlController_EmitGetMonData(u8 buffer,u8 request,u8 selector) { assert(buffer==0&&request==0&&selector==0); }
static void MarkBattlerForControllerExec(u8 b) { gBattleControllerExecFlags|=1u<<b; }
// Link-only services are excluded from this non-link admission and must not run.
#define UNREACHED(name) static void name() { assert(0); }
UNREACHED(LoadWirelessStatusIndicatorSpriteGfx)
UNREACHED(BufferPartyVsScreenHealth_AtStart)
UNREACHED(SetPlayerBerryDataInBattleStruct)
UNREACHED(SendBlock)
UNREACHED(CreateWirelessStatusIndicatorSprite)
UNREACHED(ResetBlockReceivedFlags)
UNREACHED(LinkBattleComputeBattleTypeFlags)
UNREACHED(SetDeoxysStats)
UNREACHED(TryCorrectShedinjaLanguage)
static bool8 IsLinkTaskFinished(void) { assert(0);return 0; }
static u8 GetBlockReceivedStatus(void) { assert(0);return 0; }
static u8 BitmaskAllOtherLinkPlayers(void) { assert(0);return 0; }
static void InitLinkBattleVsScreen(u8 id) { (void)id;assert(0); }
static u8 CreateTask(void (*function)(u8),u8 priority) { (void)function;(void)priority;assert(0);return 0; }
#include "graphics.inc"
#include "startup.inc"
#include "data.inc"
int main(void) {
    for (unsigned profile=0;profile<2;profile++) {
        busy_frames=profile?3:0;
        shown=pal_mask=tiles=health=coords=paint=shadows=controllers=runs=anim=oam=read_mask=0;
        for(int b=0;b<4;b++) tile_by_battler[b]=bar_by_battler[b]=-1;
        memset(gBattleCommunication,0,sizeof gBattleCommunication);gBattleTypeFlags=9;gMain.callback1=NULL;cb2=CB2_HandleStartBattle;
        for(frame=0;frame<80&&cb2!=BattleMainCB2;frame++) {
            cb2();
            printf("I,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u",profile,frame,
                gBattleCommunication[0],gBattleCommunication[1],gBattleCommunication[2],cb2==BattleMainCB2,
                pal_mask,tiles,health,coords,paint,shadows,controllers,shown,runs,anim,oam);
            for(int b=0;b<4;b++) printf(",%d,%d",tile_by_battler[b],bar_by_battler[b]);
            putchar('\n');
        }
        assert(cb2==BattleMainCB2);
        for(frame=0;frame<20&&gBattleMainFunc!=BattleIntroPrepareBackgroundSlide;frame++) {
            BattleMainCB1();
            printf("R,%u,%u,%u,%u,%u,%u\n",profile,frame,gBattleMainFunc==BattleIntroPrepareBackgroundSlide,
                gBattleCommunication[0],gBattleCommunication[1],read_mask);
        }
        assert(gBattleMainFunc==BattleIntroPrepareBackgroundSlide&&read_mask==15);
    }
}
