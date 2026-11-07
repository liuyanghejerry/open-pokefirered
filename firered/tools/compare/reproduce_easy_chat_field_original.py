#!/usr/bin/env python3
"""Execute the original local return, task10, weather gate and normal palette.

Indoor, no-link/no-forest initial fixture. Map/resource services are typed
stubs; this does not claim pixel parity or execute Easy Chat's word editor.
The shared palette facade is reused from the maintained shop-transition oracle.
"""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

from reproduce_tm_field_context_original import COMMIT, function

HOST = r'''
typedef void (*MainCallback)(void); typedef void (*TaskFunc)(u8);
#define NUM_TASKS 16
#define HEAD_SENTINEL 254
#define TAIL_SENTINEL 255
#define FADE_FROM_BLACK 0
#define WEATHER_RAIN 3
#define WEATHER_SNOW 4
#define WEATHER_RAIN_THUNDERSTORM 5
#define WEATHER_FOG_HORIZONTAL 6
#define WEATHER_VOLCANIC_ASH 7
#define WEATHER_SANDSTORM 8
#define WEATHER_FOG_DIAGONAL 9
#define WEATHER_UNDERWATER 10
#define WEATHER_SHADE 11
#define WEATHER_DROUGHT 12
#define WEATHER_DOWNPOUR 13
#define WEATHER_PAL_STATE_FADING_IN 1
#define WEATHER_PAL_STATE_SCREEN_FADING_IN 1
#define WEATHER_PAL_STATE_IDLE 3
#define CONTEXT_RUNNING 0
struct Task {TaskFunc func; u8 isActive,prev,next,priority; s16 data[16];};
static struct Task gTasks[16];
static struct {MainCallback callback2;u8 state;} gMain;
static void (*gFieldCallback)(void);
static bool8 (*gFieldCallback2)(void);
static struct {u8 fadeInCounter,fadeInActive,currWeather,palProcessingState; s8 gammaIndex,gammaTargetIndex;} weather;
#define gWeatherPtr (&weather)
static int sGlobalScriptContextStatus,locks,enables,music,weather_main,vblank;
static void LockPlayerFieldControls(void){locks++;}
static void Overworld_PlaySpecialMapMusic(void){music++;}
static bool8 IsUpdateLinkStateCBActive(void){return FALSE;}
static void FieldClearVBlankHBlankCallbacks(void){vblank=0;}
static void SetMainCallback2(MainCallback cb){gMain.callback2=cb;gMain.state=0;}
static void SetFieldVBlankCallback(void){vblank=1;}
static void CB2_ReturnToFieldLink(void){abort();}
static void InitOverworldBgs(void){}
static void QuestLog_InitPalettesBackup(void){}
static void ReloadObjectsAndRunReturnToFieldMapScript(void){}
static void SetCameraToTrackPlayer(void){}
static void InitViewGraphics(void){}
static void SetHelpContextForMap(void){}
static void FieldCB_DefaultWarpExit(void){abort();}
static bool8 ForestMapPreviewScreenIsRunning(void){return TRUE;}
static bool8 FadeInScreen_RainShowShade(void){abort();}
static bool8 FadeInScreen_Drought(void){abort();}
static bool8 FadeInScreen_FogHorizontal(void){abort();}
static void palette_bg_faded_fill_black(void){memset(gPlttBufferFaded,0,512);}
static void FadeScreen(u8 mode,s8 speed);
static void ResumeMap(bool8 link);
static void CB2_Overworld(void);
'''

