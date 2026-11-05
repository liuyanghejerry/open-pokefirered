
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;typedef u16 bool16;
#define TRUE 1
#define FALSE 0
#define REVISION 0
#define NUM_TASKS 16
#define HEAD_SENTINEL 254
#define TAIL_SENTINEL 255
#define A_BUTTON 1
#define B_BUTTON 2
#define SELECT_BUTTON 4
#define START_BUTTON 8
#define DPAD_RIGHT 16
#define DPAD_LEFT 32
#define DPAD_UP 64
#define DPAD_DOWN 128
#define L_BUTTON 512
#define R_BUTTON 256
#define JOY_NEW(n) (gMain.newKeys&(n))
#define SE_SELECT 5
#define SE_M_LOCK_ON 203
#define SE_M_SWAGGER2 187
#define FCWINDOWID_ICONDESC 3
#define FCWINDOWID_MSGBOX 2
#define FCWINDOWID_LIST 0
#define PIXEL_FILL(n) ((n)*17)
#define ST_OAM_OBJ_NORMAL 0
#define ST_OAM_OBJ_BLEND 1
#define FCPICKSTATE_COLORED 2
#define NUM_FAMECHECKER_PERSONS 16
#define FONT_NORMAL 2
#define TEXT_COLOR_DARK_GRAY 2
#define TEXT_COLOR_WHITE 1
#define TEXT_COLOR_LIGHT_GRAY 3
#define LIST_NO_MULTIPLE_SCROLL 0
#define LIST_MULTIPLE_SCROLL_DPAD 1
#define LIST_MULTIPLE_SCROLL_L_R 2
#define LIST_CANCEL -2
#define LIST_NOTHING_CHOSEN -1
#define LIST_HEADER -3
#define COPYWIN_GFX 2
struct Task;typedef void(*TaskFunc)(u8);
struct Task {TaskFunc func;u8 isActive,prev,next,priority;_Alignas(8) s16 data[128];};
static struct Task gTasks[16];
struct ListMenu;
struct ListMenuItem {const u8 *label;s32 index;};
struct ListMenuTemplate {struct ListMenuItem *items;void(*moveCursorFunc)(s32,bool8,struct ListMenu*);u16 totalItems,maxShowed;u8 scrollMultiple,windowId;};
struct ListMenu {struct ListMenuTemplate template;u16 cursorPos,itemsAbove;};
struct Sprite {s16 data[8],x,y,x2,y2;void(*callback)(struct Sprite*);bool8 inUse,invisible;u8 type,person,age,angle;struct {u8 objMode;}oam;};
static struct Sprite gSprites[64];
static struct {u16 newKeys,newAndRepeatedKeys;}gMain;
static struct {u8 active;}gPaletteFade;
static struct {u16 pickState,flavorTextFlags;}bank[16];
static struct {typeof(bank) fameChecker;}save,*gSaveBlock1Ptr=&save;
static void CB2_BagMenuFromStartMenu(void){}static void FieldCallback(void){}
static struct {u8 unlockedPersons[17],spriteIds[6],numUnlockedPersons,listMenuTaskId,scrollIndicatorPairTaskId;
 u16 listMenuCurIdx,listMenuTopIdx2,listMenuDrawnSelIdx,listMenuTopIdx;
 bool8 inPickMode,pickModeOverCancel,personHasUnlockedPanels,viewingFlavorText;void(*savedCallback)(void);
}fame,*sFameCheckerData=&fame;
static struct ListMenuItem items[17];
#define sListMenuItems items
static u8 GetTextSpeedSetting(void){return 1;}
static u8 gIconDescriptionBoxIsOpen,sLastMenuIdx,h_main_id,h_help,h_busy,h_sounds[32],h_nsounds;
static int h_maps[3];
static u8 h_arrows[2]={255,255};static u32 bgx;
static u8 h_text[128][2],gStringVar4[2];
static const u8 *sFameCheckerNameAndQuotesPointers[32],*sFameCheckerFlavorTextPointers[96];
static const u8 gFameCheckerText_ClearTextbox[2]={0,0},gFameCheckerText_FameCheckerWillBeClosed[2]={1,0};
static u8 sFameCheckerArrayNpcGraphicsIds[96];
static const u8 sTextColor_Green[3]={0},sTextColor_DkGrey[3]={0};
static void RunTextPrinters(void){}static bool8 IsTextPrinterActive(u8 id){return h_busy;}
static void PlaySE(u16 id){h_sounds[h_nsounds++]=id;}
static void FillWindowPixelRect(int a,int b,int c,int d,int e,int f){}
static void CopyWindowToVram(int a,int b){}
static void FC_PutWindowTilemapAndCopyWindowToVramMode3(u8 id){}
static void PrintUIHelp(u8 value){h_help=value;}
static void PlaceListMenuCursor(bool8 active){}
static void MessageBoxPrintEmptyText(void){}
static void WipeMsgBoxAndTransfer(void){}
static void PrintCancelDescription(void){}
static void AddTextPrinterParameterized2(int a,int b,const u8*c,int d,void*e,int f,int g,int h){}
static void AddTextPrinterParameterized4(int a,int b,int c,int d,int e,int f,const u8*g,int h,const u8*i){}
static void StringExpandPlaceholders(u8 *dest,const u8*src){memcpy(dest,src,2);}
static void UpdateInfoBoxTilemap(u8 bg,s16 state){h_maps[bg]=state;}
static void ChangeBgX(u8 bg,u32 value,u8 op){if(op==0)bgx=value;else if(op==1)bgx+=value;else bgx-=value;}
static u32 GetBgX(u8 bg){return bgx;}
static void ListMenuErasePrintedCursor(struct ListMenu*l,u16 old){}
static void ListMenuDrawCursor(struct ListMenu*l){}
static void ListMenuScroll(struct ListMenu*l,u8 count,bool8 down){}
static void Task_StartToCloseFameChecker(u8 id){}
static void SpriteDummy(struct Sprite*s){}
static u8 alloc(bool8 end,u8 type,s16 x,s16 y){
 for(int n=0;n<64;n++){int i=end?63-n:n;if(!gSprites[i].inUse){struct Sprite*s=&gSprites[i];memset(s,0,sizeof(*s));s->inUse=1;s->type=type;s->x=x;s->y=y;s->callback=SpriteDummy;return i;}}
 abort();
}
static void DestroySprite(struct Sprite*s){s->inUse=0;}
static u8 PlaceQuestionMarkTile(u8 x,u8 y){return alloc(0,0,x,y);}
static u8 CreateFameCheckerObject(u8 gfx,u8 local,s16 x,s16 y){u8 id=alloc(1,1,x,y);gSprites[id].data[0]=local;return id;}
static void DestroyAllFlavorTextIcons(void){for(int i=0;i<6;i++)DestroySprite(&gSprites[fame.spriteIds[i]]);}
static bool8 SetMessageSelectorIconObjMode(u8 id,u8 mode){if(gSprites[id].data[1]!=255){gSprites[id].oam.objMode=mode;return TRUE;}return FALSE;}
static void DestroyPersonPicSprite(u8 taskId,u16 who){DestroySprite(&gSprites[gTasks[taskId].data[2]]);}
static void SpriteCB_DestroyFlavorTextIconSelectorCursor(struct Sprite*s){DestroySprite(s);}
static void SpriteCB_DestroySpinningPokeball(struct Sprite*s){DestroySprite(s);}
static u8 CreateFlavorTextIconSelectorCursorSprite(s16 where){return alloc(0,2,114+47*(where%3),34+27*(where>=3));}
static u8 CreatePersonPicSprite(u8 person);
static u8 CreateSpinningPokeballSprite(void);
static void UpdateIconDescriptionBox(u8 slot);
static void UpdateIconDescriptionBoxOff(void);
static void FC_CreateScrollIndicatorArrowPair(void);
static void FreeListMenuSelectorArrowPairResources(void);

