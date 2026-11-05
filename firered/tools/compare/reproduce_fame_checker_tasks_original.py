#!/usr/bin/env python3
"""Original Fame Checker info animation and shared portrait/ball callbacks."""
import argparse,hashlib,json,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT,function
FACADE=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint8_t bool8;typedef int16_t s16;typedef uint64_t u64;
#define TRUE 1
#define FALSE 0
struct Task {s16 data[16];};static struct Task gTasks[1];
struct Sprite {s16 x2; s16 data[8];};
static struct {bool8 viewingFlavorText;} fame,*sFameCheckerData=&fame;
static int active,tile;
static void Task_FCOpenOrCloseInfoBox(u8 taskId);
static u8 FindTaskIdByFunc(void(*fn)(u8)){return active?0:255;}
static u8 CreateTask(void(*fn)(u8),u8 priority){active=1;return 0;}
static void DestroyTask(u8 id){active=0;}
static void UpdateInfoBoxTilemap(u8 bg,s16 state){tile=state;}
#include "original-task-functions.c"
static u64 add(u64 h,s16 n){uint16_t v=n;h=(h^(v&255))*UINT64_C(0x100000001b3);return(h^(v>>8))*UINT64_C(0x100000001b3);}
int main(void){
 u64 h=UINT64_C(0xcbf29ce484222325);
 for(int schedule=0;schedule<59049;schedule++){
  memset(gTasks,0,sizeof(gTasks));fame.viewingFlavorText=0;active=0;int code=schedule;
  for(int frame=0;frame<20;frame++){
   int request=code%3;code/=3;if(request)HandleFlavorTextModeSwitch(request==1);
   tile=-1;if(active)Task_FCOpenOrCloseInfoBox(0);
   h=add(h,fame.viewingFlavorText);h=add(h,active);h=add(h,gTasks[0].data[0]);h=add(h,gTasks[0].data[1]);h=add(h,gTasks[0].data[2]);h=add(h,tile);
  }
 }
 printf("{\"info_digest\":\"%016llx\",\"info_schedules\":59049,\"info_frames\":1180980,",(unsigned long long)h);
 h=UINT64_C(0xcbf29ce484222325);
 for(int state=0;state<=3;state++)for(int x=-20;x<=270;x++){
  struct Sprite sprite={0};sprite.x2=x;sprite.data[0]=state;
  for(int frame=0;frame<32;frame++){SpriteCB_FCSpinningPokeball(&sprite);h=add(h,sprite.x2);h=add(h,sprite.data[0]);}
 }
 printf("\"slide_digest\":\"%016llx\",\"slide_cases\":1164,\"slide_frames\":37248}\n",(unsigned long long)h);
}
'''
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original');a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
 raw=(r/'src/fame_checker.c').read_bytes();names=['HandleFlavorTextModeSwitch','Task_FCOpenOrCloseInfoBox','SpriteCB_FCSpinningPokeball']
 (o/'original-task-functions.c').write_text('\n\n'.join(function(raw.decode(),n) for n in names)+'\n');(o/'task-host-oracle.c').write_text(FACADE)
 with tempfile.TemporaryDirectory(prefix='fame-tasks-') as temp:
  exe=Path(temp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(o/'task-host-oracle.c'),'-o',str(exe)],check=True);cases=json.loads(subprocess.check_output([str(exe)],text=True))
 (o/'task-cases.json').write_text(json.dumps(cases,indent=2)+'\n');(o/'task-manifest.json').write_text(json.dumps(dict(commit=COMMIT,functions=names,source_sha256=hashlib.sha256(raw).hexdigest(),scope='Info task restart/callback states and portrait/ball slide callbacks; excludes global scheduler, text and video publication.'),indent=2)+'\n');print(cases)
if __name__=='__main__':main()
