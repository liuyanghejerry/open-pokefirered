#!/usr/bin/env python3
"""Execute the original ship tasks and sprite animation callbacks on a typed host."""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path
from PIL import Image

from reproduce_tm_field_context_original import COMMIT, function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int8_t s8; typedef int16_t s16; typedef int32_t s32;
typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define MAX_SPRITES 64
#define ST_OAM_AFFINE_ON_MASK 1
#define ST_OAM_V_RECTANGLE 2
#define ST_OAM_SQUARE 0
#define SPRITE_TAG_WAKE 4000
#define SPRITE_TAG_SMOKE 4001
#define SE_SS_ANNE_HORN 249
'''
SERVICES = r'''
struct OamData {u8 shape,size,affineMode,matrixNum,priority,paletteNum;u16 tileNum;};
struct Sprite {
 struct OamData oam;
 const union AnimCmd *const *anims;void *images;
 void (*callback)(struct Sprite*);
 s16 data[8],x,y,x2,y2;
 u8 inUse,subpriority,animCmdIndex,animEnded,animLoopCounter,animNum;
 u8 animBeginning,animDelayCounter,usingSheet,animPaused,hFlip,vFlip,affineAnimBeginning;
 u16 sheetTileStart;int kind;
};
struct SpriteTemplate {
 u16 tileTag,paletteTag;const struct OamData *oam;
 const union AnimCmd *const *anims;void *images;void *affineAnims;
 void (*callback)(struct Sprite*);
};
struct Task {s16 data[16];void(*func)(u8);u8 active;};
struct ObjectEvent {u8 spriteId;};
static struct Sprite gSprites[64];static struct Task gTasks[1];
static struct ObjectEvent gObjectEvents[1];
static struct {struct {u8 mapNum,mapGroup;} location;} save;
#define gSaveBlock1Ptr (&save)
static int horns,loads,frees,resumes;
static u8 gAffineAnimsDisabled=TRUE;
static const int sSpriteSheets[]={4000,4001};
static void *gDummySpriteAffineAnimTable;
static void no_affine(struct Sprite*s){abort();}
static void empty(struct Sprite*s){}
static void PlaySE(u16 id){if(id!=249)abort();horns++;}
static u8 CreateTask(void(*fn)(u8),u8 priority){if(priority!=8||gTasks[0].active)abort();gTasks[0].active=1;gTasks[0].func=fn;return 0;}
static void DestroyTask(u8 id){if(id)abort();gTasks[0].active=0;}
static void DestroySprite(struct Sprite*s){s->inUse=0;}
static void ScriptContext_Enable(void){resumes++;}
static void LoadSpriteSheets(const int*s){if(s!=sSpriteSheets)abort();loads++;}
static void FreeSpriteTilesByTag(u16 tag){if(tag!=4000&&tag!=4001)abort();frees++;}
static void TryGetObjectEventIdByLocalIdAndMap(u8 id,u8 map,u8 group,u8*out){if(id!=1)abort();*out=0;}
static void RequestSpriteFrameImageCopy(s16 image,u16 tile,void*images){abort();}
static u8 CreateSprite(const struct SpriteTemplate*t,s16 x,s16 y,u8 sub){
 for(u8 id=0;id<64;id++)if(!gSprites[id].inUse){
  struct Sprite*s=&gSprites[id];memset(s,0,sizeof(*s));s->inUse=1;
  s->oam=*t->oam;s->anims=t->anims;s->callback=t->callback;
  s->x=x;s->y=y;s->subpriority=sub;s->animBeginning=1;s->usingSheet=1;
  s->kind=t->tileTag==4000?1:2;return id;
 }return 64;
}
'''
DISPATCH = r'''
static void(*sAnimCmdFuncs[])(struct Sprite*)={AnimCmd_loop,AnimCmd_jump,AnimCmd_end,AnimCmd_frame};
static void(*sAnimFuncs[])(struct Sprite*)={ContinueAnim,BeginAnim};
static void(*sAffineAnimFuncs[])(struct Sprite*)={no_affine,no_affine};
'''
MAIN = r'''
int main(void){
 int positions[]={88,0,-81,-120,-121,240};int comma=0;printf("[");
 for(int p=0;p<6;p++)for(int occupied=3;occupied<=63;occupied+=60){
  memset(gSprites,0,sizeof(gSprites));memset(gTasks,0,sizeof(gTasks));
  horns=loads=frees=resumes=0;
  for(int i=0;i<occupied;i++){gSprites[i].inUse=1;gSprites[i].callback=empty;gSprites[i].animPaused=1;gSprites[i].animDelayCounter=1;gSprites[i].anims=sWakeAnimTable;}
  gSprites[0].x=positions[p];DoSSAnneDepartureCutscene();
  printf("%s{\"boat_x\":%d,\"occupied\":%d,\"frames\":[",comma++?",":"",positions[p],occupied);
  for(int frame=1;frame<3000;frame++){
   if(gTasks[0].active)gTasks[0].func(0);
   AnimateSprites();
   int phase=!gTasks[0].active?3:gTasks[0].func==Task_SSAnneInit?0:gTasks[0].func==Task_SSAnneRun?1:2;
   printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,[",frame==1?"":",",frame,phase,gTasks[0].data[0],gTasks[0].data[1],gTasks[0].data[2],gTasks[0].data[3],gSprites[0].x2,horns,loads,frees,resumes);
   int sc=0;
   for(int i=0;i<64;i++){struct Sprite*s=&gSprites[i];if(!s->inUse||!s->kind)continue;
    printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d]",sc++?",":"",i,s->kind,s->x,s->y,s->x2,s->y2,s->data[0],s->animCmdIndex,s->animDelayCounter,s->oam.tileNum,s->animEnded,s->oam.priority,s->oam.paletteNum,s->subpriority,s->x+s->x2-8,s->y-(s->kind==1?16:8));
   }printf("]]");if(!gTasks[0].active&&!sc)break;
  }printf("]}");
 }puts("]");
}
'''


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--reference', type=Path, required=True)
    ap.add_argument('--output', type=Path, required=True)
    args = ap.parse_args()
    ref, out = args.reference, args.output
    assert subprocess.check_output(['git', '-C', str(ref), 'rev-parse', 'HEAD'], text=True).strip() == COMMIT
    out.mkdir(parents=True, exist_ok=False)
    sprite = (ref / 'src/sprite.c').read_text()
    ship = (ref / 'src/ss_anne.c').read_text()
    header = (ref / 'include/sprite.h').read_text()
    types = header[header.index('struct AnimFrameCmd'):header.index('\nenum', header.index('struct AffineAnimState'))]
    sprite_names = ['AnimateSprites', 'AnimateSprite', 'BeginAnim', 'ContinueAnim', 'AnimCmd_frame', 'AnimCmd_end',
                    'AnimCmd_jump', 'AnimCmd_loop', 'BeginAnimLoop', 'ContinueAnimLoop', 'JumpToTopOfAnimLoop',
                    'DecrementAnimDelayCounter', 'SetSpriteOamFlipBits']
    ship_names = ['DoSSAnneDepartureCutscene', 'Task_SSAnneInit', 'Task_SSAnneRun', 'Task_SSAnneFinish',
                  'CreateWakeBehindBoat', 'WakeSpriteCallback', 'CreateSmokeSprite', 'SmokeSpriteCallback']
    chunks = [function(sprite, n) for n in sprite_names] + [function(ship, n) for n in ship_names]
    declarations = '\n'.join(c.split('{', 1)[0].strip() + ';' for c in chunks)
    tables = ship[ship.index('static const union AnimCmd sWakeAnim'):ship.index('\nvoid DoSSAnneDepartureCutscene')]
    # The original templates refer to a static array, not a runtime pointer.
    services = SERVICES.replace('static void *gDummySpriteAffineAnimTable;', 'static const int gDummySpriteAffineAnimTable[1]={0};')
    unit = HOST + types + services + declarations + DISPATCH + tables + '\n'.join(chunks) + MAIN
    source = out / 'ship-host-oracle.c'
    source.write_text(unit)
    results = []
    for opt in ['O0', 'O2']:
        exe = out / opt
        build = subprocess.run(['cc', '-std=gnu11', '-'+opt, '-fwrapv', '-fno-strict-aliasing', '-w', str(source), '-o', str(exe)], capture_output=True, text=True)
        (out / (opt+'-build.log')).write_text(build.stderr)
        assert build.returncode == 0, build.stderr
        results.append(subprocess.check_output([str(exe)]))
    assert results[0] == results[1]
    cases = json.loads(results[0])
    (out / 'cases.json').write_text(json.dumps(cases, separators=(',', ':'))+'\n')
    # Independent pixel fixtures: original PNG indices positioned by the C
    # callback trace, including the native centre-to-corner coordinates.
    render_fixtures = []
    normal = next(c for c in cases if c['boat_x'] == 88 and c['occupied'] == 3)
    for frame in [130, 170, 201]:
        rgba = bytearray(240 * 160 * 4)
        sprites = normal['frames'][frame-1][11]
        for s in sorted(sprites, key=lambda s:(s[11], s[13], s[0]), reverse=True):
            name, height = ('wake', 32) if s[1] == 1 else ('smoke', 16)
            im = Image.open(ref / 'graphics/ss_anne' / (name+'.png'))
            pal = [((v >> 3) << 3) | ((v >> 3) >> 2) for v in im.getpalette()[:48]]
            picture = im.crop((0, s[9]*4, 16, s[9]*4+height))
            for y in range(height):
                for x in range(16):
                    v = picture.getpixel((x,y))
                    px, py = s[14]+x, s[15]+y
                    if v and 0 <= px < 240 and 0 <= py < 160:
                        at = (py*240+px)*4
                        rgba[at:at+4] = bytes([*pal[v*3:v*3+3],255])
        filename = 'effects-frame-'+str(frame)+'.rgba'
        (out/filename).write_bytes(rgba)
        render_fixtures.append(dict(frame=frame, file=filename, sha256=hashlib.sha256(rgba).hexdigest()))
    records = [{'path': path, 'name': n, 'sha256': hashlib.sha256(function(src, n).encode()).hexdigest()}
               for path, src, names in [('src/sprite.c', sprite, sprite_names), ('src/ss_anne.c', ship, ship_names)] for n in names]
    manifest = dict(commit=COMMIT, functions=records, animation_templates_sha256=hashlib.sha256(tables.encode()).hexdigest(),
                    cases=len(cases), frames=sum(len(c['frames']) for c in cases), O0_O2_identical=True,
                    fixture_sha256=hashlib.sha256((out/'cases.json').read_bytes()).hexdigest(),render_fixtures=render_fixtures,
                    scope='Original ship tasks, wake/smoke callbacks and image animation interpreter. Six fixed hull screen coordinates and two occupancies (successful wake allocation; smoke allocation can fail). Typed task/64-slot sprite services; tile resource calls counted, no VRAM/DMA, audio waveform, full map rendering or ROM subframe oracle.')
    (out/'manifest.json').write_text(json.dumps(manifest, indent=2)+'\n')
    print(json.dumps({k:manifest[k] for k in ['cases','frames','O0_O2_identical']}))


if __name__ == '__main__':
    main()
