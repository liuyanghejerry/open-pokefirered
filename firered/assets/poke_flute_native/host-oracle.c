#define ITEM_AWAKENING 17
#define ITEM_POKE_FLUTE 350
#define MUS_POKE_FLUTE            338 // MUS_POKEFUE
#define FANFARE_POKE_FLUTE          11

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef uint8_t bool8; typedef uint16_t bool16;
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
#define SPECIES_NONE 0
#define MON_DATA_SPECIES 0
#define MON_DATA_STATUS 1
#define STATUS1_SLEEP 7
#define MAX_BATTLERS_COUNT 4
#define FONT_NORMAL 2
#define QL_EVENT_USED_ITEM 1
#define QL_STATE_PLAYBACK 2
#define MUS_DUMMY 0
struct Pokemon {u32 species,status;};
static struct Pokemon gPlayerParty[6];
static u8 gPlayerPartyCount,gQuestLogState;
static struct {bool8 inBattle;} gMain;
static struct {u32 status1;} gBattleMons[4];
static u16 gSpecialVar_ItemId=ITEM_POKE_FLUTE,sFanfareCounter;
static struct {void (*func)(u8);int data[16];} gTasks[1];
static void (*sMessageNextTask)(u8);
static u8 sMessageWindowId;
static int message,context,printer_left,printer_delay,prints,records,stops,starts,resumes,closed;
static const u8 gText_PlayedPokeFluteCatchy[]={0},gText_PlayedPokeFlute[]={1},gText_PokeFluteAwakenedMon[]={2};
static const struct {u16 songNum,duration;} sFanfares[12]={[FANFARE_POKE_FLUTE]={MUS_POKE_FLUTE,450}};
static int gMPlayInfo_BGM;
static void Task_ContinueTaskAfterMessagePrints(u8);
static void Task_PlayPokeFlute(u8);
static void Task_DisplayPokeFluteMessage(u8);
static bool8 HealStatusConditions(struct Pokemon*,u32,u32,u8);
static void Task_ReturnToBagFromContextMenu(u8 id){closed=1;gTasks[id].func=NULL;}
static void Task_ItemUse_CloseMessageBoxAndReturnToField(u8 id){closed=2;gTasks[id].func=NULL;}
static u32 GetMonData(struct Pokemon *m,int field,void *out){return field==MON_DATA_SPECIES?m->species:m->status;}
static void SetMonData(struct Pokemon *m,int field,const void *v){assert(field==MON_DATA_STATUS);m->status=*(const u32*)v;}
static bool8 ExecuteTableBasedItemEffect(struct Pokemon *m,u16 item,u8 index,u8 move){
    assert(item==ITEM_AWAKENING && !gMain.inBattle);
    return HealStatusConditions(m,index,STATUS1_SLEEP,MAX_BATTLERS_COUNT);
}
static void ItemUse_SetQuestLogEvent(int kind,void *mon,u16 item,u16 param){
    assert(kind==QL_EVENT_USED_ITEM && !mon && item==ITEM_POKE_FLUTE && param==65535);records++;
}
static void display(u8 id,u8 font,const u8 *text,void (*next)(u8),int field){
    assert(font==FONT_NORMAL);message=*text;context=field;printer_left=printer_delay;prints++;
    sMessageNextTask=next;sMessageWindowId=field?0:5;gTasks[id].func=Task_ContinueTaskAfterMessagePrints;
}
static void DisplayItemMessageInBag(u8 id,u8 font,const u8 *text,void (*next)(u8)){display(id,font,text,next,0);}
static void DisplayItemMessageOnField(u8 id,u8 font,const u8 *text,void (*next)(u8)){display(id,font,text,next,1);}
static bool16 RunTextPrinters_CheckActive(u8 window){if(printer_left)printer_left--;return printer_left!=0;}
static void m4aMPlayStop(void *p){stops++;}
static void m4aSongNumStart(u16 song){assert(song==MUS_POKE_FLUTE);starts++;}
static void m4aMPlayContinue(void *p){resumes++;}
#include "original-functions.c"
static uint64_t hash;
static void word(u32 n){for(int i=0;i<4;i++){hash^=(n>>(8*i))&255;hash*=UINT64_C(1099511628211);}}
static void snapshot(void){
    int phase=!gTasks[0].func?4:gTasks[0].func==Task_DisplayPokeFluteMessage?2:message==1?1:3;
    word(phase);word(message);word(context);word(printer_left);word(sFanfareCounter);
    word(prints);word(records);word(stops);word(starts);word(resumes);word(closed);word(gPlayerPartyCount);
    for(int i=0;i<6;i++)word(gPlayerParty[i].status);
}
int main(void){
    unsigned total;if(scanf("%u",&total)!=1)return 2;puts("[");
    for(unsigned row=0;row<total;row++){
        unsigned count,field,playback,delay;if(scanf("%u%u%u%u",&count,&field,&playback,&delay)!=4)return 3;
        memset(gTasks,0,sizeof(gTasks));memset(gPlayerParty,0,sizeof(gPlayerParty));
        for(int i=0;i<6;i++){unsigned status;if(scanf("%u",&status)!=1)return 4;gPlayerParty[i].status=status;gPlayerParty[i].species=i<count?1:0;}
        gTasks[0].data[3]=field;gQuestLogState=playback;printer_delay=delay;
        prints=records=stops=starts=resumes=closed=printer_left=sFanfareCounter=gPlayerPartyCount=0;
        hash=UINT64_C(14695981039346656037);FieldUseFunc_PokeFlute(0);snapshot();int frames=1;
        while(gTasks[0].func){gTasks[0].func(0);snapshot();frames++;assert(frames<2000);}
        printf("%s{\"frames\":%d,\"hash\":\"%016llx\",\"status\":[",row?",\n":"",frames,(unsigned long long)hash);
        for(int i=0;i<6;i++)printf("%s%u",i?",":"",gPlayerParty[i].status);
        printf("],\"records\":%d,\"prints\":%d,\"starts\":%d,\"resumes\":%d,\"closed\":%d}",records,prints,starts,resumes,closed);
    }
    puts("\n]");return 0;
}
