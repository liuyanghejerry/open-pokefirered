
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef int32_t s32; typedef u8 bool8; typedef int bool32;
typedef void (*TaskFunc)(u8);
#define TRUE 1
#define FALSE 0
#define FONT_NORMAL 2
#define SE_ITEMFINDER 1
#define DIR_NONE 0
#define DIR_SOUTH 1
#define DIR_NORTH 2
#define DIR_WEST 3
#define DIR_EAST 4
#define CONNECTION_SOUTH 1
#define CONNECTION_NORTH 2
#define CONNECTION_WEST 3
#define CONNECTION_EAST 4
#define CONNECTION_DIVE 5
#define CONNECTION_EMERGE 6
#define MAP_OFFSET 7
#define HIDDEN_ITEM_FLAG 0
#define HIDDEN_ITEM_ITEM 1
#define HIDDEN_ITEM_UNDERFOOT 2
#define ARROW_TILE_TAG 2000
struct BgEvent {s16 x,y;u8 kind;union {u32 hiddenItem;} bgUnion;};
struct MapEvents {u8 bgEventCount;struct BgEvent *bgEvents;};
struct MapLayout {s32 width,height;};
struct MapConnection {u8 direction; s32 offset;u8 map;};
struct MapConnections {s32 count;struct MapConnection *connections;};
struct MapHeader {struct MapEvents *events;struct MapLayout *mapLayout;struct MapConnections *connections;};
static struct MapHeader gMapHeader,maps[8];
static struct MapEvents events[8];static struct MapLayout layouts[8];
static struct BgEvent spots[8][32];static struct MapConnections connections;
static struct MapConnection conns[7];
static struct {u16 flag,item,underfoot;} attrs[256];
static u8 flags[65536];static unsigned attr_count;
static s16 playerX,playerY;static u8 facing;
static struct {s16 data[16];TaskFunc func;} gTasks[1];
struct Sprite {s16 x,y,data[8];struct {u8 paletteNum;} oam;u8 active,anim,angle;void (*callback)(struct Sprite*);};
static struct Sprite gSprites[8];
static u16 gSpecialVar_0x8004,gSpecialVar_0x8005,gSpecialVar_0x8006;
static const u8 gText_NopeTheresNoResponse[]={0},gText_ItemfinderResponding[]={1},gText_ItemfinderShakingWildly[]={2};
static const int sArrowAndStarSpriteSheet=0,sSpriteTemplate_ArrowAndStar=0,EventScript_ItemfinderDigUpUnderfootItem[]={0};
static unsigned loaded,message,sounds,cleared,unlocked,script,alive,busy;
static TaskFunc follow;
static void Wait(u8 task){if(!busy)follow(task);}
static void PlayerGetDestCoords(s16*x,s16*y){*x=playerX+7;*y=playerY+7;}
static bool8 FlagGet(u16 n){return flags[n];}
static u16 GetHiddenItemAttr(u32 n,u8 attr){return attr==0?attrs[n].flag:attr==1?attrs[n].item:attrs[n].underfoot;}
static void TV_PrintIntToStringVar(int a,int b){}
static const struct MapHeader *GetMapHeaderFromConnection(const struct MapConnection*c){return maps+c->map;}
static void DisplayItemMessageOnField(u8 t,int font,const u8*text,TaskFunc next){message=text[0];follow=next;gTasks[t].func=Wait;}
static void ClearDialogWindowAndFrame(int a,int b){cleared++;}
static void ClearPlayerHeldMovementAndUnfreezeObjectEvents(void){}
static void UnlockPlayerFieldControls(void){unlocked++;}
static void DestroyTask(u8 t){alive=0;}
static void LockPlayerFieldControls(void){}
static void ScriptContext_SetupScript(const int*p){script++;}
static void PlaySE(int n){sounds++;}
static void LoadSpriteSheet(const int*p){loaded=1;}
static void FreeSpriteTilesByTag(int n){loaded=0;}
static u8 GetPlayerFacingDirection(void){return facing;}
static u8 CreateSprite(const int*p,s16 x,s16 y,int priority){for(int i=0;i<8;i++)if(!gSprites[i].active){gSprites[i]=(struct Sprite){.x=x,.y=y,.active=1};return i;}abort();}
static void StartSpriteAnim(struct Sprite*s,u8 n){s->anim=n;}
static void StartSpriteAffineAnim(struct Sprite*s,u8 n){s->angle=n;}
static void FreeSpriteOamMatrix(struct Sprite*s){}
static void DestroySprite(struct Sprite*s){s->active=0;}
void ItemUseOnFieldCB_Itemfinder(u8 taskId);
static void Task_NoResponse_CleanUp(u8 taskId);
static void Task_ItemfinderResponseSoundsAndAnims(u8 taskId);
static void Task_ItemfinderUnderfootSoundsAndAnims(u8 taskId);
static bool8 HiddenItemIsWithinRangeOfPlayer(const struct MapEvents * events, u8 taskId);
static void SetUnderfootHiddenItem(u8 taskId, u32 hiddenItem);
static void SetNormalHiddenItem(u8 taskId);
static bool8 HiddenItemAtPos(const struct MapEvents * events, s16 x, s16 y);
static bool8 HiddenItemInConnectedMapAtPos(const struct MapConnection * connection, s32 x, s32 y);
static void FindHiddenItemsInConnectedMaps(u8 taskId);
static void RegisterHiddenItemRelativeCoordsIfCloser(u8 taskId, s16 dx, s16 dy);
static u8 GetPlayerDirectionTowardsHiddenItem(s16 itemX, s16 itemY);
static void Task_ItemfinderResponsePrintMessage(u8 taskId);
static void Task_ItemfinderResponseCleanUp(u8 taskId);
static void Task_ItemfinderUnderfootPrintMessage(u8 taskId);
static void Task_ItemfinderUnderfootDigUpItem(u8 taskId);
static void LoadArrowAndStarTiles(void);
static void DestroyArrowAndStarTiles(void);
static void CreateArrowSprite(u8 animNum, u8 direction);
static void SpriteCallback_Arrow(struct Sprite *sprite);
static void SpriteCallback_DestroyArrow(struct Sprite *sprite);
static u8 CreateStarSprite(void);
static void SpriteCallback_Star(struct Sprite *sprite);
static void SpriteCallback_DestroyStar(struct Sprite *sprite);
#define tItemX data[0]
#define tItemY data[1]
#define tHiddenItemFound data[2]
#define tDingTimer data[3]
#define tNumDingsRemaining data[4]
#define tDingNum data[5]
#define tUnderfoot data[6]
#define tStartSpriteId data[7]
#define spData0 data[0]
#define spDeltaX data[1]
#define spDeltaY data[2]
#define spCurX data[3]
#define spCurY data[4]
#define spCenterX data[5]
#define spCenterY data[6]
#define spAnimNum data[7]
static bool32 IsCoordInConnectingMap(s32 coord, s32 max)
{
    if (coord >= 0 && coord < max)
        return TRUE;

    return FALSE;
}

