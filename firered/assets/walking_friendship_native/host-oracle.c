
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdarg.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef int bool32;
#define FALSE 0
#define TRUE 1
#define NULL ((void*)0)
#define PARTY_SIZE 6
#define SPECIES_NONE 0
#define SPECIES_EGG 412
#define STATUS1_NONE 0
#define AILMENT_PSN 1
#define FLDPSN_NONE 0
#define FLDPSN_PSN 1
#define FLDPSN_FNT 2
#define FRIENDSHIP_EVENT_GROW_LEVEL 0
#define FRIENDSHIP_EVENT_VITAMIN 1
#define FRIENDSHIP_EVENT_BATTLE_ITEM 2
#define FRIENDSHIP_EVENT_LEAGUE_BATTLE 3
#define FRIENDSHIP_EVENT_LEARN_TMHM 4
#define FRIENDSHIP_EVENT_WALKING 5
#define FRIENDSHIP_EVENT_MASSAGE 6
#define FRIENDSHIP_EVENT_FAINT_SMALL 7
#define FRIENDSHIP_EVENT_FAINT_OUTSIDE_BATTLE 8
#define FRIENDSHIP_EVENT_FAINT_LARGE 9
#define ITEM_ENIGMA_BERRY 175
#define ITEM_LUXURY_BALL 11
#define HOLD_EFFECT_FRIENDSHIP_UP 27
#define BATTLE_TYPE_TRAINER 8
#define TRAINER_CLASS_LEADER 1
#define TRAINER_CLASS_ELITE_FOUR 2
#define TRAINER_CLASS_CHAMPION 3
#define MAX_FRIENDSHIP 255
#define MON_DATA_SPECIES_OR_EGG 0
#define MON_DATA_HP 1
#define MON_DATA_STATUS 2
#define MON_DATA_NICKNAME 3
#define MON_DATA_SANITY_HAS_SPECIES 4
#define MON_DATA_HELD_ITEM 5
#define MON_DATA_FRIENDSHIP 6
#define MON_DATA_POKEBALL 7
#define MON_DATA_MET_LOCATION 8
struct Pokemon {u16 species,hp,held;u32 status;u8 egg,bad,friendship,ball,met;};
static struct Pokemon gPlayerParty[6];
static struct {s16 data[16];} gTasks[1];
static u16 gSpecialVar_Result;static u8 active,stopped,hidden,effects;static u8 gStringVar1[32];static const u8 gText_PkmnFainted3[]={255};
static struct {u8 inBattle;} gMain;
static struct {u8 holdEffect;} gEnigmaBerries[1];
static struct {struct {u8 holdEffect;} enigmaBerry;} saveBlock,*gSaveBlock1Ptr=&saveBlock;
static u32 gBattleTypeFlags;static u16 gTrainerBattleOpponent_A;
static struct {u8 trainerClass;} gTrainers[1];
static u32 GetMonData(struct Pokemon*m,int field,...){switch(field){case MON_DATA_SPECIES_OR_EGG:return m->species?((m->egg||m->bad)?SPECIES_EGG:m->species):0;case MON_DATA_HP:return m->hp;case MON_DATA_STATUS:return m->status;case MON_DATA_SANITY_HAS_SPECIES:return !!m->species;case MON_DATA_FRIENDSHIP:return m->friendship;case MON_DATA_HELD_ITEM:return m->held;case MON_DATA_POKEBALL:return m->ball;case MON_DATA_MET_LOCATION:return m->met;case MON_DATA_NICKNAME:{va_list ap;va_start(ap,field);u8*out=va_arg(ap,u8*);out[0]='A'+(m-gPlayerParty);out[1]=255;va_end(ap);return 0;}default:return 0;}}
static void SetMonData(struct Pokemon*m,int field,const void*p){switch(field){case MON_DATA_HP:m->hp=*(const u32*)p;break;case MON_DATA_STATUS:m->status=*(const u32*)p;break;case MON_DATA_FRIENDSHIP:m->friendship=*(const s16*)p;break;}}
static u8 GetAilmentFromStatus(u32 s){return s==1?AILMENT_PSN:0;}
static u8 ItemId_GetHoldEffect(u16 x){return x==184?HOLD_EFFECT_FRIENDSHIP_UP:0;}
static u8 current_section=88;static u8 GetCurrentRegionMapSectionId(void){return current_section;}
static u32 gRngValue,calls;
static u16 happiness;
#define VAR_HAPPINESS_STEP_COUNTER 0x4021
static u16* GetVarPointer(u16 id){return &happiness;}
static void StringGet_Nickname(u8*s){}
static void ShowFieldMessage(const u8*s){if(hidden)hidden=0;}
static bool32 IsFieldMessageBoxHidden(void){return hidden;}
static void DestroyTask(u8 id){active=0;}
static void ScriptContext_Enable(void){stopped=0;}
static void ScriptContext_Stop(void){stopped=1;}
static u8 CreateTask(void(*f)(u8),u8 priority){memset(gTasks,0,sizeof(gTasks));active=1;return 0;}
static void FldEffPoison_Start(void){effects++;}



