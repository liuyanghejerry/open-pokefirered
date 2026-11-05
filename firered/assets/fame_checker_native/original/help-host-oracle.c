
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
static const u16 sPals[]={25056,32767,12684,26458,1084,11262,1636,19410,25926,31508,0,30505,28322,15648,22944,25056};
static const u16 sTiles[]={56797,56797,56797,56797,52428,52428,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,65535,61166,61166,56797,56797,56797,56797,43690,43690,43690,43690,43690,43690,43690,43690,43690,43690,43690,43690,43690,43690,43690,43690,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,56797,56797,56797,56797,52428,52428,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,61166,56797,56797,56797,56797,17476,17476,17476,17476,17472,1092,17472,1092,17408,68,17408,68,16384,4,16384,4,16384,4,16384,4,17408,68,17408,68,17472,1092,17472,1092,17476,17476,17476,17476,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0};
u8 RunHelpSystemCallback(void);
void SaveCallbacks(void);
void SaveMapGPURegs(void);
void SaveMapTiles(void);
void SaveMapTextColors(void);
void RestoreCallbacks(void);
void RestoreGPURegs(void);
void RestoreMapTiles(void);
void RestoreMapTextColors(void);
void CommitTilemap(void);
void InitGpuRegManager(void);
static void CopyBufferedValueToGpuReg(u8 regOffset);
void CopyBufferedValuesToGpuRegs(void);
void SetGpuReg(u8 regOffset, u16 value);
u16 GetGpuReg(u8 regOffset);
static void CallCallbacks(void);
static void VBlankIntr(void);
static void FC_VBlankCallback(void);
static void MainCB2_FameCheckerMain(void);
u8 RunHelpSystemCallback(void)
{
    s32 i;

    switch (sVideoState.state)
    {
    case 0:
        sInHelpSystem = 0;
        if (gSaveBlock2Ptr->optionsButtonMode != OPTIONS_BUTTON_MODE_HELP)
            return 0;
        if (JOY_NEW(R_BUTTON) && gHelpSystemToggleWithRButtonDisabled == TRUE)
            return 0;
        if (JOY_NEW(L_BUTTON | R_BUTTON))
        {
            if (!HelpSystem_IsSinglePlayer() || !gHelpSystemEnabled)
            {
                PlaySE(SE_HELP_ERROR);
                return 0;
            }
            m4aMPlayStop(&gMPlayInfo_SE1);
            m4aMPlayStop(&gMPlayInfo_SE2);
            PlaySE(SE_HELP_OPEN);
            if (!gDisableHelpSystemVolumeReduce)
                m4aMPlayVolumeControl(&gMPlayInfo_BGM, TRACKS_ALL, 0x80);
            SaveCallbacks();
            sInHelpSystem = 1;
            sVideoState.state = 1;
        }
        break;
    case 1:
        SaveMapTiles();
        SaveMapGPURegs();
        SaveMapTextColors();
        (*(vu16 *)PLTT) = sPals[15];
        SetGpuReg(REG_OFFSET_DISPCNT, 0);
        sVideoState.state = 2;
        break;
    case 2:
        RequestDma3Fill(0, (void *)BG_CHAR_ADDR(3), BG_CHAR_SIZE, DMA3_16BIT);
        RequestDma3Copy(sPals, (void *)PLTT, sizeof(sPals), DMA3_16BIT);
        RequestDma3Copy(sTiles, gDecompressionBuffer + 0x3EE0, sizeof(sTiles), DMA3_16BIT);
        sVideoState.state = 3;
        break;
    case 3:
        HS_BufferFillMapWithTile1FF();
        HelpSystem_FillPanel3();
        HelpSystem_FillPanel2();
        HelpSystem_PrintTextInTopLeftCorner(gString_Help);
        HS_ShowOrHideWordHELPinTopLeft(1);
        if (HelpSystem_UpdateHasntSeenIntro() == TRUE)
            HelpSystemSubroutine_PrintWelcomeMessage(&gHelpSystemListMenu, gHelpSystemListMenuItems);
        else
            HelpSystemSubroutine_WelcomeEndGotoMenu(&gHelpSystemListMenu, gHelpSystemListMenuItems);
        HS_ShowOrHideHeaderAndFooterLines_Lighter(1);
        HS_ShowOrHideVerticalBlackBarsAlongSides(1);
        CommitTilemap();
        sVideoState.state = 4;
        break;
    case 4:
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BG0HOFS, 0);
        SetGpuReg(REG_OFFSET_BG0VOFS, 0);
        SetGpuReg(REG_OFFSET_BG0CNT, BGCNT_PRIORITY(0) | BGCNT_CHARBASE(3) | BGCNT_16COLOR | BGCNT_SCREENBASE(31));
        SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_BG0_ON);
        sVideoState.state = 5;
        break;
    case 5:
        if (!RunHelpMenuSubroutine(&gHelpSystemListMenu, gHelpSystemListMenuItems))
        {
            PlaySE(SE_HELP_CLOSE);
            sVideoState.state = 6;
        }
        break;
    case 6:
        SetGpuReg(REG_OFFSET_DISPCNT, 0);
        RestoreMapTiles();
        for (i = 0; i < 0x200; i += 2)
        {
            *((vu16 *)(PLTT + 0x000 + i)) = sPals[15];
            *((vu16 *)(PLTT + 0x200 + i)) = sPals[15];
        }
        sVideoState.state = 7;
        break;
    case 7:
        if (!gDisableHelpSystemVolumeReduce)
            m4aMPlayVolumeControl(&gMPlayInfo_BGM, TRACKS_ALL, 0x100);
        RestoreMapTextColors();
        RestoreGPURegs();
        sVideoState.state = 8;
        break;
    case 8:
        RestoreCallbacks();
        sInHelpSystem = 0;
        sVideoState.state = 0;
        break;
    }
    return sVideoState.state;
}

