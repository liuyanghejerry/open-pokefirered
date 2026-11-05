
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int8_t s8; typedef int16_t s16; typedef int32_t s32;
#define TRUE 1
#define FALSE 0
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define JOY_NEW(x) (keys & (x))
#define MENU_B_PRESSED -1
#define MENU_NOTHING_CHOSEN -2
#define SE_SELECT 5
#define POCKET_TM_CASE 4
#define IS_HM(x) ((x)>=339 && (x)<=346)
#define WIN_SELECTED_MSG 0
#define WIN_LIST 1
#define WIN_DESCRIPTION 2
#define WIN_MOVE_INFO_LABELS 3
#define WIN_MOVE_INFO 4
#define COLOR_DARK 0
#define tSelection data[1]
#define tListTaskId data[0]
enum {ACTION_USE,ACTION_GIVE,ACTION_EXIT};
static int keys, busy, party, sound, outcome;
static u16 gSpecialVar_ItemId;
static struct {u8 cursorPos,minCursorPos,maxCursorPos,APressMuted;} sMenu;
static struct {s16 data[16];} gTasks[1];
static struct {u8 contextMenuWindowId; const u8 *menuActionIndices; u8 numMenuActions; void (*nextScreenCallback)(void);} dynamic;
#define sTMCaseDynamicResources (&dynamic)
static void (*gItemUseCB)(void);
static void Action_Use(u8); static void Action_Give(u8); static void Action_Exit(u8);
static const struct {const char *text; union {void (*void_u8)(u8);} func;} sMenuActions[]={
    {"USE",{Action_Use}},{"GIVE",{Action_Give}},{"EXIT",{Action_Exit}}};
static const u8 sMenuActionIndices_Field[]={ACTION_USE,ACTION_GIVE,ACTION_EXIT};
static const u8 sMenuActionIndices_UnionRoom[]={ACTION_GIVE,ACTION_EXIT};
static void ItemUseCB_TMHM(void){} static void CB2_ShowPartyMenuForItemUse(void){} static void CB2_ChooseMonToGiveItem(void){}
static void PlaySE(int n){sound++;}
static int IsActiveOverworldLinkBusy(void){return busy;}
static int CalculatePlayerPartyCount(void){return party;}
static int BagGetItemIdByPocketPosition(int p,int i){return gSpecialVar_ItemId;}
static void Menu_RedrawCursor(int a,int b){}
static void RemoveContextMenu(u8 *id){}
static void ClearStdWindowAndFrameToTransparent(int w,int x){}
static void ClearWindowTilemap(int w){} static void PutWindowTilemap(int w){}
static void ScheduleBgCopyTilemapToVram(int bg){}
static void PrintListCursor(int task,int color){}
static void PrintError_ThereIsNoPokemon(u8 task){outcome=3;}
static void PrintError_ItemCantBeHeld(u8 task){outcome=4;}
static void Task_BeginFadeOutFromTMCase(u8 task){outcome=dynamic.nextScreenCallback==CB2_ShowPartyMenuForItemUse?1:2;}
static void ReturnToList(u8 task){outcome=5;}
#include "original-functions.c"
int main(void){
    int masks[]={0,1,2,3,4,8,64,128,192,65,129,66,130,195};
    int counts[]={0,1,6}; int first=1;
    puts("[");
    for(int restricted=0;restricted<2;restricted++)
    for(int cursor=0;cursor<(restricted?2:3);cursor++)
    for(int h=0;h<2;h++) for(int p=0;p<3;p++) for(int b=0;b<2;b++)
    for(int k=0;k<14;k++){
        keys=masks[k];busy=b;party=counts[p];sound=outcome=0;
        gSpecialVar_ItemId=h?341:291;
        sMenu.cursorPos=cursor;sMenu.minCursorPos=0;sMenu.maxCursorPos=restricted?1:2;sMenu.APressMuted=0;
        dynamic.menuActionIndices=restricted?sMenuActionIndices_UnionRoom:sMenuActionIndices_Field;
        dynamic.numMenuActions=restricted?2:3;dynamic.nextScreenCallback=0;gItemUseCB=0;
        Task_ContextMenu_HandleInput(0);
        printf("%s{\"restricted\":%d,\"cursor\":%d,\"item\":%d,\"party\":%d,\"busy\":%d,\"keys\":%d,\"after_cursor\":%d,\"outcome\":%d,\"sounds\":%d}",
          first?"":",\n",restricted,cursor,gSpecialVar_ItemId,party,b,keys,sMenu.cursorPos,outcome,sound);first=0;
    }
    puts("\n]");return 0;
}
