u8 GetBattlerAtPosition(u8 position)
{
    u8 i;

    for (i = 0; i < gBattlersCount; ++i)
        if (gBattlerPositions[i] == position)
            break;
    return i;
}
