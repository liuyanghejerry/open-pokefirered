
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16;
typedef int16_t s16; typedef uint32_t u32; typedef int32_t s32;
typedef u8 bool8; typedef void (*TaskFunc)(u8); typedef void (*MainCallback)(void);
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
#define SPECIES_NONE 0
#define PARTY_MENU_TYPE_FIELD 0
#define PARTY_MENU_TYPE_IN_BATTLE 1
#define PARTY_LAYOUT_SINGLE 0
#define PARTY_ACTION_USE_ITEM 1
#define PARTY_MSG_NONE 127
#define PARTY_MSG_USE_ON_WHICH_MON 5
#define PARTY_MSG_TEACH_WHICH_MON 6
#define POCKET_BERRY_POUCH 2
#define POCKET_TM_CASE 3
#define ITEM_EFFECT_SACRED_ASH 10
#define DRAW_MENU_BOX_AND_TEXT 1
#define STR_CONV_MODE_LEFT_ALIGN 0
#define SE_USE_ITEM 1
#define QL_EVENT_USED_ITEM 4
#define MAX_BATTLERS_COUNT 4
#define B_SIDE_PLAYER 0
#define BUFFER_A 0
#define REQUEST_ALL_BATTLE 0
enum {MON_DATA_SPECIES,MON_DATA_HP,MON_DATA_MAX_HP};
struct Pokemon {u16 species,hp,maxhp;u8 status;};
static struct Pokemon gPlayerParty[6],*sSacredAshQuestLogMonBackup;
static struct {u8 slotId,menuType;} gPartyMenu;
static struct {s16 data[16];void *exitCallback;} internal,*sPartyMenuInternal=&internal;
static struct {s16 data[16];TaskFunc func,follow;} gTasks[1];
static struct {u8 statusSpriteId;} sPartyMenuBoxes[6];
static struct {u8 invisible;} gSprites[6];
static struct {u8 active;} gPaletteFade;
static struct {u8 inBattle;} gMain;
static struct {u16 hp;} gBattleMons[4];
static struct {u8 numRevivesUsed,numHealingItemsUsed;} gBattleResults;
static struct {u16 levelUpHP;} gBattleScripting;
static u8 gAbsentBattlerFlags,gActiveBattler,gBattlerPartyIndexes[4];
static const u8 gBitTable[]={1,2,4,8};
static s32 gBattleMoveDamage;
static u16 gSpecialVar_ItemId=45;
static bool8 gPartyMenuUseExitCallback;
static u8 gStringVar1[64],gStringVar2[64],gStringVar4[128];
static const u8 gText_WontHaveEffect[]={0},gText_PkmnHPRestoredByVar2[]={1};
static unsigned visual,wait_left,wait_length,consumed,recorded=255;
static uint64_t events;
static void mix(uint64_t *h,uint64_t v){for(int i=0;i<8;i++){*h^=(u8)(v>>(i*8));*h*=UINT64_C(1099511628211);}}
static void event(unsigned id,unsigned a,unsigned b){mix(&events,id);mix(&events,a);mix(&events,b);}
static u32 get(struct Pokemon*m,int f){return f==MON_DATA_SPECIES?m->species:f==MON_DATA_HP?m->hp:m->maxhp;}
#define GetMonData(m,f,...) get(m,f)
static void SetMonData(struct Pokemon*m,int f,const void*p){if(f==MON_DATA_HP){memcpy(&m->hp,p,sizeof(m->hp));event(1,m-gPlayerParty,m->hp);}}
static void PlaySE(int id){event(2,0,0);}
static void SetPartyMonAilmentGfx(struct Pokemon*m,void*b){event(3,m-gPlayerParty,0);}
static void DisplayPartyPokemonLevelCheck(struct Pokemon*m,void*b,int mode){event(4,m-gPlayerParty,0);}
static void AnimatePartySlot(u8 slot,u8 active){event(5,slot,active);if(active)visual=slot;}
static void DisplayPartyPokemonHPCheck(struct Pokemon*m,void*b,int mode){}
static void DisplayPartyPokemonHPBarCheck(struct Pokemon*m,void*b){}
static void SetTaskFuncWithFollowupFunc(u8 t,TaskFunc f,TaskFunc next){gTasks[t].func=f;gTasks[t].follow=next;}
static void SwitchTaskToFollowupFunc(u8 t){gTasks[t].func=gTasks[t].follow;}
static void ConvertIntToDecimalStringN(u8*b,unsigned n,int mode,int digits){event(6,n,0);}
static void GetMonNickname(struct Pokemon*m,u8*b){event(12,m-gPlayerParty,0);}
static void StringExpandPlaceholders(u8*dst,const u8*src){event(13,src[0],0);}
static void DisplayPartyMenuMessage(const u8*text,bool8 keep){event(7,text==gText_WontHaveEffect?0:1,keep);wait_left=wait_length;}
static void ScheduleBgCopyTilemapToVram(u8 bg){event(8,bg,0);}
static bool8 IsPartyMenuTextPrinterActive(void){return wait_left!=0;}
static void ItemUse_SetQuestLogEvent(int e,struct Pokemon*m,u16 item,u16 param){recorded=m-gPlayerParty;event(9,recorded,0);}
static void RemoveBagItem(u16 item,u16 n){consumed+=n;event(10,n,0);}
static void End(u8 task){}
static void Task_ClosePartyMenu(u8 task){event(11,0,0);gTasks[task].func=End;}
static void CB2_SetUpExitToBattleScreen(void){}
static void CB2_ReturnToBagMenu(void){}
static void CB2_ReturnToBerryPouchMenu(void){}
static void CB2_ReturnToTMCaseMenu(void){}
static u8 GetItemEffectType(u16 item){return ITEM_EFFECT_SACRED_ASH;}
static u8 GetPartyLayoutFromBattleType(void){return 0;}
static u8 GetPocketByItemId(u16 item){return 0;}
static void Task_HandleChooseMonInput(u8 t){}
static void InitPartyMenu(u8 type,u8 layout,u8 action,u8 keep,u8 msg,TaskFunc task,MainCallback cb){gPartyMenu.menuType=type;gTasks[0].func=task;visual=gPartyMenu.slotId;}
static void CopyPlayerPartyMonToBattleData(u8 a,u8 b){}
static u8 GetPartyIdFromBattlePartyId(u8 i){return i;}
static u8 GetBattlerSide(u8 i){return 0;}
static void BtlController_EmitGetMonData(int a,int b,int c){}
static void MarkBattlerForControllerExec(u8 i){}
static void Task_SetSacredAshCB(u8);
static void Task_SacredAshLoop(u8);
static void UseSacredAsh(u8);
static void Task_SacredAshDisplayHPRestored(u8);
static void Task_ClosePartyMenuAfterText(u8);
void ItemUseCB_SacredAsh(u8,TaskFunc);
static void (*gItemUseCB)(u8,TaskFunc)=ItemUseCB_SacredAsh;
#ifndef GUARD_CONSTANTS_ITEM_EFFECTS_H
#define GUARD_CONSTANTS_ITEM_EFFECTS_H