void TaskDummy(u8 taskId);
void ResetTasks(void);
static u8 FindFirstActiveTask();
static void InsertTask(u8 newTaskId);
u8 CreateTask(TaskFunc func, u8 priority);
void DestroyTask(u8 taskId);
void RunTasks(void);
u8 FindTaskIdByFunc(TaskFunc func);
static u8 ListMenuUpdateSelectedRowIndexAndScrollOffset(struct ListMenu *list, bool8 movingDown);
static void ListMenuCallSelectionChangedCallback(struct ListMenu *list, u8 onInit);
static bool8 ListMenuChangeSelection(struct ListMenu *list, bool8 updateCursorAndCallCallback, u8 count, bool8 movingDown);
s32 ListMenu_ProcessInput(u8 listTaskId);
void ListMenuGetScrollAndRow(u8 listTaskId, u16 *cursorPos, u16 *itemsAbove);
static void Task_TopMenuHandleInput(u8 taskId);
static bool8 TryExitPickMode(u8 taskId);
static void Task_EnterPickMode(u8 taskId);
static void Task_ExitPickMode(u8 taskId);
static void Task_FlavorTextDisplayHandleInput(u8 taskId);
static void FC_MoveSelectorCursor(u8 taskId, s8 dx, s8 dy);
static void GetPickModeText(void);
static void PrintSelectedNameInBrightGreen(u8 taskId);
static bool8 CreateAllFlavorTextIcons(u8 who);
static bool8 HasUnlockedAllFlavorTextsForCurrentPerson(void);
static void SpriteCB_FCSpinningPokeball(struct Sprite *sprite);
static void FC_MoveCursorFunc(s32 itemIndex, bool8 onInit, struct ListMenu *list);
static void Task_SwitchToPickMode(u8 taskId);
static void FC_DoMoveCursor(s32 itemIndex, bool8 onInit);
static u16 FameCheckerGetCursorY(void);
static void HandleFlavorTextModeSwitch(bool8 state);
static void Task_FCOpenOrCloseInfoBox(u8 taskId);
void TaskDummy(u8 taskId)
{
}

void ResetTasks(void)
{
    u8 i;

    for (i = 0; i < NUM_TASKS; i++)
    {
        gTasks[i].isActive = FALSE;
        gTasks[i].func = TaskDummy;
        gTasks[i].prev = i;
        gTasks[i].next = i + 1;
        gTasks[i].priority = -1;
        memset(gTasks[i].data, 0, sizeof(gTasks[i].data));
    }

    gTasks[0].prev = HEAD_SENTINEL;
    gTasks[NUM_TASKS - 1].next = TAIL_SENTINEL;
}

static u8 FindFirstActiveTask()
{
    u8 taskId;

    for (taskId = 0; taskId < NUM_TASKS; taskId++)
        if (gTasks[taskId].isActive == TRUE && gTasks[taskId].prev == HEAD_SENTINEL)
            break;

    return taskId;
}

