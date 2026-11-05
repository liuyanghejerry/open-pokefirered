#!/usr/bin/env python3
"""Execute original Fame item callbacks, local return, and normal palette fade.

The host supplies non-link, indoor weather, successful allocation and field
resource calls. It does not emulate graphics or the Fame screen controller.
"""
import argparse, hashlib, json, subprocess, tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

HOST=r'''
typedef void (*MainCallback)(void);
static void Task_UseFameCheckerFromField(u8),UseFameCheckerFromBag(void),Task_ItemUseWaitForFade(u8);
static bool8 FieldCB2_UseItemFromField(void),RunFieldCallback(void);
static bool32 ReturnToFieldLocal(u8 *);
static void CB2_ReturnToFieldLocal(void),CB2_ReturnToField(void),CB2_Overworld(void);
static struct {u8 state;} gMain;
static struct {void (*func)(u8);s16 data[16];} gTasks[1];
static MainCallback h_main,h_vblank,gFieldCallback;
static bool8 (*gFieldCallback2)(void);
static int h_scene,h_locked,h_frozen,h_weather_ready,h_weather_init,h_cleanup,h_record,h_item,h_species,h_param,h_lighting;
static bool8 gExitStairsMovementDisabled;
static u16 gSpecialVar_ItemId=363;
#define QL_EVENT_USED_ITEM 4
#define FADE_FROM_BLACK 0
#define FADE_TO_BLACK 1
#define MON_DATA_SPECIES_OR_EGG 0
struct Pokemon {u16 species;};
struct QuestLogEvent_Item {u16 itemId,species,itemParam;};
static void *Alloc(unsigned n){return malloc(n);}
static void Free(void *p){free(p);}
static u16 GetMonData(struct Pokemon *p,int attr){return p->species;}
static void SetQuestLogEvent(u8 id,void *p){struct QuestLogEvent_Item *d=p;h_record++;h_item=d->itemId;h_species=d->species;h_param=d->itemParam;}
static void ItemUse_SetQuestLogEvent(u8,struct Pokemon*,u16,u16);
static void SetMainCallback2(MainCallback cb){h_main=cb;gMain.state=0;}
static void CB2_BagMenuFromStartMenu(void){}
static void ItemMenu_SetExitCallback(MainCallback cb){}
static void ItemMenu_StartFadeToExitCallback(u8 id){}
static void StopPokemonLeagueLightingEffectTask(void){h_lighting=0;}
static void CleanupOverworldWindowsAndTilemaps(void){h_cleanup++;}
static void UseFameChecker(MainCallback cb){h_scene=1;h_vblank=NULL;}
static void DestroyTask(u8 id){gTasks[id].func=NULL;}
static u8 CreateTask(void(*fn)(u8),u8 priority){gTasks[0].func=fn;return 0;}
static void FreezeObjectEvents(void){h_frozen=1;}
static void UnfreezeObjectEvents(void){h_frozen=0;}
static void LockPlayerFieldControls(void){h_locked=1;}
static void UnlockPlayerFieldControls(void){h_locked=0;}
static bool8 IsWeatherNotFadingIn(void){return h_weather_ready;}
static void FadeScreen(u8 mode,s8 delay){h_weather_ready=0;BeginNormalPaletteFade(PALETTES_ALL,delay,mode==FADE_TO_BLACK?0:16,mode==FADE_TO_BLACK?16:0,RGB_BLACK);}
static void CpuFastFill16(u16 v,void *d,unsigned n){for(unsigned i=0;i<n/2;i++)((u16*)d)[i]=v;}
static void FieldClearVBlankHBlankCallbacks(void){h_vblank=NULL;}
static bool8 IsUpdateLinkStateCBActive(void){return FALSE;}
static void CB2_ReturnToFieldLink(void){abort();}
static void SetFieldVBlankCallback(void){h_vblank=TransferPlttBuffer;}
static void InitOverworldBgs(void){}
static void QuestLog_InitPalettesBackup(void){}
static void ResumeMap(bool8 link){memset(&gPaletteFade,0,sizeof(gPaletteFade));sPlttBufferTransferPending=0;gTasks[0].func=NULL;h_weather_init=0;h_weather_ready=0;}
static void ReloadObjectsAndRunReturnToFieldMapScript(void){}
static void SetCameraToTrackPlayer(void){}
static void InitViewGraphics(void){}
static void SetHelpContextForMap(void){}
static void FieldCB_DefaultWarpExit(void){abort();}
#include "original-field-functions.c"
static void CB2_Overworld(void){
 if(gTasks[0].func)gTasks[0].func(0);
 // Task_WeatherInit runs once, then WeatherMain's normal indoor branch
 // observes gPaletteFade.active before the main callback's palette tail.
 if(!h_weather_init)h_weather_init=1;
 else if(!gPaletteFade.active)h_weather_ready=1;
 UpdatePaletteFade();
}
static void reset(void){
 memset(&gPaletteFade,0,sizeof(gPaletteFade));sPlttBufferTransferPending=0;
 h_events[0]=0;h_record=0;h_cleanup=0;h_scene=0;h_locked=h_frozen=1;
 for(unsigned i=0;i<512;i++)gPlttBufferUnfaded[i]=gPlttBufferFaded[i]=h_pltt[i]=32767;
}
int main(void){
 puts("route,frame,state,active,visible_bg,visible_obj,locked,frozen,records,item,species,param,cleanup");
 reset();h_lighting=1;h_vblank=TransferPlttBuffer;gTasks[0].data[3]=1;
 for(int frame=0;frame<100;frame++){
  if(h_vblank)h_vblank();
  if(frame==0)FieldUseFunc_FameChecker(0);else if(gTasks[0].func)gTasks[0].func(0);
  UpdatePaletteFade();
  printf("entry,%d,%d,%u,%u,%u,%d,%d,%d,%d,%d,%d,%d\n",frame,h_scene,gPaletteFade.active,h_pltt[0]&31,h_pltt[256]&31,h_locked,h_frozen,h_record,h_item,h_species,h_param,h_cleanup);
  if(h_scene)break;
 }
 reset();gFieldCallback2=FieldCB2_UseItemFromField;h_main=CB2_ReturnToField;h_vblank=NULL;
 for(unsigned i=0;i<512;i++)gPlttBufferFaded[i]=h_pltt[i]=0;
 for(int frame=0;frame<100;frame++){
  if(h_vblank)h_vblank();h_main();
  printf("return,%d,%d,%u,%u,%u,%d,%d,%d,%d,%d,%d,%d\n",frame,h_main==CB2_Overworld?5:gMain.state,gPaletteFade.active,h_pltt[0]&31,h_pltt[256]&31,h_locked,h_frozen,h_record,h_item,h_species,h_param,h_cleanup);
  if(!h_locked)break;
 }
}
'''

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'))
    p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original')
    a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
    groups=[('src/blend_palette.c',['BlendPalette']),('src/palette.c',['IsSoftwarePaletteFadeFinishing','UpdateNormalPaletteFade','UpdatePaletteFade','BeginNormalPaletteFade','TransferPlttBuffer','BlendPalettes']),
            ('src/field_fadetransition.c',['palette_bg_faded_fill_black','FadeInFromBlack']),
            ('src/item_use.c',['SetFieldCallback2ForItemUse','FieldCB2_UseItemFromField','Task_ItemUseWaitForFade','FieldUseFunc_FameChecker','UseFameCheckerFromBag','Task_UseFameCheckerFromField','ItemUse_SetQuestLogEvent']),
            ('src/overworld.c',['RunFieldCallback','ReturnToFieldLocal','CB2_ReturnToField','CB2_ReturnToFieldLocal'])]
    source=[];manifest=[]
    for path,names in groups:
        raw=(r/path).read_text()
        for name in names:
            code=function(raw,name);source.append(code)
            manifest.append(dict(path=path,name=name,sha256=hashlib.sha256(code.encode()).hexdigest()))
    prefix=(Path(__file__).resolve().parents[2]/'assets/shop_transition_native/host-prefix.h').read_text().replace('static void BlendPalette(u16,u16,u8,u16);','void BlendPalette(u16,u16,u8,u16);')
    (o/'original-field-functions.c').write_text('\n\n'.join(source[7:])+'\n')
    unit=prefix+'\n'+'\n\n'.join(source[:7])+HOST
    (o/'field-host-oracle.c').write_text(unit)
    with tempfile.TemporaryDirectory(prefix='fame-field-') as temp:
        exe=Path(temp)/'oracle';subprocess.run(['cc','-std=c99','-O2','-fno-strict-aliasing',str(o/'field-host-oracle.c'),'-o',str(exe)],check=True)
        rows=subprocess.check_output([str(exe)])
    (o/'field-cases.csv').write_bytes(rows)
    (o/'field-manifest.json').write_text(json.dumps(dict(commit=COMMIT,functions=manifest,host_sha256=hashlib.sha256(unit.encode()).hexdigest(),cases_sha256=hashlib.sha256(rows).hexdigest(),scope='Original Fame registered item tasks, ReturnToFieldLocal and normal palette functions. Host simulates non-link indoor WeatherInit/Main active-flag gate; not a weather pixel, field resource or Fame controller oracle.'),indent=2)+'\n')
    print(rows.decode())
if __name__=='__main__':main()