static s32 IsPosInConnectingMap(const struct MapConnection *connection, s32 x, s32 y)
{
    struct MapHeader const *mapHeader;
    mapHeader = GetMapHeaderFromConnection(connection);
    switch (connection->direction)
    {
    case CONNECTION_SOUTH:
    case CONNECTION_NORTH:
        return IsCoordInConnectingMap(x - connection->offset, mapHeader->mapLayout->width);
    case CONNECTION_WEST:
    case CONNECTION_EAST:
        return IsCoordInConnectingMap(y - connection->offset, mapHeader->mapLayout->height);
    }
    return FALSE;
}

const struct MapConnection *GetMapConnectionAtPos(s16 x, s16 y)
{
    s32 count;
    const struct MapConnection *connection;
    s32 i;
    u8 direction;
    if (!gMapHeader.connections)
    {
        return NULL;
    }
    else
    {
        count = gMapHeader.connections->count;
        connection = gMapHeader.connections->connections;
        for (i = 0; i < count; i++, connection++)
        {
            direction = connection->direction;
            if ((direction == CONNECTION_DIVE || direction == CONNECTION_EMERGE)
                || (direction == CONNECTION_NORTH && y > MAP_OFFSET - 1)
                || (direction == CONNECTION_SOUTH && y < gMapHeader.mapLayout->height + MAP_OFFSET)
                || (direction == CONNECTION_WEST && x > MAP_OFFSET - 1)
                || (direction == CONNECTION_EAST && x < gMapHeader.mapLayout->width + MAP_OFFSET))
            {
                continue;
            }

            if (IsPosInConnectingMap(connection, x - MAP_OFFSET, y - MAP_OFFSET) == TRUE)
                return connection;
        }
    }
    return NULL;
}
void ItemUseOnFieldCB_Itemfinder(u8 taskId)
{
    u8 i;
    for (i = 0; i < 16; i++)
        gTasks[taskId].data[i] = 0;
    if (HiddenItemIsWithinRangeOfPlayer(gMapHeader.events, taskId) == TRUE)
    {
        LoadArrowAndStarTiles();
        if (gTasks[taskId].tUnderfoot == TRUE)
            gTasks[taskId].func = Task_ItemfinderUnderfootSoundsAndAnims;
        else
            gTasks[taskId].func = Task_ItemfinderResponseSoundsAndAnims;
    }
    else
    {
        DisplayItemMessageOnField(taskId, FONT_NORMAL, gText_NopeTheresNoResponse, Task_NoResponse_CleanUp);
    }
}

