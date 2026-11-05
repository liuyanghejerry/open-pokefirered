#!/usr/bin/env python3
"""Execute original Fly-map cursor handlers, including their sprite callback."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_tm_field_context_original import function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16;
#define TRUE 1
#define FALSE 0
#define MAP_WIDTH 22
#define MAP_HEIGHT 15
#define CANCEL_BUTTON_X 21
#define CANCEL_BUTTON_Y 13
#define SWITCH_BUTTON_X 21
#define SWITCH_BUTTON_Y 11
#define MAPPERM_HAS_SWITCH_BUTTON 0
#define LAYER_MAP 0
#define LAYER_DUNGEON 1
enum {MAP_INPUT_NONE,MAP_INPUT_MOVE_START,MAP_INPUT_MOVE_CONT,MAP_INPUT_MOVE_END,
 MAP_INPUT_A_BUTTON,MAP_INPUT_SWITCH,MAP_INPUT_CANCEL};
enum {A_BUTTON=1,B_BUTTON=2,SELECT_BUTTON=4,START_BUTTON=8,DPAD_RIGHT=16,
 DPAD_LEFT=32,DPAD_UP=64,DPAD_DOWN=128,SE_M_HYPER_BEAM2=240};
static int held,new,rept;
#define JOY_HELD(k) (held&(k))
#define JOY_NEW(k) (new&(k))
#define JOY_REPT(k) (rept&(k))
struct Sprite {s16 x,y;};
struct Cursor {s16 x,y;u16 spriteX,spriteY;s16 horizontalMove,verticalMove;
 u16 moveCounter;u8 snapId;u8(*inputHandler)(void);u16 selectedMapsec,
 selectedMapsecType,selectedDungeonType;struct Sprite *sprite;};
static struct Cursor cursor,*sMapCursor=&cursor;
static struct {void(*savedCallback)(void);} region,*sRegionMap=&region;
static struct Sprite sprite;
static void CB2_ReturnToField(void){}
static void PlaySE(int n){}
static int GetRegionMapPermission(int attr){return FALSE;}
static int GetSelectedRegionMap(void){return 0;}
static int GetRegionMapPlayerIsOn(void){return 0;}
static int GetPlayerIconX(void){return 7;}
static int GetPlayerIconY(void){return 6;}
static int GetSelectedMapSection(int region,int layer,int y,int x){return y*22+x;}
static int GetMapsecType(int s){return 1;}
static int GetDungeonMapsecType(int s){return 1;}
static void SnapToIconOrButton(void);
static u8 HandleRegionMapInput(void);
static u8 MoveMapCursor(void);
#include "original-cursor.c"
static void sample(int reset,int x,int y,int h,int n,int r){
 if(reset){cursor=(struct Cursor){.x=x,.y=y,.sprite=&sprite,
   .inputHandler=HandleRegionMapInput};sprite=(struct Sprite){x*8+36,y*8+36};}
 held=h;new=n;rept=r;
 int event=cursor.inputHandler();SpriteCB_MapCursor(&sprite);
 int16_t row[16]={reset,x,y,h,n,r,event,cursor.x,cursor.y,sprite.x,sprite.y,
  cursor.horizontalMove,cursor.verticalMove,cursor.moveCounter,
  cursor.inputHandler==MoveMapCursor,cursor.snapId};
 fwrite(row,sizeof(row),1,stdout);
}
int main(void){
 // All grid cells, all directional combinations, and A/B/START precedence.
 int keys[5]={0,1,2,3,8};
 for(int y=0;y<15;y++)for(int x=0;x<22;x++)for(int d=0;d<16;d++)for(int k=0;k<5;k++)
  sample(1,x,y,(d<<4)|keys[k],keys[k],keys[k]);
 // Persistent traces exercise the four sprite steps and fifth task callback.
 uint32_t seed=0x4f4c5946;
 sample(1,7,6,0,0,0);
 for(int i=0;i<4096;i++){
  seed=seed*1664525+1013904223;int d=1<<((seed>>28)&3);
  int n=(seed>>16)%19==0?1:((seed>>16)%23==0?2:0);
  sample(0,0,0,d<<4,n,((seed>>8)%29==0)?8:n);
 }
 return 0;
}
'''

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--source',type=Path,required=True)
    p.add_argument('--output',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fly_map_native/original')
    args=p.parse_args();args.output.mkdir(parents=True,exist_ok=True)
    source=(args.source/'src/region_map.c').read_text()
    functions=['SpriteCB_MapCursor','HandleRegionMapInput','MoveMapCursor','SnapToIconOrButton']
    original='\n\n'.join(function(source,name) for name in functions)+'\n'
    (args.output/'original-cursor.c').write_text(original)
    (args.output/'host-cursor.c').write_text(HOST)
    with tempfile.TemporaryDirectory(prefix='fly-cursor-') as tmp:
        exe=Path(tmp)/'oracle'
        subprocess.run(['cc','-std=c99','-O2',str(args.output/'host-cursor.c'),'-o',str(exe)],check=True)
        result=subprocess.check_output([str(exe)])
    assert len(result)%32==0
    (args.output/'cursor-cases.bin').write_bytes(result)
    (args.output/'cursor-manifest.json').write_text(json.dumps({
        'source':'src/region_map.c','source_sha256':hashlib.sha256(source.encode()).hexdigest(),
        'functions':functions,'records':len(result)//32,'record_i16':['reset','x','y','held','new','repeat','event','x_after','y_after','sprite_x','sprite_y','dx','dy','remaining','moving','snap'],
        'scope':'Original cursor task and SpriteCB with FLY permissions (no switch button); host mocks section queries, not rendering or Fly field effects.',
    },indent=2)+'\n')
    print(len(result)//32,'original C cursor callbacks')

if __name__=='__main__':main()
