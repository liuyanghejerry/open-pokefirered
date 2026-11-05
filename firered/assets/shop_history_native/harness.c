#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint8_t bool8;
#define TRUE 1
#define ITEM_NONE 0
#define QL_EVENT_USED_POKEMART 36
#define QL_EVENT_BOUGHT_ITEM 37
#define QL_EVENT_SOLD_ITEM 38
#include "original-struct.h"
static struct QuestLogEvent_Shop sHistory[2];
static u16 price, encoded[2][16];
static unsigned emitted;
static u16 ItemId_GetPrice(u16 id) { (void)id; return price; }
static u16 *RecordEventHeader(u16 id, u16 *dest) { dest[0]=id;dest[1]=0;return dest+2; }
static void SetQuestLogEvent(u16 id, const u16 *data);
#include "original.c"
static void SetQuestLogEvent(u16 id, const u16 *data) {
    if (id==37) RecordEvent_BoughtItem(encoded[emitted],(const struct QuestLogEvent_Shop *)data);
    else RecordEvent_SoldItem(encoded[emitted],(const struct QuestLogEvent_Shop *)data);
    emitted++;
}
int main(void) {
    const u16 prices[]={0,1,2,199,200,9999,65535};
    for (unsigned seed=0;seed<64;seed++) {
        memset(sHistory,0,sizeof(sHistory));sHistory[0].mapSec=seed;sHistory[1].mapSec=seed;
        uint32_t rng=seed+17;
        for (unsigned step=0;step<=48;step++) {
            if (step) {
                rng=rng*1664525u+1013904223u;
                unsigned kind=seed%3==0?1:seed%3==1?2:1+((rng>>3)&1);
                price=prices[(rng>>17)%7];
                RecordItemTransaction(1+rng%349,1+((rng>>9)%99),kind);
            }
            printf("%u %u",seed,step);
            for (unsigned i=0;i<2;i++) {
                struct QuestLogEvent_Shop *h=&sHistory[i];
                printf(" %u %u %u %u %u %u",h->totalMoney,h->lastItemId,h->itemQuantity,h->mapSec,h->hasMultipleTransactions,h->logEventId);
            }
            emitted=0;RecordTransactionForQuestLog();printf(" %u",emitted);
            for (unsigned i=0;i<emitted;i++) {
                printf(" %u",encoded[i][0]);
                for (unsigned j=0;j<10;j++) printf(" %u",((u8 *)(encoded[i]+2))[j]);
            }
            putchar('\n');
        }
    }
    return 0;
}