void SaveCallbacks(void)
{
    vu16 * dma;
    sVideoState.savedVblankCb = gMain.vblankCallback;
    sVideoState.savedHblankCb = gMain.hblankCallback;
    gMain.vblankCallback = NULL;
    gMain.hblankCallback = NULL;

    dma = (void *)REG_ADDR_DMA0;
    dma[5] &= ~(DMA_START_MASK | DMA_DREQ_ON | DMA_REPEAT);
    dma[5] &= ~DMA_ENABLE;
    dma[5];
}

void SaveMapGPURegs(void)
{
    sVideoState.savedDispCnt = GetGpuReg(REG_OFFSET_DISPCNT);
    sVideoState.savedBg0Cnt = GetGpuReg(REG_OFFSET_BG0CNT);
    sVideoState.savedBg0Hofs = GetGpuReg(REG_OFFSET_BG0HOFS);
    sVideoState.savedBg0Vofs = GetGpuReg(REG_OFFSET_BG0VOFS);
    sVideoState.savedBldCnt = GetGpuReg(REG_OFFSET_BLDCNT);
}

void SaveMapTiles(void)
{
    RequestDma3Copy((void *)BG_CHAR_ADDR(3), sMapTilesBackup, BG_CHAR_SIZE, DMA3_16BIT);
}

void SaveMapTextColors(void)
{
    SaveTextColors(
        &sVideoState.savedTextColor[0],
        &sVideoState.savedTextColor[1],
        &sVideoState.savedTextColor[2]
    );
}

void RestoreCallbacks(void)
{
    gMain.vblankCallback = sVideoState.savedVblankCb;
    gMain.hblankCallback = sVideoState.savedHblankCb;
}

void RestoreGPURegs(void)
{
    SetGpuReg(REG_OFFSET_BLDCNT, sVideoState.savedBldCnt);
    SetGpuReg(REG_OFFSET_BG0HOFS, sVideoState.savedBg0Hofs);
    SetGpuReg(REG_OFFSET_BG0VOFS, sVideoState.savedBg0Vofs);
    SetGpuReg(REG_OFFSET_BG0CNT, sVideoState.savedBg0Cnt);
    SetGpuReg(REG_OFFSET_DISPCNT, sVideoState.savedDispCnt);
}

void RestoreMapTiles(void)
{
    RequestDma3Copy(sMapTilesBackup, (void *)BG_CHAR_ADDR(3), BG_CHAR_SIZE, DMA3_16BIT);
}

void RestoreMapTextColors(void)
{
    RestoreTextColors(
        &sVideoState.savedTextColor[0],
        &sVideoState.savedTextColor[1],
        &sVideoState.savedTextColor[2]
    );
}

