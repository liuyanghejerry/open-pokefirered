#!/usr/bin/env python3
"""Run verbatim original TM wobble/zoom/spiral children with a task/sprite facade."""
import argparse,hashlib,json,re,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import function,COMMIT
HEAD=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef int16_t s16;typedef uint32_t u32;typedef int32_t s32;typedef int bool8;typedef int bool32;
#define TRUE 1
#define FALSE 0
#define SE_SWITCH 29
#define SE_BALL_TRAY_EXIT 61
#define SE_M_MEGA_KICK 133
#define SE_EXP_MAX 120
#define MAX_SPRITES 64
#define RGB(a,b,c) ((a)|((b)<<5)|((c)<<10))
#define ISO_RANDOMIZE1(n) ((n)*1103515245u+24691u)
struct Sprite{ s16 x,y,x2,y2; s16 data[8];void(*callback)(struct Sprite*);int active,affine;};
struct Task{ s16 data[16];uintptr_t args[16];void(*func)(u8);int active;};
struct PokemonSpecialAnimScene{u16 state,field_0002,field_0004,monSpriteY1,monSpriteY2;u8 lastCloseness;struct Sprite *monSprite,*itemIconSprite;};
static struct Sprite gSprites[64];static struct Task gTasks[8];static struct PokemonSpecialAnimScene scene;
static const u16 sAffineScales[]={256,341,426,512};static s16 gSineTable[320];
static int sSpriteTemplate_UseItem_OutwardSpiralDots;
static struct PokemonSpecialAnimScene*PSA_GetSceneWork(void){return&scene;}
static void SpriteCallbackDummy(struct Sprite*s){}
static void Task_ZoomAnim(u8);static void Task_UseItem_OutwardSpiralDots(u8);static void SpriteCallback_UseItem_OutwardSpiralDots(struct Sprite*);
static void MachineSetWobbleInit(void);static void MachineSetWobble_SetCB(struct Sprite*);static bool8 MachineSetWobbleCBIsRunning(void);static void SpriteCB_MachineSetWobble(struct Sprite*);
static void StartZoomOutAnimForUseTM(u8);static void StartMonWiggleAnim(struct PokemonSpecialAnimScene*,u8,u8,u8);static void StopMonWiggleAnim(struct PokemonSpecialAnimScene*);
static void SpriteCallback_MonSpriteWiggle(struct Sprite*);static void SetSpriteWithCloseness(struct Sprite*,u8);static bool8 IsZoomSpriteCBActive(struct Sprite*);
static void MonSpriteZoom_UpdateYPos(struct Sprite*,u8);static void ItemSpriteZoom_UpdateYPos(struct Sprite*,u8);
static void PSAScene_SeedRandomInTask(struct PokemonSpecialAnimScene*);static u16 PSAScene_RandomFromTask(u8);static bool32 IsOutwardSpiralDotsTaskRunning(void);
static u8 CreateTask(void(*f)(u8),int priority){for(int i=0;i<8;i++)if(!gTasks[i].active){memset(&gTasks[i],0,sizeof(gTasks[i]));gTasks[i].active=1;gTasks[i].func=f;return i;}__builtin_trap();}
static void DestroyTask(int id){gTasks[id].active=0;}static int FuncIsActiveTask(void(*f)(u8)){for(int i=0;i<8;i++)if(gTasks[i].active&&gTasks[i].func==f)return 1;return 0;}
static void SetWordTaskArg(int id,int arg,uintptr_t n){gTasks[id].args[arg]=n;}
static uintptr_t GetWordTaskArg(int id,int arg){return gTasks[id].args[arg];}
static void StartSpriteAffineAnim(struct Sprite*s,u8 n){s->affine=n;}
static void DestroySprite(struct Sprite*s){s->active=0;}
static u8 CreateSprite(void*t,s16 x,s16 y,int p){for(int i=2;i<64;i++)if(!gSprites[i].active){struct Sprite*s=&gSprites[i];memset(s,0,sizeof(*s));s->active=1;s->x=x;s->y=y;s->callback=SpriteCallback_UseItem_OutwardSpiralDots;return i;}return 64;}
static void PlaySE(int id){}static void BeginNormalPaletteFade(u32 a,int b,int c,int d,int e){}
static void LoadOutwardSpiralDotsGfx(void){}
static bool8 PSA_IsZoomTaskActive(void){return FuncIsActiveTask(Task_ZoomAnim);}
static bool32 IsOutwardSpiralDotsTaskRunning(void){return FuncIsActiveTask(Task_UseItem_OutwardSpiralDots);}
'''
ZOOM={'tState':'data[0]','tCurrCloseness':'data[1]','tFinalCloseness':'data[2]','tDeltaCloseness':'data[3]','tTimer':'data[4]','tDelay':'data[5]','tOff_MonSprite':'6','tHasItemSprite':'data[8]','tOff_ItemSprite':'9'}
DOT={'tState':'data[0]','tTimer':'data[1]','tActiveSprCt':'data[2]','tOff_RngState':'3','tAngle':'data[5]','tMadeSprCt':'data[6]','tsRadius':'data[0]','tsSpeed':'data[1]','tsXinit':'data[2]','tsYinit':'data[3]','tsXorig':'data[4]','tsYorig':'data[5]','tsTaskId':'data[6]'}
TAIL=r'''
int main(void){int attrs[][3]={{13,17,48},{25,19,48},{27,7,40},{20,29,8},{32,32,32}};int first=1;puts("[");
 for(int a=0;a<5;a++){
 memset(gSprites,0,sizeof(gSprites));memset(gTasks,0,sizeof(gTasks));memset(&scene,0,sizeof(scene));
 scene.monSprite=&gSprites[0];scene.itemIconSprite=&gSprites[1];scene.monSpriteY1=72;scene.monSpriteY2=attrs[a][2]+48;scene.lastCloseness=3;
 for(int i=0;i<2;i++){gSprites[i].active=1;gSprites[i].callback=SpriteCallbackDummy;gSprites[i].x=120+(i?4:0);}
 MonSpriteZoom_UpdateYPos(&gSprites[0],3);gSprites[1].data[6]=attrs[a][0];gSprites[1].data[7]=attrs[a][1];ItemSpriteZoom_UpdateYPos(&gSprites[1],3);
 int phase=0;PSA_UseTM_SetUpMachineSetWobble();
 for(int frame=0;frame<500&&phase<2;frame++){
  int running=phase==0?PSA_UseTM_RunMachineSetWobble():PSA_UseTM_RunZoomOutAnim();
  if(!running){phase++;if(phase==1)PSA_UseTM_SetUpZoomOutAnim();}
  // Both original children have priority1; earlier equal-priority tasks precede later ones.
  for(int i=0;i<8;i++)if(gTasks[i].active)gTasks[i].func(i);
  for(int i=0;i<64;i++)if(gSprites[i].active)gSprites[i].callback(&gSprites[i]);
  printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,[",first?"":",\n",a,frame,phase,scene.state,gSprites[0].affine,gSprites[0].x,gSprites[0].y,gSprites[0].x2,gSprites[1].x,gSprites[1].y,gSprites[1].x2,gSprites[1].y2);first=0;
  int any=0;for(int i=2;i<64;i++)if(gSprites[i].active){printf("%s[%d,%d]",any?",":"",gSprites[i].x,gSprites[i].y);any=1;}printf("]]");
 }
 }puts("\n]");}
'''
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/tm_learning_native/motion');a=p.parse_args();assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.decomp,text=True).strip()==COMMIT
 src=(a.decomp/'src/pokemon_special_anim_scene.c').read_text();groups=[(ZOOM,['Task_ZoomAnim','SetSpriteWithCloseness','IsZoomSpriteCBActive','GetSpriteOffsetByScale','GetYPosByScale','MonSpriteZoom_UpdateYPos','ItemSpriteZoom_UpdateYPos','StartZoomOutAnimForUseTM']),({},['StartMonWiggleAnim','StopMonWiggleAnim','SpriteCallback_MonSpriteWiggle','MachineSetWobbleInit','MachineSetWobble_SetCB','MachineSetWobbleCBIsRunning','SpriteCB_MachineSetWobble','PSA_UseTM_SetUpMachineSetWobble','PSA_UseTM_RunMachineSetWobble','PSA_UseTM_SetUpZoomOutAnim','PSA_UseTM_RunZoomOutAnim']),(DOT,['PSAScene_SeedRandomInTask','Task_UseItem_OutwardSpiralDots','PSAScene_RandomFromTask','SpriteCallback_UseItem_OutwardSpiralDots'])]
 text='';names=[]
 for macros,ns in groups:
  text+='\n'.join('#define '+n+' '+v for n,v in macros.items())+'\n';text+='\n\n'.join(function(src,n) for n in ns)+'\n';text+='\n'.join('#undef '+n for n in macros)+'\n';names+=ns
 trig=(a.decomp/'src/trig.c').read_text();sine=re.search(r'const s16 gSineTable\[\]\s*=\s*\{(.*?)\};',trig,re.S).group(1)
 a.out.mkdir(parents=True,exist_ok=True);(a.out/'original-functions.c').write_text(text)
 table=re.search(r'const s16 gSineTable\[\]\s*=\s*\{.*?\};',trig,re.S).group(0).replace('const s16 gSineTable[]','static const s16 original_sine[]')
 facade=HEAD+'\n#define Q_8_8(n) ((int)((n)*256))\n'+table+'\n#include "original-functions.c"\n'+TAIL.replace('int main(void){','int main(void){memcpy(gSineTable,original_sine,sizeof(gSineTable));')
 (a.out/'host-oracle.c').write_text(facade)
 with tempfile.TemporaryDirectory(prefix='firered-psa-motion-') as d:
  exe=Path(d)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(a.out/'host-oracle.c'),'-o',str(exe)],check=True);cases=json.loads(subprocess.check_output([str(exe)],text=True))
 (a.out/'frames.json').write_text(json.dumps(cases,separators=(',',':'))+'\n')
 (a.out/'manifest.json').write_text(json.dumps({'upstream_commit':COMMIT,'functions':names,'frames':len(cases),'source_sha256':hashlib.sha256(src.encode()).hexdigest(),'scope':'Original child task/sprite callback geometry, with successful synchronous allocations and no palette/audio emulation; attributes cover five distinct coordinate patterns.'},indent=2)+'\n');print(len(cases),'original C motion frames')
if __name__=='__main__':main()