#define RAND_MULT 1103515245
#define ISO_RANDOMIZE1(val)(RAND_MULT * (val) + 24691)
#define Random OriginalRandom
u16 Random(void)
{
    gRngValue = ISO_RANDOMIZE1(gRngValue);
    return gRngValue >> 16;
}
#undef Random
static u16 Random(void){calls++;return OriginalRandom();}

static const s8 sFriendshipEventDeltas[][3] = 
{
    [FRIENDSHIP_EVENT_GROW_LEVEL]           = { 5,  3,  2 },
    [FRIENDSHIP_EVENT_VITAMIN]              = { 5,  3,  2 },
    [FRIENDSHIP_EVENT_BATTLE_ITEM]          = { 1,  1,  0 },
    [FRIENDSHIP_EVENT_LEAGUE_BATTLE]        = { 3,  2,  1 },
    [FRIENDSHIP_EVENT_LEARN_TMHM]           = { 1,  1,  0 },
    [FRIENDSHIP_EVENT_WALKING]              = { 1,  1,  1 },
    [FRIENDSHIP_EVENT_MASSAGE]              = { 3,  3,  3 },
    [FRIENDSHIP_EVENT_FAINT_SMALL]          = {-1, -1, -1 },
    [FRIENDSHIP_EVENT_FAINT_OUTSIDE_BATTLE] = {-5, -5, -10 },
    [FRIENDSHIP_EVENT_FAINT_LARGE]          = {-5, -5, -10 },
};
void AdjustFriendship(struct Pokemon *mon, u8 event)
{
    u16 species = GetMonData(mon, MON_DATA_SPECIES_OR_EGG, NULL);
    u16 heldItem = GetMonData(mon, MON_DATA_HELD_ITEM, NULL);
    u8 holdEffect;

    if (heldItem == ITEM_ENIGMA_BERRY)
    {
        if (gMain.inBattle)
            holdEffect = gEnigmaBerries[0].holdEffect;
        else
            holdEffect = gSaveBlock1Ptr->enigmaBerry.holdEffect;
    }
    else
    {
        holdEffect = ItemId_GetHoldEffect(heldItem);
    }

    if (species && species != SPECIES_EGG)
    {
        s8 delta;
        // Friendship level refers to the column in sFriendshipEventDeltas.
        // 0-99: Level 0 (maximum increase, typically)
        // 100-199: Level 1
        // 200-255: Level 2
        u8 friendshipLevel = 0;
        s16 friendship = GetMonData(mon, MON_DATA_FRIENDSHIP, NULL);
        if (friendship >= 100)
            friendshipLevel++;
        if (friendship >= 200)
            friendshipLevel++;

        if (event == FRIENDSHIP_EVENT_WALKING)
        {
            // 50% chance every 128 steps
            if (Random() & 1)
                return;
        }
        if (event == FRIENDSHIP_EVENT_LEAGUE_BATTLE)
        {
            // Only if it's a trainer battle with league progression significance
            if (!(gBattleTypeFlags & BATTLE_TYPE_TRAINER))
                return;
            if (!(gTrainers[gTrainerBattleOpponent_A].trainerClass == TRAINER_CLASS_LEADER
                || gTrainers[gTrainerBattleOpponent_A].trainerClass == TRAINER_CLASS_ELITE_FOUR
                || gTrainers[gTrainerBattleOpponent_A].trainerClass == TRAINER_CLASS_CHAMPION))
                return;
        }

        delta = sFriendshipEventDeltas[event][friendshipLevel];
        if (delta > 0 && holdEffect == HOLD_EFFECT_FRIENDSHIP_UP)
            // 50% increase, rounding down
            delta = (150 * delta) / 100;

        friendship += delta;
        if (delta > 0)
        {
            if (GetMonData(mon, MON_DATA_POKEBALL, NULL) == ITEM_LUXURY_BALL)
                friendship++;
            if (GetMonData(mon, MON_DATA_MET_LOCATION, NULL) == GetCurrentRegionMapSectionId())
                friendship++;
        }

        if (friendship < 0)
            friendship = 0;
        if (friendship > MAX_FRIENDSHIP)
            friendship = MAX_FRIENDSHIP;

        SetMonData(mon, MON_DATA_FRIENDSHIP, &friendship);
    }
}
static void UpdateHappinessStepCounter(void)
{
    u16 *ptr = GetVarPointer(VAR_HAPPINESS_STEP_COUNTER);
    int i;

    (*ptr)++;
    (*ptr) %= 128;
    if (*ptr == 0)
    {
        struct Pokemon *mon = gPlayerParty;
        for (i = 0; i < PARTY_SIZE; i++)
        {
            AdjustFriendship(mon, FRIENDSHIP_EVENT_WALKING);
            mon++;
        }
    }
}

