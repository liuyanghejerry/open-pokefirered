#!/usr/bin/env python3
"""Original HELP, CallCallbacks, VBlank interrupt and buffered GPU registers.

Uses the non-link visible-scanline SetGpuReg path and a synchronous VBlank DMA
queue. Menu text is a resource facade and the root HELP B decision is supplied;
Fame's task counter stands for an in-progress PICK slide. Not a ROM pixel oracle.
"""
import argparse, hashlib, json, re, subprocess, tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

HOST=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int16_t s16;typedef int32_t s32;typedef u8 bool8;typedef volatile u16 vu16;
typedef void(*MainCallback)(void);
#define TRUE 1
#define FALSE 0
#define NDEBUG 1
#define REVISION 0
#define OPTIONS_BUTTON_MODE_HELP 0
#define R_BUTTON 256
#define L_BUTTON 512
#define JOY_NEW(n) (gMain.newKeys&(n))
#define SE_HELP_ERROR 252
#define SE_HELP_OPEN 250
#define SE_HELP_CLOSE 251
#define TRACKS_ALL 65535
#define BG_CHAR_SIZE 0x4000
#define DMA3_16BIT 0
#define DMA_START_MASK 0
#define DMA_DREQ_ON 0
#define DMA_REPEAT 0
#define DMA_ENABLE 0
#define INTR_FLAG_VBLANK 1
#define DISPSTAT_HBLANK_INTR 16
#define DISPSTAT_VBLANK_INTR 8
#define DISPCNT_FORCED_BLANK 128
#define DISPCNT_BG0_ON 256
#define REG_OFFSET_DISPCNT 0
#define REG_OFFSET_DISPSTAT 4
#define REG_OFFSET_VCOUNT 6
#define REG_OFFSET_BG0CNT 8
#define REG_OFFSET_BG0HOFS 16
#define REG_OFFSET_BG0VOFS 18
#define REG_OFFSET_BG1HOFS 20
#define REG_OFFSET_BLDCNT 80
#define BGCNT_PRIORITY(n) (n)
#define BGCNT_CHARBASE(n) ((n)<<2)
#define BGCNT_16COLOR 0
#define BGCNT_SCREENBASE(n) ((n)<<8)
static u16 hardware[48],dma0[6],vcount;
#define REG_BASE ((uintptr_t)hardware)
#define REG_ADDR_DMA0 ((uintptr_t)dma0)
#define REG_DISPSTAT hardware[2]
#define REG_DISPCNT hardware[0]
#define REG_VCOUNT vcount
#define GPU_REG_BUF_SIZE 0x60
#define GPU_REG_BUF(offset) (*(u16 *)(&sGpuRegBuffer[offset]))
#define GPU_REG(offset) (*(vu16 *)(REG_BASE + offset))
#define EMPTY_SLOT 0xff
static u8 sGpuRegBuffer[96],sGpuRegWaitingList[96];static bool8 sGpuRegBufferLocked,sShouldSyncRegIE;static vu16 sRegIE;
static u8 vram[65536],sMapTilesBackup[16384],gDecompressionBuffer[16384],initial[16384];
static u16 palette[512];
#define PLTT ((uintptr_t)palette)
#define BG_CHAR_ADDR(n) (vram+(n)*16384)
struct HelpSystemVideoState {MainCallback savedVblankCb,savedHblankCb;u16 savedDispCnt,savedBg0Cnt,savedBg0Hofs,savedBg0Vofs,savedBldCnt;u8 savedTextColor[3],state;};
static struct HelpSystemVideoState sVideoState;
static u8 gHelpSystemEnabled=1,gHelpSystemToggleWithRButtonDisabled,gDisableHelpSystemVolumeReduce,sInHelpSystem;
static struct {u8 optionsButtonMode;} save,*gSaveBlock2Ptr=&save;
static struct {MainCallback vblankCallback,hblankCallback,callback1,callback2;u32 *vblankCounter1,vblankCounter2;u16 newKeys,intrCheck;}gMain;
static int gHelpSystemListMenu,gHelpSystemListMenuItems[52],gMPlayInfo_SE1,gMPlayInfo_SE2,gMPlayInfo_BGM;
static int gWirelessCommType,gLinkVSyncDisabled,gPcmDmaCounter,INTR_CHECK;static struct{int pcmDmaCounter;}gSoundInfo;
static const u8 gString_Help[]={255};
static struct {const void*source;void*dest;unsigned size;int fill;} copies[128];static unsigned pending;
static void RequestDma3Copy(const void*source,void*dest,unsigned size,int mode){copies[pending++]=(typeof(copies[0])){source,dest,size,0};}
static void RequestDma3Fill(int value,void*dest,unsigned size,int mode){if(value)abort();copies[pending++]=(typeof(copies[0])){0,dest,size,1};}
static void ProcessDma3Requests(void){for(unsigned i=0;i<pending;i++){if(copies[i].fill)memset(copies[i].dest,0,copies[i].size);else memcpy(copies[i].dest,copies[i].source,copies[i].size);}pending=0;}
static int cpu_x=100,main_calls,scene_vblanks;
static void SetGpuReg(u8,u16);
static void RunTasks(void){main_calls++;cpu_x+=10;SetGpuReg(REG_OFFSET_BG1HOFS,cpu_x);}
static void AnimateSprites(void){}static void BuildOamBuffer(void){}static void UpdatePaletteFade(void){}
static void LoadOam(void){scene_vblanks++;}static void ProcessSpriteCopyRequests(void){}
static void TransferPlttBuffer(void){for(int i=0;i<512;i++)palette[i]=i;}
static bool8 RunSaveFailedScreen(void){return 0;}static bool8 HelpSystem_IsSinglePlayer(void){return 1;}
static void PlaySE(int n){}static void m4aMPlayStop(void*p){}static void m4aMPlayVolumeControl(void*p,int tracks,int volume){}
static void SaveTextColors(u8*a,u8*b,u8*c){*a=2;*b=1;*c=3;}static void RestoreTextColors(u8*a,u8*b,u8*c){}
static void RfuVSync(void){}static void LinkVSync(void){}static void m4aSoundMain(void){}
static void TryReceiveLinkBattleData(void){}static void Random(void){}static void UpdateWirelessStatusIndicatorSprite(void){}
static void HS_BufferFillMapWithTile1FF(void){memset(gDecompressionBuffer,0x77,sizeof(gDecompressionBuffer));}
static void HelpSystem_FillPanel3(void){}static void HelpSystem_FillPanel2(void){}
static void HelpSystem_PrintTextInTopLeftCorner(const u8*p){}static void HS_ShowOrHideWordHELPinTopLeft(int n){}
static bool8 HelpSystem_UpdateHasntSeenIntro(void){return 0;}
static void HelpSystemSubroutine_PrintWelcomeMessage(void*a,void*b){}
static void HelpSystemSubroutine_WelcomeEndGotoMenu(void*a,void*b){}
static void HS_ShowOrHideHeaderAndFooterLines_Lighter(int n){}static void HS_ShowOrHideVerticalBlackBarsAlongSides(int n){}
static bool8 RunHelpMenuSubroutine(void*a,void*b){return !(gMain.newKeys&2);}
'''
TAIL=r'''
int main(void){
 InitGpuRegManager();vcount=0;
 for(int i=0;i<65536;i++)vram[i]=(i*37+19)&255;
 memcpy(initial,vram+0xc000,16384);
 SetGpuReg(REG_OFFSET_DISPCNT,0x1f40);SetGpuReg(REG_OFFSET_BG0CNT,0x1f02);
 SetGpuReg(REG_OFFSET_BLDCNT,0x3f40);CopyBufferedValuesToGpuRegs();
 SetGpuReg(REG_OFFSET_BG1HOFS,cpu_x);
 gMain.vblankCallback=FC_VBlankCallback;gMain.callback2=MainCB2_FameCheckerMain;
 const u16 keys[]={512,0,0,0,0,0,0,2,0,0,0,0,0};
 printf("[");
 for(unsigned f=0;f<sizeof(keys)/sizeof(keys[0]);f++){
  vcount=161;VBlankIntr();vcount=0;gMain.newKeys=keys[f];CallCallbacks();
  int blue=1;for(int i=0;i<512;i++)if(palette[i]!=sPals[15])blue=0;
  printf("%s{\"key\":%u,\"state\":%u,\"callback\":%u,\"main_calls\":%u,\"scene_vblanks\":%u,\"cpu_x\":%u,\"display_x\":%u,\"display\":%u,\"help_bg0\":%u,\"blue\":%u,\"restored\":%u,\"pending\":%u}",f?",":"",keys[f],sVideoState.state,gMain.vblankCallback!=NULL,main_calls,scene_vblanks,cpu_x,hardware[10],hardware[0],(hardware[4]&12)==12,blue,memcmp(initial,vram+0xc000,16384)==0,pending);
 }
 puts("]");
}
'''

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'))
    p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original')
    a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
    groups=[('src/help_system_util.c',['RunHelpSystemCallback','SaveCallbacks','SaveMapGPURegs','SaveMapTiles','SaveMapTextColors','RestoreCallbacks','RestoreGPURegs','RestoreMapTiles','RestoreMapTextColors','CommitTilemap']),('src/gpu_regs.c',['InitGpuRegManager','CopyBufferedValueToGpuReg','CopyBufferedValuesToGpuRegs','SetGpuReg','GetGpuReg']),('src/main.c',['CallCallbacks','VBlankIntr']),('src/fame_checker.c',['FC_VBlankCallback','MainCB2_FameCheckerMain'])]
    chunks=[];manifest=[]
    for path,names in groups:
        source=(r/path).read_text()
        for name in names:
            raw=function(source,name);chunks.append(raw);manifest.append(dict(path=path,name=name,sha256=hashlib.sha256(raw.encode()).hexdigest()))
    assets=Path(__file__).resolve().parents[2]/'assets/help'
    def array(name,path):
        raw=path.read_bytes();return 'static const u16 '+name+'[]={'+','.join(str(int.from_bytes(raw[i:i+2],'little'))for i in range(0,len(raw),2))+'};\n'
    unit=HOST+array('sPals',assets/'render_bg_palette.bin')+array('sTiles',assets/'render_bg_tiles.bin')+'\n'.join(raw.split('{',1)[0].strip()+';' for raw in chunks)+'\n'+'\n\n'.join(chunks)+TAIL
    (o/'help-host-oracle.c').write_text(unit)
    with tempfile.TemporaryDirectory(prefix='fame-help-') as tmp:
        exe=Path(tmp)/'oracle';subprocess.run(['cc','-std=gnu11','-O2',str(o/'help-host-oracle.c'),'-o',str(exe)],check=True)
        rows=json.loads(subprocess.check_output([str(exe)],text=True))
    (o/'help-cases.json').write_text(json.dumps(rows,indent=2)+'\n')
    (o/'help-manifest.json').write_text(json.dumps(dict(commit=COMMIT,functions=manifest,callbacks=len(rows),scope=__doc__,facade_sha256=hashlib.sha256(unit.encode()).hexdigest()),indent=2)+'\n')
    print(json.dumps(rows,indent=2))
if __name__=='__main__':main()
