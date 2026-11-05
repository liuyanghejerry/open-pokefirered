void RecordItemTransaction(u16 itemId, u16 quantity, u8 logEventId)
{
    struct QuestLogEvent_Shop *history;

    // There should only be a single entry for buying/selling respectively,
    // so if one has already been created then get it first.
    if (sHistory[0].logEventId == logEventId)
    {
        history = &sHistory[0];
    }
    else if (sHistory[1].logEventId == logEventId)
    {
        history = &sHistory[1];
    }
    else
    {
        // First transaction of this type, save it in an empty slot
        if (sHistory[0].logEventId == 0)
            history = &sHistory[0];
        else
            history = &sHistory[1];
        history->logEventId = logEventId;
    }

    // Set flag if this isn't the first time we've bought/sold in this session
    if (history->lastItemId != ITEM_NONE)
        history->hasMultipleTransactions = TRUE;

    history->lastItemId = itemId;

    // Add to number of items bought/sold
    if (history->itemQuantity < 999)
    {
        history->itemQuantity += quantity;
        if (history->itemQuantity > 999)
            history->itemQuantity = 999;
    }

    // Add to amount of money spent buying or earned selling
    if (history->totalMoney < 999999)
    {
        // logEventId will either be 1 (bought) or 2 (sold)
        // so for buying it will add the full price and selling will add half price
        history->totalMoney += (ItemId_GetPrice(itemId) >> (logEventId - 1)) * quantity;
        if (history->totalMoney > 999999)
            history->totalMoney = 999999;
    }
}

static void RecordTransactionForQuestLog(void)
{
    u16 eventId = sHistory[0].logEventId;
    if (eventId != 0)
        SetQuestLogEvent(eventId + QL_EVENT_USED_POKEMART, (const u16 *)&sHistory[0]);

    eventId = sHistory[1].logEventId;
    if (eventId != 0)
        SetQuestLogEvent(eventId + QL_EVENT_USED_POKEMART, (const u16 *)&sHistory[1]);
}

static u16 *RecordEvent_BoughtItem(u16 *dest, const struct QuestLogEvent_Shop * data)
{
    dest = RecordEventHeader(QL_EVENT_BOUGHT_ITEM, dest);
    if (dest == NULL)
        return NULL;
    dest[0] = data->lastItemId;
    dest[1] = data->itemQuantity;
    dest[2] = data->totalMoney >> 16;
    dest[3] = data->totalMoney;
    *((u8 *)dest + 8) = data->mapSec;
    *((u8 *)dest + 9) = TRUE; // data->hasMultipleTransactions ignored for some reason. It's assumed true if quantity >= 2
    return dest + 5;
}

static u16 *RecordEvent_SoldItem(u16 *dest, const struct QuestLogEvent_Shop * data)
{
    dest = RecordEventHeader(QL_EVENT_SOLD_ITEM, dest);
    if (dest == NULL)
        return NULL;
    dest[0] = data->lastItemId;
    dest[1] = data->itemQuantity;
    dest[2] = data->totalMoney >> 16;
    dest[3] = data->totalMoney;
    *((u8 *)dest + 8) = data->mapSec;
    *((u8 *)dest + 9) = data->hasMultipleTransactions;
    return dest + 5;
}
