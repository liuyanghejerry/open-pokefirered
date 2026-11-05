#!/usr/bin/env python3
"""Original Fame input/controller, task-list scheduler and ListMenu navigation.

Start after loading. Printing activity is an explicit post-RunTextPrinters
input; allocation succeeds. Resource and printer pixel services are facades.
"""
import argparse, hashlib, json, subprocess, tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

HOST=r'''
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
'''
TAIL=r'''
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
'''

def plans(config):
    rows=[]
    def add(key=0,frames=1,busy=0): rows.extend([[key,key,busy] for _ in range(frames)])
    add(0,10)
    count=1 if config==0 else 7 if config==1 else 16
    for person in range(count):
        # Flavor panels, close/reopen during info animation, both A activity gates.
        known=0 if config==0 else (0 if person%3==0 else 2 if person%3==1 else 63) if config==1 else 63
        add(1);add(0,9)
        if known:
            add(1,busy=1);add(1,busy=0)
            for key in [16,16,128,32,64,32,17,65,130]: add(key);add(0,2)
            add(2);add(0,9)
        # Enter and leave PICK, allowing the extra terminal callback.
        add(8);add(0,28);add(1,busy=1);add(1,busy=0);add(8);add(0,28)
        add(128);add(0,2)
    # On CANCEL, backtrack and switch portraits repeatedly inside PICK.
    add(64);add(8);add(0,28)
    for _ in range(2):add(128);add(0,2);add(64);add(0,2)
    for _ in range(min(3,count-1)):add(64);add(0,2)
    add(2);add(0,28);add(4);add(2)
    return rows

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original');a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
    groups=[('src/task.c',['TaskDummy','ResetTasks','FindFirstActiveTask','InsertTask','CreateTask','DestroyTask','RunTasks','FindTaskIdByFunc']),('src/list_menu.c',['ListMenuUpdateSelectedRowIndexAndScrollOffset','ListMenuCallSelectionChangedCallback','ListMenuChangeSelection','ListMenu_ProcessInput','ListMenuGetScrollAndRow']),('src/fame_checker.c',['Task_TopMenuHandleInput','TryExitPickMode','Task_EnterPickMode','Task_ExitPickMode','Task_FlavorTextDisplayHandleInput','FC_MoveSelectorCursor','GetPickModeText','PrintSelectedNameInBrightGreen','CreateAllFlavorTextIcons','HasUnlockedAllFlavorTextsForCurrentPerson','SpriteCB_FCSpinningPokeball','FC_MoveCursorFunc','Task_SwitchToPickMode','FC_DoMoveCursor','FameCheckerGetCursorY','HandleFlavorTextModeSwitch','Task_FCOpenOrCloseInfoBox'])]
    chunks=[];manifest=[]
    for path,names in groups:
        source=(r/path).read_text()
        for name in names:
            text=function(source,name);chunks.append(text);manifest.append(dict(path=path,name=name,sha256=hashlib.sha256(text.encode()).hexdigest()))
    prototypes='\n'.join(s.split('{',1)[0].strip()+';' for s in chunks)
    unit=HOST+'\n'+prototypes+'\n'+'\n\n'.join(chunks)+TAIL
    (o/'controller-host-oracle.c').write_text(unit)
    cases=[]
    with tempfile.TemporaryDirectory(prefix='fame-controller-') as tmp:
        exe=Path(tmp)/'oracle';subprocess.run(['cc','-std=gnu11','-O2','-fno-strict-aliasing',str(o/'controller-host-oracle.c'),'-o',str(exe)],check=True)
        for config in range(3):
            for bag in [0,1]:
                inputs=plans(config);result=json.loads(subprocess.check_output([str(exe),str(config),str(bag)],input=''.join(' '.join(map(str,row))+'\n' for row in inputs),text=True));cases.append(dict(config=config,bag=bag,inputs=inputs[:len(result)],frames=result))
    (o/'controller-cases.json').write_text(json.dumps(cases,separators=(',',':'))+'\n')
    (o/'controller-manifest.json').write_text(json.dumps(dict(commit=COMMIT,functions=manifest,facade_sha256=hashlib.sha256(unit.encode()).hexdigest(),frames=sum(len(c['frames']) for c in cases),scope=__doc__),indent=2)+'\n')
    print(len(cases),'scenarios',sum(len(c['frames'])for c in cases),'callback frames')
if __name__=='__main__':main()