void CommitTilemap(void)
{
    RequestDma3Copy(gDecompressionBuffer, (void *)BG_CHAR_ADDR(3), BG_CHAR_SIZE, DMA3_16BIT);
}

void InitGpuRegManager(void)
{
	s32 i;

	for (i = 0; i < GPU_REG_BUF_SIZE; i++)
    {
		sGpuRegBuffer[i] = 0;
		sGpuRegWaitingList[i] = EMPTY_SLOT;
	}

	sGpuRegBufferLocked = FALSE;
	sShouldSyncRegIE = FALSE;
	sRegIE = 0;
}

static void CopyBufferedValueToGpuReg(u8 regOffset)
{
	if (regOffset == REG_OFFSET_DISPSTAT)
    {
		REG_DISPSTAT &= ~(DISPSTAT_HBLANK_INTR | DISPSTAT_VBLANK_INTR);
		REG_DISPSTAT |= GPU_REG_BUF(REG_OFFSET_DISPSTAT);
	}
	else
    {
		GPU_REG(regOffset) = GPU_REG_BUF(regOffset);
	}
}

void CopyBufferedValuesToGpuRegs(void)
{
	if (!sGpuRegBufferLocked)
    {
		s32 i;

		for (i = 0; i < GPU_REG_BUF_SIZE; i++)
        {
			u8 regOffset = sGpuRegWaitingList[i];
			if (regOffset == EMPTY_SLOT)
				return;
			CopyBufferedValueToGpuReg(regOffset);
			sGpuRegWaitingList[i] = EMPTY_SLOT;
		}
	}
}

void SetGpuReg(u8 regOffset, u16 value)
{
	if (regOffset < GPU_REG_BUF_SIZE)
	{
		u16 vcount;

		GPU_REG_BUF(regOffset) = value;
		vcount = REG_VCOUNT & 0xFF;

		if ((vcount >= 161 && vcount <= 225)
		 || (REG_DISPCNT & DISPCNT_FORCED_BLANK)) {
			CopyBufferedValueToGpuReg(regOffset);
		} else {
			s32 i;

			sGpuRegBufferLocked = TRUE;

			for (i = 0; i < GPU_REG_BUF_SIZE && sGpuRegWaitingList[i] != EMPTY_SLOT; i++) {
				if (sGpuRegWaitingList[i] == regOffset) {
					sGpuRegBufferLocked = FALSE;
					return;
				}
			}

			sGpuRegWaitingList[i] = regOffset;
			sGpuRegBufferLocked = FALSE;
		}
	}
}

u16 GetGpuReg(u8 regOffset)
{
	if (regOffset == REG_OFFSET_DISPSTAT)
		return REG_DISPSTAT;

	if (regOffset == REG_OFFSET_VCOUNT)
		return REG_VCOUNT;

	return GPU_REG_BUF(regOffset);
}

static void CallCallbacks(void)
{
    if (!RunSaveFailedScreen() && !RunHelpSystemCallback())
    {
        if (gMain.callback1)
            gMain.callback1();

        if (gMain.callback2)
            gMain.callback2();
    }
}

static void VBlankIntr(void)
{
    if (gWirelessCommType)
        RfuVSync();
    else if (!gLinkVSyncDisabled)
        LinkVSync();

    if (gMain.vblankCounter1)
        (*gMain.vblankCounter1)++;

    if (gMain.vblankCallback)
        gMain.vblankCallback();

    gMain.vblankCounter2++;

    CopyBufferedValuesToGpuRegs();
    ProcessDma3Requests();

    gPcmDmaCounter = gSoundInfo.pcmDmaCounter;

#if !defined(NDEBUG) || REVISION >= 0xA
    sVcountBeforeSound = REG_VCOUNT;
#endif
    m4aSoundMain();
#if !defined(NDEBUG) || REVISION >= 0xA
    sVcountAfterSound = REG_VCOUNT;
#endif

    TryReceiveLinkBattleData();
    Random();
    UpdateWirelessStatusIndicatorSprite();

    INTR_CHECK |= INTR_FLAG_VBLANK;
    gMain.intrCheck |= INTR_FLAG_VBLANK;
}

static void FC_VBlankCallback(void)
{
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}

static void MainCB2_FameCheckerMain(void)
{
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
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