// field 0 masks
#define ITEM0_X_ATTACK          0x0F
#define ITEM0_DIRE_HIT          0x30 // Works the same way as move Focus Energy.
#define ITEM0_SACRED_ASH        0x40
#define ITEM0_INFATUATION       0x80

// field 1 masks
#define ITEM1_X_SPEED           0x0F
#define ITEM1_X_DEFEND          0xF0

// field 2 masks
#define ITEM2_X_SPATK           0x0F
#define ITEM2_X_ACCURACY        0xF0

// field 3 masks
#define ITEM3_CONFUSION         0x1
#define ITEM3_PARALYSIS         0x2
#define ITEM3_FREEZE            0x4
#define ITEM3_BURN              0x8
#define ITEM3_POISON            0x10
#define ITEM3_SLEEP             0x20
#define ITEM3_LEVEL_UP          0x40
#define ITEM3_GUARD_SPEC        0x80 // Works the same way as the move Mist.

#define ITEM3_STATUS_ALL        (ITEM3_CONFUSION | ITEM3_PARALYSIS | ITEM3_FREEZE | ITEM3_BURN | ITEM3_POISON | ITEM3_SLEEP)

// field 4 masks
#define ITEM4_EV_HP             0x1
#define ITEM4_EV_ATK            0x2
#define ITEM4_HEAL_HP           0x4
#define ITEM4_HEAL_PP_ALL       0x8
#define ITEM4_HEAL_PP_ONE       0x10
#define ITEM4_PP_UP             0x20
#define ITEM4_REVIVE            0x40
#define ITEM4_EVO_STONE         0x80

