void AnimTask_RotateMonToSideAndRestore(u8 taskId)
{
    u8 spriteId = GetAnimBattlerSpriteId(gBattleAnimArgs[2]);
    PrepareBattlerSpriteForRotScale(spriteId, 0);
    gTasks[taskId].data[1] = 0;
    gTasks[taskId].data[2] = gBattleAnimArgs[0];
    if (gBattleAnimArgs[2] == ANIM_ATTACKER)
    {
        if (GetBattlerSide(gBattleAnimAttacker) != B_SIDE_PLAYER)
            gBattleAnimArgs[1] = -gBattleAnimArgs[1];
    }
    else
    {
        if (GetBattlerSide(gBattleAnimTarget) != B_SIDE_PLAYER)
            gBattleAnimArgs[1] = -gBattleAnimArgs[1];
    }
    if (gBattleAnimArgs[3] != 1)
        gTasks[taskId].data[3] = 0;
    else
        gTasks[taskId].data[3] = gBattleAnimArgs[0] * gBattleAnimArgs[1];
    gTasks[taskId].data[4] = gBattleAnimArgs[1];
    gTasks[taskId].data[5] = spriteId;
    gTasks[taskId].data[6] = gBattleAnimArgs[3];
    gTasks[taskId].data[7] = 1;
    if (gTasks[taskId].data[7] )
    {
        s16 tmp = gTasks[taskId].data[3];
        gTasks[taskId].data[3] = -tmp;
        tmp = gTasks[taskId].data[4];
        gTasks[taskId].data[4] = -tmp;
    }
    gTasks[taskId].func = AnimTask_RotateMonSpriteToSide_Step;
}

static void AnimTask_RotateMonSpriteToSide_Step(u8 taskId)
{
    gTasks[taskId].data[3] += gTasks[taskId].data[4];
    SetSpriteRotScale(gTasks[taskId].data[5], 0x100, 0x100, gTasks[taskId].data[3]);
    if (gTasks[taskId].data[7])
        SetBattlerSpriteYOffsetFromRotation(gTasks[taskId].data[5]);
    if (++gTasks[taskId].data[1] >= gTasks[taskId].data[2])
    {
        switch (gTasks[taskId].data[6])
        {
        case 1:
            ResetSpriteRotScale(gTasks[taskId].data[5]);
            // fallthrough
        case 0:
        default:
            DestroyAnimVisualTask(taskId);
            break;
        case 2:
            gTasks[taskId].data[1] = 0;
            gTasks[taskId].data[4] *= -1;
            gTasks[taskId].data[6] = 1;
            break;
        }
    }
}
