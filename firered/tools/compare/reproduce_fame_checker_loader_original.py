#!/usr/bin/env python3
"""Original Fame loader with successful allocations and delayed background DMA.

Verbatim loader/setup functions drive resource allocation, palette loads, display
gates and map publication. Services use extracted original art, zero initial CPU
palette buffers and untinted object palettes. Window/text/sprite creation are
resource facades: this is not a loader pixel, allocation-failure or ROM timing
oracle. Register writes use the previously tested visible-scanline queue model.
"""
import argparse
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef u8 bool8; typedef void(*MainCallback)(void);
#define TRUE 1
#define FALSE 0
#define NELEMS(a) (sizeof(a)/sizeof((a)[0]))
#define BG_SCREEN_SIZE 2048
#define PLTT_SIZE_4BPP 32
#define BG_PLTT_ID(n) ((n)*16)
#define PALETTES_ALL 0xffffffff
#define SE_M_SWIFT 199
#define FCWINDOWID_LIST 0
#define FCWINDOWID_UIHELP 1
#define FCWINDOWID_MSGBOX 2
#define FCWINDOWID_ICONDESC 3
#define DISPCNT_MODE_0 0
#define DISPCNT_OBJ_1D_MAP 64
#define DISPCNT_BG_ALL_ON 0x0f00
#define DISPCNT_OBJ_ON 0x1000
#define BLDCNT_EFFECT_BLEND 64
#define BLDCNT_TGT2_BG0 0x100
#define BLDCNT_TGT2_BG1 0x200
#define BLDCNT_TGT2_BG2 0x400
#define BLDCNT_TGT2_BG3 0x800
#define BLDCNT_TGT2_OBJ 0x1000
#define BLDCNT_TGT2_BD 0x2000
#define SPRITETAG_SCROLL_INDICATORS 0x1004
#define REG_OFFSET_DISPCNT 0
#define REG_OFFSET_BG0CNT 8
#define REG_OFFSET_BG0HOFS 16
#define REG_OFFSET_BG0VOFS 18
#define REG_OFFSET_BG1CNT 10
#define REG_OFFSET_BG1HOFS 20
#define REG_OFFSET_BG1VOFS 22
#define REG_OFFSET_BG2CNT 12
#define REG_OFFSET_BG2HOFS 24
#define REG_OFFSET_BG2VOFS 26
#define REG_OFFSET_BG3CNT 14
#define REG_OFFSET_BG3HOFS 28
#define REG_OFFSET_BG3VOFS 30
#define REG_OFFSET_WIN0H 64
#define REG_OFFSET_WIN0V 68
#define REG_OFFSET_WININ 72
#define REG_OFFSET_WINOUT 74
#define REG_OFFSET_BLDCNT 80
#define REG_OFFSET_BLDALPHA 82
#define REG_OFFSET_BLDY 84
static u8 vram_bytes[98304],oam[1024]; static u16 hardware_palette[512],cpu_palette[512];
#define VRAM vram_bytes
#define VRAM_SIZE sizeof(vram_bytes)
#define OAM oam
#define OAM_SIZE sizeof(oam)
#define PLTT hardware_palette
#define PLTT_SIZE sizeof(hardware_palette)
#define DmaClearLarge16(c,p,n,b) memset(p,0,n)
#define DmaClear32(c,p,n) memset(p,0,n)
#define DmaClear16(c,p,n) memset(p,0,n)
static u16 cpu_regs[48],display_regs[48];
static struct {u8 state; MainCallback callback2,vblankCallback;} gMain;
static struct FameCheckerData {MainCallback savedCallback; u16 listMenuTopIdx; u8 listMenuCurIdx,listMenuTopIdx2,listMenuDrawnSelIdx,viewingFlavorText,numUnlockedPersons,scrollIndicatorPairTaskId;} *sFameCheckerData;
struct ListMenuItem {const u8*label; int index;}; static struct ListMenuItem *sListMenuItems;
static u16 *sBg3TilemapBuffer,*sBg1TilemapBuffer,*sBg2TilemapBuffer;
static u16 *maps[4]; static unsigned map_sizes[4],window_sizes[4];
static const unsigned map_dest[]={0xf800,0xe000,0xd800,0xf000};
static u8 gReservedSpritePaletteCount,people,icons,arrows;
struct ScrollArrowsTemplate {u8 a,b,c,d,e,f; u16 fullyUpThreshold,fullyDownThreshold,tileTag,palTag; u8 palNum;};
struct WindowTemplate {u8 width,height;};
static const int sUIBgTemplates[4],sUISpriteSheets[1],sUISpritePalettes[1];
struct Copy {const void*src; unsigned dst,size; int bg,map;};
static struct Copy copies[128]; static unsigned pending;
static void queue(const void*p,unsigned dst,unsigned size,int bg,int map){copies[pending++]=(struct Copy){p,dst,size,bg,map};}
static void process_dma(void){for(unsigned i=0;i<pending;i++)memcpy(vram_bytes+copies[i].dst,copies[i].src,copies[i].size);pending=0;}
static void SetGpuReg(unsigned r,u16 v){cpu_regs[r/2]=v;}
static void SetVBlankCallback(MainCallback cb){gMain.vblankCallback=cb;}
static void SetMainCallback2(MainCallback cb){gMain.callback2=cb;gMain.state=0;}
static void* AllocZeroed(unsigned n){return calloc(1,n);}
static void PlaySE(unsigned n){}
static void ScanlineEffect_Stop(void){} static void ResetTasks(void){}
static void ResetSpriteData(void){} static void ResetAllPicSprites(void){}
static void ResetPaletteFade(void){}
static void LoadPalette(const void*p,unsigned start,unsigned size){memcpy(cpu_palette+start,p,size);}
static void ResetBgsAndClearDma3BusyFlags(unsigned n){pending=0;}
static void InitBgsFromTemplates(unsigned n,const int*t,unsigned len){}
static void SetBgTilemapBuffer(unsigned bg,u16*p){maps[bg]=p;map_sizes[bg]=bg==1?4096:2048;}
static void ChangeBgX(unsigned bg,unsigned value,unsigned op){} static void ChangeBgY(unsigned bg,unsigned value,unsigned op){}
static void LoadBgTiles(unsigned bg,const void*p,unsigned n,unsigned base){queue(p,0xc000+base*32,n,1,-1);}
static void CopyToBgTilemapBufferRect(unsigned bg,const u16*p,unsigned x,unsigned y,unsigned w,unsigned h){memcpy(maps[bg],p,w*h*2);}
static void CopyToBgTilemapBufferRect_ChangePalette(unsigned bg,const u16*p,unsigned x,unsigned y,unsigned w,unsigned h,unsigned pal){
 for(unsigned yy=0;yy<h;yy++)for(unsigned xx=0;xx<w;xx++){unsigned dx=x+xx;maps[bg][dx/32*1024+(y+yy)*32+dx%32]=p[yy*w+xx];}
}
static bool8 IsDma3ManagerBusyWithBgCopy(void){for(unsigned i=0;i<pending;i++)if(copies[i].bg)return 1;return 0;}
static void ShowBg(unsigned bg){cpu_regs[0]|=256<<bg;}
static void CopyBgTilemapBufferToVram(unsigned bg){queue(maps[bg],map_dest[bg],map_sizes[bg],0,bg);}
static void DeactivateAllTextPrinters(void){}
static void FC_CreateListMenu(void){sFameCheckerData->numUnlockedPersons=people+1;CopyBgTilemapBufferToVram(0);}
static bool8 CreateAllFlavorTextIcons(unsigned who){icons=6;return 0;}
#define FAMECHECKER_OAK 0
static void WipeMsgBoxAndTransfer(void){CopyBgTilemapBufferToVram(0);}
static void BeginNormalPaletteFade(u32 mask,int delay,unsigned start,unsigned target,unsigned color){memset(hardware_palette,0,sizeof(hardware_palette));}
static void Task_WaitFadeOnInit(u8 task){} static u8 CreateTask(void(*fn)(u8),u8 priority){return 0;}
static void UpdateInfoBoxTilemap(u8 bg,s16 state){CopyBgTilemapBufferToVram(bg);}
static void FC_VBlankCallback(void){} static void MainCB2_FameCheckerMain(void){} static void saved_callback(void){}
'''

SERVICES = r'''
static void InitObjectEventPalettes(unsigned slot){LoadPalette(initial_object_palettes,256,sizeof(initial_object_palettes));}
static const u16* GetTextWindowPalette(unsigned n){return help_palette;}
static void InitWindows(const struct WindowTemplate*t){maps[0]=calloc(1024,2);map_sizes[0]=2048;for(int i=0;i<4;i++)window_sizes[i]=t[i].width*t[i].height*32;}
static void Setup_DrawMsgAndListBoxes(void){LoadPalette(message_palette,240,sizeof(message_palette));maps[0][0]=1;CopyBgTilemapBufferToVram(0);}
static void LoadSpriteSheets(const int*p){}
static void LoadSpritePalettes(const int*p){LoadPalette(cursor_palette,368,32);LoadPalette(ball_palette,384,32);}
static u8 AddScrollIndicatorArrowPair(const struct ScrollArrowsTemplate*t,u16*p){arrows=2;LoadPalette(arrow_palette,t->palNum*16+256,32);return 0;}
static u32 hash_palette(void){u32 h=2166136261u;for(unsigned i=0;i<512;i++){h=(h^(cpu_palette[i]&255))*16777619u;h=(h^(cpu_palette[i]>>8))*16777619u;}return h;}
static void snapshot(unsigned scenario,unsigned frame,unsigned hold,unsigned drain){
 unsigned published=0,pending_maps=0;for(unsigned bg=0;bg<4;bg++)for(unsigned i=0;i<(bg==1?4096:2048);i++)if(vram_bytes[map_dest[bg]+i]){published|=1<<bg;break;}
 for(unsigned i=0;i<pending;i++)if(copies[i].map>=0)pending_maps|=1<<copies[i].map;
 printf("%s{\"scenario\":%u,\"frame\":%u,\"hold\":%u,\"drain_only\":%u,\"people\":%u,\"stage\":%u,\"vblank\":%u,\"bg\":%u,\"obj\":%u,\"blend\":%u,\"display_bg\":%u,\"display_obj\":%u,\"display_blend\":%u,\"map_sizes\":[%u,%u,%u,%u],\"window_sizes\":[%u,%u,%u,%u],\"pending_bg\":%u,\"pending_maps\":%u,\"published_maps\":%u,\"palette_hash\":%u,\"icons\":%u,\"arrows\":%u}",scenario||frame?",":"",scenario,frame,hold,drain,people,gMain.callback2==MainCB2_FameCheckerMain?8:gMain.state,gMain.vblankCallback!=NULL,(cpu_regs[0]>>8)&15,!!(cpu_regs[0]&4096),!!(cpu_regs[40]&64),(display_regs[0]>>8)&15,!!(display_regs[0]&4096),!!(display_regs[40]&64),map_sizes[0],map_sizes[1],map_sizes[2],map_sizes[3],window_sizes[0],window_sizes[1],window_sizes[2],window_sizes[3],IsDma3ManagerBusyWithBgCopy(),pending_maps,published,hash_palette(),icons,arrows);
}
'''

TAIL = r'''
int main(void){
 puts("[");unsigned scenario=0;
 for(unsigned count=1;count<=8;count+=7)for(unsigned delay=0;delay<=3;delay++){
  memset(&gMain,0,sizeof(gMain));memset(cpu_regs,0,sizeof(cpu_regs));memset(display_regs,0,sizeof(display_regs));
  memset(vram_bytes,0,sizeof(vram_bytes));memset(cpu_palette,0,sizeof(cpu_palette));memset(maps,0,sizeof(maps));
  memset(map_sizes,0,sizeof(map_sizes));memset(window_sizes,0,sizeof(window_sizes));pending=icons=arrows=0;people=count;
  UseFameChecker(saved_callback);unsigned remaining=delay,frame=0;
  while(gMain.callback2!=MainCB2_FameCheckerMain){
   unsigned hold=gMain.state==4&&remaining>0;if(hold)remaining--;
   memcpy(display_regs,cpu_regs,sizeof(cpu_regs));if(!hold)process_dma();gMain.callback2();snapshot(scenario,frame++,hold,0);
  }
  memcpy(display_regs,cpu_regs,sizeof(cpu_regs));process_dma();snapshot(scenario,frame,0,1);
  for(unsigned bg=0;bg<4;bg++)free(maps[bg]);free(sFameCheckerData);free(sListMenuItems);scenario++;
 }
 puts("]");
}
'''


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'))
    p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original')
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.decomp,text=True).strip()==COMMIT
    data_path=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/ui-data.json'
    data=json.loads(data_path.read_text());g=data['graphics']
    def array(name,values,ctype='u16',shape=''):
        return f'static const {ctype} {name}{shape or "[]"}={{'+','.join(map(str,values))+'};\n'
    assets=array('gFameCheckerBgTiles',g['bg']['tiles'],'u8')
    assets+=array('gFameCheckerBgPals',g['bg']['palette'],shape='[2][16]')
    for name,key in [('gFameCheckerBg2Tilemap','2'),('gFameCheckerBg3Tilemap','3'),('sFameCheckerTilemap','1')]:assets+=array(name,data['maps'][key])
    for name,key in [('help_palette','help_palette'),('message_palette','message_frame'),('cursor_palette','cursor'),('ball_palette','spinning_pokeball'),('arrow_palette','scroll_arrows')]:assets+=array(name,g[key]['palette'])
    assets+=array('initial_object_palettes',[v for i in range(10) for v in g[f'initial_object_palette_{i}']['palette']])
    assets+='static const struct WindowTemplate sUIWindowTemplates[]={' + ','.join('{'+str(w['width'])+','+str(w['height'])+'}' for w in data['windows'])+'};\n'
    names=['UseFameChecker','MainCB2_LoadFameChecker','LoadUISpriteSheetsAndPalettes','FCSetup_ClearVideoRegisters','FCSetup_ResetTasksAndSpriteResources','FCSetup_TurnOnDisplay','FCSetup_ResetBGCoords','FC_CreateScrollIndicatorArrowPair']
    source=(a.decomp/'src/fame_checker.c').read_text();chunks=[function(source,n) for n in names]
    unit=HOST+assets+SERVICES+'\n'.join(c.split('{',1)[0].strip()+';' for c in chunks)+'\n'+'\n\n'.join(chunks)+TAIL
    path=a.out/'loader-host-oracle.c';path.write_text(unit)
    with tempfile.TemporaryDirectory(prefix='fame-loader-') as tmp:
        exe=Path(tmp)/'oracle';subprocess.run(['cc','-std=gnu11','-O2',str(path),'-o',str(exe)],check=True)
        rows=json.loads(subprocess.check_output([str(exe)],text=True))
    (a.out/'loader-cases.json').write_text(json.dumps(rows,indent=2)+'\n')
    manifest={'commit':COMMIT,'functions':[{'path':'src/fame_checker.c','name':n,'sha256':hashlib.sha256(c.encode()).hexdigest()} for n,c in zip(names,chunks)],'callbacks':len(rows),'scenarios':8,'scope':__doc__,'asset_sha256':hashlib.sha256(data_path.read_bytes()).hexdigest(),'facade_sha256':hashlib.sha256(unit.encode()).hexdigest()}
    (a.out/'loader-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    print(json.dumps({'callbacks':len(rows),'scenarios':8}))


if __name__=='__main__':main()