// field 5 masks
#define ITEM5_EV_DEF            0x1
#define ITEM5_EV_SPEED          0x2
#define ITEM5_EV_SPDEF          0x4
#define ITEM5_EV_SPATK          0x8
#define ITEM5_PP_MAX            0x10
#define ITEM5_FRIENDSHIP_LOW    0x20
#define ITEM5_FRIENDSHIP_MID    0x40
#define ITEM5_FRIENDSHIP_HIGH   0x80

#define ITEM5_FRIENDSHIP_ALL    (ITEM5_FRIENDSHIP_LOW | ITEM5_FRIENDSHIP_MID | ITEM5_FRIENDSHIP_HIGH)

// fields 6 and onwards are item-specific arguments
#define ITEM_EFFECT_ARG_START 6

// Special HP recovery amounts for ITEM4_HEAL_HP
#define ITEM6_HEAL_HP_FULL   ((u8) -1)
#define ITEM6_HEAL_HP_HALF   ((u8) -2)
#define ITEM6_HEAL_HP_LVL_UP ((u8) -3)

// Special PP recovery amounts for ITEM4_HEAL_PP
#define ITEM6_HEAL_PP_FULL   0x7F

// Amount of EV modified by ITEM4_EV_HP, ITEM4_EV_ATK, ITEM5_EV_DEF, ITEM5_EV_SPEED, ITEM5_EV_SPDEF and ITEM5_EV_SPATK
#define ITEM6_ADD_EV       10
#define ITEM6_SUBTRACT_EV -10

// Used for GetItemEffectType.
#define ITEM_EFFECT_X_ITEM 0
#define ITEM_EFFECT_RAISE_LEVEL 1
#define ITEM_EFFECT_HEAL_HP 2
#define ITEM_EFFECT_CURE_POISON 3
#define ITEM_EFFECT_CURE_SLEEP 4
#define ITEM_EFFECT_CURE_BURN 5
#define ITEM_EFFECT_CURE_FREEZE 6
#define ITEM_EFFECT_CURE_PARALYSIS 7
#define ITEM_EFFECT_CURE_CONFUSION 8
#define ITEM_EFFECT_CURE_INFATUATION 9
#define ITEM_EFFECT_SACRED_ASH 10
#define ITEM_EFFECT_CURE_ALL_STATUS 11
#define ITEM_EFFECT_ATK_EV 12
#define ITEM_EFFECT_HP_EV 13
#define ITEM_EFFECT_SPATK_EV 14
#define ITEM_EFFECT_SPDEF_EV 15
#define ITEM_EFFECT_SPEED_EV 16
#define ITEM_EFFECT_DEF_EV 17
#define ITEM_EFFECT_EVO_STONE 18
#define ITEM_EFFECT_PP_UP 19
#define ITEM_EFFECT_PP_MAX 20
#define ITEM_EFFECT_HEAL_PP 21
#define ITEM_EFFECT_NONE 22

