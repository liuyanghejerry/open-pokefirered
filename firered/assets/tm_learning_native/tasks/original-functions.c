static void SetUseItemAnimCallback(u8 taskId, TaskFunc func)
{
    struct PokemonSpecialAnim * ptr = (void *)GetWordTaskArg(taskId, 0);
    ptr->state = 0;
    gTasks[taskId].func = func;
}

static void Task_UseTM_NoForget(u8 taskId)
{
    struct PokemonSpecialAnim * ptr = (void *)GetWordTaskArg(taskId, 0);

    if (JOY_NEW(B_BUTTON))
    {
        SetUseItemAnimCallback(taskId, Task_CleanUp);
        return;
    }

    switch (ptr->state)
    {
    case 0:
        SetVBlankCallback(NULL);
        InitPokemonSpecialAnimScene(&ptr->sceneResources, ptr->animType);
        PSA_CreateMonSpriteAtCloseness(3);
        ptr->state++;
        break;
    case 1:
        if (!PokemonSpecialAnimSceneInitIsNotFinished())
        {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, RGB_BLACK);
            ptr->state++;
            SetVBlankCallback(VBlankCB_PSA);
        }
        break;
    case 2:
        if (!gPaletteFade.active)
        {
            ptr->delayTimer = 0;
            ptr->state++;
        }
        break;
    case 3:
        ptr->delayTimer++;
        if (ptr->delayTimer > 20)
        {
            SetUseItemAnimCallback(taskId, Task_MachineSet);
        }
        break;
    }
}

static void Task_ForgetMove(u8 taskId)
{
    struct PokemonSpecialAnim * ptr = (void *)GetWordTaskArg(taskId, 0);
    u8 r4;

    switch (ptr->state)
    {
    case 0:
        SetVBlankCallback(NULL);
        InitPokemonSpecialAnimScene(&ptr->sceneResources, ptr->animType);
        PSA_CreateMonSpriteAtCloseness(3);
        ptr->state++;
        break;
    case 1:
        if (!PokemonSpecialAnimSceneInitIsNotFinished())
        {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, RGB_BLACK);
            ptr->state++;
            SetVBlankCallback(VBlankCB_PSA);
        }
        break;
    case 2:
        if (!gPaletteFade.active)
        {
            ptr->delayTimer = 0;
            ptr->state++;
        }
        break;
    case 3:
        ptr->delayTimer++;
        if (ptr->delayTimer > 30)
        {
            PSA_ShowMessageWindow();
            ptr->state++;
        }
        break;
    case 4:
        PSA_PrintMessage(PSA_TEXT_FORGET_1);
        ptr->state++;
        break;
    case 5:
        if (!PSA_IsMessagePrintTaskActive())
        {
            ptr->delayTimer = 0;
            ptr->state++;
        }
        break;
    case 6:
        ptr->delayTimer++;
        if (ptr->delayTimer > 30)
        {
            PSA_PrintMessage(PSA_TEXT_FORGET_2_AND);
            ptr->state++;
        }
        break;
    case 7:
        if (!PSA_IsMessagePrintTaskActive())
        {
            ptr->delayTimer = 0;
            ptr->state++;
        }
        break;
    case 8:
        ptr->delayTimer++;
        if (ptr->delayTimer > 30)
        {
            PlaySE(SE_M_SPIT_UP);
            PSA_PrintMessage(PSA_TEXT_FORGET_POOF);
            PSA_DarkenMonSprite();
            ptr->state++;
        }
        break;
    case 9:
        r4 = PSA_RunPoofAnim();
        if (!(r4 | PSA_IsMessagePrintTaskActive()))
        {
            PSA_AfterPoof_ClearMessageWindow();
            ptr->state++;
        }
        break;
    case 10:
        PSA_PrintMessage(PSA_TEXT_FORGET_FORGOT);
        ptr->state++;
        break;
    case 11:
        if (!PSA_IsMessagePrintTaskActive())
        {
            PSA_PrintMessage(PSA_TEXT_FORGET_AND);
            ptr->state++;
        }
        break;
    case 12:
        if (!PSA_IsMessagePrintTaskActive())
        {
            PSA_HideMessageWindow();
            ptr->state++;
        }
        break;
    case 13:
        SetUseItemAnimCallback(taskId, Task_MachineSet);
        break;
    }
}

static void Task_MachineSet(u8 taskId)
{
    struct PokemonSpecialAnim * ptr = (void *)GetWordTaskArg(taskId, 0);

    if (!ptr->cancelDisabled && JOY_NEW(B_BUTTON))
    {
        PSA_UseTM_CleanUpForCancel();
        SetUseItemAnimCallback(taskId, Task_CleanUp);
        return;
    }

    switch (ptr->state)
    {
    case 0:
        CreateItemIconSpriteAtMaxCloseness(ptr->itemId);
        ptr->delayTimer = 0;
        ptr->state++;
        break;
    case 1:
        PSA_ShowMessageWindow();
        PSA_PrintMessage(PSA_TEXT_MACHINE_SET);
        ptr->state++;
        break;
    case 2:
        if (!PSA_IsMessagePrintTaskActive())
        {
            PSA_HideMessageWindow();
            ptr->state++;
        }
        break;
    case 3:
        PSA_UseTM_SetUpMachineSetWobble();
        ptr->state++;
        break;
    case 4:
        if (!PSA_UseTM_RunMachineSetWobble())
        {
            ptr->state++;
        }
        break;
    case 5:
        PSA_UseTM_SetUpZoomOutAnim();
        ptr->state++;
        break;
    case 6:
        if (!PSA_UseTM_RunZoomOutAnim())
        {
            ptr->delayTimer = 0;
            ptr->state++;
        }
        break;
    case 7:
        ptr->delayTimer++;
        if (ptr->delayTimer > 30)
        {
            PSA_ShowMessageWindow();
            PSA_PrintMessage(PSA_TEXT_LEARNED_MOVE);
            ptr->state++;
        }
        break;
    case 8:
        if (!PSA_IsMessagePrintTaskActive())
        {
            PlayFanfare(MUS_LEVEL_UP);
            ptr->cancelDisabled = TRUE;
            ptr->state++;
        }
        break;
    case 9:
        if (IsFanfareTaskInactive())
        {
            SetUseItemAnimCallback(taskId, Task_CleanUp);
        }
        break;
    }
}

static void Task_CleanUp(u8 taskId)
{
    struct PokemonSpecialAnim * ptr = (void *)GetWordTaskArg(taskId, 0);

    switch (ptr->state)
    {
    case 0:
        SetVBlankCallback(VBlankCB_PSA);
        BlendPalettes(PALETTES_ALL, 16, RGB_BLACK);
        ptr->state++;
        break;
    case 1:
        if (!gPaletteFade.active && (ptr->field_00a4 != 1 || IsCryFinished()))
        {
            sCancelDisabled = ptr->cancelDisabled;
            SetMainCallback2(ptr->savedCallback);
            DestroyTask(taskId);
            PSA_FreeWindowBuffers();
            Free(ptr);
        }
        break;
    }
}