static void Task_NoResponse_CleanUp(u8 taskId)
{
    ClearDialogWindowAndFrame(0, TRUE);
    ClearPlayerHeldMovementAndUnfreezeObjectEvents();
    UnlockPlayerFieldControls();
    DestroyTask(taskId);
}

static void Task_ItemfinderResponseSoundsAndAnims(u8 taskId)
{
    s16 *data = gTasks[taskId].data;
    u8 direction;
    if (tDingTimer % 25 == 0)
    {
        direction = GetPlayerDirectionTowardsHiddenItem(tItemX, tItemY);
        if (tNumDingsRemaining == 0)
        {
            gTasks[taskId].func = Task_ItemfinderResponsePrintMessage;
            return;
        }
        else
        {
            PlaySE(SE_ITEMFINDER);
            CreateArrowSprite(tDingNum, direction);
            tDingNum++;
            tNumDingsRemaining--;
        }
    }
    tDingTimer++;
}

static void Task_ItemfinderUnderfootSoundsAndAnims(u8 taskId)
{
    s16 *data = gTasks[taskId].data;
    if (tDingTimer % 25 == 0)
    {
        if (tNumDingsRemaining == 0)
        {
            gTasks[taskId].func = Task_ItemfinderUnderfootPrintMessage;
            return;
        }
        else
        {
            PlaySE(SE_ITEMFINDER);
            tStartSpriteId = CreateStarSprite();
            tDingNum++;
            tNumDingsRemaining--;
        }
    }
    tDingTimer++;
}

static bool8 HiddenItemIsWithinRangeOfPlayer(const struct MapEvents * events, u8 taskId)
{
    s16 x, y, i, dx, dy;
    PlayerGetDestCoords(&x, &y);
    gTasks[taskId].tHiddenItemFound = FALSE;
    for (i = 0; i < events->bgEventCount; i++)
    {
        if (events->bgEvents[i].kind == 7 && !FlagGet(GetHiddenItemAttr(events->bgEvents[i].bgUnion.hiddenItem, HIDDEN_ITEM_FLAG)))
        {
            dx = events->bgEvents[i].x + 7 - x;
            dy = events->bgEvents[i].y + 7 - y;
            if (GetHiddenItemAttr(events->bgEvents[i].bgUnion.hiddenItem, HIDDEN_ITEM_UNDERFOOT) == TRUE)
            {
                if (dx == 0 && dy == 0)
                {
                    SetUnderfootHiddenItem(taskId, events->bgEvents[i].bgUnion.hiddenItem);
                    return TRUE;
                }
            }
            else if (
                dx >= -7
             && dx <=  7
             && dy >= -5
             && dy <=  5
            )
            {
                RegisterHiddenItemRelativeCoordsIfCloser(taskId, dx, dy);
            }
        }
    }
    FindHiddenItemsInConnectedMaps(taskId);
    if (gTasks[taskId].tHiddenItemFound == TRUE)
    {
        SetNormalHiddenItem(taskId);
        return TRUE;
    }
    return FALSE;
}

