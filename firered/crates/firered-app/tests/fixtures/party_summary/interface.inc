#define tBattler                data[0]
#define tSummaryBarSpriteId     data[1]
#define tBallIconSpriteId(n)    data[3 + n]
#define tIsBattleStart          data[10]
#define tTimer                  data[11]
#define tBlendWeight            data[15]

// sprite data for party summary bar
#define sEnterSpeed             data[0]
#define sExitSpeed              data[1]

// sprite data for party summary ball icon
#define sSummaryBarSpriteId     data[0]
#define sTimer                  data[1]
#define sIsOpponent             data[2]
#define sSpeed                  data[3]
#define sIsEmptyBall            data[7]


u8 CreatePartyStatusSummarySprites(u8 battlerId, struct HpAndStatus *partyInfo, bool8 isSwitchingMons, bool8 isBattleStart)
{
    bool8 isOpponent;
    s8 nValidMons;
    s16 x, y, x2, speed;
    s32 i, s;
    u8 summaryBarSpriteId;
    u8 ballIconSpritesIds[PARTY_SIZE];
    u8 taskId;

    if (!isSwitchingMons || GetBattlerPosition(battlerId) != B_POSITION_OPPONENT_RIGHT)
    {
        if (GetBattlerSide(battlerId) == B_SIDE_PLAYER)
        {
            isOpponent = FALSE;
            x = 136, y = 96;
            x2 = 100;
            speed = -5;
        }
        else
        {
            isOpponent = TRUE;

            if (!isSwitchingMons || !IsDoubleBattle())
                x = 104, y = 40;
            else
                x = 104, y = 16;

            x2 = -100;
            speed = 5;
        }
    }
    else
    {
        isOpponent = TRUE;
        x = 104, y = 40;
        x2 = -100;
        speed = 5;
    }

    for (i = 0, nValidMons = 0; i < PARTY_SIZE; i++)
    {
        if (partyInfo[i].hp != HP_EMPTY_SLOT)
            nValidMons++;
    }

    LoadCompressedSpriteSheetUsingHeap(&sPartySummaryBarSpriteSheets[isOpponent]);
    LoadSpriteSheet(&sPartySummaryBallSpriteSheets[isOpponent]);
    LoadSpritePalette(&sPartySummaryBarSpritePals[isOpponent]);
    LoadSpritePalette(&sPartySummaryBallSpritePals[isOpponent]);

    summaryBarSpriteId = CreateSprite(&sPartySummaryBarSpriteTemplates[isOpponent], x, y, 10);
    SetSubspriteTables(&gSprites[summaryBarSpriteId], sStatusSummaryBar_SubspriteTable_Enter);
    gSprites[summaryBarSpriteId].x2 = x2;
    gSprites[summaryBarSpriteId].sEnterSpeed = speed;

    if (isOpponent)
    {
        gSprites[summaryBarSpriteId].x -= 96;
        gSprites[summaryBarSpriteId].oam.matrixNum = ST_OAM_HFLIP;
    }
    else
        gSprites[summaryBarSpriteId].x += 96;

    for (i = 0; i < PARTY_SIZE; i++)
    {
        ballIconSpritesIds[i] = CreateSpriteAtEnd(&sPartySummaryBallSpriteTemplates[isOpponent], x, y - 4, 9);

        if (!isBattleStart)
            gSprites[ballIconSpritesIds[i]].callback = SpriteCB_PartySummaryBall_OnSwitchout;

        if (!isOpponent)
        {
            gSprites[ballIconSpritesIds[i]].x2 = 0;
            gSprites[ballIconSpritesIds[i]].y2 = 0;
        }

        gSprites[ballIconSpritesIds[i]].sSummaryBarSpriteId = summaryBarSpriteId;

        if (!isOpponent)
        {
            gSprites[ballIconSpritesIds[i]].x += 10 * i + 24;
            gSprites[ballIconSpritesIds[i]].sTimer = i * 7 + 10;
            gSprites[ballIconSpritesIds[i]].x2 = 120;
        }
        else
        {
            gSprites[ballIconSpritesIds[i]].x -= 10 * (5 - i) + 24;
            gSprites[ballIconSpritesIds[i]].sTimer = (6 - i) * 7 + 10;
            gSprites[ballIconSpritesIds[i]].x2 = -120;
        }

        gSprites[ballIconSpritesIds[i]].sIsOpponent = isOpponent;
    }

    if (GetBattlerSide(battlerId) == B_SIDE_PLAYER)
    {
        for (i = 0; i < PARTY_SIZE; i++)
        {
            if (gBattleTypeFlags & BATTLE_TYPE_MULTI)
            {
                if (partyInfo[i].hp == HP_EMPTY_SLOT) 
                {
                    gSprites[ballIconSpritesIds[i]].oam.tileNum += 1;
                    gSprites[ballIconSpritesIds[i]].sIsEmptyBall = TRUE;
                }
                else if (partyInfo[i].hp == 0)
                    gSprites[ballIconSpritesIds[i]].oam.tileNum += 3;
                else if (partyInfo[i].status != STATUS1_NONE)
                    gSprites[ballIconSpritesIds[i]].oam.tileNum += 2;
            }
            else
            {
                if (i >= nValidMons) 
                {
                    gSprites[ballIconSpritesIds[i]].oam.tileNum += 1;
                    gSprites[ballIconSpritesIds[i]].sIsEmptyBall = TRUE;
                }
                else if (partyInfo[i].hp == 0)
                    gSprites[ballIconSpritesIds[i]].oam.tileNum += 3;
                else if (partyInfo[i].status != STATUS1_NONE)
                    gSprites[ballIconSpritesIds[i]].oam.tileNum += 2;
            }
        }
    }
    else
    {
        s = 5;
        for (i = 0; i < PARTY_SIZE; i++)
        {
            if (gBattleTypeFlags & BATTLE_TYPE_MULTI)
            {
                if (partyInfo[i].hp == HP_EMPTY_SLOT)
                {
                    gSprites[ballIconSpritesIds[s]].oam.tileNum += 1;
                    gSprites[ballIconSpritesIds[s]].sIsEmptyBall = TRUE;
                }
                else if (partyInfo[i].hp == 0)
                    gSprites[ballIconSpritesIds[s]].oam.tileNum += 3;
                else if (partyInfo[i].status != STATUS1_NONE)
                    gSprites[ballIconSpritesIds[s]].oam.tileNum += 2;
                s--;
            }
            else
            {
                if (i >= nValidMons)
                {
                    gSprites[ballIconSpritesIds[s]].oam.tileNum += 1;
                    gSprites[ballIconSpritesIds[s]].sIsEmptyBall = TRUE;
                }
                else if (partyInfo[i].hp == 0)
                    gSprites[ballIconSpritesIds[s]].oam.tileNum += 3;
                else if (partyInfo[i].status != STATUS1_NONE)
                    gSprites[ballIconSpritesIds[s]].oam.tileNum += 2;
                s--;
            }
        }
    }

    taskId = CreateTask(TaskDummy, 5);
    gTasks[taskId].tBattler = battlerId;
    gTasks[taskId].tSummaryBarSpriteId = summaryBarSpriteId;

    for (i = 0; i < PARTY_SIZE; i++)
        gTasks[taskId].tBallIconSpriteId(i) = ballIconSpritesIds[i];

    gTasks[taskId].tIsBattleStart = isBattleStart;
    PlaySE12WithPanning(SE_BALL_TRAY_ENTER, 0);
    return taskId;
}

