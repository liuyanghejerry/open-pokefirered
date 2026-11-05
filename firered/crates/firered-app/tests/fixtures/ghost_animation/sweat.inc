static void AnimSprayWaterDroplet(struct Sprite *sprite)
{
    s32 v1 = 0x1FF & Random();
    s32 v2 = 0x7F & Random();

    if (v1 % 2)
        sprite->data[0] = 736 + v1;
    else
        sprite->data[0] = 736 - v1;

    if (v2 % 2)
        sprite->data[1] = 896 + v2;
    else
        sprite->data[1] = 896 - v2;
    sprite->data[2] = gBattleAnimArgs[0];
    if (sprite->data[2])
        sprite->oam.matrixNum = ST_OAM_HFLIP;
    if (gBattleAnimArgs[1] == 0)
    {
        sprite->x = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_X);
        sprite->y = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_Y) + 32;
    }
    else
    {
        sprite->x = GetBattlerSpriteCoord(gBattleAnimTarget, BATTLER_COORD_X);
        sprite->y = GetBattlerSpriteCoord(gBattleAnimTarget, BATTLER_COORD_Y) + 32;
    }
    sprite->callback = AnimSprayWaterDroplet_Step;
}

static void AnimSprayWaterDroplet_Step(struct Sprite *sprite)
{
    if (sprite->data[2] == 0)
    {
        sprite->x2 += sprite->data[0] >> 8;
        sprite->y2 -= sprite->data[1] >> 8;
    }
    else
    {
        sprite->x2 -= sprite->data[0] >> 8;
        sprite->y2 -= sprite->data[1] >> 8;
    }
    sprite->data[0] = sprite->data[0];
    sprite->data[1] -= 32;
    if (sprite->data[0] < 0)
        sprite->data[0] = 0;
    if (++sprite->data[3] == 31)
        DestroyAnimSprite(sprite);
}
