/* Bounded original-C task oracle. See README.md for all service boundaries. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16; typedef int16_t s16;
typedef uint32_t u32; typedef int32_t s32; typedef u8 bool8;
typedef void (*TaskFunc)(u8); typedef void (*MainCallback)(void);
#define TRUE 1
#define FALSE 0
#define NUM_TASKS 16
#define NUM_TASK_DATA 16
#define HEAD_SENTINEL 0xFE
#define TAIL_SENTINEL 0xFF
#define REVISION 0
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define JOY_NEW(mask) (gMain.newKeys & (mask))
#define PALETTES_ALL 0xffffffffu
#define RGB_BLACK 0
#define NELEMS(a) (sizeof(a)/sizeof((a)[0]))
#define FONT_NORMAL 2
#define TEXT_SKIP_DRAW 255
#define POKESUM_WIN_RIGHT_PANE 3
#define POKESUM_WIN_TRAINER_MEMO 4
#include "original/constants.inc"
#include "original/summary-modes.inc"
enum {CAN_LEARN_MOVE,CANNOT_LEARN_MOVE,ALREADY_KNOWS_MOVE,CANNOT_LEARN_MOVE_IS_EGG};
enum {LEARN_VIA_TMHM,LEARN_VIA_LEVEL_UP,LEARN_VIA_TUTOR};
#define learnMoveId data[0]
#define learnMoveMethod data[1]
struct Task {TaskFunc func;bool8 isActive;u8 prev,next,priority;s16 data[16];};
static struct Task gTasks[NUM_TASKS];
struct BoxPokemon {u16 species;u8 egg,friendship;u16 moves[4];u8 pp[4],pp_bonus;};
struct Pokemon {struct BoxPokemon box;u16 hp;};
static struct Pokemon gPlayerParty[6]; static u8 gPlayerPartyCount;
static struct {u8 menuType,action,slotId; s16 data[16];MainCallback exitCallback;} gPartyMenu;
static bool8 gPartyMenuUseExitCallback=TRUE;
static struct {MainCallback exitCallback;} internal, *sPartyMenuInternal=&internal;
static struct {bool8 active;} gPaletteFade;
static struct {u16 newKeys,heldKeys;} gMain;
static struct {u8 cursorPos,minCursorPos,maxCursorPos,APressMuted;} sMenu;
static int yes_no_open;
static u16 gSpecialVar_ItemId,gSpecialVar_0x8005,gSpecialVar_0x8006,gSpecialVar_0x8007,gSpecialVar_Result;
static u8 gStringVar1[128],gStringVar2[128],gStringVar4[512];
static bool8 flags[1024];
static struct {struct Pokemon currentMon;u8 mode,selectMoveInputHandlerState,isSwappingMoves,moveIdsPadding;u16 moveIds[5];u8 windowIds[8];} summary, *sMonSummaryScreen=&summary;
static u8 sMoveSelectionCursorPos,sMoveSwapCursorPos;
static const u8 sLevelNickTextColors[1][3]={{0,1,2}};
#include "original/moves.inc"
#include "original/tmhm.inc"
#include "original/species.inc"
#include "original/pp-mask.inc"
static const u8 gText_PkmnCantLearnMove[]="cant_learn",gText_PkmnAlreadyKnows[]="already_knows",gText_PkmnLearnedMove3[]="learned_move",gText_PkmnNeedsToReplaceMove[]="needs_replace",gText_WhichMoveToForget[]="which_move",gText_12PoofForgotMove[]="poof_forgot",gText_StopLearningMove2[]="stop_learning",gText_MoveNotLearned[]="not_learned",gText_PokeSum_HmMovesCantBeForgotten[]="hm_warning";
static char events[32768];static size_t used;static unsigned event_count;
static int printer_active,fanfare_inactive,menu_answer,compatibility,returned,loader_pending;
static int input_printer,input_fanfare,input_fade,input_menu;
static u16 entry_tutor;
static MainCallback main_callback,summary_return_callback;static TaskFunc pending_loader_task;
static const u8 *expanded_template;static unsigned frame;
static void op(const char *fmt,...){assert(used+300<sizeof(events));if(event_count++)events[used++]=',';events[used++]='"';va_list a;va_start(a,fmt);used+=(size_t)vsnprintf(events+used,sizeof(events)-used,fmt,a);va_end(a);events[used++]='"';events[used]=0;}
static void clear_events(void){used=event_count=0;events[0]=0;}
static int slot_of_box(struct BoxPokemon *box){for(int i=0;i<6;i++)if(box==&gPlayerParty[i].box)return i;return -1;}
static u32 GetBoxMonData(struct BoxPokemon *m,int field,...){
 if(field==MON_DATA_SPECIES||field==MON_DATA_SPECIES_OR_EGG)return field==MON_DATA_SPECIES_OR_EGG&&m->egg?SPECIES_EGG:m->species;
 if(field==MON_DATA_IS_EGG)return m->egg;if(field==MON_DATA_FRIENDSHIP)return m->friendship;
 if(field>=MON_DATA_MOVE1&&field<=MON_DATA_MOVE4)return m->moves[field-MON_DATA_MOVE1];
 if(field>=MON_DATA_PP1&&field<=MON_DATA_PP4)return m->pp[field-MON_DATA_PP1];
 if(field==MON_DATA_PP_BONUSES)return m->pp_bonus;assert(!"uncontrolled GetBoxMonData");return 0;
}
static u32 GetMonData(struct Pokemon *m,int field,...){return GetBoxMonData(&m->box,field);}
static void SetBoxMonData(struct BoxPokemon *m,int field,const void *value){int slot=slot_of_box(m);assert(slot>=0);
 if(field>=MON_DATA_MOVE1&&field<=MON_DATA_MOVE4){u16 v;memcpy(&v,value,2);m->moves[field-MON_DATA_MOVE1]=v;op("WRITE:mon%d:move%d:%u",slot,field-MON_DATA_MOVE1,v);}
 else if(field>=MON_DATA_PP1&&field<=MON_DATA_PP4){u8 v;memcpy(&v,value,1);m->pp[field-MON_DATA_PP1]=v;op("WRITE:mon%d:pp%d:%u",slot,field-MON_DATA_PP1,v);}
 else if(field==MON_DATA_PP_BONUSES){u8 v;memcpy(&v,value,1);m->pp_bonus=v;op("WRITE:mon%d:ppbonus:%u",slot,v);}
 else assert(!"uncontrolled SetBoxMonData");}
static void SetMonData(struct Pokemon *m,int field,const void *v){SetBoxMonData(&m->box,field,v);}
static bool8 FlagGet(u16 flag){assert(flag<1024);op("FlagGet:%u",flag);return flags[flag];}
static void FlagSet(u16 flag){assert(flag<1024);op("WRITE:flag:%u",flag);flags[flag]=1;}
static u8 *StringCopy(u8 *dest,const u8 *src){return (u8*)strcpy((char*)dest,(const char*)src);}
static void GetMonNickname(struct Pokemon *mon,u8 *dest){(void)mon;strcpy((char*)dest,"AERO");op("GetMonNickname");}
static void StringExpandPlaceholders(u8 *dest,const u8 *src){expanded_template=src;strcpy((char*)dest,(const char*)src);op("Expand:%s",src);}
static void DisplayPartyMenuMessage(const u8 *str,bool8 wait){op("Message:%s:wait%d",str==gStringVar4?expanded_template:str,wait);printer_active=1;}
static void ScheduleBgCopyTilemapToVram(u8 bg){op("ScheduleBg:%u",bg);}
static bool8 IsPartyMenuTextPrinterActive(void){op("PrinterActive:%d",printer_active);return (bool8)printer_active;}
static bool8 IsFanfareTaskInactive(void){op("FanfareInactive:%d",fanfare_inactive);return (bool8)fanfare_inactive;}
static void PlayFanfare(u16 id){op("PlayFanfare:%u",id);fanfare_inactive=0;}
static void PlaySE(u16 id){op("PlaySE:%u",id);}
static void PartyMenuDisplayYesNoMenu(void){op("YesNoCreate");sMenu.cursorPos=0;sMenu.minCursorPos=0;sMenu.maxCursorPos=1;yes_no_open=1;}
static s8 Menu_ProcessInputNoWrapClearOnChoose(void);
static u16 GetTutorMove(u16 tutor){op("GetTutorMove:%u",tutor);return tutor==15?MOVE_FRENZY_PLANT:tutor==16?MOVE_BLAST_BURN:tutor==17?MOVE_HYDRO_CANNON:MOVE_MEGA_PUNCH;}
static u8 CanMonLearnTMTutor(struct Pokemon *m,u16 item,u16 tutor){(void)m;op("CanLearn:%u:%u:%d",item,tutor,compatibility);return (u8)compatibility;}
static void AdjustFriendship(struct Pokemon *m,u8 event){(void)m;(void)event;assert(!"Tutor must not use TM friendship leaf");}
static void RemoveBagItem(u16 item,u16 n){(void)item;(void)n;assert(!"Tutor must not consume bag item");}
static void Task_TryLearningNextMove(u8 task){(void)task;assert(!"level-up branch outside Tutor scope");}
static void Task_TryLearningNextMoveAfterText(u8 task){(void)task;assert(!"level-up branch outside Tutor scope");}
static void CB2_UseTMHMAfterForgettingMove(void){assert(!"TM branch outside Tutor scope");}
static void ItemUseCB_ReplaceMoveWithTMHM(u8 task,TaskFunc f){(void)task;(void)f;assert(!"TM branch outside Tutor scope");}
static void (*gItemUseCB)(u8,TaskFunc);
static void StartUseItemAnim_ForgetMoveAndLearnTMorHM(u8 m,u16 item,u16 move,MainCallback cb){(void)m;(void)item;(void)move;(void)cb;assert(!"TM branch outside scope");}
static u8 CheckIfItemIsTMHMOrEvolutionStone(u16 item){(void)item;assert(!"item action outside scope");return 0;}
static u16 GetEvolutionTargetSpecies(struct Pokemon *m,int mode,u16 item){(void)m;(void)mode;(void)item;assert(!"evolution outside scope");return 0;}
static void DisplayPartyPokemonDataToTeachMove(u8 slot,u16 item,u16 tutor){op("Description:%u:%u:%u",slot,item,tutor);}
static void DisplayPartyPokemonDescriptionData(u8 slot,u8 kind){(void)slot;(void)kind;assert(!"evolution description outside scope");}
static void BeginNormalPaletteFade(u32 mask,s8 delay,u8 from,u8 to,u16 color){op("BeginFade:%u:%d:%u:%u:%u",mask,delay,from,to,color);gPaletteFade.active=1;}
static void FreePartyPointers(void){op("FreePartyPointers");}
static void UpdatePartyToFieldOrder(void){assert(!"battle-only branch");}
static void SetMainCallback2(MainCallback callback){op("SetMainCallback2");main_callback=callback;}
static void CB2_ReturnToFieldContinueScriptPlayMapMusic(void){op("CONTROLLED:fieldreturn-boundary");returned=1;main_callback=NULL;}
static void oracle_party_callback(void);
static void oracle_summary_callback(void);
static void InitPartyMenu(u8 type,u8 layout,u8 action,bool8 keep,u8 message,TaskFunc task,MainCallback callback);
static void ShowSelectMovePokemonSummaryScreen(struct Pokemon*,u8,u8,MainCallback,u16);
static void Task_HandleChooseMonInput(u8 task){(void)task;assert(!"ordinary picker is an explicit unexecuted boundary");}
static void Task_DestroyResourcesOnExit(u8 task);
static void PokeSum_TryPlayMonCry(void){op("SummaryCry");}
static void PokeSum_PrintRightPaneText(void){op("SummaryBufferRight");}
static void PokeSum_PrintBottomPaneText(void){op("SummaryBufferBottom");}
static void PokeSum_PrintAbilityDataOrMoveTypes(void){op("SummaryBufferTypes");}
static bool8 IsActiveOverworldLinkBusy(void){op("LinkBusy:0");return 0;}
static bool8 IsLinkRecvQueueAtOverworldMax(void){op("LinkQueue:0");return 0;}
static void CopyWindowToVram(u8 window,u8 mode){op("WindowCopy:%u:%u",window,mode);}
static void CopyBgTilemapBufferToVram(u8 bg){op("BgCopy:%u",bg);}
static void FillWindowPixelBuffer(u8 w,u8 color){op("WindowFill:%u:%u",w,color);}
static void AddTextPrinterParameterized4(u8 w,u8 font,u8 x,u8 y,u8 a,u8 b,const u8 *colors,u8 speed,const u8 *text){(void)a;(void)b;(void)colors;op("SummaryText:%u:%u:%u:%u:%u:%s",w,font,x,y,speed,text);}
static void Menu_RedrawCursor(u8 old,u8 next){op("YesNoCursor:%u:%u",old,next);}
static void DestroyYesNoMenu(void){op("YesNoDestroy");yes_no_open=0;}
static s8 Menu_ProcessInputNoWrapAround(void);
#include "original/prototypes.inc"
#include "original/Menu_MoveCursorNoWrapAround.c"
#include "original/Menu_ProcessInputNoWrapAround.c"
#include "original/Menu_ProcessInputNoWrapClearOnChoose.c"
#include "original/functions.inc"
static void InitPartyMenu(u8 type,u8 layout,u8 action,bool8 keep,u8 message,TaskFunc task,MainCallback callback){
 op("CONTROLLED:InitPartyMenu:%u:%u:%u:%u:%u",type,layout,action,keep,message);
 gPartyMenu.menuType=type;gPartyMenu.action=action;gPartyMenu.exitCallback=callback;if(!keep)gPartyMenu.slotId=0;
 internal.exitCallback=NULL;ResetTasks();pending_loader_task=task;loader_pending=1;gPaletteFade.active=1;main_callback=oracle_party_callback;
}
static void oracle_party_callback(void){op("CALLBACK:Party:RunTasks");RunTasks();}
static void oracle_summary_callback(void){op("CALLBACK:Summary:RunTasks");RunTasks();}
static void complete_loader(void){assert(loader_pending);op("CONTROLLED:loader-boxes-and-task");for(u8 i=0;i<gPlayerPartyCount;i++)DisplayPartyPokemonDataForMoveTutorOrEvolutionItem(i);CreateTask(pending_loader_task,0);loader_pending=0;}
static void ShowSelectMovePokemonSummaryScreen(struct Pokemon *party,u8 slot,u8 last,MainCallback cb,u16 move){
 op("CONTROLLED:SummaryLoader:%u:%u:%u",slot,last,move);ResetTasks();memset(&summary,0,sizeof(summary));summary.currentMon=party[slot];summary.mode=PSS_MODE_SELECT_MOVE;
 for(int i=0;i<4;i++)summary.moveIds[i]=party[slot].box.moves[i];summary.moveIds[4]=move;
 for(int i=0;i<8;i++)summary.windowIds[i]=(u8)i;
 sMoveSelectionCursorPos=sMoveSwapCursorPos=0;summary_return_callback=cb;main_callback=oracle_summary_callback;CreateTask(Task_InputHandler_SelectOrForgetMove,0);
}
static void Task_DestroyResourcesOnExit(u8 task){op("CONTROLLED:SummaryDestroy-deliver-next-callback");DestroyTask(task);SetMainCallback2(summary_return_callback);}
static const char *task_name(TaskFunc task){
#define T(x) if(task==x)return #x
 T(TryTutorSelectedMon);T(Task_LearnedMove);T(Task_DoLearnedMoveFanfareAfterText);T(Task_LearnNextMoveOrClosePartyMenu);T(Task_ReplaceMoveYesNo);T(Task_HandleReplaceMoveYesNoInput);T(Task_ShowSummaryScreenToForgetMove);T(Task_ReturnToPartyMenuWhileLearningMove);T(Task_PartyMenuReplaceMove);T(Task_StopLearningMoveYesNo);T(Task_HandleStopLearningMoveYesNoInput);T(Task_ClosePartyMenuAfterText);T(Task_ClosePartyMenu);T(Task_ClosePartyMenuAndSetCB2);T(Task_InputHandler_SelectOrForgetMove);T(Task_HandleChooseMonInput);
#undef T
 return "none";}
static const char *callback_name(MainCallback cb){
 if(cb==oracle_party_callback)return "controlled_Party_RunTasks";if(cb==oracle_summary_callback)return "controlled_Summary_RunTasks";
 if(cb==CB2_ShowSummaryScreenToForgetMove)return "CB2_ShowSummaryScreenToForgetMove";
 if(cb==CB2_ReturnToPartyMenuWhileLearningMove)return "CB2_ReturnToPartyMenuWhileLearningMove";
 if(cb==CB2_ReturnToFieldContinueScriptPlayMapMusic)return "controlled_fieldreturn";return "none";
}
static TaskFunc active_task(void){for(int i=0;i<16;i++)if(gTasks[i].isActive)return gTasks[i].func;return NULL;}

#include "stream_protocol.inc"
