#!/usr/bin/env python3
"""Original Seagallop menu rows, window, task initialization and destinations.

Text pointers are declared semantic handles; fonts, allocation and rendering
are service stubs. This is a menu-layout/selection oracle, not a pixel or ROM
frame oracle. Input uses the existing original-C multichoice regressions.
"""
import argparse
import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16; typedef uint8_t bool8;
#define TRUE 1
#define FALSE 0
#define FONT_NORMAL 2
#define FONTATTR_MAX_LETTER_HEIGHT 1
#define TEXT_SKIP_DRAW 255
/* ORIGINAL_MENU_CONSTANTS */
#define tIgnoreBPress data[4]
#define tWrapAround data[5]
#define tWindowId data[6]
#define tMultichoiceId data[7]
static u16 gSpecialVar_0x8004,gSpecialVar_0x8005,gSpecialVar_Result;
static u8 sDelay;
struct {s16 data[16];}gTasks[1];
static const u8 gText_Vermilion[]={0},gText_OneIsland[]={1},gText_TwoIsland[]={2},gText_ThreeIsland[]={3};
static const u8 gText_FourIsland[]={4},gText_FiveIsland[]={5},gText_SixIsland[]={6},gText_SevenIsland[]={7};
static const u8 gText_Other[]={8},gOtherText_Exit[]={9};
struct WindowTemplate {u8 left,top,width,height;};
static struct WindowTemplate window;
static int rows[6][3],num_rows,priority,cursor_pitch,cursor_count;
static struct WindowTemplate SetWindowTemplateFields(u8 bg,u8 left,u8 top,u8 width,u8 height,u8 pal,u16 base){return (struct WindowTemplate){left,top,width,height};}
static u8 AddWindow(const struct WindowTemplate *w){window=*w;return 0;}
static void PutWindowTilemap(u8 id){}
static void QL_DestroyAbortedDisplay(void){}
static bool8 QL_AvoidDisplay(void(*cb)(void)){return FALSE;}
static u8 GetMenuCursorDimensionByFont(u8 font,u8 dimension){return 8;}
static u8 GetFontAttribute(u8 font,u8 attr){return 14;}
static void SetStdWindowBorderStyle(u8 id,bool8 copy){}
static void ScheduleBgCopyTilemapToVram(u8 bg){}
static void AddTextPrinterParameterized(u8 w,u8 f,const u8 *text,u8 x,u8 y,u8 speed,void *cb){rows[num_rows][0]=*text;rows[num_rows][1]=x;rows[num_rows++][2]=y;}
static void Menu_InitCursor(u8 w,u8 f,u8 x,u8 y,u8 pitch,u8 count,u8 init){cursor_pitch=pitch;cursor_count=count;}
static void Task_MultichoiceMenu_HandleInput(u8 id){}
static u8 CreateTask(void(*fn)(u8),u8 p){priority=p;return 0;}
static void MultiChoicePrintHelpDescription(u8 id){}
'''

DRIVER = r'''
int main(void){
 puts("[");
 for(int origin=0;origin<8;origin++)for(int page=0;page<2;page++){
  gSpecialVar_0x8004=origin;gSpecialVar_0x8005=page;num_rows=0;
  DrawSeagallopDestinationMenu();
  printf("%s{\"origin\":%d,\"page\":%d,\"window\":[%d,%d,%d,%d],\"task\":[%d,%d,%d,%d,%d],\"cursor\":[%d,%d],\"unset\":%d,\"rows\":[",origin||page?",":"",origin,page,
   window.left*8,window.top*8,window.width*8,window.height*8,priority,sDelay,gTasks[0].tIgnoreBPress,gTasks[0].tWrapAround,gTasks[0].tMultichoiceId,cursor_pitch,cursor_count,gSpecialVar_Result);
  for(int i=0;i<num_rows;i++)printf("%s[%d,%d,%d]",i?",":"",rows[i][0],rows[i][1],rows[i][2]);
  printf("],\"destinations\":[");
  for(int i=0;i<=num_rows;i++){gSpecialVar_Result=i==num_rows?SCR_MENU_CANCEL:i;printf("%s%d",i?",":"",GetSelectedSeagallopDestination());}
  printf("]}");
 }
 puts("]");
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    def read(path):
        return subprocess.check_output(['git','-C',str(args.reference),'show',f'{COMMIT}:{path}'],text=True)
    source = read('src/script_menu.c')
    constants = read('include/constants/seagallop.h')
    menu_header = read('include/constants/menu.h')
    menu_constants = '\n'.join(re.search(r'^#define '+name+r'\s+[^\n]+',menu_header,re.M)[0]
        for name in ['SCR_MENU_UNSET','SCR_MENU_CANCEL','MULTICHOICE_NONE',
            'MULTICHOICE_TRADE_CENTER_COLOSSEUM','MULTICHOICE_TRADE_COLOSSEUM_CRUSH',
            'MULTICHOICE_TRADE_COLOSSEUM_2'])
    table = re.search(r'static const u8 \*const sSeagallopDestStrings\[\].*?\n};',source,re.S)[0]
    chunks = [function(source,name) for name in ['CreateWindowFromRect','CreateMCMenuInputHandlerTask',
        'DrawSeagallopDestinationMenu','GetSelectedSeagallopDestination']]
    declarations = '\n'.join(c.split('{',1)[0].strip()+';' for c in chunks)
    with tempfile.TemporaryDirectory(prefix='seagallop-menu-c-') as tmp:
        path=Path(tmp)/'oracle.c'
        path.write_text(HOST.replace('/* ORIGINAL_MENU_CONSTANTS */',menu_constants)+constants+table+'\n'+declarations+'\n'+'\n'.join(chunks)+DRIVER)
        runs=[]
        for opt in ['O0','O2']:
            binary=Path(tmp)/opt
            subprocess.run(['cc','-std=gnu11','-'+opt,'-w',str(path),'-o',str(binary)],check=True)
            runs.append(subprocess.check_output([str(binary)]))
    assert runs[0]==runs[1]
    result=dict(commit=COMMIT,scope=__doc__.strip(),O0_O2_identical=True,
        source_sha256=hashlib.sha256((constants+menu_constants+table+'\n'.join(chunks)).encode()).hexdigest(),
        task_columns=['priority','delay','ignore_b','wrap','menu_id'],cases=json.loads(runs[0]))
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.write_text(json.dumps(result,separators=(',',':'))+'\n')
    print(f'Original C: {len(result["cases"])} port/page layouts, {sum(len(c["destinations"]) for c in result["cases"])} destination answers; O0/O2 identical')


if __name__=='__main__': main()