void Task_HidePartyStatusSummary(u8 taskId)
{
    u8 ballIconSpriteIds[PARTY_SIZE];
    bool8 isBattleStart;
    u8 summaryBarSpriteId;
    u8 battlerId;
    s32 i;

    isBattleStart = gTasks[taskId].tIsBattleStart;
    summaryBarSpriteId = gTasks[taskId].tSummaryBarSpriteId;
    battlerId = gTasks[taskId].tBattler;

    for (i = 0; i < PARTY_SIZE; i++)
        ballIconSpriteIds[i] = gTasks[taskId].tBallIconSpriteId(i);

    SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT2_ALL | BLDCNT_EFFECT_BLEND);
    SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(16, 0));

    gTasks[taskId].tBlendWeight = 16;

    for (i = 0; i < PARTY_SIZE; i++)
        gSprites[ballIconSpriteIds[i]].oam.objMode = ST_OAM_OBJ_BLEND;

    gSprites[summaryBarSpriteId].oam.objMode = ST_OAM_OBJ_BLEND;

    if (isBattleStart)
    {
        for (i = 0; i < PARTY_SIZE; i++)
        {
            if (GetBattlerSide(battlerId) != B_SIDE_PLAYER)
            {
                gSprites[ballIconSpriteIds[5 - i]].sTimer = 7 * i;
                gSprites[ballIconSpriteIds[5 - i]].sSpeed = 0;
                gSprites[ballIconSpriteIds[5 - i]].data[4] = 0;
                gSprites[ballIconSpriteIds[5 - i]].callback = SpriteCB_PartySummaryBall_Exit;
            }
            else
            {
                gSprites[ballIconSpriteIds[i]].sTimer = 7 * i;
                gSprites[ballIconSpriteIds[i]].sSpeed = 0;
                gSprites[ballIconSpriteIds[i]].data[4] = 0;
                gSprites[ballIconSpriteIds[i]].callback = SpriteCB_PartySummaryBall_Exit;
            }
        }
        gSprites[summaryBarSpriteId].sEnterSpeed /= 2;
        gSprites[summaryBarSpriteId].sExitSpeed = 0;
        gSprites[summaryBarSpriteId].callback = SpriteCB_PartySummaryBar_Exit;
        SetSubspriteTables(&gSprites[summaryBarSpriteId], sStatusSummaryBar_SubspriteTable_Exit);
        gTasks[taskId].func = Task_HidePartyStatusSummary_BattleStart_1;
    }
    else
        gTasks[taskId].func = Task_HidePartyStatusSummary_DuringBattle;

}