static void InsertTask(u8 newTaskId)
{
    u8 taskId = FindFirstActiveTask();

    if (taskId == NUM_TASKS)
    {
        // The new task is the only task.
        gTasks[newTaskId].prev = HEAD_SENTINEL;
        gTasks[newTaskId].next = TAIL_SENTINEL;
        return;
    }

    while (1)
    {
        if (gTasks[newTaskId].priority < gTasks[taskId].priority)
        {
            // We've found a task with a higher priority value,
            // so we insert the new task before it.
            gTasks[newTaskId].prev = gTasks[taskId].prev;
            gTasks[newTaskId].next = taskId;
            if (gTasks[taskId].prev != HEAD_SENTINEL)
                gTasks[gTasks[taskId].prev].next = newTaskId;
            gTasks[taskId].prev = newTaskId;
            return;
        }
        if (gTasks[taskId].next == TAIL_SENTINEL)
        {
            // We've reached the end.
            gTasks[newTaskId].prev = taskId;
            gTasks[newTaskId].next = gTasks[taskId].next;
            gTasks[taskId].next = newTaskId;
            return;
        }
        taskId = gTasks[taskId].next;
    }
}

u8 CreateTask(TaskFunc func, u8 priority)
{
    u8 i;

    for (i = 0; i < NUM_TASKS; i++)
    {
        if (!gTasks[i].isActive)
        {
            gTasks[i].func = func;
            gTasks[i].priority = priority;
            InsertTask(i);
            memset(gTasks[i].data, 0, sizeof(gTasks[i].data));
            gTasks[i].isActive = TRUE;
            return i;
        }
    }

    return 0;
}

void DestroyTask(u8 taskId)
{
#if REVISION >= 0xA
    // Bounds check on the task ID.
    if (taskId >= NUM_TASKS) return;
#endif
    if (gTasks[taskId].isActive)
    {
        gTasks[taskId].isActive = FALSE;

        if (gTasks[taskId].prev == HEAD_SENTINEL)
        {
            if (gTasks[taskId].next != TAIL_SENTINEL)
                gTasks[gTasks[taskId].next].prev = HEAD_SENTINEL;
        }
        else
        {
            if (gTasks[taskId].next == TAIL_SENTINEL)
            {
                gTasks[gTasks[taskId].prev].next = TAIL_SENTINEL;
            }
            else
            {
                gTasks[gTasks[taskId].prev].next = gTasks[taskId].next;
                gTasks[gTasks[taskId].next].prev = gTasks[taskId].prev;
            }
        }
    }
}

void RunTasks(void)
{
    u8 taskId = FindFirstActiveTask();

    if (taskId != NUM_TASKS)
    {
        do
        {
            gTasks[taskId].func(taskId);
            taskId = gTasks[taskId].next;
        } while (taskId != TAIL_SENTINEL);
    }
}

u8 FindTaskIdByFunc(TaskFunc func)
{
    s32 i;

    for (i = 0; i < NUM_TASKS; i++)
        if (gTasks[i].isActive == TRUE && gTasks[i].func == func)
            return (u8)i;

    return -1;
}

static u8 ListMenuUpdateSelectedRowIndexAndScrollOffset(struct ListMenu *list, bool8 movingDown)
{
    u16 itemsAbove = list->itemsAbove;
    u16 cursorPos = list->cursorPos;
    u16 newRow;
    u32 newScroll;

    if (!movingDown)
    {
        if (list->template.maxShowed == 1)
            newRow = 0;
        else
            newRow = list->template.maxShowed - ((list->template.maxShowed / 2) + (list->template.maxShowed % 2)) - 1;

        if (cursorPos == 0)
        {
            while (itemsAbove != 0)
            {
                itemsAbove--;
                if (list->template.items[cursorPos + itemsAbove].index != LIST_HEADER)
                {
                    list->itemsAbove = itemsAbove;
                    return 1;
                }
            }
            return 0;
        }
        else
        {
            while (itemsAbove > newRow)
            {
                itemsAbove--;
                if (list->template.items[cursorPos + itemsAbove].index != LIST_HEADER)
                {
                    list->itemsAbove = itemsAbove;
                    return 1;
                }
            }
            newScroll = cursorPos - 1;
        }
    }
    else
    {
        if (list->template.maxShowed == 1)
            newRow = 0;
        else
            newRow = ((list->template.maxShowed / 2) + (list->template.maxShowed % 2));

        if (cursorPos == list->template.totalItems - list->template.maxShowed)
        {
            while (itemsAbove < list->template.maxShowed - 1)
            {
                itemsAbove++;
                if (list->template.items[cursorPos + itemsAbove].index != LIST_HEADER)
                {
                    list->itemsAbove = itemsAbove;
                    return 1;
                }
            }
            return 0;
        }
        else
        {
            while (itemsAbove < newRow)
            {
                itemsAbove++;
                if (list->template.items[cursorPos + itemsAbove].index != LIST_HEADER)
                {
                    list->itemsAbove = itemsAbove;
                    return 1;
                }
            }
            newScroll = cursorPos + 1;
        }
    }
    list->itemsAbove = newRow;
    list->cursorPos = newScroll;
    return 2;
}

static void ListMenuCallSelectionChangedCallback(struct ListMenu *list, u8 onInit)
{
    if (list->template.moveCursorFunc != NULL)
        list->template.moveCursorFunc(list->template.items[list->cursorPos + list->itemsAbove].index, onInit, list);
}

