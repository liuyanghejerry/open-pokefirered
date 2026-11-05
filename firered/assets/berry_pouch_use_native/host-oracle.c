
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int32_t s32;
typedef void (*TaskFunc)(u8); typedef void (*MainCallback)(void);
#define FALSE 0
#define FONT_NORMAL 2
#define FONT_MALE 4
#define BERRYPOUCH_FROMBATTLE 1
#define BERRYPOUCH_FROMBERRYCRUSH 5
#define POCKET_BERRY_POUCH 5
#define A_BUTTON 1
#define SE_SELECT 5
#define JOY_NEW(k) (keys & (k))
#include "original-items.h"
#include "original-item-types.h"
static void Task_BerryPouch_DestroyDialogueWindowAndRefreshListMenu(u8 id);
static void Task_WaitButtonBeforeDialogueWindowDestruction(u8 id);
static void Task_Give_PrintThereIsNoPokemon(u8 id);
void FieldUseFunc_OakStopsYou(u8 id);
void FieldUseFunc_Medicine(u8 id);
void FieldUseFunc_Ether(u8 id);
void ItemUseCB_Medicine(void) {} void ItemUseCB_TryRestorePP(void) {}
void CB2_ShowPartyMenuForItemUse(void) {} void CB2_ReturnToField(void) {}
static MainCallback sExitCallbackByItemType[]={CB2_ShowPartyMenuForItemUse,CB2_ReturnToField,NULL,NULL};
static MainCallback gItemUseCB;
static struct {int type;u16 listMenuSelectedRow,listMenuScrollOffset;} sStaticCnt;
static struct {u8 listMenuNumItems,listMenuMaxShowed;} resources,*sResources=&resources;
static struct {int data[16];} gTasks[1];
static int sContextMenuNumOptions=4,party_count,keys,result,font,wait_a,callback,refreshed,sounds;
static u16 gSpecialVar_ItemId;
static char gText_ThereIsNoPokemon[1],gText_OakForbidsUseOfItemHere[1],gStringVar4[1];
struct Item {u16 id;int type;TaskFunc field;const char *name;const char *function;};
#include "original-berry-items.inc"
static const struct Item *selected;
static void DestroyVariableWindow(int n) {} static void PutWindowTilemap(int n) {}
static void ScheduleBgCopyTilemapToVram(int n) {}
static TaskFunc ItemId_GetBattleFunc(u16 item) {return NULL;}
static TaskFunc ItemId_GetFieldFunc(u16 item) {return selected->field;}
static int ItemId_GetType(u16 item) {return selected->type;}
static int CalculatePlayerPartyCount(void) {return party_count;}
static int GetPocketByItemId(u16 item) {return POCKET_BERRY_POUCH;}
static void BerryPouch_SetExitCallback(MainCallback cb) {callback=cb==CB2_ShowPartyMenuForItemUse?1:2;}
static void BerryPouch_StartFadeToExitCallback(u8 id) {result=1;}
static void ItemMenu_SetExitCallback(MainCallback cb) {}
static void Bag_BeginCloseWin0Animation(void) {}
static void ItemMenu_StartFadeToExitCallback(u8 id) {}
static void StringExpandPlaceholders(char *out,const char *in) {}
static void PrintNotTheTimeToUseThat(u8 id,int field) {}
static void DisplayItemMessageInBerryPouch(u8 id,u8 f,const char *str,TaskFunc next) {
 result=str==gText_ThereIsNoPokemon?2:3;font=f;wait_a=next==Task_WaitButtonBeforeDialogueWindowDestruction;
}
static void PlaySE(int id) {sounds++;}
static void Task_BerryPouch_DestroyDialogueWindowAndRefreshListMenu(u8 id) {refreshed++;}
#include "original-functions.c"
int main(void) {
 int first=1;puts("{\"routes\":[");
 for(unsigned i=0;i<sizeof(items)/sizeof(items[0]);i++) for(party_count=0;party_count<=6;party_count++) {
  selected=&items[i];gSpecialVar_ItemId=selected->id;result=font=wait_a=callback=0;gItemUseCB=NULL;
  Task_BerryPouch_Use(0);
  printf("%s{\"item\":\"%s\",\"type\":%d,\"function\":\"%s\",\"party_count\":%d,\"result\":%d,\"callback\":%d,\"font\":%d,\"wait_a\":%d,\"effect_callback\":%d}",
   first?"":",",selected->name,selected->type,selected->function,party_count,result,callback,font,wait_a,
   gItemUseCB==ItemUseCB_Medicine?1:gItemUseCB==ItemUseCB_TryRestorePP?2:0);first=0;
 }
 puts("],\"no_pokemon_input\":[");first=1;
 for(keys=0;keys<16;keys++) {refreshed=sounds=0;Task_WaitButtonBeforeDialogueWindowDestruction(0);
  printf("%s{\"keys\":%d,\"refresh\":%d,\"sounds\":%d}",first?"":",",keys,refreshed,sounds);first=0;}
 puts("],\"return_positions\":[");first=1;
 for(int count=1;count<=43;count++) for(int removed=0;removed<=1;removed++) {
  int old_max=count+1<7?count+1:7;resources.listMenuNumItems=count-removed;
  resources.listMenuMaxShowed=count-removed+1<7?count-removed+1:7;
  for(int scroll=0;scroll<=count+1-old_max;scroll++) for(int row=0;row<old_max;row++) {
   if(scroll+row>=count)continue;
   sStaticCnt.listMenuSelectedRow=row;sStaticCnt.listMenuScrollOffset=scroll;
   SanitizeListMenuSelectionParams();UpdateListMenuScrollOffset();
   printf("%s{\"count\":%d,\"removed\":%d,\"row\":%d,\"scroll\":%d,\"after_row\":%d,\"after_scroll\":%d}",
    first?"":",",count,removed,row,scroll,sStaticCnt.listMenuSelectedRow,sStaticCnt.listMenuScrollOffset);first=0;
  }
 }
 puts("]}");
}