static void Task_HidePartyStatusSummary_BattleStart_1(u8 taskId)
{
    if ((gTasks[taskId].tTimer++ % 2) == 0)
    {
        if (--gTasks[taskId].tBlendWeight < 0)
            return;

        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(gTasks[taskId].tBlendWeight, 16 - gTasks[taskId].tBlendWeight));
    }
    if (gTasks[taskId].tBlendWeight == 0)
        gTasks[taskId].func = Task_HidePartyStatusSummary_BattleStart_2;
}

static void Task_HidePartyStatusSummary_BattleStart_2(u8 taskId)
{
    u8 ballIconSpriteIds[PARTY_SIZE];
    s32 i;

    u8 battlerId = gTasks[taskId].tBattler;
    if (--gTasks[taskId].tBlendWeight == -1)
    {
        u8 summaryBarSpriteId = gTasks[taskId].tSummaryBarSpriteId;

        for (i = 0; i < PARTY_SIZE; i++)
            ballIconSpriteIds[i] = gTasks[taskId].tBallIconSpriteId(i);

        DestroySpriteAndFreeResources(&gSprites[summaryBarSpriteId]);
        DestroySpriteAndFreeResources(&gSprites[ballIconSpriteIds[0]]);

        for (i = 1; i < PARTY_SIZE; i++)
            DestroySprite(&gSprites[ballIconSpriteIds[i]]);
    }
    else if (gTasks[taskId].tBlendWeight == -3)
    {
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        DestroyTask(taskId);
    }
}