static void SetUnderfootHiddenItem(u8 taskId, u32 hiddenItem)
{
    s16 *data = gTasks[taskId].data;
    gSpecialVar_0x8004 = GetHiddenItemAttr(hiddenItem, HIDDEN_ITEM_FLAG);
    gSpecialVar_0x8005 = GetHiddenItemAttr(hiddenItem, HIDDEN_ITEM_ITEM);
    gSpecialVar_0x8006 = 1; // Quantity. The 'HIDDEN_ITEM_QUANTITY' data is ignored for underfoot items
    TV_PrintIntToStringVar(0, gSpecialVar_0x8005);
    tHiddenItemFound = TRUE;
    tItemX = 0;
    tItemY = 0;
    tNumDingsRemaining = 3;
    tUnderfoot = TRUE;
}

static void SetNormalHiddenItem(u8 taskId)
{
    s16 *data = gTasks[taskId].data;
    s16 absY = tItemY;
    s16 absX = tItemX;
    
    // The strength of the response increases inversely with distance to the item.
    if (tItemX == 0 && tItemY == 0)
        tNumDingsRemaining = 4;
    else
    {
        if (tItemX < 0)
            absX = tItemX * -1;
        if (tItemY < 0)
            absY = tItemY * -1;
        if (absX > absY)
        {
            if (absX > 3)
                tNumDingsRemaining = 2;
            else
                tNumDingsRemaining = 4;
        }
        else
        {
            if (absY > 3)
                tNumDingsRemaining = 2;
            else
                tNumDingsRemaining = 4;
        }
    }
}

static bool8 HiddenItemAtPos(const struct MapEvents * events, s16 x, s16 y)
{
    u8 bgEventCount = events->bgEventCount;
    const struct BgEvent * bgEvents = events->bgEvents;
    u16 eventFlag;
    int i;

    for (i = 0; i < bgEventCount; i++)
    {
        if (
            bgEvents[i].kind == 7
         && x == bgEvents[i].x
         && y == bgEvents[i].y
        )
        {
            eventFlag = GetHiddenItemAttr(bgEvents[i].bgUnion.hiddenItem, HIDDEN_ITEM_FLAG);
            if (GetHiddenItemAttr(bgEvents[i].bgUnion.hiddenItem, HIDDEN_ITEM_UNDERFOOT) != TRUE && !FlagGet(eventFlag))
                return TRUE;
            else
                return FALSE;
        }
    }
    return FALSE;
}

static bool8 HiddenItemInConnectedMapAtPos(const struct MapConnection * connection, s32 x, s32 y)
{
    const struct MapHeader * mapHeader;
    u16 localX, localY;
    u32 localOffset;
    s32 localLength;

    mapHeader = GetMapHeaderFromConnection(connection);

    switch (connection->direction)
    {
    // same weird temp variable behavior seen in HiddenItemAtPos
    case CONNECTION_NORTH:
        localOffset = connection->offset + 7;
        localX = x - localOffset;
        localLength = mapHeader->mapLayout->height - 7;
        localY = localLength + y; // additions are reversed for some reason
        break;
    case CONNECTION_SOUTH:
        localOffset = connection->offset + 7;
        localX = x - localOffset;
        localLength = gMapHeader.mapLayout->height + 7;
        localY = y - localLength;
        break;
    case CONNECTION_WEST:
        localLength = mapHeader->mapLayout->width - 7;
        localX = localLength + x; // additions are reversed for some reason
        localOffset = connection->offset + 7;
        localY = y - localOffset;
        break;
    case CONNECTION_EAST:
        localLength = gMapHeader.mapLayout->width + 7;
        localX = x - localLength;
        localOffset = connection->offset + 7;
        localY = y - localOffset;
        break;
    default:
        return FALSE;
    }
    return HiddenItemAtPos(mapHeader->events, localX, localY);
}