#endif // GUARD_CONSTANTS_ITEM_EFFECTS_H
static const u8 sItemEffect_SacredAsh[7] = {
    [0] = ITEM0_SACRED_ASH,
    [4] = ITEM4_REVIVE | ITEM4_HEAL_HP,
    [6] = ITEM6_HEAL_HP_FULL,
};static bool8 ExecuteTableBasedItemEffect_(u8 slot,u16 item,u8 move){
struct Pokemon *mon=&gPlayerParty[slot];const u8 *itemEffect=sItemEffect_SacredAsh;u8 val=itemEffect[4]>>2,idx=6,battleMonId=4,usedByAI=0;u32 data=0;int r5;bool8 retVal=TRUE;switch(2){
                    case 2: // ITEM4_HEAL_HP
                        // If Revive, update number of times revive has been used
                        if (val & (ITEM4_REVIVE >> 2))
                        {
                            if (GetMonData(mon, MON_DATA_HP, NULL) != 0)
                            {
                                idx++;
                                break;
                            }
                            if (gMain.inBattle)
                            {
                                if (battleMonId != MAX_BATTLERS_COUNT)
                                {
                                    gAbsentBattlerFlags &= ~gBitTable[battleMonId];
                                    CopyPlayerPartyMonToBattleData(battleMonId, GetPartyIdFromBattlePartyId(gBattlerPartyIndexes[battleMonId]));
                                    if (GetBattlerSide(gActiveBattler) == B_SIDE_PLAYER && gBattleResults.numRevivesUsed < 255)
                                        gBattleResults.numRevivesUsed++;
                                }
                                else
                                {
                                    gAbsentBattlerFlags &= ~gBitTable[gActiveBattler ^ 2];
                                    if (GetBattlerSide(gActiveBattler) == B_SIDE_PLAYER && gBattleResults.numRevivesUsed < 255)
                                        gBattleResults.numRevivesUsed++;
                                }
                            }
                        }
                        else
                        {
                            if (GetMonData(mon, MON_DATA_HP, NULL) == 0)
                            {
                                idx++;
                                break;
                            }
                        }

                        // Get amount of HP to restore
                        data = itemEffect[idx++];
                        switch (data)
                        {
                        case ITEM6_HEAL_HP_FULL:
                            data = GetMonData(mon, MON_DATA_MAX_HP, NULL) - GetMonData(mon, MON_DATA_HP, NULL);
                            break;
                        case ITEM6_HEAL_HP_HALF:
                            data = GetMonData(mon, MON_DATA_MAX_HP, NULL) / 2;
                            if (data == 0)
                                data = 1;
                            break;
                        case ITEM6_HEAL_HP_LVL_UP:
                            data = gBattleScripting.levelUpHP;
                            break;
                        }

                        // Only restore HP if not at max health
                        if (GetMonData(mon, MON_DATA_MAX_HP, NULL) != GetMonData(mon, MON_DATA_HP, NULL))
                        {
                            if (!usedByAI)
                            {
                                // Restore HP
                                data = GetMonData(mon, MON_DATA_HP, NULL) + data;
                                if (data > GetMonData(mon, MON_DATA_MAX_HP, NULL))
                                    data = GetMonData(mon, MON_DATA_MAX_HP, NULL);
                                SetMonData(mon, MON_DATA_HP, &data);
                                
                                // Update battler (if applicable)
                                if (gMain.inBattle && battleMonId != MAX_BATTLERS_COUNT)
                                {
                                    gBattleMons[battleMonId].hp = data;
                                    if (!(val & (ITEM4_REVIVE >> 2)) && GetBattlerSide(gActiveBattler) == B_SIDE_PLAYER)
                                    {
                                        if (gBattleResults.numHealingItemsUsed < 255)
                                            gBattleResults.numHealingItemsUsed++;

                                        r5 = gActiveBattler;
                                        gActiveBattler = battleMonId;
                                        BtlController_EmitGetMonData(BUFFER_A, REQUEST_ALL_BATTLE, 0);
                                        MarkBattlerForControllerExec(gActiveBattler);
                                        gActiveBattler = r5;
                                    }
                                }
                            }
                            else
                            {
                                gBattleMoveDamage = -data;
                            }
                            retVal = FALSE;
                        }
                        val &= ~(ITEM4_REVIVE >> 2);
                        break;
}return retVal;}
#define tHP           data[0]
#define tMaxHP        data[1]
#define tHPIncrement  data[2]
#define tHPToAdd      data[3]
#define tPartyId      data[4]
#define tStartHP      data[5]