static void Task_HidePartyStatusSummary_DuringBattle(u8 taskId)
{
    u8 ballIconSpriteIds[PARTY_SIZE];
    s32 i;
    u8 battlerId = gTasks[taskId].tBattler;

    if (--gTasks[taskId].tBlendWeight >= 0)
        SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(gTasks[taskId].tBlendWeight, 16 - gTasks[taskId].tBlendWeight));
    else if (gTasks[taskId].tBlendWeight == -1)
    {
        u8 summaryBarSpriteId = gTasks[taskId].tSummaryBarSpriteId;

        for (i = 0; i < PARTY_SIZE; i++)
            ballIconSpriteIds[i] = gTasks[taskId].tBallIconSpriteId(i);

        DestroySpriteAndFreeResources(&gSprites[summaryBarSpriteId]);
        DestroySpriteAndFreeResources(&gSprites[ballIconSpriteIds[0]]);

        for (i = 1; i < PARTY_SIZE; i++)
            DestroySprite(&gSprites[ballIconSpriteIds[i]]);
    }
    else if (gTasks[taskId].tBlendWeight == -3)
    {
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        DestroyTask(taskId);
    }
}

static void SpriteCB_PartySummaryBar(struct Sprite *sprite)
{
    if (sprite->x2 != 0)
        sprite->x2 += sprite->sEnterSpeed;
}

static void SpriteCB_PartySummaryBar_Exit(struct Sprite *sprite)
{
    sprite->sExitSpeed += 32;
    if (sprite->sEnterSpeed > 0)
        sprite->x2 += sprite->sExitSpeed >> 4;
    else
        sprite->x2 -= sprite->sExitSpeed >> 4;
    sprite->sExitSpeed &= 0xF;
}

static void SpriteCB_PartySummaryBall_OnBattleStart(struct Sprite *sprite)
{
    bool8 isOpponent;
    u16 speed;

    if (sprite->sTimer > 0)
    {
        sprite->sTimer--;
        return;
    }

    isOpponent = sprite->sIsOpponent;
    speed = sprite->sSpeed;
    speed += 56;
    sprite->sSpeed = speed & 0xFFF0;

    if (isOpponent != FALSE)
    {
        sprite->x2 += speed / 16;
        if (sprite->x2 > 0)
            sprite->x2 = 0;
    }
    else
    {
        sprite->x2 -= speed / 16;
        if (sprite->x2 < 0)
            sprite->x2 = 0;
    }

    if (sprite->x2 == 0)
    {
        s8 pan = isOpponent ? SOUND_PAN_ATTACKER : SOUND_PAN_TARGET;
        if (sprite->sIsEmptyBall != FALSE)
            PlaySE2WithPanning(SE_BALL_TRAY_EXIT, pan);
        else
            PlaySE1WithPanning(SE_BALL_TRAY_BALL, pan);

        sprite->callback = SpriteCallbackDummy;
    }
}

static void SpriteCB_PartySummaryBall_Exit(struct Sprite *sprite)
{
    bool8 isOpponent;
    u16 speed;

    if (sprite->sTimer > 0)
    {
        sprite->sTimer--;
        return;
    }
    isOpponent = sprite->sIsOpponent;
    speed = sprite->sSpeed;
    speed += 56;
    sprite->sSpeed = speed & 0xFFF0;
    if (isOpponent != FALSE)
        sprite->x2 += speed / 16;
    else
        sprite->x2 -= speed / 16;

    if (sprite->x2 + sprite->x > DISPLAY_WIDTH + 8 || sprite->x2 + sprite->x < -8)
    {
        sprite->invisible = TRUE;
        sprite->callback = SpriteCallbackDummy;
    }
}

static void SpriteCB_PartySummaryBall_OnSwitchout(struct Sprite *sprite)
{
    u8 summaryBarSpriteId = sprite->sSummaryBarSpriteId;

    sprite->x2 = gSprites[summaryBarSpriteId].x2;
    sprite->y2 = gSprites[summaryBarSpriteId].y2;
}