static bool8 ListMenuChangeSelection(struct ListMenu *list, bool8 updateCursorAndCallCallback, u8 count, bool8 movingDown)
{
    u16 oldSelectedRow;
    u8 selectionChange, i, cursorCount;

    oldSelectedRow = list->itemsAbove;
    cursorCount = 0;
    selectionChange = 0;
    for (i = 0; i < count; i++)
    {
        do
        {
            u8 ret = ListMenuUpdateSelectedRowIndexAndScrollOffset(list, movingDown);
            
            selectionChange |= ret;
            if (ret != 2)
                break;
            cursorCount++;
        }
        while (list->template.items[list->cursorPos + list->itemsAbove].index == LIST_HEADER);
    }

    if (updateCursorAndCallCallback)
    {
        switch (selectionChange)
        {
        case 0:
        default:
            return TRUE;
        case 1:
            ListMenuErasePrintedCursor(list, oldSelectedRow);
            ListMenuDrawCursor(list);
            ListMenuCallSelectionChangedCallback(list, FALSE);
            CopyWindowToVram(list->template.windowId, COPYWIN_GFX);
            break;
        case 2:
        case 3:
            ListMenuErasePrintedCursor(list, oldSelectedRow);
            ListMenuScroll(list, cursorCount, movingDown);
            ListMenuDrawCursor(list);
            ListMenuCallSelectionChangedCallback(list, FALSE);
            CopyWindowToVram(list->template.windowId, COPYWIN_GFX);
            break;
        }
    }
    return FALSE;
}

s32 ListMenu_ProcessInput(u8 listTaskId)
{
    struct ListMenu *list = (struct ListMenu *)gTasks[listTaskId].data;

    if (JOY_NEW(A_BUTTON))
    {
        return list->template.items[list->cursorPos + list->itemsAbove].index;
    }
    else if (JOY_NEW(B_BUTTON))
    {
        return LIST_CANCEL;
    }
    else if (gMain.newAndRepeatedKeys & DPAD_UP)
    {
        ListMenuChangeSelection(list, TRUE, 1, FALSE);
        return LIST_NOTHING_CHOSEN;
    }
    else if (gMain.newAndRepeatedKeys & DPAD_DOWN)
    {
        ListMenuChangeSelection(list, TRUE, 1, TRUE);
        return LIST_NOTHING_CHOSEN;
    }
    else // try to move by one window scroll
    {
        bool16 rightButton, leftButton;
        switch (list->template.scrollMultiple)
        {
        case LIST_NO_MULTIPLE_SCROLL:
        default:
            leftButton = FALSE;
            rightButton = FALSE;
            break;
        case LIST_MULTIPLE_SCROLL_DPAD:
            leftButton = gMain.newAndRepeatedKeys & DPAD_LEFT;
            rightButton = gMain.newAndRepeatedKeys & DPAD_RIGHT;
            break;
        case LIST_MULTIPLE_SCROLL_L_R:
            leftButton = gMain.newAndRepeatedKeys & L_BUTTON;
            rightButton = gMain.newAndRepeatedKeys & R_BUTTON;
            break;
        }
        if (leftButton)
        {
            ListMenuChangeSelection(list, TRUE, list->template.maxShowed, FALSE);
            return LIST_NOTHING_CHOSEN;
        }
        else if (rightButton)
        {
            ListMenuChangeSelection(list, TRUE, list->template.maxShowed, TRUE);
            return LIST_NOTHING_CHOSEN;
        }
        else
        {
            return LIST_NOTHING_CHOSEN;
        }
    }
}

void ListMenuGetScrollAndRow(u8 listTaskId, u16 *cursorPos, u16 *itemsAbove)
{
    struct ListMenu *list = (struct ListMenu *)gTasks[listTaskId].data;

    if (cursorPos != NULL)
        *cursorPos = list->cursorPos;
    if (itemsAbove != NULL)
        *itemsAbove = list->itemsAbove;
}

static void Task_TopMenuHandleInput(u8 taskId)
{
    u16 cursorPos;
    u8 i;
    struct Task *task = &gTasks[taskId];
    s16 * data = gTasks[taskId].data;
    if (FindTaskIdByFunc(Task_FCOpenOrCloseInfoBox) == 0xFF)
    {
        RunTextPrinters();
        if ((JOY_NEW(SELECT_BUTTON)) && !sFameCheckerData->inPickMode && sFameCheckerData->savedCallback != CB2_BagMenuFromStartMenu)
            task->func = Task_StartToCloseFameChecker;
        else if (JOY_NEW(START_BUTTON))
        {
            cursorPos = FameCheckerGetCursorY();
            if (TryExitPickMode(taskId) == TRUE)
            {
                PlaySE(SE_M_LOCK_ON);
            }
            else if (cursorPos != sFameCheckerData->numUnlockedPersons - 1) // anything but CANCEL
            {
                PlaySE(SE_M_LOCK_ON);
                FillWindowPixelRect(FCWINDOWID_ICONDESC, PIXEL_FILL(0), 0, 0, 88, 32);
                FC_PutWindowTilemapAndCopyWindowToVramMode3(FCWINDOWID_ICONDESC);
                UpdateInfoBoxTilemap(2, 4);
                UpdateInfoBoxTilemap(1, 5);
                PrintUIHelp(1);
                task->data[2] = CreatePersonPicSprite(sFameCheckerData->unlockedPersons[cursorPos]);
                gSprites[task->data[2]].x2 = 0xF0;
                gSprites[task->data[2]].data[0] = 1;
                task->data[3] = CreateSpinningPokeballSprite();
                gSprites[task->data[3]].x2 = 0xF0;
                gSprites[task->data[3]].data[0] = 1;
                task->func = Task_EnterPickMode;
            }
        }
        else if (JOY_NEW(A_BUTTON))
        {
            cursorPos = ListMenu_ProcessInput(0);
            if (cursorPos == sFameCheckerData->numUnlockedPersons - 1) // CANCEL
                task->func = Task_StartToCloseFameChecker;
            else if (sFameCheckerData->inPickMode)
            {
                if (!IsTextPrinterActive(2) && HasUnlockedAllFlavorTextsForCurrentPerson() == TRUE)
                    GetPickModeText();
            }
            else if (sFameCheckerData->personHasUnlockedPanels)
            {
                PlaySE(SE_SELECT);
                task->data[0] = CreateFlavorTextIconSelectorCursorSprite(task->data[1]);
                for (i = 0; i < 6; i++)
                {
                    if (i != task->data[1])
                        SetMessageSelectorIconObjMode(sFameCheckerData->spriteIds[i], ST_OAM_OBJ_BLEND);
                }
                gIconDescriptionBoxIsOpen = 0xFF;
                PlaceListMenuCursor(FALSE);
                PrintUIHelp(2);
                if (gSprites[sFameCheckerData->spriteIds[task->data[1]]].data[1] != 0xFF) // not a ? tile
                {
                    PrintSelectedNameInBrightGreen(taskId);
                    UpdateIconDescriptionBox(data[1]);
                }
                FreeListMenuSelectorArrowPairResources();
                task->func = Task_FlavorTextDisplayHandleInput;
            }
        }
        else if (JOY_NEW(B_BUTTON))
        {
            if (TryExitPickMode(taskId) != TRUE)
                task->func = Task_StartToCloseFameChecker;
        }
        else
            ListMenu_ProcessInput(0);
    }
}

