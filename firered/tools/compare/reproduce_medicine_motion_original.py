#!/usr/bin/env python3
"""Execute original item-use children, zoom, outward dots and affine interpreter."""
import argparse,hashlib,json,re,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import function,COMMIT
from reproduce_tm_learning_motion_original import ZOOM
HEAD=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef int bool8;typedef int bool32;
#define TRUE 1
#define FALSE 0
#define MAX_SPRITES 64
#define SE_BALL_TRAY_EXIT 109
#define SE_M_SWAGGER2 187
#define SE_M_MILK_DRINK 218
#define SE_M_REVERSAL 210
#define ST_OAM_AFFINE_ON_MASK 1
#define SAFE_DIV(a,b) ((b)?(a)/(b):0)
#define AFFINEANIMCMD_FRAME(x,y,r,d) {.frame={x,y,r,d}}
#define AFFINEANIMCMD_END {.type=32767}
struct AffineAnimFrameCmd {s16 xScale,yScale;u8 rotation,duration;};
union AffineAnimCmd {s16 type;struct AffineAnimFrameCmd frame;};
struct OamMatrix {s16 a,b,c,d;};struct ObjAffineSrcData {s16 xScale,yScale;u16 rotation;};
struct Sprite {s16 x,y,x2,y2,data[8];void(*callback)(struct Sprite*);int active,invisible,affineAnimBeginning,affineAnimEnded,affineAnimPaused,anchored,sAnchorX,sAnchorY;struct{int affineMode;u8 matrixNum;}oam;const union AffineAnimCmd*const*affineAnims;};
struct Task {s16 data[16];uintptr_t args[16];void(*func)(u8);int active;};
static struct {u8 animNum,animCmdIndex,delayCounter,loopCounter;s16 xScale,yScale,rotation;}sAffineAnimStates[2];
struct PokemonSpecialAnimScene {u16 monSpriteY1,monSpriteY2;u8 lastCloseness;struct Sprite*monSprite;};
static struct Sprite gSprites[64];static struct Task gTasks[8];static struct PokemonSpecialAnimScene scene;
static const u16 sAffineScales[]={256,341,426,512};static int sSpriteTemplate_UseItem_OutwardSpiralDots;
static struct PokemonSpecialAnimScene*PSA_GetSceneWork(void){return &scene;}
static void SpriteCallbackDummy(struct Sprite*s){}
static void Task_ZoomAnim(u8);static void SetSpriteWithCloseness(struct Sprite*,u8);static bool8 IsZoomSpriteCBActive(struct Sprite*);
static void MonSpriteZoom_UpdateYPos(struct Sprite*,u8);static void ItemSpriteZoom_UpdateYPos(struct Sprite*,u8);
static void Task_ItemUseOnMonAnim(u8);static void CreateSprites_UseItem_OutwardSpiralDots(u8,s16*,struct Sprite*);static void SpriteCB_OutwardSpiralDots(struct Sprite*);
static u8 CreateTask(void(*f)(u8),int priority){int i=f==Task_ItemUseOnMonAnim?0:1;memset(&gTasks[i],0,sizeof(gTasks[i]));gTasks[i].func=f;gTasks[i].active=1;return i;}
static void DestroyTask(int id){gTasks[id].active=0;}static int FuncIsActiveTask(void(*f)(u8)){for(int i=0;i<8;i++)if(gTasks[i].active&&gTasks[i].func==f)return 1;return 0;}
static void SetWordTaskArg(int id,int arg,uintptr_t n){gTasks[id].args[arg]=n;}static uintptr_t GetWordTaskArg(int id,int arg){return gTasks[id].args[arg];}
static u8 CreateSprite(void*t,s16 x,s16 y,int p){for(int i=2;i<64;i++)if(!gSprites[i].active){struct Sprite*s=&gSprites[i];memset(s,0,sizeof(*s));s->active=1;s->x=x;s->y=y;return i;}return 64;}
static void DestroySprite(struct Sprite*s){s->active=0;}static void StartSpriteAnim(struct Sprite*s,u8 n){}
static void LoadOutwardSpiralDotsGfx(void){}static void PlaySE(int n){}
static void BeginNormalPaletteFade(u32 mask,int d,int from,int to,int color){}static void BlendPalettes(u32 mask,int n,int color){}
static int IndexOfSpritePaletteTag(int tag){return tag;}
static void ObjAffineSet(struct ObjAffineSrcData*s,struct OamMatrix*d,int n,int step){}static void CopyOamMatrix(u8 i,struct OamMatrix*m){}
static void UpdateSpriteMatrixAnchorPos(struct Sprite*s,s32 x,s32 y){}
void ApplyAffineAnimFrame(u8,struct AffineAnimFrameCmd*);void ApplyAffineAnimFrameRelativeAndUpdateMatrix(u8,struct AffineAnimFrameCmd*);
void GetAffineAnimFrame(u8,struct Sprite*,struct AffineAnimFrameCmd*);void AffineAnimStateRestartAnim(u8);u8 GetSpriteMatrixNum(struct Sprite*);void AffineAnimDelay(u8,struct Sprite*);
void AffineAnimCmd_frame(u8,struct Sprite*);void AffineAnimCmd_end(u8,struct Sprite*);bool8 DecrementAffineAnimDelayCounter(struct Sprite*,u8);s16 ConvertScaleParam(s16);
static void unused(u8 n,struct Sprite*s){__builtin_trap();}
static void(*sAffineAnimCmdFuncs[])(u8,struct Sprite*)={unused,unused,AffineAnimCmd_end,AffineAnimCmd_frame};
'''
ITEM={'tState':'data[0]','tTimer':'data[1]','tCloseness':'data[2]','tYpos':'data[3]','tOff_ItemSprite':'4','tData6':'data[6]','tData7':'data[7]','tActiveSprCt':'data[8]','tBlendColor':'data[9]','tTimerReset':'data[10]','tSuppressDots':'data[11]'}
TAIL=r'''
int main(void){int attrs[][3]={{15,34,48},{30,35,8},{20,29,40}};int first=1;puts("[");
for(int a=0;a<3;a++)for(int close=0;close<4;close++){
 memset(gSprites,0,sizeof(gSprites));memset(gTasks,0,sizeof(gTasks));memset(sAffineAnimStates,0,sizeof(sAffineAnimStates));memset(&scene,0,sizeof(scene));
 scene.monSprite=&gSprites[0];scene.monSpriteY1=72;scene.monSpriteY2=attrs[a][2]+48;
 for(int i=0;i<2;i++){struct Sprite*s=&gSprites[i];s->active=1;s->x=120+(i?4:0);s->y=72;s->callback=SpriteCallbackDummy;s->oam.affineMode=1;s->oam.matrixNum=i;s->affineAnims=sAffineAnimTable_Zoom;StartSpriteAffineAnim(s,0);}
 gSprites[1].invisible=1;gSprites[1].data[6]=attrs[a][0];gSprites[1].data[7]=attrs[a][1];int phase=0;
 PSA_SetUpZoomAnim(close);
 for(int frame=0;frame<300;frame++){
  if(phase==0&&!FuncIsActiveTask(Task_ZoomAnim)){phase=1;ItemSpriteZoom_UpdateYPos(&gSprites[1],close);StartSpriteAffineAnim(&gSprites[1],close);int id=CreateTask(Task_ItemUseOnMonAnim,2);SetWordTaskArg(id,4,(uintptr_t)&gSprites[1]);gTasks[id].data[2]=close;gTasks[id].data[6]=1;gTasks[id].data[9]=32767;}
  else if(phase==1&&!FuncIsActiveTask(Task_ItemUseOnMonAnim)){phase=2;PSA_SetUpZoomAnim(0);}
  else if(phase==2&&!FuncIsActiveTask(Task_ZoomAnim))break;
  for(int i=0;i<8;i++)if(gTasks[i].active)gTasks[i].func(i);
  for(int i=0;i<64;i++)if(gSprites[i].active){gSprites[i].callback(&gSprites[i]);if(i<2){if(gSprites[i].affineAnimBeginning)BeginAffineAnim(&gSprites[i]);else ContinueAffineAnim(&gSprites[i]);}}
  struct Sprite*it=&gSprites[1];printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,[",first?"":",\n",a,close,frame,phase,scene.monSprite->y,sAffineAnimStates[0].animNum,it->x+it->x2,it->y+it->y2,!it->invisible,FuncIsActiveTask(Task_ItemUseOnMonAnim),sAffineAnimStates[1].xScale,it->affineAnimEnded);first=0;
  int any=0;for(int i=2;i<64;i++)if(gSprites[i].active){struct Sprite*s=&gSprites[i];printf("%s[%d,%d,%d,%d,%d]",any?",":"",s->x+s->x2,s->y+s->y2,s->data[0],s->data[1],s->data[2]);any=1;}printf("]]");
 }
}puts("\n]");}
'''
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/medicine_native/motion');a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
 src=(r/'src/pokemon_special_anim_scene.c').read_text();spr=(r/'src/sprite.c').read_text();trig=(r/'src/trig.c').read_text()
 affine=['GetSpriteMatrixNum','AffineAnimStateRestartAnim','AffineAnimStateStartAnim','ApplyAffineAnimFrameAbsolute','DecrementAffineAnimDelayCounter','ApplyAffineAnimFrameRelativeAndUpdateMatrix','ConvertScaleParam','GetAffineAnimFrame','ApplyAffineAnimFrame','StartSpriteAffineAnim','BeginAffineAnim','ContinueAffineAnim','AffineAnimDelay','AffineAnimCmd_end','AffineAnimCmd_frame']
 groups=[(ZOOM,['PSA_SetUpZoomAnim','Task_ZoomAnim','SetSpriteWithCloseness','IsZoomSpriteCBActive','GetSpriteOffsetByScale','GetYPosByScale','MonSpriteZoom_UpdateYPos','ItemSpriteZoom_UpdateYPos']),(ITEM,['Task_ItemUseOnMonAnim','CreateSprites_UseItem_OutwardSpiralDots','SpriteCB_OutwardSpiralDots'])]
 text='\n\n'.join(function(spr,n) for n in affine)+'\n';names=list(affine)
 for macros,ns in groups:
  text+='\n'.join('#define '+n+' '+v for n,v in macros.items())+'\n'+'\n\n'.join(function(src,n) for n in ns)+'\n'+'\n'.join('#undef '+n for n in macros)+'\n';names+=ns
 arrays='\n'.join(re.search(r'static const union AffineAnimCmd '+re.escape(n)+r'\[\].*?\n\};',src,re.S)[0] for n in ['sAffineAnim_Zoom_'+str(i) for i in range(4)]+['sAffineAnim_ItemZoom_'+str(i) for i in range(4)])
 for table in ['Zoom','ItemZoom']:arrays+='\nstatic const union AffineAnimCmd*const sAffineAnimTable_'+table+'[]={'+','.join('sAffineAnim_'+table+'_'+str(i) for i in range(4))+'};\n'
 sine=re.search(r'const s16 gSineTable\[\]\s*=\s*\{.*?\};',trig,re.S)[0]
 (o/'original-functions.c').write_text(text);(o/'host-oracle.c').write_text(HEAD+'\n#define Q_8_8(n) ((int)((n)*256))\n'+sine+'\n'+arrays+'\n#include "original-functions.c"\n'+TAIL)
 with tempfile.TemporaryDirectory(prefix='firered-medicine-motion-')as d:
  exe=Path(d)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(o/'host-oracle.c'),'-o',str(exe)],check=True);rows=json.loads(subprocess.check_output([str(exe)],text=True))
 (o/'frames.json').write_text(json.dumps(rows,separators=(',',':'))+'\n')
 (o/'manifest.json').write_text(json.dumps({'upstream_commit':COMMIT,'functions':names,'frames':len(rows),'source_sha256':{n:hashlib.sha256((r/n).read_bytes()).hexdigest()for n in ['src/pokemon_special_anim_scene.c','src/sprite.c','src/trig.c']},'scope':'Original zoom/item child tasks, dot sprite callbacks and affine command interpreter. Successful allocation and explicit task ordering; palette/audio calls and BIOS matrix calculation are facades, not pixel or audio proof.'},indent=2)+'\n');print(len(rows),'original C medicine motion frames')
if __name__=='__main__':main()
