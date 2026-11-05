
#include <stdio.h>
#include <stdint.h>
typedef uint8_t u8;typedef uint16_t u16;
#define FALSE 0
#define TRUE 1
#define A_BUTTON 1
#define B_BUTTON 2
#define JOY_NEW(n) (gMain.newKeys&(n))
#define SE_SELECT 5
#define MUS_LEVEL_UP 258
#define MOVE_NONE 0
#define MON_HAS_MAX_MOVES 65535
#define MON_ALREADY_KNOWS_MOVE 65534
#define LEARN_VIA_LEVEL_UP 0
#define LEARN_VIA_TUTOR 1
typedef void (*TaskFunc)(u8);
struct Pokemon {int unused;};
static struct Pokemon gPlayerParty[6];
static struct {TaskFunc func;} gTasks[1];
static struct {int slotId,learnMoveMethod;} gPartyMenu;
static struct {int newKeys;} gMain;
static int busy,printer,learn,target,page,removed,tried,sound,fanfare,terminal;
static int gSpecialVar_Result;
static int WaitFanfare(int stop){return !busy;}
static int IsFanfareTaskInactive(void){return !busy;}
static int IsPartyMenuTextPrinterActive(void){return printer;}
static void PlaySE(int id){sound++;}
static void PlayFanfare(int id){fanfare++;}
static void DisplayLevelUpStatsPg1(u8 task){page=1;}
static void DisplayLevelUpStatsPg2(u8 task){page=2;}
static void RemoveLevelUpStatsWindow(void){removed=1;}
static u16 MonTryLearningNewMove(struct Pokemon *m,int first){tried=first?2:1;return learn;}
static void Task_ClosePartyMenu(u8 task){terminal=10;}
static void Task_ClosePartyMenuAfterText(u8 task){}
static void Task_ReplaceMoveYesNo(u8 task){}
static void PartyMenuTryEvolution(u8 task){if(target)terminal=9;else gTasks[task].func=Task_ClosePartyMenuAfterText;}
static void DisplayMonNeedsToReplaceMove(u8 task){gTasks[task].func=Task_ReplaceMoveYesNo;}
static void Task_DisplayLevelUpStatsPg1(u8);
static void Task_DisplayLevelUpStatsPg2(u8);
static void Task_TryLearnNewMoves(u8);
static void Task_TryLearningNextMove(u8);
static void Task_TryLearningNextMoveAfterText(u8);
static void Task_DoLearnedMoveFanfareAfterText(u8);
static void Task_LearnNextMoveOrClosePartyMenu(u8);
static void DisplayMonLearnedMove(u8 task,u16 move){gTasks[task].func=Task_DoLearnedMoveFanfareAfterText;}

#include "original-functions.c"
static TaskFunc funcs[]={Task_DisplayLevelUpStatsPg1,Task_DisplayLevelUpStatsPg2,Task_TryLearnNewMoves,Task_TryLearningNextMove,Task_TryLearningNextMoveAfterText,Task_DoLearnedMoveFanfareAfterText,Task_LearnNextMoveOrClosePartyMenu,Task_ReplaceMoveYesNo,Task_ClosePartyMenuAfterText};

int main(void){int keys[]={0,1,2,3,64,128,65,130};int moves[]={0,65535,65534,10};int first=1;puts("[");
 for(int task=0;task<7;task++)for(busy=0;busy<2;busy++)for(printer=0;printer<2;printer++)for(int k=0;k<8;k++)for(int move=0;move<4;move++)for(target=0;target<2;target++){
  page=removed=tried=sound=fanfare=terminal=0;gPartyMenu.learnMoveMethod=0;gTasks[0].func=funcs[task];gMain.newKeys=keys[k];learn=moves[move];funcs[task](0);
  int next=terminal;if(!next)for(int i=0;i<9;i++)if(gTasks[0].func==funcs[i])next=i;
  printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d]",first?"":",\n",task,busy,printer,keys[k],move,target,next,page,removed,tried,sound,fanfare);first=0;
 }puts("\n]");}
