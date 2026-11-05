#!/usr/bin/env python3
"""Original flavor-task input precedence and ordered host effects."""
import argparse,hashlib,json,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT,function
FACADE=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef int16_t s16;typedef uint16_t u16;typedef uint64_t u64;
#define TRUE 1
#define FALSE 0
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_RIGHT 16
#define DPAD_LEFT 32
#define DPAD_UP 64
#define DPAD_DOWN 128
#define JOY_NEW(k) (keys&(k))
#define SE_SELECT 5
#define SE_M_SWAGGER2 187
#define ST_OAM_OBJ_NORMAL 0
#define ST_OAM_OBJ_BLEND 1
#define FCWINDOWID_MSGBOX 2
#define PIXEL_FILL(n) ((n)*17)
struct Task{s16 data[16];void(*func)(u8);};static struct Task gTasks[1];
struct Sprite{s16 x,y,data[8];void(*callback)(struct Sprite*);};static struct Sprite gSprites[7];
static struct {u8 spriteIds[6];}fame,*sFameCheckerData=&fame;
static u16 keys;static int printerActive;static u8 gIconDescriptionBoxIsOpen;
static int effects[64][3],count;
static void effect(int id,int a,int b){effects[count][0]=id;effects[count][1]=a;effects[count++][2]=b;}
static void Task_FlavorTextDisplayHandleInput(u8);
static void FC_MoveSelectorCursor(u8,s8,s8);
static void RunTextPrinters(void){}
static int IsTextPrinterActive(int id){return printerActive;}
static void PrintSelectedNameInBrightGreen(u8 id){effect(1,gTasks[id].data[1],0);}
static void PlaySE(int se){effect(2,se,0);}
static int SetMessageSelectorIconObjMode(u8 sprite,u8 mode){effect(3,sprite-1,mode);return gSprites[sprite].data[1]!=255;}
static void WipeMsgBoxAndTransfer(void){effect(4,0,0);}
static void SpriteCB_DestroyFlavorTextIconSelectorCursor(struct Sprite*s){}
static void UpdateIconDescriptionBoxOff(void){effect(5,0,0);gIconDescriptionBoxIsOpen=255;}
static void PlaceListMenuCursor(int active){effect(6,active,0);}
static void PrintUIHelp(u8 state){effect(7,state,0);}
static void FC_CreateScrollIndicatorArrowPair(void){effect(8,0,0);}
static void MessageBoxPrintEmptyText(void){effect(9,0,0);}
static void Task_TopMenuHandleInput(u8 id){}
static void FillWindowPixelRect(int window,int fill,int x,int y,int w,int h){effect(10,0,0);}
static void UpdateIconDescriptionBox(u8 slot){effect(11,slot,0);gIconDescriptionBoxIsOpen=1;}
#include "original-flavor-functions.c"
static u64 add(u64 h,s16 n){uint16_t v=n;h=(h^(v&255))*UINT64_C(0x100000001b3);return(h^(v>>8))*UINT64_C(0x100000001b3);}
int main(void){u64 h=UINT64_C(0xcbf29ce484222325);int bits[]={1,2,16,32,64,128};int cases=0;
 for(int slot=0;slot<6;slot++)for(int known=0;known<64;known++)for(int mask=0;mask<64;mask++)for(int busy=0;busy<2;busy++)for(int info=0;info<2;info++){
  memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));count=0;keys=0;
  for(int b=0;b<6;b++)if(mask&(1<<b))keys|=bits[b];
  for(int i=0;i<6;i++){fame.spriteIds[i]=i+1;gSprites[i+1].data[1]=(known&(1<<i))?0:255;}
  gTasks[0].func=Task_FlavorTextDisplayHandleInput;gTasks[0].data[1]=slot;gSprites[0].x=114+(slot%3)*47;gSprites[0].y=34+(slot/3)*27;
  printerActive=busy;gIconDescriptionBoxIsOpen=info?1:255;Task_FlavorTextDisplayHandleInput(0);
  h=add(h,count);for(int i=0;i<count;i++)for(int j=0;j<3;j++)h=add(h,effects[i][j]);
  h=add(h,gTasks[0].data[1]);h=add(h,gSprites[0].x);h=add(h,gSprites[0].y);h=add(h,gSprites[0].callback==SpriteCB_DestroyFlavorTextIconSelectorCursor);h=add(h,gTasks[0].func==Task_TopMenuHandleInput);h=add(h,gIconDescriptionBoxIsOpen);cases++;
 }
 printf("{\"digest\":\"%016llx\",\"cases\":%d}\n",(unsigned long long)h,cases);
}
'''
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original');a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
 raw=(r/'src/fame_checker.c').read_bytes();names=['Task_FlavorTextDisplayHandleInput','FC_MoveSelectorCursor']
 (o/'original-flavor-functions.c').write_text('\n\n'.join(function(raw.decode(),n) for n in names)+'\n');(o/'flavor-host-oracle.c').write_text(FACADE)
 with tempfile.TemporaryDirectory(prefix='fame-flavor-') as temp:
  exe=Path(temp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(o/'flavor-host-oracle.c'),'-o',str(exe)],check=True);cases=json.loads(subprocess.check_output([str(exe)],text=True))
 (o/'flavor-cases.json').write_text(json.dumps(cases,indent=2)+'\n');(o/'flavor-manifest.json').write_text(json.dumps(dict(commit=COMMIT,functions=names,source_sha256=hashlib.sha256(raw).hexdigest(),scope='All six-slot, known-mask, A/B/direction-mask, post-printer-active and info-open combinations. Ordered host calls and final cursor/callback/info state. Text execution, pixels and global scheduler are external inputs, not verified here.'),indent=2)+'\n');print(cases)
if __name__=='__main__':main()