#include <stdlib.h>
static void byte(u8 b){fputc(b,stdout);}static void word(u16 v){byte(v);byte(v>>8);}static void dword(u32 v){word(v);word(v>>16);}
static const u32 seeds[]={0,3,0xffffffff,0x12345678};
static void counters(void){for(u32 n=0;n<65536;n++){memset(gPlayerParty,0,sizeof(gPlayerParty));gPlayerParty[0]=(struct Pokemon){.species=4,.friendship=50,.ball=4,.met=255};happiness=n;gRngValue=0;calls=0;UpdateHappinessStepCounter();word(n);word(happiness);byte(gPlayerParty[0].friendship);dword(gRngValue);byte(calls);}}
static void individual(void){for(int kind=0;kind<4;kind++)for(int f=0;f<256;f++)for(int item=0;item<4;item++)for(int lux=0;lux<2;lux++)for(int same=0;same<2;same++)for(int seed=0;seed<4;seed++){struct Pokemon*m=&gPlayerParty[0];*m=(struct Pokemon){.species=kind==3?0:4,.egg=kind==1,.bad=kind==2,.friendship=f,.held=item==1?184:(item>=2?ITEM_ENIGMA_BERRY:0),.ball=lux?ITEM_LUXURY_BALL:4,.met=same?88:255};gSaveBlock1Ptr->enigmaBerry.holdEffect=item==3?HOLD_EFFECT_FRIENDSHIP_UP:0;gRngValue=seeds[seed];calls=0;AdjustFriendship(m,FRIENDSHIP_EVENT_WALKING);byte(kind);byte(f);byte(item);byte(lux);byte(same);dword(seeds[seed]);byte(m->friendship);dword(gRngValue);byte(calls);}}
static void parties(void){const u8 values[]={0,99,100,199,200,254};const u16 counters[]={126,127,65535};for(u16 code=0;code<4096;code++)for(int seed=0;seed<4;seed++)for(int c=0;c<3;c++){for(int i=0;i<6;i++){u8 kind=code>>(i*2)&3;gPlayerParty[i]=(struct Pokemon){.species=kind==3?0:4,.hp=kind==1?0:1,.egg=kind==2,.friendship=values[i],.held=i%3==0?184:0,.ball=i%2?ITEM_LUXURY_BALL:4,.met=i%3==0?88:255};}happiness=counters[c];gRngValue=seeds[seed];calls=0;UpdateHappinessStepCounter();word(code);dword(seeds[seed]);word(counters[c]);word(happiness);for(int i=0;i<6;i++)byte(gPlayerParty[i].friendship);dword(gRngValue);byte(calls);}}
static void runtime(int argc,char**argv){memset(gPlayerParty,0,sizeof(gPlayerParty));happiness=strtoul(argv[2],0,0);gRngValue=strtoul(argv[3],0,0);calls=0;gPlayerParty[0]=(struct Pokemon){.species=4,.friendship=strtoul(argv[4],0,0),.ball=strtoul(argv[5],0,0),.met=strtoul(argv[6],0,0)};current_section=strtoul(argv[7],0,0);if(argc>8){for(int i=0;i<atoi(argv[8]);i++)Random();}UpdateHappinessStepCounter();printf("{\"counter\":%u,\"friendship\":%u,\"rng\":%u,\"calls\":%u}\n",happiness,gPlayerParty[0].friendship,gRngValue,calls);}
int main(int argc,char**argv){if(argv[1][0]=='r'){runtime(argc,argv);return 0;}if(argv[1][0]=='c')counters();else if(argv[1][0]=='i')individual();else parties();return ferror(stdout)?1:0;}