static void FindHiddenItemsInConnectedMaps(u8 taskId)
{
    s16 x, y;
    s16 curX, curY;
    s16 width = gMapHeader.mapLayout->width + 7;
    s16 height = gMapHeader.mapLayout->height + 7;

    s16 var1 = 7;
    s16 var2 = 7;

    PlayerGetDestCoords(&x, &y);

    for (curX = x - 7; curX <= x + 7; curX++)
    {
        for (curY = y - 5; curY <= y + 5; curY++)
        {
            if (var1 > curX
                || curX >= width
                || var2 > curY
                || curY >= height)
            {
                const struct MapConnection * conn = GetMapConnectionAtPos(curX, curY);
                if (conn != NULL && HiddenItemInConnectedMapAtPos(conn, curX, curY) == TRUE)
                    RegisterHiddenItemRelativeCoordsIfCloser(taskId, curX - x, curY - y);
            }
        }
    }
}

static void RegisterHiddenItemRelativeCoordsIfCloser(u8 taskId, s16 dx, s16 dy)
{
    s16 *data = gTasks[taskId].data;
    s16 dx2, dy2, dx3, dy3;

    if (tHiddenItemFound == FALSE)
    {
        tItemX = dx;
        tItemY = dy;
        tHiddenItemFound = TRUE;
    }
    else
    {
        // tItemX and tItemY contain the player's coordinates.
        // dx and dy contain the item's coordinates.
        if (tItemX < 0)
            dx2 = tItemX * -1; // item is to the left
        else
            dx2 = tItemX; // item is to the right

        if (tItemY < 0)
            dy2 = tItemY * -1; // item is to the north
        else
            dy2 = tItemY; // item is to the south

        if (dx < 0)
            dx3 = dx * -1;
        else
            dx3 = dx;

        if (dy < 0)
            dy3 = dy * -1;
        else
            dy3 = dy;

        if (dx2 + dy2 > dx3 + dy3)
        {
            tItemX = dx;
            tItemY = dy;
        }
        else
        {
            if (dx2 + dy2 == dx3 + dy3 && (dy2 > dy3 || (dy2 == dy3 && tItemY < dy)))
            {
                tItemX = dx;
                tItemY = dy;
            }
        }
    }
}

static u8 GetPlayerDirectionTowardsHiddenItem(s16 itemX, s16 itemY)
{
    s16 abX, abY;

    if (itemX == 0 && itemY == 0)
        return DIR_NONE; // player is standing on the item.

    // get absolute X distance.
    if (itemX < 0)
        abX = itemX * -1;
    else
        abX = itemX;

    // get absolute Y distance.
    if (itemY < 0)
        abY = itemY * -1;
    else
        abY = itemY;

    if (abX > abY)
    {
        if (itemX < 0)
            return DIR_EAST;
        else
            return DIR_NORTH;
    }
    else
    {
        if (abX < abY)
        {
            if (itemY < 0)
                return DIR_SOUTH;
            else
                return DIR_WEST;
        }
        if (abX == abY)
        {
            if (itemY < 0)
                return DIR_SOUTH;
            else
                return DIR_WEST;
        }
        return DIR_NONE; // should never get here. return something so it doesnt crash.
    }
}

static void Task_ItemfinderResponsePrintMessage(u8 taskId)
{
    DisplayItemMessageOnField(taskId, FONT_NORMAL, gText_ItemfinderResponding, Task_ItemfinderResponseCleanUp);
}

static void Task_ItemfinderResponseCleanUp(u8 taskId)
{
    DestroyArrowAndStarTiles();
    ClearDialogWindowAndFrame(0, TRUE);
    ClearPlayerHeldMovementAndUnfreezeObjectEvents();
    UnlockPlayerFieldControls();
    DestroyTask(taskId);
}

static void Task_ItemfinderUnderfootPrintMessage(u8 taskId)
{
    DisplayItemMessageOnField(taskId, FONT_NORMAL, gText_ItemfinderShakingWildly, Task_ItemfinderUnderfootDigUpItem);
}

static void Task_ItemfinderUnderfootDigUpItem(u8 taskId)
{
    DestroyArrowAndStarTiles();
    DestroyTask(taskId);
    ScriptContext_SetupScript(EventScript_ItemfinderDigUpUnderfootItem);
    LockPlayerFieldControls();
}

static void LoadArrowAndStarTiles(void)
{
    LoadSpriteSheet(&sArrowAndStarSpriteSheet);
}

static void DestroyArrowAndStarTiles(void)
{
    FreeSpriteTilesByTag(ARROW_TILE_TAG);
}