static void Task_PartyMenuModifyHP(u8 taskId)
{
    s16 *data = gTasks[taskId].data;

    tHP += tHPIncrement;
    --tHPToAdd;
    SetMonData(&gPlayerParty[tPartyId], MON_DATA_HP, &tHP);
    DisplayPartyPokemonHPCheck(&gPlayerParty[tPartyId], &sPartyMenuBoxes[tPartyId], DRAW_MENU_BOX_AND_TEXT);
    DisplayPartyPokemonHPBarCheck(&gPlayerParty[tPartyId], &sPartyMenuBoxes[tPartyId]);
    if (tHPToAdd == 0 || tHP == 0 || tHP == tMaxHP)
    {
        // If HP was recovered, buffer the amount recovered
        if (tHP > tStartHP)
            ConvertIntToDecimalStringN(gStringVar2, tHP - tStartHP, STR_CONV_MODE_LEFT_ALIGN, 3);
        SwitchTaskToFollowupFunc(taskId);
    }
}

void PartyMenuModifyHP(u8 taskId, u8 slot, s8 hpIncrement, s16 hpDifference, TaskFunc task)
{
    struct Pokemon *mon = &gPlayerParty[slot];
    s16 *data = gTasks[taskId].data;

    tHP = GetMonData(mon, MON_DATA_HP);
    tMaxHP = GetMonData(mon, MON_DATA_MAX_HP);
    tHPIncrement = hpIncrement;
    tHPToAdd = hpDifference;
    tPartyId = slot;
    tStartHP = tHP;
    SetTaskFuncWithFollowupFunc(taskId, Task_PartyMenuModifyHP, task);
}

// The usage of hp in this function is mostly nonsense
// Because caseId is always passed 0, none of the other cases ever occur
static void ResetHPTaskData(u8 taskId, u8 caseId, u32 hp)
{
    s16 *data = gTasks[taskId].data;

    switch (caseId) // always zero
    {
    case 0:
        tHP = hp;
        tStartHP = hp;
        break;
    case 1:
        tMaxHP = hp;
        break;
    case 2:
        tHPIncrement = hp;
        break;
    case 3:
        tHPToAdd = hp;
        break;
    case 4:
        tPartyId = hp;
        break;
    case 5:
        SetTaskFuncWithFollowupFunc(taskId, Task_PartyMenuModifyHP, (TaskFunc)hp); // >casting hp as a taskfunc
        break;
    }
}

#undef tHP
#undef tMaxHP
#undef tHPIncrement
#undef tHPToAdd
#undef tPartyId
#undef tStartHP
#define tUsedOnSlot data[0]
#define tHadEffect data[1]
#define tLastSlotUsed data[2]
void CB2_ShowPartyMenuForItemUse(void)
{
    MainCallback callback = CB2_ReturnToBagMenu;
    u8 partyLayout;
    u8 menuType;
    u8 i;
    u8 msgId;
    TaskFunc task;

    if (gMain.inBattle)
    {
        menuType = PARTY_MENU_TYPE_IN_BATTLE;
        partyLayout = GetPartyLayoutFromBattleType();
    }
    else
    {
        menuType = PARTY_MENU_TYPE_FIELD;
        partyLayout = PARTY_LAYOUT_SINGLE;
    }

    if (GetItemEffectType(gSpecialVar_ItemId) == ITEM_EFFECT_SACRED_ASH)
    {
        gPartyMenu.slotId = 0;
        for (i = 0; i < PARTY_SIZE; ++i)
        {
            if (GetMonData(&gPlayerParty[i], MON_DATA_SPECIES) != SPECIES_NONE && GetMonData(&gPlayerParty[i], MON_DATA_HP) == 0)
            {
                gPartyMenu.slotId = i;
                break;
            }
        }
        if (GetPocketByItemId(gSpecialVar_ItemId) == POCKET_BERRY_POUCH)
            callback = CB2_ReturnToBerryPouchMenu;
        task = Task_SetSacredAshCB;
        msgId = PARTY_MSG_NONE;
    }
    else
    {
        switch (GetPocketByItemId(gSpecialVar_ItemId))
        {
        default:
            msgId = PARTY_MSG_USE_ON_WHICH_MON;
            break;
        case POCKET_TM_CASE:
            msgId = PARTY_MSG_TEACH_WHICH_MON;
            callback = CB2_ReturnToTMCaseMenu;
            break;
        case POCKET_BERRY_POUCH:
            msgId = PARTY_MSG_USE_ON_WHICH_MON;
            callback = CB2_ReturnToBerryPouchMenu;
            break;
        }
        task = Task_HandleChooseMonInput;
    }
    InitPartyMenu(menuType, partyLayout, PARTY_ACTION_USE_ITEM, TRUE, msgId, task, callback);
}

