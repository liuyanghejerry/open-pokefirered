void AnimTask_GhostGetOut(u8 taskId)
{
    struct Task *task = &gTasks[taskId];

    task->data[15] = 0;
    task->func = AnimTask_GhostGetOut_Step1;
    task->func(taskId);
}

static void AnimTask_GhostGetOut_Step1(u8 taskId)
{
    s16 y;
    struct BattleAnimBgData animBgData;
    struct Task *task = &gTasks[taskId];
    u8 rank = GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker);

    switch (task->data[15])
    {
    case 0:
        SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 2);
        SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 1);
        task->data[1] = 0;
        task->data[2] = 0;
        task->data[3] = 16;
        task->data[4] = GetAnimBattlerSpriteId(ANIM_ATTACKER);
        task->data[5] = gSprites[task->data[4]].oam.priority;
        task->data[6] = OBJ_PLTT_ID2(gSprites[task->data[4]].oam.paletteNum);
        gSprites[task->data[4]].oam.objMode = ST_OAM_OBJ_BLEND;
        gSprites[task->data[4]].oam.priority = 3;
        task->data[7] = BG_PLTT_ID(8);
        break;
    case 1:
        ++task->data[1];
        if (task->data[1] & 1)
            return;
        BlendPalette(task->data[6], 0x10, task->data[2], RGB(0, 23, 25));
        BlendPalette(task->data[7], 0x10, task->data[2], RGB(0, 23, 25));
        if (task->data[2] <= 11)
        {
            ++task->data[2];
            return;
        }
        task->data[1] = 0;
        task->data[2] = 0;
        SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT1_BG2 | BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_ALL);
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(0, 0x10));
        break;
    case 2:
        SetAnimBgAttribute(2, BG_ANIM_CHAR_BASE_BLOCK, 1);
        SetAnimBgAttribute(2, BG_ANIM_SCREEN_SIZE, 0);
        gBattle_BG2_X = 0;
        gBattle_BG2_Y = 0;
        SetGpuReg(REG_OFFSET_BG2HOFS, gBattle_BG2_X);
        SetGpuReg(REG_OFFSET_BG2VOFS, gBattle_BG2_Y);
        GetBattleAnimBgData(&animBgData, 2);
        AnimLoadCompressedBgGfx(animBgData.bgId, gBattleAnim_ScaryFaceGfx, animBgData.tilesOffset);
        LoadCompressedPalette(gBattleAnim_ScaryFacePal, BG_PLTT_ID(animBgData.paletteId), PLTT_SIZE_4BPP);
        break;
    case 3:
        GetBattleAnimBgData(&animBgData, 2);
        gMonSpritesGfxPtr->multiUseBuffer = AllocZeroed(0x2000);
        LZDecompressWram(gBattleAnimBgTilemap_ScaryFacePlayer, gMonSpritesGfxPtr->multiUseBuffer);
        RelocateBattleBgPal(animBgData.paletteId, gMonSpritesGfxPtr->multiUseBuffer, 256, 0);
        CopyToBgTilemapBufferRect_ChangePalette(animBgData.bgId, gMonSpritesGfxPtr->multiUseBuffer, 0, 0, 0x20, 0x20, 0x11);
        CopyBgTilemapBufferToVram(2);
        FREE_AND_SET_NULL(gMonSpritesGfxPtr->multiUseBuffer);
        break;
    case 4:
        ++task->data[1];
        if (task->data[1] & 1)
            return;
        ++task->data[2];
        --task->data[3];
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(task->data[2], task->data[3]));
        if (task->data[3])
            return;
        task->data[1] = 0;
        task->data[2] = 0;
        task->data[3] = 16;
        SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT1_BG1 | BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_ALL);
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(0, 0x10));
        SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
        SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 2);
        break;
    case 5:
        if (rank == 1)
            ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG1_ON);
        else
            ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
        break;
    case 6:
        y = gSprites[task->data[4]].y + gSprites[task->data[4]].y2 - 0x20;
        if (y < 0)
            y = 0;
        if (rank == 1)
            task->data[10] = ScanlineEffect_InitWave(y, y + 0x40, 4, 8, 0, 4, 1);
        else
            task->data[10] = ScanlineEffect_InitWave(y, y + 0x40, 4, 8, 0, 8, 1);
        break;
    case 7:
        BlendPalette(task->data[7], 0x10, 0xC, RGB(31, 31, 29));
        if (rank == 1)
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG1_ON);
        else
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
        task->func = AnimTask_GhostGetOut_Step2;
        task->data[15] = 0;
        break;
    }
    ++task->data[15];
}

static void AnimTask_GhostGetOut_Step2(u8 taskId)
{
    struct Task *task = &gTasks[taskId];

    ++task->data[1];
    task->data[8] = task->data[1] & 1;
    if (!task->data[8])
        task->data[2] = gSineTable[task->data[1]] / 18;
    if (task->data[8] == 1)
        task->data[3] = 16 - gSineTable[task->data[1]] / 18;
    SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(task->data[2], task->data[3]));
    if (task->data[1] == 128)
    {
        task->data[15] = 0;
        task->func = AnimTask_GhostGetOut_Step3;
        task->func(taskId);
    }
}

static void AnimTask_GhostGetOut_Step3(u8 taskId)
{
    struct Task *task = &gTasks[taskId];

    switch (task->data[15])
    {
    case 0:
        gScanlineEffect.state = 3;
        BlendPalette(task->data[7], 0x10, 0xC, RGB(0, 23, 25));
        break;
    case 1:
        SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT1_BG2 | BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_ALL);
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(0x10, 0));
        task->data[2] = 16;
        task->data[3] = 0;
        break;
    case 2:
        --task->data[2];
        ++task->data[3];
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(task->data[2], task->data[3]));
        if (task->data[3] <= 15)
            return;
        SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 2);
        SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 2);
        break;
    case 3:
        InitBattleAnimBg(2);
        FillPalette(RGB_BLACK, BG_PLTT_ID(9), PLTT_SIZE_4BPP);
        SetAnimBgAttribute(2, BG_ANIM_CHAR_BASE_BLOCK, 0);
        task->data[1] = 12;
        break;
    case 4:
        BlendPalette(task->data[6], 0x10, task->data[1], RGB(0, 23, 25));
        BlendPalette(task->data[7], 0x10, task->data[1], RGB(0, 23, 25));
        if ( task->data[1] )
        {
            --task->data[1];
            return;
        }
        task->data[1] = 0;
        SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT1_BG2 | BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_ALL);
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(0, 0x10));
        break;
    case 5:
        gSprites[task->data[4]].oam.priority = task->data[5];
        gSprites[task->data[4]].oam.objMode = ST_OAM_OBJ_NORMAL;
        SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
        SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 1);
        SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_EFFECT_NONE);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        DestroyAnimVisualTask(taskId);
        break;
    }
    ++task->data[15];
}
