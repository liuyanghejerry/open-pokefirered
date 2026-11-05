#!/usr/bin/env python3
"""Original ShowMon C task/sprite/BG-map oracle (indoor and outdoor)."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_flash_original import function

SHIM = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int16_t s16;
typedef u8 bool8;typedef u16 bool16;
typedef void (*IntrCallback)(void);typedef void (*TaskFunc)(u8);
#define TRUE 1
#define FALSE 0
struct Task {s16 data[16];};static struct Task gTasks[16];
struct Sprite {void (*callback)(struct Sprite *);struct {u8 priority;}oam;s16 x,y,data[8];};
static struct Sprite gSprites[64];
static u8 vram[0x18000];
#define VRAM ((uintptr_t)vram)
#define CpuCopy16(src,dest,size) memcpy(dest,src,size)
#define CpuFill32(value,dest,size) memset(dest,value,size)
#define BG_PLTT_ID(n) ((n)*16)
#define WIN_RANGE(a,b) (((a)<<8)|(b))
#define WININ_WIN0_BG_ALL 15
#define WININ_WIN0_OBJ 16
#define WININ_WIN0_CLR 32
#define WININ_WIN1_BG0 256
#define WININ_WIN1_OBJ 4096
#define WINOUT_WIN01_BG1 2
#define WINOUT_WIN01_BG2 4
#define WINOUT_WIN01_BG3 8
#define WINOUT_WIN01_OBJ 16
#define WINOUT_WIN01_CLR 32
#define FLDEFF_FIELD_MOVE_SHOW_MON 6
#define CRY_VOLUME_RS 120
#define CRY_PRIORITY_NORMAL 10
enum {REG_OFFSET_BG0CNT,REG_OFFSET_BG0HOFS,REG_OFFSET_BG0VOFS,REG_OFFSET_WININ,
REG_OFFSET_WINOUT,REG_OFFSET_WIN0H,REG_OFFSET_WIN0V,REG_OFFSET_WIN1H,REG_OFFSET_WIN1V};
static u16 regs[16];static int active,cries;
static void base_vblank(void) {}
static struct {IntrCallback vblankCallback;}gMain={base_vblank};
static void SetGpuReg(u8 reg,u16 value){regs[reg]=value;}
static u16 GetGpuReg(u8 reg){return regs[reg];}
static void SetVBlankCallback(IntrCallback cb){gMain.vblankCallback=cb;}
// Store/load callback pointers use the same original save/restore boundary;
// a host pointer cannot fit in the original two halfwords.
#define StoreWordInTwoHalfwords(out,value) ((void)0)
#define LoadWordFromTwoHalfwords(in,out) (*(IntrCallback *)(void *)(out)=base_vblank)
static void LoadPalette(const void *p,int at,int size){(void)p;(void)at;(void)size;}
static void ChangeBgX(int bg,int x,int mode){(void)bg;(void)mode;regs[REG_OFFSET_BG0HOFS]=x;}
static void ChangeBgY(int bg,int y,int mode){(void)bg;(void)mode;regs[REG_OFFSET_BG0VOFS]=y;}
static void Menu_LoadStdPal(void){}
static void FreeResourcesAndDestroySprite(struct Sprite *s,int id){(void)s;(void)id;}
static void FieldEffectActiveListRemove(int effect){(void)effect;}
static void DestroyTask(int task){(void)task;active=0;}
static int FindTaskIdByFunc(TaskFunc fn){(void)fn;return 0;}
static void SpriteCallbackDummy(struct Sprite *sprite){(void)sprite;}
static u8 CreateMonSprite_FieldMove(u32 species,u32 ot,u32 personality,int x,int y,int subpriority){
    (void)species;(void)ot;(void)personality;(void)subpriority;gSprites[0].x=x;gSprites[0].y=y;return 0;
}
static void PlayCry_Normal(int species,int pan){(void)species;(void)pan;cries++;}
static void PlayCry_NormalNoDucking(int species,int pan,int volume,int priority){
    (void)volume;(void)priority;PlayCry_Normal(species,pan);
}
static const u16 sFieldMoveStreaksOutdoors_Gfx[256]={0},sFieldMoveStreaksOutdoors_Pal[16]={0};
static const u16 sFieldMoveStreaksIndoors_Gfx[64]={0},sFieldMoveStreaksIndoors_Pal[16]={0};
'''
DRIVER=r'''
static void word(u32 v){for(int i=0;i<4;i++)putchar((v>>(i*8))&255);}
static u32 hash(const u8 *bytes,int n){u32 h=2166136261u;for(int i=0;i<n;i++)h=(h^bytes[i])*16777619u;return h;}
int main(void){
    fwrite("SHOWM001",1,8,stdout);
    for(int indoor=0;indoor<2;indoor++){
        memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));
        memset(regs,0,sizeof(regs));memset(vram,0,sizeof(vram));regs[REG_OFFSET_BG0CNT]=0x100;
        active=1;cries=0;gMain.vblankCallback=base_vblank;
        InitFieldMoveMonSprite(43,0x12345678,0x98765432);
        for(int frame=0;frame<130;frame++){
            gMain.vblankCallback();
            if(active){if(indoor)Task_ShowMon_Indoors(0);else Task_ShowMon_Outdoors(0);}
            if(active)gSprites[0].callback(&gSprites[0]);
            for(int i=0;i<6;i++)word((u32)(int32_t)gTasks[0].data[i]);
            word(gSprites[0].callback==SpriteCallbackDummy?0:gSprites[0].callback==SpriteCB_FieldMoveMonSlideOnscreen?1:gSprites[0].callback==SpriteCB_FieldMoveMonWaitAfterCry?2:3);
            word((u32)(int32_t)gSprites[0].x);word(gSprites[0].data[1]);word(gSprites[0].data[7]);
            word(cries);word(active);word(hash(vram+0x800,0x800));
        }
    }
    return 0;
}
'''

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('original',type=Path)
    parser.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/flash_native')
    args=parser.parse_args()
    path=args.original/'src/field_effect.c';source=path.read_text()
    names=[f'ShowMonEffect_{kind}_{i}' for kind in ('Outdoors','Indoors') for i in range(1,8)]
    names+=['Task_ShowMon_Outdoors','Task_ShowMon_Indoors','VBlankCB_ShowMonEffect_Outdoors','VBlankCB_ShowMonEffect_Indoors',
            'LoadFieldMoveStreaksTilemapToVram','AnimateIndoorShowMonBg','SlideIndoorBannerOnscreen','SlideIndoorBannerOffscreen',
            'InitFieldMoveMonSprite','SpriteCB_FieldMoveMonSlideOnscreen','SpriteCB_FieldMoveMonWaitAfterCry','SpriteCB_FieldMoveMonSlideOffscreen']
    bodies=[function(source,name) for name in names]
    code=SHIM+'\n'.join(body[:body.index('{')].strip()+';' for body in bodies)+'\n'
    asset_hashes={}
    for kind in ('Outdoors','Indoors'):
        asset=args.original/f'graphics/field_effects/pics/field_move_streaks_{kind.lower()}.bin'
        raw=asset.read_bytes();asset_hashes[str(asset.relative_to(args.original))]=hashlib.sha256(raw).hexdigest()
        words=[int.from_bytes(raw[i:i+2],'little') for i in range(0,len(raw),2)]
        code+=f'static const u16 sFieldMoveStreaks{kind}_Tilemap[]={{'+','.join(map(str,words))+'};\n'
        at=source.index(f'static void (*const sShowMon{kind}EffectFuncs[]')
        code+=source[at:source.index('};',at)+2]+'\n'
    code+='\n'.join(bodies)+DRIVER
    with tempfile.TemporaryDirectory(prefix='firered-show-mon-') as tmp:
        c=Path(tmp)/'original.c';binary=Path(tmp)/'original';c.write_text(code)
        subprocess.run(['cc','-std=gnu99','-O2',str(c),'-o',str(binary)],check=True)
        result=subprocess.check_output([str(binary)])
    args.out.mkdir(parents=True,exist_ok=True)
    (args.out/'show-mon.bin').write_bytes(result)
    (args.out/'show-mon-provenance.json').write_text(json.dumps({
        'original_commit':subprocess.check_output(['git','-C',str(args.original),'rev-parse','HEAD'],text=True).strip(),
        'source_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'assets_sha256':asset_hashes,
        'harness_sha256':hashlib.sha256(code.encode()).hexdigest(),'fixture_sha256':hashlib.sha256(result).hexdigest(),
        'cases':2,'frames_per_case':130,'snapshot_words':['data0','data1','data2','data3','data4','data5','spriteCallback','x','hold','done','cries','active','tilemapHash'],
        'scope':'Verbatim original task and sprite functions plus original tilemaps. GPU register buffer, callbacks and memory-copy leaves modeled; graphics/palette uploads and ROM pixel composition are not covered.'
    },indent=2)+'\n')
    print('wrote',len(result),'bytes',hashlib.sha256(result).hexdigest())

if __name__=='__main__':main()