static void Task_SetSacredAshCB(u8 taskId)
{
    if (!gPaletteFade.active)
    {
        if (gPartyMenu.menuType == PARTY_MENU_TYPE_IN_BATTLE)
            sPartyMenuInternal->exitCallback = CB2_SetUpExitToBattleScreen;
        gItemUseCB(taskId, Task_ClosePartyMenuAfterText); // ItemUseCB_SacredAsh in this case
    }
}

void ItemUseCB_SacredAsh(u8 taskId, TaskFunc func)
{
    sPartyMenuInternal->tUsedOnSlot = FALSE;
    sPartyMenuInternal->tHadEffect = FALSE;
    sPartyMenuInternal->tLastSlotUsed = gPartyMenu.slotId;
    UseSacredAsh(taskId);
}

static void UseSacredAsh(u8 taskId)
{
    struct Pokemon *mon = &gPlayerParty[gPartyMenu.slotId];
    u16 hp;

    if (GetMonData(mon, MON_DATA_SPECIES) == SPECIES_NONE)
    {
        gTasks[taskId].func = Task_SacredAshLoop;
        return;
    }
    hp = GetMonData(mon, MON_DATA_HP);
    if (ExecuteTableBasedItemEffect_(gPartyMenu.slotId, gSpecialVar_ItemId, 0))
    {
        gTasks[taskId].func = Task_SacredAshLoop;
        return;
    }
    PlaySE(SE_USE_ITEM);
    if (sPartyMenuInternal->tHadEffect == 0)
        sSacredAshQuestLogMonBackup = mon;
    SetPartyMonAilmentGfx(mon, &sPartyMenuBoxes[gPartyMenu.slotId]);
    if (gSprites[sPartyMenuBoxes[gPartyMenu.slotId].statusSpriteId].invisible)
        DisplayPartyPokemonLevelCheck(mon, &sPartyMenuBoxes[gPartyMenu.slotId], DRAW_MENU_BOX_AND_TEXT);
    AnimatePartySlot(sPartyMenuInternal->tLastSlotUsed, 0);
    AnimatePartySlot(gPartyMenu.slotId, 1);
    PartyMenuModifyHP(taskId, gPartyMenu.slotId, 1, GetMonData(mon, MON_DATA_HP) - hp, Task_SacredAshDisplayHPRestored);
    ResetHPTaskData(taskId, 0, hp);
    sPartyMenuInternal->tUsedOnSlot = TRUE;
    sPartyMenuInternal->tHadEffect = TRUE;
}

static void Task_SacredAshLoop(u8 taskId)
{
    if (IsPartyMenuTextPrinterActive() != TRUE)
    {
        if (sPartyMenuInternal->tUsedOnSlot == TRUE)
        {
            sPartyMenuInternal->tUsedOnSlot = FALSE;
            sPartyMenuInternal->tLastSlotUsed = gPartyMenu.slotId;
        }
        if (++(gPartyMenu.slotId) == PARTY_SIZE)
        {
            if (sPartyMenuInternal->tHadEffect == FALSE)
            {
                gPartyMenuUseExitCallback = FALSE;
                DisplayPartyMenuMessage(gText_WontHaveEffect, TRUE);
                ScheduleBgCopyTilemapToVram(2);
            }
            else
            {
                gPartyMenuUseExitCallback = TRUE;
                if (gPartyMenu.menuType != PARTY_MENU_TYPE_IN_BATTLE)
                    ItemUse_SetQuestLogEvent(QL_EVENT_USED_ITEM, sSacredAshQuestLogMonBackup, gSpecialVar_ItemId, 0xFFFF);
                RemoveBagItem(gSpecialVar_ItemId, 1);
            }
            gTasks[taskId].func = Task_ClosePartyMenuAfterText;
            gPartyMenu.slotId = 0;
        }
        else
        {
            UseSacredAsh(taskId);
        }
    }
}

