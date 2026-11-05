#!/usr/bin/env python3
"""Compile original info-panel tile writes against a 512x256 BG facade."""
import argparse
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

FACADE = r'''
#include <stdint.h>
#include <stdio.h>
#include <limits.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16; typedef int32_t s32;
static u16 tilemap[2048];static int copies;
#include "original-tile-entry.c"
static void FillBgTilemapBufferRect(u8 bg,u16 tile,u8 x,u8 y,u8 w,u8 h,u8 pal){
 for(int yy=y;yy<y+h;yy++)for(int xx=x;xx<x+w;xx++)
  CopyTileMapEntry(&tile,&tilemap[(xx/32)*1024+yy*32+xx%32],pal,0,0);
}
static void CopyBgTilemapBufferToVram(u8 bg){copies++;}
#include "original-info-box.c"
int main(void){puts("[");for(int state=-1;state<=6;state++){
 for(int i=0;i<2048;i++)tilemap[i]=0x5a5a;copies=0;UpdateInfoBoxTilemap(1,state);
 printf("{\"state\":%d,\"copies\":%d,\"map\":[",state,copies);
 for(int i=0;i<2048;i++)printf("%s%u",i?",":"",tilemap[i]);
 printf("]}%s\n",state==6?"":",");}puts("]");}
'''

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'))
    p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original')
    a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
    inputs={}
    for path,name,outname in [('src/fame_checker.c','UpdateInfoBoxTilemap','original-info-box.c'),('src/bg.c','CopyTileMapEntry','original-tile-entry.c')]:
        raw=(r/path).read_bytes();inputs[path]=hashlib.sha256(raw).hexdigest()
        (o/outname).write_text(function(raw.decode(),name)+'\n')
    (o/'info-box-host-oracle.c').write_text(FACADE)
    with tempfile.TemporaryDirectory(prefix='fame-info-') as temp:
        exe=Path(temp)/'oracle'
        subprocess.run(['cc','-std=gnu99','-O2',str(o/'info-box-host-oracle.c'),'-o',str(exe)],check=True)
        cases=json.loads(subprocess.check_output([str(exe)],text=True))
    (o/'info-box-cases.json').write_text(json.dumps(cases,separators=(',',':'))+'\n')
    (o/'info-box-manifest.json').write_text(json.dumps(dict(commit=COMMIT,source_sha256=inputs,cases=len(cases),scope='All info-box states and two invalid states; full 2048-word map and copy count. No task animation or DMA scheduling claim.'),indent=2)+'\n')
    print(len(cases),'original info-panel tilemap cases')
if __name__=='__main__':main()