static void CreateArrowSprite(u8 animNum, u8 direction)
{
    u8 spriteId = CreateSprite(&sSpriteTemplate_ArrowAndStar, 120, 76, 0);
    gSprites[spriteId].oam.paletteNum = 0;
    StartSpriteAnim(&gSprites[spriteId], animNum);
    gSprites[spriteId].spAnimNum = animNum;
    gSprites[spriteId].spData0 = 0;
    gSprites[spriteId].spCurX = 0;
    gSprites[spriteId].spCurY = 0;
    gSprites[spriteId].spCenterX = 120;
    gSprites[spriteId].spCenterY = 76;
    switch (direction)
    {
    case DIR_NONE:
        switch (GetPlayerFacingDirection())
        {
        case DIR_WEST:
            gSprites[spriteId].spDeltaX = -100;
            gSprites[spriteId].spDeltaY = 0;
            StartSpriteAffineAnim(&gSprites[spriteId], 0);
            break;
        case DIR_NORTH:
            gSprites[spriteId].spDeltaX = 0;
            gSprites[spriteId].spDeltaY = -100;
            StartSpriteAffineAnim(&gSprites[spriteId], 3);
            break;
        case DIR_EAST:
            gSprites[spriteId].spDeltaX = 100;
            gSprites[spriteId].spDeltaY = 0;
            StartSpriteAffineAnim(&gSprites[spriteId], 2);
            break;
        case DIR_SOUTH:
            gSprites[spriteId].spDeltaX = 0;
            gSprites[spriteId].spDeltaY = 100;
            StartSpriteAffineAnim(&gSprites[spriteId], 1);
            break;
        }
        break;
    case DIR_SOUTH:
        gSprites[spriteId].spDeltaX = 0;
        gSprites[spriteId].spDeltaY = -100;
        StartSpriteAffineAnim(&gSprites[spriteId], 3);
        break;
    case DIR_NORTH:
        gSprites[spriteId].spDeltaX = 100;
        gSprites[spriteId].spDeltaY = 0;
        StartSpriteAffineAnim(&gSprites[spriteId], 2);
        break;
    case DIR_WEST:
        gSprites[spriteId].spDeltaX = 0;
        gSprites[spriteId].spDeltaY = 100;
        StartSpriteAffineAnim(&gSprites[spriteId], 1);
        break;
    case DIR_EAST:
        gSprites[spriteId].spDeltaX = -100;
        gSprites[spriteId].spDeltaY = 0;
        break;
    }
}

static void SpriteCallback_Arrow(struct Sprite *sprite)
{
    s16 x, y;
    sprite->spCurX += sprite->spDeltaX;
    sprite->spCurY += sprite->spDeltaY;
    sprite->x = sprite->spCenterX + (sprite->spCurX >> 8);
    sprite->y = sprite->spCenterY + (sprite->spCurY >> 8);
    if (sprite->x <= 104
     || sprite->x > 132
     || sprite->y <= 60
     || sprite->y > 88)
        sprite->callback = SpriteCallback_DestroyArrow;
}

static void SpriteCallback_DestroyArrow(struct Sprite *sprite)
{
    FreeSpriteOamMatrix(sprite);
    DestroySprite(sprite);
}

static u8 CreateStarSprite(void)
{
    u8 spriteId = CreateSprite(&sSpriteTemplate_ArrowAndStar, 120, 76, 0);
    gSprites[spriteId].oam.paletteNum = 0;
    gSprites[spriteId].callback = SpriteCallback_Star;
    StartSpriteAnim(&gSprites[spriteId], 4);
    gSprites[spriteId].spAnimNum = 0;
    gSprites[spriteId].spData0 = 0;
    gSprites[spriteId].spCurX = 0;
    gSprites[spriteId].spCurY = 0;
    gSprites[spriteId].spCenterX = 120;
    gSprites[spriteId].spCenterY = 76;
    gSprites[spriteId].spDeltaX = 0;
    gSprites[spriteId].spDeltaY = -100;
    return spriteId;
}

static void SpriteCallback_Star(struct Sprite *sprite)
{
    s16 x, y;
    sprite->spCurX += sprite->spDeltaX;
    sprite->spCurY += sprite->spDeltaY;
    sprite->x = sprite->spCenterX + (sprite->spCurX >> 8);
    sprite->y = sprite->spCenterY + (sprite->spCurY >> 8);
    if (sprite->x <= 104
        || sprite->x > 132
        || sprite->y <= 60
        || sprite->y > 88)
        sprite->callback = SpriteCallback_DestroyStar;
}