static bool8 TryExitPickMode(u8 taskId)
{
    struct Task *task = &gTasks[taskId];
    if (sFameCheckerData->inPickMode)
    {
        gSprites[task->data[2]].data[0] = 2;
        gSprites[task->data[2]].x2 += 10;
        gSprites[task->data[3]].data[0] = 2;
        gSprites[task->data[3]].x2 += 10;
        WipeMsgBoxAndTransfer();
        task->func = Task_ExitPickMode;
        MessageBoxPrintEmptyText();
        sFameCheckerData->pickModeOverCancel = FALSE;
        return TRUE;
    }
    return FALSE;
}

static void Task_EnterPickMode(u8 taskId)
{
    struct Task *task = &gTasks[taskId];
    if (gSprites[task->data[2]].data[0] == 0)
    {
        GetPickModeText();
        sFameCheckerData->inPickMode = TRUE;
        task->func = Task_TopMenuHandleInput;
    }
    else
        ChangeBgX(1, 0xA00, 1);
}

static void Task_ExitPickMode(u8 taskId)
{
    struct Task *task = &gTasks[taskId];
    if (GetBgX(1) != 0)
        ChangeBgX(1, 0xA00, 2);
    else
        ChangeBgX(1, 0x000, 0);
    if (gSprites[task->data[2]].data[0] == 0)
    {
        if (sFameCheckerData->personHasUnlockedPanels)
            PrintUIHelp(0);
        UpdateInfoBoxTilemap(1, 4);
        UpdateInfoBoxTilemap(2, 2);
        sFameCheckerData->inPickMode = FALSE;
        DestroyPersonPicSprite(taskId, FameCheckerGetCursorY());
        task->func = Task_TopMenuHandleInput;
        gSprites[task->data[3]].callback = SpriteCB_DestroySpinningPokeball;
    }
}

static void Task_FlavorTextDisplayHandleInput(u8 taskId)
{
    struct Task *task = &gTasks[taskId];
    s16 *data = gTasks[taskId].data;

    RunTextPrinters();
    if (JOY_NEW(A_BUTTON) && !IsTextPrinterActive(2))
    {
        u8 spriteId = sFameCheckerData->spriteIds[data[1]];
        if (gSprites[spriteId].data[1] != 0xFF)
            PrintSelectedNameInBrightGreen(taskId);
    }
    if (JOY_NEW(B_BUTTON))
    {
        u8 i;
        PlaySE(SE_SELECT);
        for (i = 0; i < 6; i++)
            SetMessageSelectorIconObjMode(sFameCheckerData->spriteIds[i], ST_OAM_OBJ_NORMAL);
        WipeMsgBoxAndTransfer();
        gSprites[task->data[0]].callback = SpriteCB_DestroyFlavorTextIconSelectorCursor;
        if (gIconDescriptionBoxIsOpen != 0xFF)
            UpdateIconDescriptionBoxOff();
        PlaceListMenuCursor(TRUE);
        PrintUIHelp(0);
        FC_CreateScrollIndicatorArrowPair();
        MessageBoxPrintEmptyText();
        task->func = Task_TopMenuHandleInput;
    }
    else if (JOY_NEW(DPAD_UP) || JOY_NEW(DPAD_DOWN))
    {
        if (task->data[1] >= 3)
        {
            task->data[1] -= 3;
            FC_MoveSelectorCursor(taskId, 0, -0x1b);
        }
        else
        {
            task->data[1] += 3;
            FC_MoveSelectorCursor(taskId, 0, +0x1b);
        }
    }
    else if (JOY_NEW(DPAD_LEFT))
    {
        if (task->data[1] == 0 || task->data[1] % 3 == 0)
        {
            task->data[1] += 2;
            FC_MoveSelectorCursor(taskId, +0x5e, 0);
        }
        else
        {
            task->data[1]--;
            FC_MoveSelectorCursor(taskId, -0x2f, 0);
        }
    }
    else if (JOY_NEW(DPAD_RIGHT))
    {
        if ((task->data[1] + 1) % 3 == 0)
        {
            task->data[1] -= 2;
            FC_MoveSelectorCursor(taskId, -0x5e, 0);
        }
        else
        {
            task->data[1]++;
            FC_MoveSelectorCursor(taskId, +0x2f, 0);
        }
    }
}

