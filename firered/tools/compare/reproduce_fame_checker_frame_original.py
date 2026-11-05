#!/usr/bin/env python3
"""Original dialogue frame writes for the Fame Checker's 26x4 message window."""
import hashlib,json,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT,function
ROOT=Path('/tmp/open-pokefirered-audit-reference')
OUT=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original'
FACADE=r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;
#define DLG_WINDOW_PALETTE_NUM 15
#define DLG_WINDOW_BASE_TILE_NUM 0x200
#define BG_TILE_V_FLIP(n) ((n)|0x800)
#define QL_STATE_PLAYBACK 2
static int gQuestLogState;
static int IsMsgSignpost(void){return 0;}
static u16 map[1024];
static void FillBgTilemapBufferRect(u8 bg,u16 tile,u8 x,u8 y,u8 w,u8 h,u8 pal){
 for(int yy=y;yy<y+h;yy++)for(int xx=x;xx<x+w;xx++)map[yy*32+xx]=(tile&0xfff)|(pal<<12);
}
#include "original-message-frame.c"
int main(void){for(int i=0;i<1024;i++)map[i]=0x5a5a;
 WindowFunc_DrawDialogueFrame(0,2,15,26,4,15);puts("[");
 for(int i=0;i<1024;i++)printf("%s%u",i?",":"",map[i]);puts("]");}
'''
def main():
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()==COMMIT
 raw=(ROOT/'src/new_menu_helpers.c').read_bytes();OUT.mkdir(parents=True,exist_ok=True)
 (OUT/'original-message-frame.c').write_text(function(raw.decode(),'WindowFunc_DrawDialogueFrame')+'\n');(OUT/'message-frame-host-oracle.c').write_text(FACADE)
 with tempfile.TemporaryDirectory(prefix='fame-frame-') as temp:
  exe=Path(temp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(OUT/'message-frame-host-oracle.c'),'-o',str(exe)],check=True)
  data=json.loads(subprocess.check_output([str(exe)],text=True))
 (OUT/'message-frame-case.json').write_text(json.dumps(data,separators=(',',':'))+'\n')
 (OUT/'message-frame-manifest.json').write_text(json.dumps(dict(commit=COMMIT,source_sha256=hashlib.sha256(raw).hexdigest(),scope='Original non-signpost dialogue frame at Fame Checker message window geometry; touched tile entries only.'),indent=2)+'\n')
 print(sum(x!=0x5a5a for x in data),'frame tiles')
if __name__=='__main__':main()
