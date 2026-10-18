
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define MUSICPLAYER_STATUS_TRACK 0x0000ffff
#define MUSICPLAYER_STATUS_PAUSE 0x80000000
#define ID_NUMBER 0x68736D53
struct MusicPlayerTrack{u32 unused;};
struct MusicPlayerInfo{u32 status,ident;u8 trackCount;struct MusicPlayerTrack*tracks;};
static struct MusicPlayerTrack tracks[2];
static struct MusicPlayerInfo gMPlayInfo_SE1,gMPlayInfo_SE2;
static struct {u8 soundTimer;}healthBoxes[4];
static struct {void*dummy;void*healthBoxesData;}unused;
struct BattleSpriteData {__typeof__(healthBoxes[0])*healthBoxesData;};
static struct BattleSpriteData spriteData={healthBoxes},*gBattleSpritesDataPtr=&spriteData;
static u8 gActiveBattler;static unsigned stop_track_calls[2];
/* TrackStop audio-channel mutation is an admitted host leaf. Each SE owns one
 * track so its calls count each complete original m4aMPlayStop traversal. */
static void TrackStop(struct MusicPlayerInfo*p,struct MusicPlayerTrack*t){
 assert(t==p->tracks);if(p==&gMPlayInfo_SE1)stop_track_calls[0]++;else {assert(p==&gMPlayInfo_SE2);stop_track_calls[1]++;}
}
bool8 IsSEPlaying(void);void m4aMPlayStop(struct MusicPlayerInfo*);
bool8 IsBattleSEPlaying(u8 battlerId)
{
    u8 zero = 0;

    if (IsSEPlaying())
    {
        ++gBattleSpritesDataPtr->healthBoxesData[battlerId].soundTimer;
        // UB: Uses gActiveBattler instead of battlerId.
        // In practice, this is never a problem, as this routine
        // is only ever passed gActiveBattler.
        if (gBattleSpritesDataPtr->healthBoxesData[gActiveBattler].soundTimer < 30)
            return TRUE;
        m4aMPlayStop(&gMPlayInfo_SE1);
        m4aMPlayStop(&gMPlayInfo_SE2);
    }
    if (zero == 0)
    {
        gBattleSpritesDataPtr->healthBoxesData[battlerId].soundTimer = 0;
        return FALSE;
    }
    else
    {
        return TRUE;
    }
}

bool8 IsSEPlaying(void)
{
    if ((gMPlayInfo_SE1.status & MUSICPLAYER_STATUS_PAUSE) && (gMPlayInfo_SE2.status & MUSICPLAYER_STATUS_PAUSE))
        return FALSE;
    if (!(gMPlayInfo_SE1.status & MUSICPLAYER_STATUS_TRACK) && !(gMPlayInfo_SE2.status & MUSICPLAYER_STATUS_TRACK))
        return FALSE;
    return TRUE;
}

void m4aMPlayStop(struct MusicPlayerInfo *mplayInfo)
{
    s32 i;
    struct MusicPlayerTrack *track;

    if (mplayInfo->ident != ID_NUMBER)
        return;

    mplayInfo->ident++;
    mplayInfo->status |= MUSICPLAYER_STATUS_PAUSE;

    i = mplayInfo->trackCount;
    track = mplayInfo->tracks;

    while (i > 0)
    {
        TrackStop(mplayInfo, track);
        i--;
        track++;
    }

    mplayInfo->ident = ID_NUMBER;
}

static const char*scenario;static unsigned observation;
static void trace(const char*kind,int result){
 printf("{\"case\":\"%s\",\"observation\":%u,\"kind\":\"%s\",\"argument_battler\":%u,\"active_battler\":%u,\"timer\":[%u,%u],\"result\":%d,\"se_status\":[%u,%u],\"stop_track_calls\":[%u,%u],\"playing_after\":%u}\n",scenario,observation,kind,gActiveBattler,gActiveBattler,healthBoxes[0].soundTimer,healthBoxes[1].soundTimer,result,gMPlayInfo_SE1.status,gMPlayInfo_SE2.status,stop_track_calls[0],stop_track_calls[1],IsSEPlaying());
}
static void reset(u8 actor,u32 se1,u32 se2){
 memset(healthBoxes,0,sizeof healthBoxes);memset(stop_track_calls,0,sizeof stop_track_calls);observation=0;gActiveBattler=actor;
 gMPlayInfo_SE1=(struct MusicPlayerInfo){se1,ID_NUMBER,1,&tracks[0]};gMPlayInfo_SE2=(struct MusicPlayerInfo){se2,ID_NUMBER,1,&tracks[1]};
 trace("prepared-native-entry",-1);
}
static void call(void){observation++;bool8 result=IsBattleSEPlaying(gActiveBattler);trace("literal-native-call",result);}
int main(void){
 for(u8 actor=0;actor<2;actor++){
  char name[96];
  snprintf(name,sizeof name,"actor%u-always-idle",actor);scenario=name;reset(actor,MUSICPLAYER_STATUS_PAUSE,MUSICPLAYER_STATUS_PAUSE);for(unsigned n=0;n<35;n++)call();
  snprintf(name,sizeof name,"actor%u-no-trackbits",actor);scenario=name;reset(actor,0,0);for(unsigned n=0;n<3;n++)call();
  snprintf(name,sizeof name,"actor%u-paused-with-trackbits",actor);scenario=name;reset(actor,MUSICPLAYER_STATUS_PAUSE|1,MUSICPLAYER_STATUS_PAUSE|1);for(unsigned n=0;n<3;n++)call();
  for(unsigned mask=1;mask<=3;mask++){
   snprintf(name,sizeof name,"actor%u-busy-mask%u-timeout-and-poststop",actor,mask);scenario=name;
   reset(actor,mask&1?1:MUSICPLAYER_STATUS_PAUSE,mask&2?1:MUSICPLAYER_STATUS_PAUSE);
   for(unsigned n=0;n<35;n++)call();
  }
  snprintf(name,sizeof name,"actor%u-release-then-new-busy-streak",actor);scenario=name;reset(actor,1,1);
  for(unsigned n=0;n<11;n++)call();
  gMPlayInfo_SE1.status=gMPlayInfo_SE2.status=MUSICPLAYER_STATUS_PAUSE;trace("host-audio-release",-1);call();
  gMPlayInfo_SE2.status=1;trace("host-new-se-start",-1);for(unsigned n=0;n<32;n++)call();
 }
}