static void FC_MoveSelectorCursor(u8 taskId, s8 dx, s8 dy)
{
    u8 i;
    s16 *data = gTasks[taskId].data;
    PlaySE(SE_M_SWAGGER2);
    gSprites[data[0]].x += dx;
    gSprites[data[0]].y += dy;
    for (i = 0; i < 6; i++)
        SetMessageSelectorIconObjMode(sFameCheckerData->spriteIds[i], ST_OAM_OBJ_BLEND);
    FillWindowPixelRect(FCWINDOWID_MSGBOX, PIXEL_FILL(1), 0, 0, 0xd0, 0x20);
    MessageBoxPrintEmptyText();
    if (SetMessageSelectorIconObjMode(sFameCheckerData->spriteIds[data[1]], ST_OAM_OBJ_NORMAL) == TRUE)
    {
        PrintSelectedNameInBrightGreen(taskId);
        UpdateIconDescriptionBox(data[1]);
    }
    else if (gIconDescriptionBoxIsOpen != 0xFF)
        UpdateIconDescriptionBoxOff();
}

static void GetPickModeText(void)
{
    s32 whichText = 0;
    u16 who = FameCheckerGetCursorY();
    if (gSaveBlock1Ptr->fameChecker[sFameCheckerData->unlockedPersons[who]].pickState != FCPICKSTATE_COLORED)
    {
        WipeMsgBoxAndTransfer();
        MessageBoxPrintEmptyText();
    }
    else
    {
        FillWindowPixelRect(FCWINDOWID_MSGBOX, PIXEL_FILL(1), 0, 0, 0xd0, 0x20);
        if (HasUnlockedAllFlavorTextsForCurrentPerson() == TRUE)
            whichText = NUM_FAMECHECKER_PERSONS;
        StringExpandPlaceholders(gStringVar4, sFameCheckerNameAndQuotesPointers[sFameCheckerData->unlockedPersons[who] + whichText]);
        AddTextPrinterParameterized2(FCWINDOWID_MSGBOX, FONT_NORMAL, gStringVar4, GetTextSpeedSetting(), NULL, TEXT_COLOR_DARK_GRAY, TEXT_COLOR_WHITE, TEXT_COLOR_LIGHT_GRAY);
        FC_PutWindowTilemapAndCopyWindowToVramMode3(FCWINDOWID_MSGBOX);
    }
}

static void PrintSelectedNameInBrightGreen(u8 taskId)
{
    s16 *data = gTasks[taskId].data;
    u16 cursorPos = FameCheckerGetCursorY();
    FillWindowPixelRect(FCWINDOWID_MSGBOX, PIXEL_FILL(1), 0, 0, 0xd0, 0x20);
    StringExpandPlaceholders(gStringVar4, sFameCheckerFlavorTextPointers[sFameCheckerData->unlockedPersons[cursorPos] * 6 + data[1]]);
    AddTextPrinterParameterized2(FCWINDOWID_MSGBOX, FONT_NORMAL, gStringVar4, GetTextSpeedSetting(), NULL, TEXT_COLOR_DARK_GRAY, TEXT_COLOR_WHITE, TEXT_COLOR_LIGHT_GRAY);
    FC_PutWindowTilemapAndCopyWindowToVramMode3(FCWINDOWID_MSGBOX);
}

static bool8 CreateAllFlavorTextIcons(u8 who)
{
    bool8 result = FALSE;
    u8 i;
    for (i = 0; i < 6; i++)
    {
        if ((gSaveBlock1Ptr->fameChecker[sFameCheckerData->unlockedPersons[who]].flavorTextFlags >> i) & 1)
        {
            sFameCheckerData->spriteIds[i] = CreateFameCheckerObject(
                sFameCheckerArrayNpcGraphicsIds[sFameCheckerData->unlockedPersons[who] * 6 + i],
                i,
                47 * (i % 3) + 0x72,
                27 * (i / 3) + 0x2F
            );
            result = TRUE;
        }
        else
        {
            sFameCheckerData->spriteIds[i] = PlaceQuestionMarkTile(
                47 * (i % 3) + 0x72,
                27 * (i / 3) + 0x1F
            );
            gSprites[sFameCheckerData->spriteIds[i]].data[1] = 0xFF;
        }
    }
    if (result == TRUE)
    {
        sFameCheckerData->personHasUnlockedPanels = TRUE;
        if (sFameCheckerData->inPickMode)
            PrintUIHelp(1);
        else
            PrintUIHelp(0);
    }
    else
    {
        sFameCheckerData->personHasUnlockedPanels = FALSE;
        PrintUIHelp(1);
    }
    return result;
}

static bool8 HasUnlockedAllFlavorTextsForCurrentPerson(void)
{
    u8 i;
    u8 who = sFameCheckerData->unlockedPersons[FameCheckerGetCursorY()];
    for (i = 0; i < 6; i++)
    {
        if (!((gSaveBlock1Ptr->fameChecker[who].flavorTextFlags >> i) & 1))
            return FALSE;
    }
    return TRUE;
}

static void SpriteCB_FCSpinningPokeball(struct Sprite *sprite)
{
    if (sprite->data[0] == 1)
    {
        if (sprite->x2 - 10 < 0)
        {
            sprite->x2 = 0;
            sprite->data[0] = 0;
        }
        else
            sprite->x2 -= 10;
    }
    else if (sprite->data[0] == 2)
    {
        if (sprite->x2 > 240)
        {
            sprite->x2 = 240;
            sprite->data[0] = 0;
        }
        else
            sprite->x2 += 10;
    }
}

