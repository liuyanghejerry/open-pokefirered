// Host-only services. No palette/transition decisions live in these shims.
typedef void (*Callback)(void);
static void CB2_InitBuyMenu(void), CB2_BuyMenu(void), VBlankCB_BuyMenu(void);
static void Task_GoToBuyOrSellMenu(u8), Task_ExitBuyMenu(u8), Task_BuyMenu(u8);
static void ExitBuyMenu(u8);
static struct {u8 state;} gMain;
static struct {void (*func)(u8);s16 data[16];} gTasks[1];
static struct {u8 martType,selectedRow,scrollOffset;u16 itemPrice;} sShopData;
static int gMultiuseListMenuTemplate, h_windows=1,h_resources,h_input,h_exit,h_loads,h_frees,h_oam_memory[256];
static u8 sShopData_memory[32];
static Callback h_main,h_vblank,gFieldCallback;
static uintptr_t h_task_arg;
#define OAM h_oam_memory
#define tListTaskId data[0]
#define tItemId data[1]
#define LIST_NOTHING_CHOSEN -1
#define LIST_CANCEL -2
#define SE_SELECT 5
#define FADE_TO_BLACK 1
static void CB2_Field(void);
static void CB2_ReturnToField(void){}
static void CB2_GoToSellMenu(void){}
static void MapPostLoadHook_ReturnToShopMenu(void){}
static void SetWordTaskArg(u8 id,u8 offset,uintptr_t v){h_task_arg=v;}
static uintptr_t GetWordTaskArg(u8 id,u8 offset){return h_task_arg;}
static void SetMainCallback2(Callback cb){h_main=cb;gMain.state=0;}
static void SetVBlankCallback(Callback cb){h_vblank=cb;}
static void SetVBlankHBlankCallbacksToNull(void){h_vblank=NULL;}
static void CpuFastFill(int value,void *d,unsigned n){memset(d,value,n);}
static void ScanlineEffect_Stop(void){}
static void ResetTempTileDataBuffers(void){}
static void FreeAllSpritePalettes(void){}
static void ResetPaletteFade(void){memset(&gPaletteFade,0,sizeof(gPaletteFade));sPlttBufferTransferPending=0;}
static void ResetSpriteData(void){}
static void ResetTasks(void){gTasks[0].func=NULL;}
static void ClearScheduledBgCopiesToVram(void){}
static void ResetItemMenuIconState(void){}
static int InitShopData(void){h_resources=1;h_loads++;return TRUE;}
static int BuyMenuBuildListMenuTemplate(void){return TRUE;}
static void BuyMenuInitBgs(void){}
static void FillBgTilemapBufferRect_Palette0(int a,int b,int c,int d,int e,int f){}
static void BuyMenuInitWindows(int type){h_windows=1;}
static void BuyMenuDecompressBgGraphics(void){}
// Immediate host copy, equivalent to no remaining DMA request next callback.
static int FreeTempTileDataBuffersIfPossible(void){return FALSE;}
static void BuyMenuDrawGraphics(void){}
static void BuyMenuAddScrollIndicatorArrows(void){}
static u8 CreateTask(void (*func)(u8),u8 priority){gTasks[0].func=func;return 0;}
static int ListMenuInit(void *p,int a,int b){return 0;}
static void FreeAllWindowBuffers(void){h_windows=0;h_frees++;}
static void DestroyTask(u8 id){gTasks[id].func=NULL;}
static void DestroyListMenuTask(int id,void *a,void *b){}
static void BuyMenuFreeMemory(void){h_resources=0;FreeAllWindowBuffers();}
static void AnimateSprites(void){}
static void BuildOamBuffer(void){}
static void DoScheduledBgTilemapCopiesToVram(void){}
static void LoadOam(void){}
static void ProcessSpriteCopyRequests(void){}
static void RunTasks(void){if(gTasks[0].func)gTasks[0].func(0);}
static void FadeScreen(u8 mode,s8 delay){BeginNormalPaletteFade(PALETTES_ALL,delay,0,16,RGB_BLACK);}
static int ListMenu_ProcessInput(int id){h_input++;return h_exit?LIST_CANCEL:LIST_NOTHING_CHOSEN;}
static void ListMenuGetScrollAndRow(int id,u8 *scroll,u8 *row){}
static void PlaySE(int se){}
static void ClearWindowTilemap(int win){}
static void BuyMenuRemoveScrollIndicatorArrows(void){}
static void BuyMenuPrintCursor(int id,int mode){}
static void RecolorItemDescriptionBox(int mode){}
static int ItemId_GetPrice(int id){abort();}
static struct {u32 money;} h_save, *gSaveBlock1Ptr=&h_save;
static int IsEnoughMoney(void *p,int price){abort();}
static void BuyMenuReturnToItemList(u8 id){}
static void Task_BuyHowManyDialogueInit(u8 id){}
static const u8 gText_YouDontHaveMoney[1],gText_Var1CertainlyHowMany[1];
static u8 gStringVar1[1];
static void BuyMenuDisplayMessage(u8 id,const u8 *s,void (*cb)(u8)){abort();}
static void CopyItemName(int id,void *s){abort();}
