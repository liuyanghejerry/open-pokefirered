static void SetUpItemUseCallback(u8 taskId)
{
    u8 itemType;
    if (gSpecialVar_ItemId == ITEM_ENIGMA_BERRY)
        itemType = gTasks[taskId].data[4] - 1;
    else
        itemType = ItemId_GetType(gSpecialVar_ItemId) - 1;
    if (GetPocketByItemId(gSpecialVar_ItemId) == POCKET_BERRY_POUCH)
    {
        BerryPouch_SetExitCallback(sExitCallbackByItemType[itemType]);
        BerryPouch_StartFadeToExitCallback(taskId);
    }
    else
    {
        ItemMenu_SetExitCallback(sExitCallbackByItemType[itemType]);
        if (itemType == ITEM_TYPE_FIELD - 1)
            Bag_BeginCloseWin0Animation();
        ItemMenu_StartFadeToExitCallback(taskId);
    }
}

static void DoSetUpItemUseCallback(u8 taskId)
{
    SetUpItemUseCallback(taskId);
}

void FieldUseFunc_Medicine(u8 taskId)
{
    gItemUseCB = ItemUseCB_Medicine;
    DoSetUpItemUseCallback(taskId);
}

void FieldUseFunc_Ether(u8 taskId)
{
    gItemUseCB = ItemUseCB_TryRestorePP;
    DoSetUpItemUseCallback(taskId);
}

void FieldUseFunc_OakStopsYou(u8 taskId)
{
    if (GetPocketByItemId(gSpecialVar_ItemId) == POCKET_BERRY_POUCH)
    {
        StringExpandPlaceholders(gStringVar4, gText_OakForbidsUseOfItemHere);
        DisplayItemMessageInBerryPouch(taskId, FONT_MALE, gStringVar4, Task_BerryPouch_DestroyDialogueWindowAndRefreshListMenu);
    }
    else
        PrintNotTheTimeToUseThat(taskId, gTasks[taskId].data[3]);
}

static void Task_BerryPouch_Use(u8 taskId)
{
    DestroyVariableWindow(sContextMenuNumOptions + 9);
    DestroyVariableWindow(6);
    PutWindowTilemap(0);
    PutWindowTilemap(1);
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(2);
    if (sStaticCnt.type == BERRYPOUCH_FROMBATTLE)
    {
        if (ItemId_GetBattleFunc(gSpecialVar_ItemId) == NULL)
            FieldUseFunc_OakStopsYou(taskId);
        else
            ItemId_GetBattleFunc(gSpecialVar_ItemId)(taskId);
    }
    else if (CalculatePlayerPartyCount() == 0 && ItemId_GetType(gSpecialVar_ItemId) == ITEM_TYPE_PARTY_MENU)
        Task_Give_PrintThereIsNoPokemon(taskId);
    else
        ItemId_GetFieldFunc(gSpecialVar_ItemId)(taskId);
}

static void Task_Give_PrintThereIsNoPokemon(u8 taskId)
{
    DisplayItemMessageInBerryPouch(taskId, FONT_NORMAL, gText_ThereIsNoPokemon, Task_WaitButtonBeforeDialogueWindowDestruction);
}

static void Task_WaitButtonBeforeDialogueWindowDestruction(u8 taskId)
{
    if (JOY_NEW(A_BUTTON))
    {
        PlaySE(SE_SELECT);
        Task_BerryPouch_DestroyDialogueWindowAndRefreshListMenu(taskId);
    }
}

static void SanitizeListMenuSelectionParams(void)
{
    s32 r2;
    if (sStaticCnt.type != BERRYPOUCH_FROMBERRYCRUSH)
        r2 = sResources->listMenuNumItems + 1;
    else
        r2 = sResources->listMenuNumItems;
    if (sStaticCnt.listMenuScrollOffset != 0 && sStaticCnt.listMenuScrollOffset + sResources->listMenuMaxShowed > r2)
        sStaticCnt.listMenuScrollOffset = r2 - sResources->listMenuMaxShowed;
    if (sStaticCnt.listMenuScrollOffset + sStaticCnt.listMenuSelectedRow >= r2)
    {
        if (r2 == 0 || r2 == 1)
            sStaticCnt.listMenuSelectedRow = 0;
        else
            sStaticCnt.listMenuSelectedRow = r2 - 1;
    }
}

static void UpdateListMenuScrollOffset(void)
{
    u8 lim;
    u8 i;
    if (sStaticCnt.type != BERRYPOUCH_FROMBERRYCRUSH)
        lim = sResources->listMenuNumItems + 1;
    else
        lim = sResources->listMenuNumItems;
    if (sStaticCnt.listMenuSelectedRow > 4)
    {
        for (i = 0; i <= sStaticCnt.listMenuSelectedRow - 4; sStaticCnt.listMenuSelectedRow--, sStaticCnt.listMenuScrollOffset++, i++)
        {
            if (sStaticCnt.listMenuScrollOffset + sResources->listMenuMaxShowed == lim)
                break;
        }
    }
}