static void FC_MoveCursorFunc(s32 itemIndex, bool8 onInit, struct ListMenu *list)
{
    u16 listMenuTopIdx;
    u8 taskId;
    u16 personIdx;
    sLastMenuIdx = 0;
    personIdx = sFameCheckerData->listMenuTopIdx2 + sFameCheckerData->listMenuDrawnSelIdx;
    FC_DoMoveCursor(itemIndex, onInit);
    taskId = FindTaskIdByFunc(Task_TopMenuHandleInput);
    if (taskId != 0xFF)
    {
        struct Task *task = &gTasks[taskId];
        PlaySE(SE_SELECT);
        task->data[1] = 0;
        ListMenuGetScrollAndRow(sFameCheckerData->listMenuTaskId, &listMenuTopIdx, NULL);
        sFameCheckerData->listMenuTopIdx = listMenuTopIdx;
        if (itemIndex != sFameCheckerData->numUnlockedPersons - 1)
        {
            DestroyAllFlavorTextIcons();
            CreateAllFlavorTextIcons(itemIndex);
            if (sFameCheckerData->inPickMode)
            {
                if (!sFameCheckerData->pickModeOverCancel)
                {
                    DestroyPersonPicSprite(taskId, personIdx);
                    sLastMenuIdx = itemIndex;
                    task->func = Task_SwitchToPickMode;
                }
                else
                {
                    gSprites[task->data[2]].invisible = FALSE;
                    sFameCheckerData->pickModeOverCancel = FALSE;
                    gSprites[task->data[2]].data[0] = 0;
                    GetPickModeText();
                }
            }
            else
            {
                FillWindowPixelRect(FCWINDOWID_MSGBOX, PIXEL_FILL(1), 0, 0, 0xd0, 0x20);
                FC_PutWindowTilemapAndCopyWindowToVramMode3(FCWINDOWID_MSGBOX);
            }
        }
        else
        {
            PrintCancelDescription();
            if (sFameCheckerData->inPickMode)
            {
                gSprites[task->data[2]].invisible = TRUE;
                sFameCheckerData->pickModeOverCancel = TRUE;
            }
            else
            {
                u8 i;
                for (i = 0; i < 6; i++)
                {
                    gSprites[sFameCheckerData->spriteIds[i]].invisible = TRUE;
                }
            }
        }
    }
}

static void Task_SwitchToPickMode(u8 taskId)
{
    struct Task *task = &gTasks[taskId];
    task->data[2] = CreatePersonPicSprite(sFameCheckerData->unlockedPersons[sLastMenuIdx]);
    gSprites[task->data[2]].data[0] = 0;
    GetPickModeText();
    task->func = Task_TopMenuHandleInput;
}

static void FC_DoMoveCursor(s32 itemIndex, bool8 onInit)
{
    u16 listY;
    u16 cursorY;
    u16 who;
    ListMenuGetScrollAndRow(sFameCheckerData->listMenuTaskId, &listY, &cursorY);
    who = listY + cursorY;
    AddTextPrinterParameterized4(FCWINDOWID_LIST, FONT_NORMAL, 8, 14 * cursorY + 4, 0, 0, sTextColor_Green, 0, sListMenuItems[itemIndex].label);
    if (!onInit)
    {
        if (listY < sFameCheckerData->listMenuTopIdx2)
            sFameCheckerData->listMenuDrawnSelIdx++;
        else if (listY > sFameCheckerData->listMenuTopIdx2 && who != sFameCheckerData->numUnlockedPersons - 1)
            sFameCheckerData->listMenuDrawnSelIdx--;
        AddTextPrinterParameterized4(FCWINDOWID_LIST, FONT_NORMAL, 8, 14 * sFameCheckerData->listMenuDrawnSelIdx + 4, 0, 0, sTextColor_DkGrey, 0, sListMenuItems[sFameCheckerData->listMenuCurIdx].label);

    }
    sFameCheckerData->listMenuCurIdx = itemIndex;
    sFameCheckerData->listMenuDrawnSelIdx = cursorY;
    sFameCheckerData->listMenuTopIdx2 = listY;
}

static u16 FameCheckerGetCursorY(void)
{
    u16 listY, cursorY;
    ListMenuGetScrollAndRow(sFameCheckerData->listMenuTaskId, &listY, &cursorY);
    return listY + cursorY;
}

static void HandleFlavorTextModeSwitch(bool8 state)
{
    if (sFameCheckerData->viewingFlavorText != state)
    {
        u8 taskId = FindTaskIdByFunc(Task_FCOpenOrCloseInfoBox);
        if (taskId == 0xFF)
            taskId = CreateTask(Task_FCOpenOrCloseInfoBox, 8);
        gTasks[taskId].data[0] = 0;
        gTasks[taskId].data[1] = 4;
        if (state == TRUE)
        {
            gTasks[taskId].data[2] = 1;
            sFameCheckerData->viewingFlavorText = TRUE;
        }
        else
        {
            gTasks[taskId].data[2] = 4;
            sFameCheckerData->viewingFlavorText = FALSE;
        }
    }
}