static void Task_SacredAshDisplayHPRestored(u8 taskId)
{
    GetMonNickname(&gPlayerParty[gPartyMenu.slotId], gStringVar1);
    StringExpandPlaceholders(gStringVar4, gText_PkmnHPRestoredByVar2);
    DisplayPartyMenuMessage(gStringVar4, FALSE);
    ScheduleBgCopyTilemapToVram(2);
    gTasks[taskId].func = Task_SacredAshLoop;
}

static void Task_ClosePartyMenuAfterText(u8 taskId)
{
    if (IsPartyMenuTextPrinterActive() != TRUE)
    {
        if (gPartyMenuUseExitCallback == FALSE)
            sPartyMenuInternal->exitCallback = NULL;
        Task_ClosePartyMenu(taskId);
    }
}
static unsigned phase(void){TaskFunc f=gTasks[0].func;return f==Task_SetSacredAshCB?0:f==Task_PartyMenuModifyHP?1:f==Task_SacredAshDisplayHPRestored?2:f==Task_SacredAshLoop?3:f==Task_ClosePartyMenuAfterText?4:5;}
int main(void){
 printf("[");unsigned cases=0;
 for(unsigned count=0;count<=6;count++)for(unsigned mask=0;mask<(1u<<count);mask++)for(unsigned pattern=0;pattern<3;pattern++)for(unsigned waiting=0;waiting<2;waiting++){
  memset(gPlayerParty,0,sizeof(gPlayerParty));memset(&gPartyMenu,0,sizeof(gPartyMenu));memset(&internal,0,sizeof(internal));memset(gTasks,0,sizeof(gTasks));
  sSacredAshQuestLogMonBackup=NULL;gPartyMenuUseExitCallback=0;consumed=wait_left=0;recorded=255;wait_length=waiting?3:0;
  const u16 maxes[3][6]={{1,2,3,4,5,6},{1,41,97,100,256,714},{0,1,1,0,1,1}};
  for(unsigned i=0;i<6;i++){gPlayerParty[i]=(struct Pokemon){i<count?i+1:0,i<count&&!(mask&(1u<<i))?maxes[pattern][i]:0,maxes[pattern][i],i%2};sPartyMenuBoxes[i].statusSpriteId=i;gSprites[i].invisible=!(i%2);}
  CB2_ShowPartyMenuForItemUse();unsigned initial=gPartyMenu.slotId;
  uint64_t hash=UINT64_C(14695981039346656037);unsigned frames=0;
  do {
   gPaletteFade.active=waiting&&frames<3;events=UINT64_C(14695981039346656037);gTasks[0].func(0);
   unsigned first=sSacredAshQuestLogMonBackup?(unsigned)(sSacredAshQuestLogMonBackup-gPlayerParty):255;
   unsigned values[]={phase(),gPartyMenu.slotId,internal.data[0],internal.data[1],internal.data[2],first,visual,
     gTasks[0].data[0],gTasks[0].data[1],gTasks[0].data[5],gTasks[0].data[3],wait_left,consumed,recorded};
   for(unsigned i=0;i<14;i++)mix(&hash,values[i]);for(unsigned i=0;i<6;i++)mix(&hash,gPlayerParty[i].hp);mix(&hash,events);
   if(wait_left)--wait_left;if(++frames>10000)return 2;
  } while(gTasks[0].func!=End);
  printf("%s{\"input\":[%u,%u,%u,%u],\"initial\":%u,\"frames\":%u,\"hash\":%llu,\"consumed\":%u,\"recorded\":%u}",cases++?",":"",count,mask,pattern,waiting,initial,frames,(unsigned long long)hash,consumed,recorded);
 }
 puts("]");return 0;
}