SERVICES = r'''
static void WeatherMain(u8 id){weather_main=1;FadeInScreenWithWeather();}
static void WeatherInit(u8 id){gTasks[id].func=WeatherMain;}
static void ResumeMap(bool8 link){
 if(link)abort();ResetTasks();memset(&gPaletteFade,0,sizeof(gPaletteFade));
 memset(&weather,0,sizeof(weather));weather.palProcessingState=WEATHER_PAL_STATE_IDLE;
 CreateTask(WeatherInit,80);
}
static void FadeScreen(u8 mode,s8 speed){
 if(mode!=FADE_FROM_BLACK||speed)abort();
 BeginNormalPaletteFade(PALETTES_ALL,0,16,0,0);
 weather.palProcessingState=WEATHER_PAL_STATE_FADING_IN;
}
static void CB2_Overworld(void){RunTasks();UpdatePaletteFade();}
int main(void){
 int comma=0;puts("[");
 for(int i=0;i<512;i++)gPlttBufferUnfaded[i]=32767;
 sGlobalScriptContextStatus=1;
 gMain.callback2=CB2_ReturnToFieldContinueScript;
 for(int frame=0;frame<100;frame++){
  h_events[0]=0;if(vblank)TransferPlttBuffer();
  int previous=sGlobalScriptContextStatus;gMain.callback2();
  if(previous!=sGlobalScriptContextStatus)enables++;
  int task=255;for(int i=0;i<16;i++)if(gTasks[i].isActive&&gTasks[i].func==Task_ContinueScript)task=i;
  printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d]",comma++?",":"",frame,
   gMain.callback2==CB2_Overworld?5:gMain.state,
   gPaletteFade.active,weather.palProcessingState==WEATHER_PAL_STATE_FADING_IN,
   task,enables,locks,music,gPlttBufferFaded[0]&31,gPlttBufferFaded[256]&31,h_pltt[0]&31,h_pltt[256]&31);
  if(enables)break;
 }puts("]");return 0;
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    assert subprocess.check_output(['git','-C',str(args.reference),'rev-parse','HEAD'],text=True).strip()==COMMIT
    args.output.mkdir(parents=True,exist_ok=False)
    groups = [
        ('task.c',['ResetTasks','CreateTask','InsertTask','DestroyTask','RunTasks','FindFirstActiveTask','TaskDummy']),
        ('blend_palette.c',['BlendPalette']),
        ('palette.c',['BlendPalettes','BeginNormalPaletteFade','UpdatePaletteFade',
                      'UpdateNormalPaletteFade','IsSoftwarePaletteFadeFinishing','TransferPlttBuffer']),
        ('overworld.c',['CB2_ReturnToFieldContinueScript','CB2_ReturnToField','CB2_ReturnToFieldLocal',
                        'ReturnToFieldLocal','RunFieldCallback']),
        ('field_fadetransition.c',['FieldCB_ContinueScript','Task_ContinueScript','FadeInFromBlack',
                                 'FieldFadeTransitionBackgroundEffectIsFinished']),
        ('field_weather.c',['FadeInScreenWithWeather','IsWeatherNotFadingIn']),
        ('script.c',['ScriptContext_Enable']),
    ]
    chunks,records=[],[]
    for name,names in groups:
        source=(args.reference/'src'/name).read_text()
        for symbol in names:
            chunk=function(source,symbol);chunks.append(chunk)
            records.append(dict(path='src/'+name,name=symbol,sha256=hashlib.sha256(chunk.encode()).hexdigest()))
    prefix=(Path(__file__).resolve().parents[2]/'assets/shop_transition_native/host-prefix.h').read_text()
    declarations='\n'.join(c.split('{',1)[0].strip()+';' for c in chunks)
    unit=prefix+HOST+declarations+'\n'+'\n'.join(chunks)+SERVICES
    source=args.output/'easy-chat-field.c';source.write_text(unit)
    results=[]
    for opt in ['O0','O2']:
        binary=args.output/opt
        subprocess.run(['cc','-std=gnu11','-'+opt,'-fwrapv','-w',str(source),'-o',str(binary)],check=True)
        results.append(subprocess.check_output([str(binary)]))
    assert results[0]==results[1]
    rows=json.loads(results[0])
    manifest=dict(commit=COMMIT,functions=records,O0_O2_identical=True,rows=rows,
        scope=__doc__.strip(),columns=['frame','stage','palette_active','weather_active','task',
            'enables','locks','music','cpu_bg','cpu_obj','visible_bg','visible_obj'])
    (args.output/'cases.json').write_text(json.dumps(manifest,separators=(',',':'))+'\n')
    print(json.dumps(dict(callbacks=len(rows),last=rows[-1],O0_O2_identical=True)))


if __name__=='__main__':
    main()