static void Task_FCOpenOrCloseInfoBox(u8 taskId)
{
    struct Task *task = &gTasks[taskId];
    switch (task->data[0])
    {
        case 0:
            if (--task->data[1] == 0)
            {
                UpdateInfoBoxTilemap(1, 0);
                task->data[1] = 4;
                task->data[0]++;
            }
            break;
        case 1:
            if (--task->data[1] == 0)
            {
                UpdateInfoBoxTilemap(1, task->data[2]);
                DestroyTask(taskId);
            }
            break;
    }
}
static u8 CreatePersonPicSprite(u8 person){u8 id=alloc(0,3,148,66);gSprites[id].person=person;gSprites[id].callback=SpriteCB_FCSpinningPokeball;return id;}
static u8 CreateSpinningPokeballSprite(void){u8 id=alloc(0,4,226,66);gSprites[id].callback=SpriteCB_FCSpinningPokeball;return id;}
static void UpdateIconDescriptionBox(u8 slot){HandleFlavorTextModeSwitch(TRUE);gIconDescriptionBoxIsOpen=1;}
static void UpdateIconDescriptionBoxOff(void){HandleFlavorTextModeSwitch(FALSE);gIconDescriptionBoxIsOpen=255;}
static void ArrowTask(u8 id){gSprites[h_arrows[0]].invisible=fame.listMenuTopIdx==0;gSprites[h_arrows[1]].invisible=fame.listMenuTopIdx==fame.numUnlockedPersons-5;}
static void FC_CreateScrollIndicatorArrowPair(void){if(fame.numUnlockedPersons>5){fame.scrollIndicatorPairTaskId=CreateTask(ArrowTask,0);h_arrows[0]=alloc(0,5,40,26);h_arrows[1]=alloc(0,5,40,100);gSprites[h_arrows[0]].invisible=TRUE;gSprites[h_arrows[1]].invisible=TRUE;}}
static void FreeListMenuSelectorArrowPairResources(void){if(fame.numUnlockedPersons>5){DestroyTask(fame.scrollIndicatorPairTaskId);DestroySprite(&gSprites[h_arrows[0]]);DestroySprite(&gSprites[h_arrows[1]]);h_arrows[0]=h_arrows[1]=255;}}
static int task_code(void){TaskFunc f=gTasks[h_main_id].func;return f==Task_TopMenuHandleInput?0:f==Task_FlavorTextDisplayHandleInput?1:f==Task_EnterPickMode?2:f==Task_ExitPickMode?3:f==Task_SwitchToPickMode?4:5;}
static void init(int config,int from_bag){
 ResetTasks();memset(&fame,0,sizeof(fame));memset(gSprites,0,sizeof(gSprites));memset(&save,0,sizeof(save));bgx=0;h_arrows[0]=h_arrows[1]=255;
 for(int i=0;i<16;i++){
  save.fameChecker[i].pickState=config==0?(i==0?2:0):config==1?(i<7?(i%2+1):0):2;
  save.fameChecker[i].flavorTextFlags=config==0?0:config==1?(i%3==0?0:(i%3==1?2:63)):63;
  if(save.fameChecker[i].pickState)fame.unlockedPersons[fame.numUnlockedPersons++]=i;
 }
 fame.unlockedPersons[fame.numUnlockedPersons++]=255;fame.savedCallback=from_bag?CB2_BagMenuFromStartMenu:FieldCallback;
 CreateTask(TaskDummy,0);struct ListMenu*l=(struct ListMenu*)gTasks[0].data;
 for(int i=0;i<fame.numUnlockedPersons;i++){items[i].index=i;items[i].label=NULL;}
 l->template=(struct ListMenuTemplate){.items=items,.moveCursorFunc=FC_MoveCursorFunc,.totalItems=fame.numUnlockedPersons,.maxShowed=fame.numUnlockedPersons<5?fame.numUnlockedPersons:5};
 CreateAllFlavorTextIcons(0);FC_CreateScrollIndicatorArrowPair();h_main_id=CreateTask(Task_TopMenuHandleInput,8);gIconDescriptionBoxIsOpen=255;h_maps[1]=4;h_maps[2]=2;
 for(int i=0;i<128;i++){h_text[i][0]=i;h_text[i][1]=0;if(i<32)sFameCheckerNameAndQuotesPointers[i]=h_text[i];if(i<96)sFameCheckerFlavorTextPointers[i]=h_text[i];}
}
static void snapshot(void){
 struct ListMenu*l=(struct ListMenu*)gTasks[0].data;u8 info=FindTaskIdByFunc(Task_FCOpenOrCloseInfoBox);
 int pic=-1,ball=-1,cursor=-1;for(int i=0;i<64;i++)if(gSprites[i].inUse){if(gSprites[i].type==3)pic=i;if(gSprites[i].type==4)ball=i;if(gSprites[i].type==2)cursor=i;}
 printf("[%d,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d",task_code(),l->itemsAbove,l->cursorPos,fame.unlockedPersons[l->itemsAbove+l->cursorPos],gTasks[h_main_id].data[1],fame.inPickMode,fame.pickModeOverCancel,fame.personHasUnlockedPanels,h_help,fame.viewingFlavorText,info!=255,gIconDescriptionBoxIsOpen!=255,bgx/256,h_maps[1],h_maps[2],pic,pic<0?-1:gSprites[pic].person,pic<0?0:gSprites[pic].x2,pic<0?0:gSprites[pic].data[0],ball,ball<0?0:gSprites[ball].x2,cursor,h_arrows[0]==255?-1:h_arrows[0],h_arrows[1]==255?-1:h_arrows[1]);
 for(int i=0;i<6;i++)printf(",%u",fame.spriteIds[i]);
 for(int i=0;i<6;i++)printf(",%u",gSprites[fame.spriteIds[i]].oam.objMode);
 for(int i=0;i<6;i++)printf(",%u",gSprites[fame.spriteIds[i]].invisible);
 for(int i=0;i<2;i++)printf(",%u",h_arrows[i]==255?0:gSprites[h_arrows[i]].invisible);
 printf("],\"sounds\":[");for(int i=0;i<h_nsounds;i++)printf("%s%u",i?",":"",h_sounds[i]);printf("]}");
}
int main(int argc,char**argv){init(atoi(argv[1]),atoi(argv[2]));unsigned key,repeat,busy;int first=1;puts("[");
 while(scanf("%u %u %u",&key,&repeat,&busy)==3){h_nsounds=0;h_busy=busy;gMain.newKeys=key;gMain.newAndRepeatedKeys=repeat;
  RunTasks();for(int i=0;i<64;i++)if(gSprites[i].inUse)gSprites[i].callback(&gSprites[i]);
  if(!first)puts(",");first=0;printf("{\"state\":");snapshot();if(task_code()==5)break;
 }puts("\n]");}
