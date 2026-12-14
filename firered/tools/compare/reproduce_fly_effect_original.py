#!/usr/bin/env python3
"""Execute unmodified original FLY bird callbacks and sprite.c affine runner.

The host supplies sprite storage, the original sine table, and a Q24 BIOS
ObjAffineSet projection. It does not emulate the CPU, map loader or OAM DMA.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile
from reproduce_tm_field_context_original import function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;
typedef int8_t s8;typedef int16_t s16;typedef int32_t s32;typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define MALE 0
#define MAX_SPRITES 64
#define ST_OAM_AFFINE_OFF 0
#define ST_OAM_AFFINE_DOUBLE 3
#define ST_OAM_AFFINE_ON_MASK 1
#define SAFE_DIV(a,b) ((b)?(a)/(b):0)
#define sAnchorX data[6]
#define sAnchorY data[7]
#define sInitData data[0]
#define sPlayerSpriteId data[6]
#define sAnimCompleted data[7]
struct OamMatrix {s16 a,b,c,d;};
struct ObjAffineSrcData {s16 xScale,yScale;u16 rotation;};
struct Sprite {
 struct {int affineMode,matrixNum,shape,size;} oam;
 s16 x,y,x2,y2,data[8];
 int invisible,coordOffsetEnabled,affineAnimBeginning,affineAnimEnded,affineAnimPaused,anchored,animNum;
 const union AffineAnimCmd *const *affineAnims;
 void (*callback)(struct Sprite*);
};
static struct Sprite gSprites[64];
static struct OamMatrix gOamMatrices[32];
static struct AffineAnimState sAffineAnimStates[32];
static struct {int playerGender;} save,*gSaveBlock2Ptr=&save;
static void UpdateSpriteMatrixAnchorPos(struct Sprite*s,s32 x,s32 y){assert(!s->anchored);}
static void InitSpriteAffineAnim(struct Sprite*s){s->oam.matrixNum=0;memset(sAffineAnimStates,0,sizeof(sAffineAnimStates));}
static void FreeOamMatrix(int n){}
static void CalcCenterToCornerVec(struct Sprite*s,int a,int b,int c){}
static void StartSpriteAnim(struct Sprite*s,int n){s->animNum=n;}
static s16 Sin(u8 n,s16 a){return (gSineTable[n]*a)>>8;}
static s16 Cos(u8 n,s16 a){return Sin(n+64,a);}
static s32 BiosObjAffineSine(u8 angle){
 static const s32 quarter[65]={
  0,411733,823219,1234209,1644455,2053710,2461729,2868265,
  3273072,3675909,4076531,4474698,4870169,5262706,5652074,6038037,
  6420363,6798821,7173184,7543226,7908725,8269459,8625213,8975771,
  9320922,9660458,9994176,10321873,10643353,10958422,11266890,11568571,
  11863283,12150850,12431097,12703856,12968963,13226258,13475586,13716797,
  13949745,14174291,14390298,14597637,14796184,14985817,15166424,15337895,
  15500126,15653022,15796488,15930439,16054795,16169479,16274424,16369565,
  16454846,16530216,16595628,16651044,16696429,16731757,16757007,16772163,
  16777216,
 };
 u8 phase=angle&63;
 s32 v=quarter[(angle&64)==0?phase:(64-phase)];
 return angle<128?v:-v;
}
static void ObjAffineSet(struct ObjAffineSrcData*s,struct OamMatrix*d,int count,int stride){
 u8 n=(u8)(s->rotation>>8);s32 sin=BiosObjAffineSine(n),cos=BiosObjAffineSine((u8)(n+64));
 d->a=(s16)(((int64_t)cos*s->xScale)/(1<<24));d->b=(s16)(((int64_t)-sin*s->xScale)/(1<<24));
 d->c=(s16)(((int64_t)sin*s->yScale)/(1<<24));d->d=(s16)(((int64_t)cos*s->yScale)/(1<<24));
}
'''

MAIN = r'''
int main(void){
 for(int gender=0;gender<2;gender++)for(int kind=0;kind<4;kind++){
  memset(gSprites,0,sizeof(gSprites));memset(gOamMatrices,0,sizeof(gOamMatrices));
  save.playerGender=gender;struct Sprite*s=&gSprites[1];s->x=255;s->y=180;
  if(kind==0)s->callback=SpriteCB_FlyBirdLeaveBall;
  if(kind==1)StartFlyBirdReturnToBall(1);
  if(kind>=2)StartFlyBirdSwoopDown(1);
  if(kind==3){SetFlyBirdPlayerSpriteId(1,0);StartSpriteAnim(s,gender*2+2);
   DoBirdSpriteWithPlayerAffineAnim(s,1);s->callback=SpriteCB_FlyBirdWithPlayer;}
  for(int frame=0;frame<120;frame++){
   if(kind==2&&frame==18){SetFlyBirdPlayerSpriteId(1,0);StartSpriteAnim(s,gender*2+1);
    DoBirdSpriteWithPlayerAffineAnim(s,0);s->callback=SpriteCB_FlyBirdWithPlayer;}
   if(kind==3&&frame>0&&frame<=33)TryChangeBirdSprite(s);
   if(kind==3&&frame==33)SetFlyBirdPlayerSpriteId(1,64);
   s->callback(s);
   if(s->affineAnimBeginning)BeginAffineAnim(s);else ContinueAffineAnim(s);
   struct OamMatrix m=s->oam.affineMode?gOamMatrices[0]:(struct OamMatrix){256,0,0,256};
   printf("{\"gender\":%d,\"kind\":%d,\"frame\":%d,\"position\":[%d,%d,%d,%d],\"data\":[",gender,kind,frame,s->x,s->y,s->x2,s->y2);
   for(int i=0;i<8;i++)printf("%s%d",i?",":"",s->data[i]);
   printf("],\"matrix\":[%d,%d,%d,%d],\"affine\":%d,\"image\":%d,\"invisible\":%d,\"player\":[%d,%d]}\n",m.a,m.b,m.c,m.d,!!s->oam.affineMode,s->animNum,s->invisible,gSprites[0].x,gSprites[0].y);
  }
 }
}
'''

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('reference',type=Path)
    parser.add_argument('--output',type=Path,default=Path('assets/fly_field/original'))
    args=parser.parse_args();ref=args.reference;out=args.output;out.mkdir(parents=True,exist_ok=True)
    asset_dir=out.parent
    subprocess.run([str(ref/'tools/gbagfx/gbagfx'),str(ref/'graphics/field_effects/pics/bird.png'),
        str(asset_dir/'bird.4bpp')],check=True)
    colors=[tuple(map(int,line.split())) for line in (ref/'graphics/object_events/palettes/player.pal').read_text().splitlines()[3:]]
    (asset_dir/'player.pal').write_bytes(b''.join(struct.pack('<H',r//8|g//8<<5|b//8<<10) for r,g,b in colors))
    effect=(ref/'src/field_effect.c').read_text();sprite=(ref/'src/sprite.c').read_text()
    header=(ref/'include/sprite.h').read_text();trig=(ref/'src/trig.c').read_text()
    types=header[header.index('struct AffineAnimFrameCmd'):header.index('struct SpriteTemplate',header.index('struct AffineAnimFrameCmd'))]
    # This header range contains affine definitions only through AffineAnimState.
    types=types[:types.index('struct SpriteTemplate')] if 'struct SpriteTemplate' in types else types
    sine=re.search(r'const s16 gSineTable\[\]\s*=\s*\{.*?\};',trig,re.S).group(0)
    affine_names=['BeginAffineAnim','ContinueAffineAnim','AffineAnimDelay','AffineAnimCmd_loop',
        'BeginAffineAnimLoop','ContinueAffineAnimLoop','JumpToTopOfAffineAnimLoop','AffineAnimCmd_jump',
        'AffineAnimCmd_end','AffineAnimCmd_frame','CopyOamMatrix','GetSpriteMatrixNum',
        'AffineAnimStateRestartAnim','AffineAnimStateStartAnim','ApplyAffineAnimFrameAbsolute',
        'DecrementAffineAnimDelayCounter','ApplyAffineAnimFrameRelativeAndUpdateMatrix','ConvertScaleParam',
        'GetAffineAnimFrame','ApplyAffineAnimFrame','StartSpriteAffineAnim']
    bird_names=['GetFlyBirdAnimCompleted','StartFlyBirdSwoopDown','SetFlyBirdPlayerSpriteId',
        'SpriteCB_FlyBirdLeaveBall','SpriteCB_FlyBirdSwoopDown','SpriteCB_FlyBirdReturnToBall',
        'StartFlyBirdReturnToBall','DoBirdSpriteWithPlayerAffineAnim','SpriteCB_FlyBirdWithPlayer','TryChangeBirdSprite']
    functions=[function(sprite,n) for n in affine_names]+[function(effect,n) for n in bird_names]
    arrays=[]
    for start,end in [('static const union AffineAnimCmd sAffineAnim_FlyBirdLeaveBall','static void SpriteCB_FlyBirdLeaveBall(struct Sprite *sprite)\n{'),
                      ('static const union AffineAnimCmd sAffineAnim_FlyBirdOutOfMap','static void DoBirdSpriteWithPlayerAffineAnim(struct Sprite *sprite, u8 affineAnimId)\n{')]:
        arrays.append(effect[effect.index(start):effect.index(end,effect.index(start))])
    # Place original types/table before the host, after its integer typedefs.
    host=HOST.replace('#define TRUE 1',types+'\n#define Q_8_8(n) ((s16)((n)*256))\n'+sine+'\n#define TRUE 1')
    prototypes='\n'.join(f.split('{',1)[0].strip()+';' for f in functions)
    dispatch='static void (*const sAffineAnimCmdFuncs[])(u8,struct Sprite*)={AffineAnimCmd_loop,AffineAnimCmd_jump,AffineAnimCmd_end,AffineAnimCmd_frame};'
    source=host+'\n'+prototypes+'\n'+dispatch+'\n'+'\n'.join(arrays+functions)+'\n'+MAIN
    c=out/'original-functions.c';c.write_text(source)
    with tempfile.TemporaryDirectory(prefix='firered-fly-oracle-') as work:
        executable=Path(work)/'oracle'
        subprocess.run(['cc','-std=c99','-O2',str(c),'-o',str(executable)],check=True)
        trace=subprocess.check_output([str(executable)])
    (out/'bird.jsonl').write_bytes(trace)
    rows=[json.loads(line) for line in trace.splitlines()]
    # Independent source-PNG raster, using only the C callbacks' OAM/matrix.
    # The production side decodes gbagfx's packed, tiled bytes instead.
    from PIL import Image
    import numpy as np
    source=np.array(Image.open(ref/'graphics/field_effects/pics/bird.png'),dtype=np.uint8)
    pal=np.array([[*(int(v)//8*8+int(v)//32 for v in color),255] for color in colors],dtype=np.uint8);pal[0]=0
    yy,xx=np.mgrid[:160,:240]
    for row in rows:
        if row['frame'] not in [0,3,8,18,23,33,50,65,80,119]:continue
        x,y,x2,y2=row['position'];a,b,c,d=row['matrix'];dx=xx-x-x2;dy=yy-y-y2
        sx=((a*dx+b*dy)>>8)+32;sy=((c*dx+d*dy)>>8)+32
        radius=64 if row['affine'] else 32
        mask=(sx>=0)&(sx<64)&(sy>=0)&(sy<64)&(dx>=-radius)&(dx<radius)&(dy>=-radius)&(dy<radius)
        image=np.zeros((160,240,4),dtype=np.uint8)
        if not row['invisible']:image[mask]=pal[source[sy[mask]+row['image']*64,sx[mask]]]
        h=0xcbf29ce484222325
        for byte in image.tobytes():h=((h^byte)*0x100000001b3)&0xffffffffffffffff
        row['rgba_fnv1a64']=str(h)
    (out/'bird.jsonl').write_text(''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows))
    manifest={'scope':__doc__,'records':len(rows),'functions':affine_names+bird_names,
        'reference_commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ref,text=True).strip(),
        'sha256':{n:hashlib.sha256((ref/n).read_bytes()).hexdigest() for n in ['src/field_effect.c','src/sprite.c','src/trig.c','include/sprite.h']}}
    (out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    sources=['src/field_effect.c','src/sprite.c','src/data/field_effects/field_effect_objects.h',
        'graphics/field_effects/pics/bird.png','graphics/object_events/palettes/player.pal']
    (asset_dir/'source.json').write_text(json.dumps({'reference_commit':manifest['reference_commit'],
        'files':{name:hashlib.sha256((ref/name).read_bytes()).hexdigest() for name in sources}},indent=2)+'\n')
    print(json.dumps({'records':len(rows),'output':str(out)}))

if __name__=='__main__':main()