static void SpriteCallback_DestroyStar(struct Sprite *sprite)
{
    DestroySprite(sprite);
}
static void readarea(int n){
 int w,h,count;if(scanf("%d%d%d",&w,&h,&count)!=3)abort();layouts[n]=(struct MapLayout){w,h};events[n]=(struct MapEvents){count,spots[n]};maps[n]=(struct MapHeader){events+n,layouts+n,NULL};
 for(int i=0;i<count;i++){int x,y,taken,under,flag,item;if(scanf("%d%d%d%d%d%d",&x,&y,&taken,&under,&flag,&item)!=6)abort();unsigned a=attr_count++;attrs[a].flag=flag;attrs[a].item=item;attrs[a].underfoot=under;flags[flag]=taken;spots[n][i]=(struct BgEvent){.x=x,.y=y,.kind=7,.bgUnion.hiddenItem=a};}
}
static int phase(void){TaskFunc f=gTasks[0].func;if(!alive)return 6;if(f==Task_ItemfinderResponseSoundsAndAnims)return 1;if(f==Task_ItemfinderUnderfootSoundsAndAnims)return 2;if(f==Task_ItemfinderResponsePrintMessage)return 3;if(f==Task_ItemfinderUnderfootPrintMessage)return 4;if(f==Wait)return 5;return 0;}
static void trace(void){printf("[%d,%d,%d,%d,%u,%u,%u,%u,%u,%u,[",phase(),gTasks[0].data[3],gTasks[0].data[4],gTasks[0].data[5],loaded,message,sounds,cleared,unlocked,script);
 for(int i=0;i<8;i++){if(i)putchar(',');struct Sprite*s=gSprites+i;if(!s->active){printf("null");continue;}printf("[%d,%d,%d,%d,%d,%d,%d,%d,%d]",s->x,s->y,s->data[1],s->data[2],s->data[3],s->data[4],s->anim,s->angle,s->callback==SpriteCallback_DestroyArrow||s->callback==SpriteCallback_DestroyStar);}
 printf("]]");}
int main(void){int count;if(scanf("%d",&count)!=1)abort();printf("[");for(int k=0;k<count;k++){
 memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));memset(flags,0,sizeof(flags));attr_count=loaded=message=sounds=cleared=unlocked=script=0;alive=1;gSpecialVar_0x8004=gSpecialVar_0x8005=gSpecialVar_0x8006=0;
 int x,y,face,nconn,timeline;if(scanf("%d%d%d%d%d",&x,&y,&face,&nconn,&timeline)!=5)abort();playerX=x;playerY=y;facing=face;
 readarea(0);for(int i=0;i<nconn;i++){int d,o;if(scanf("%d%d",&d,&o)!=2)abort();conns[i]=(struct MapConnection){d,o,i+1};readarea(i+1);}connections=(struct MapConnections){nconn,conns};maps[0].connections=&connections;gMapHeader=maps[0];
 ItemUseOnFieldCB_Itemfinder(0);if(k)putchar(',');printf("{\"search\":[%d,%d,%d,%d,%d,%d,%d,%d,%d],\"frames\":[",gTasks[0].data[2],gTasks[0].data[0],gTasks[0].data[1],gTasks[0].data[4],gTasks[0].data[6],gSpecialVar_0x8004,gSpecialVar_0x8005,gSpecialVar_0x8006,GetPlayerDirectionTowardsHiddenItem(gTasks[0].data[0],gTasks[0].data[1]));
 if(timeline){trace();for(int f=0;f<150&&alive;f++){
 busy=f<135;gTasks[0].func(0);
 // CreateSprite installs template callback before StartSpriteAnim. Model that
 // assignment here for fresh arrows, before the same AnimateSprites pass.
 for(int i=0;i<8;i++)if(gSprites[i].active){if(!gSprites[i].callback)gSprites[i].callback=SpriteCallback_Arrow;gSprites[i].callback(gSprites+i);}
 putchar(',');trace();}}
 printf("]}");}printf("]\n");}
