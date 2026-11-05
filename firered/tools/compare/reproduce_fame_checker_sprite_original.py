#!/usr/bin/env python3
"""Fame sprite animation and stable OAM ordering from pinned original C.

ObjAffineSet records its input rotation/scales only: no BIOS matrix/pixel claim.
SortSprites' documented read at order[-1] uses allocated facade padding, keeping
the function verbatim and avoiding host UB. Double-size affine sprites are not
used by Fame and are excluded from these sort fixtures.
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
#include <stdlib.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;
typedef int8_t s8;typedef int16_t s16;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define ST_OAM_AFFINE_ON_MASK 1
#define ST_OAM_AFFINE_DOUBLE 3
#define ST_OAM_SQUARE 0
#define ST_OAM_V_RECTANGLE 2
#define DISPLAY_HEIGHT 160
#define MAX_SPRITES 64
#define SAFE_DIV(a,b) ((b)?(a)/(b):0)
#define Q_8_8(a) ((s16)((a)*256))
'''
SERVICES = r'''
struct OamMatrix {s16 a,b,c,d;};
struct ObjAffineSrcData {s16 xScale,yScale;u16 rotation;};
struct Sprite {
 struct {u8 affineMode,matrixNum,y,priority,size,shape;u16 tileNum;}oam;
 const union AnimCmd *const *anims;const union AffineAnimCmd *const *affineAnims;void*images;
 u8 animCmdIndex,animEnded,animLoopCounter,animNum,animBeginning,animDelayCounter,usingSheet,animPaused;
 u8 affineAnimBeginning,affineAnimEnded,affineAnimPaused,anchored,subpriority;
 u16 sheetTileStart;u8 hFlip,vFlip;s16 data[8],x2,y2;
};
#define sAnchorX data[6]
#define sAnchorY data[7]
#define tState data[0]
#define tAnimNum data[1]
#define tBounceDir data[2]
#define tMultiplier data[3]
#define tFrequency data[4]
#define tSinePos data[5]
static struct Sprite gSprites[64];static u16 gSpritePriorities[64];
static u8 paddedOrder[65];
#define gSpriteOrder (paddedOrder+1)
static struct AffineAnimState sAffineAnimStates[1];static struct OamMatrix gOamMatrices[1];
static struct ObjAffineSrcData lastAffine;
static void ObjAffineSet(struct ObjAffineSrcData*src,struct OamMatrix*dst,int n,int stride){lastAffine=*src;*dst=(struct OamMatrix){0};}
static void UpdateSpriteMatrixAnchorPos(struct Sprite*s,s32 x,s32 y){abort();}
static void RequestSpriteFrameImageCopy(u16 i,u16 tile,void*images){abort();}
static void AnimCmd_loop(struct Sprite*s){abort();}
static void AffineAnimCmd_loop(u8 m,struct Sprite*s){abort();}
'''
DISPATCH = r'''
static void(*sAnimCmdFuncs[])(struct Sprite*)={AnimCmd_loop,AnimCmd_jump,AnimCmd_end,AnimCmd_frame};
static void(*sAffineAnimCmdFuncs[])(u8,struct Sprite*)={AffineAnimCmd_loop,AffineAnimCmd_jump,AffineAnimCmd_end,AffineAnimCmd_frame};
'''
TAIL = r'''
int main(void){
 const union AnimCmd*cursorAnims[]={sSelectorCursorAnim0};
 const union AffineAnimCmd*ballAnims[]={sSpinningPokeballAffineAnim0};
 struct Sprite cursor={.anims=cursorAnims,.animBeginning=1,.usingSheet=1};
 struct Sprite ball={.affineAnims=ballAnims,.affineAnimBeginning=1};ball.oam.affineMode=1;
 struct Sprite arrows[2]={0};
 for(int i=0;i<2;i++){arrows[i].tBounceDir=1;arrows[i].tMultiplier=2;arrows[i].tFrequency=i?-8:8;arrows[i].tAnimNum=i?3:2;}
 AffineAnimStateReset(0);printf("{\"animation\":[");
 for(int f=0;f<192;f++){
  if(cursor.animBeginning)BeginAnim(&cursor);else ContinueAnim(&cursor);
  if(ball.affineAnimBeginning)BeginAffineAnim(&ball);else ContinueAffineAnim(&ball);
  for(int i=0;i<2;i++)SpriteCallback_ScrollIndicatorArrow(&arrows[i]);
  printf("%s[%u,%u,%d,%d,%d,%d]",f?",":"",cursor.oam.tileNum,lastAffine.rotation>>8,arrows[0].y2,arrows[1].y2,lastAffine.xScale,lastAffine.yScale);
 }
 printf("],\"sort\":[");
 for(int i=0;i<64;i++)gSpriteOrder[i]=i;
 u32 seed=0x46c02;
 for(int f=0;f<96;f++){
  printf("%s{\"input\":[",f?",":"");
  for(int i=0;i<64;i++){
   struct Sprite*s=&gSprites[i];
   seed=seed*1664525u+1013904223u;
   s->oam.priority=i<20?(seed>>24)%3:3;s->subpriority=i<20?((seed>>22)&1)*8:255;
   // Every fourth frame deliberately ties all y coordinates, retaining prior order.
   s->oam.y=i<20?(f%4==0?34:(seed>>8)&255):160;
   printf("%s[%u,%u,%u]",i?",":"",s->oam.priority,s->subpriority,s->oam.y);
  }
  BuildSpritePriorities();SortSprites();printf("],\"order\":[");
  for(int i=0;i<64;i++)printf("%s%u",i?",":"",gSpriteOrder[i]);
  printf("]}");
 }
 puts("]}");
}
'''

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--decomp', type=Path, default=Path('/tmp/open-pokefirered-audit-reference'))
    parser.add_argument('--out', type=Path, default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original')
    args = parser.parse_args()
    ref, out = args.decomp, args.out
    out.mkdir(parents=True, exist_ok=True)
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ref,text=True).strip()==COMMIT
    header=(ref/'include/sprite.h').read_text()
    types=header[header.index('struct AnimFrameCmd'):header.index('\nenum',header.index('struct AffineAnimState'))]
    groups=[('src/sprite.c',[
        'BeginAnim','ContinueAnim','AnimCmd_frame','AnimCmd_end','AnimCmd_jump',
        'DecrementAnimDelayCounter','SetSpriteOamFlipBits','StartSpriteAnim',
        'BeginAffineAnim','ContinueAffineAnim','AffineAnimDelay','AffineAnimCmd_jump',
        'AffineAnimCmd_end','AffineAnimCmd_frame','GetSpriteMatrixNum','AffineAnimStateRestartAnim',
        'AffineAnimStateReset','ApplyAffineAnimFrameAbsolute','DecrementAffineAnimDelayCounter',
        'ApplyAffineAnimFrameRelativeAndUpdateMatrix','ConvertScaleParam','GetAffineAnimFrame',
        'ApplyAffineAnimFrame','CopyOamMatrix','BuildSpritePriorities','SortSprites']),
        ('src/menu_indicators.c',['SpriteCallback_ScrollIndicatorArrow'])]
    chunks=[]
    manifest=[]
    for path,names in groups:
        source=(ref/path).read_text()
        for name in names:
            raw=function(source,name)
            chunks.append(raw)
            manifest.append(dict(path=path,name=name,sha256=hashlib.sha256(raw.encode()).hexdigest()))
    fame=(ref/'src/fame_checker.c').read_text()
    tables='\n'.join(re.search(r'static const union \w+ '+name+r'\[\] = \{.*?\n\};',fame,re.S)[0] for name in ['sSelectorCursorAnim0','sSpinningPokeballAffineAnim0'])
    sine=re.search(r'const s16 gSineTable\[\] =\s*\{.*?\n\};',(ref/'src/trig.c').read_text(),re.S)[0]
    prototypes='\n'.join(chunk.split('{',1)[0].strip()+';' for chunk in chunks)
    unit=HOST+types+SERVICES+prototypes+DISPATCH+sine+'\n'+'\n\n'.join(chunks)+tables+TAIL
    (out/'sprite-host-oracle.c').write_text(unit)
    with tempfile.TemporaryDirectory(prefix='fame-sprite-') as tmp:
        exe=Path(tmp)/'oracle'
        subprocess.run(['cc','-std=c99','-O2',str(out/'sprite-host-oracle.c'),'-o',str(exe)],check=True)
        cases=json.loads(subprocess.check_output([str(exe)],text=True))
    (out/'sprite-cases.json').write_text(json.dumps(cases,separators=(',',':'))+'\n')
    (out/'sprite-manifest.json').write_text(json.dumps(dict(commit=COMMIT,functions=manifest,facade_sha256=hashlib.sha256(unit.encode()).hexdigest(),scope=__doc__,animation_frames=len(cases['animation']),sort_frames=len(cases['sort'])),indent=2)+'\n')
    print(len(cases['animation']),'animation frames;',len(cases['sort']),'persistent sort frames')

if __name__=='__main__':
    main()
