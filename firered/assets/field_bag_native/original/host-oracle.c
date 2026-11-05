
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef int32_t s32;typedef int bool8;
#define FALSE 0
#define TRUE 1
#define FONT_NORMAL 2
#define FONTATTR_LETTER_SPACING 2
#define FONTATTR_MAX_LETTER_HEIGHT 14
#define PLAYER_AVATAR_FLAG_ACRO_BIKE 2
#define PLAYER_AVATAR_FLAG_MACH_BIKE 4
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define DPAD_RIGHT 16
#define DPAD_LEFT 32
#define DPAD_ANY 240
#define JOY_NEW(n) (new_keys&(n))
#define JOY_REPT(n) (repeat_keys&(n))
#define SE_SELECT 5
#define POCKET_KEY_ITEMS 2
#include "original-item-menu.h"
#include "original-items.h"
static int link_active,in_union,biking,mail,new_keys,repeat_keys,sounds,outcome;
static u16 gSpecialVar_ItemId;
static struct{u16 registeredItem;}save;
#define gSaveBlock1Ptr (&save)
static struct{int location,pocket;}gBagMenuState;
static u8 sContextMenuItemsBuffer[4];static const u8*sContextMenuItemsPtr;static u8 sContextMenuNumItems;
static int sItemMenuContextActions[12];static char gStringVar1[256],gStringVar4[256];static char gText_Var1IsSelected[1];static struct{s16 data[16];void(*func)(u8);}gTasks[1];
static int MenuHelpers_IsLinkActive(void){return link_active;}static int InUnionRoom(void){return in_union;}
static int ItemIsMail(int n){return mail;}static int TestPlayerAvatarFlags(int n){return biking;}static int ItemId_GetBattleUsage(int n){return 0;}
static int ShowBagWindow(int a,int b){return 0;}static void HideBagWindow(int a){}static void ClearWindowTilemap(int a){}static int GetBagWindow(int a){return 0;}
static int GetMenuCursorDimensionByFont(int a,int b){return 8;}static int GetFontAttribute(int a,int b){return b==14?14:1;}
static void AddItemMenuActionTextPrinters(int a,...){}static void Menu_InitCursor(int a,...){}static void BagPrintTextOnWindow(int a,...){}
static void CopyItemName(int a,void*b){}static void StringExpandPlaceholders(void*a,void*b){}
static void PlaySE(int n){sounds++;}static void UpdateQuantityToTossOrDeposit(int a,int b){}
static void Task_ConfirmTossItems(u8 id){outcome=1;}static void BagDestroyPocketScrollArrowPair(void){}static void PutWindowTilemap(int a){}
static void ScheduleBgCopyTilemapToVram(int a){}static void bag_menu_print_cursor_(int a,int b){}static void Task_RedrawArrowsAndReturnToBagMenuSelect(u8 id){outcome=2;}
#include "original-functions.c"
int main(void){int ids[]={ITEM_POTION,ITEM_ORANGE_MAIL,ITEM_TM_CASE,ITEM_BERRY_POUCH,ITEM_BICYCLE,ITEM_SS_TICKET};int first=1;puts("{\"context\":[");
for(int p=0;p<3;p++)for(int id=0;id<6;id++)for(int reg=0;reg<3;reg++)for(biking=0;biking<2;biking++)for(link_active=0;link_active<2;link_active++)for(in_union=0;in_union<2;in_union++){
 gSpecialVar_ItemId=ids[id];mail=id==1;gBagMenuState.location=ITEMMENULOCATION_FIELD;gBagMenuState.pocket=p;save.registeredItem=reg==0?0:reg==1?ids[id]:500;OpenContextMenu(0);
 printf("%s[%d,%d,%d,%d,%d,%d,%d,[",first?"":",\n",p,ids[id],reg,biking,link_active,in_union,mail);first=0;for(int i=0;i<sContextMenuNumItems;i++)printf("%s%d",i?",":"",sContextMenuItemsPtr[i]);printf("]]");}
puts("],\"quantity\":[");first=1;int caps[]={2,3,10,999};for(int c=0;c<4;c++)for(int q=0;q<3;q++)for(int dpad=0;dpad<16;dpad++)for(new_keys=0;new_keys<4;new_keys++){
 int qty=q==0?1:q==1?2:caps[c];repeat_keys=dpad<<4;sounds=outcome=0;gTasks[0].data[2]=caps[c];gTasks[0].data[8]=qty;Task_SelectQuantityToToss(0);
 printf("%s[%d,%d,%d,%d,%d,%d,%d]",first?"":",\n",qty,caps[c],new_keys,repeat_keys,gTasks[0].data[8],outcome,sounds);first=0;}
puts("]}");}
