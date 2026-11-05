#!/usr/bin/env python3
"""Literal FireRed healing task/sprite/animation/palette callbacks on a typed host."""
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
typedef u8 bool8; typedef u16 bool16;
#define TRUE 1
#define FALSE 0
#define MAX_SPRITES 64
#define ST_OAM_AFFINE_ON_MASK 1
#define OBJ_PLTT_ID(slot) ((slot)*16)
#define FLDEFF_POKECENTER_HEAL 25
#define FLDEFF_HALL_OF_FAME_RECORD 62
#define SE_BALL 23
#define MUS_HEAL 258
'''
SERVICES = r'''
struct Coords16 {s16 x,y;};
struct Sprite {
 struct {u8 affineMode,matrixNum,priority;u16 tileNum;} oam;
 const union AnimCmd *const *anims;void *images;
 void (*callback)(struct Sprite*);
 s16 data[8],x,y,x2,y2;
 u8 inUse,invisible,subpriority,animCmdIndex,animEnded,animLoopCounter,animNum;
 u8 animBeginning,animDelayCounter,usingSheet,animPaused,hFlip,vFlip,affineAnimBeginning;
 u16 sheetTileStart;int image,kind;
};
struct SpriteTemplate {const union AnimCmd *const *anims;void(*callback)(struct Sprite*);int kind;};
struct Task {s16 data[16];void(*func)(u8);int active;};
static struct Sprite gSprites[64];static struct Task gTasks[1];
static u16 gPlttBufferUnfaded[16],gPlttBufferFaded[16];
static int frame,party,mode,active_effect,placed,ball_sounds,heal_sounds,heal_frame,monitor_id,glow_id;
static u8 gAffineAnimsDisabled=TRUE;
static void Task_PokecenterHeal(u8);
static void SpriteCB_PokeballGlow(struct Sprite*);
static void SpriteCB_PokecenterMonitor(struct Sprite*);
static void SpriteCB_HallOfFameMonitor(struct Sprite*);
static void no_affine(struct Sprite*s){abort();}
static u8 CalculatePlayerPartyCount(void){return party;}
static u8 CreateTask(void(*fn)(u8),u8 priority){if(priority!=255||gTasks[0].active)abort();gTasks[0].active=1;gTasks[0].func=fn;return 0;}
static u8 FindTaskIdByFunc(void(*fn)(u8)){if(gTasks[0].func!=fn)abort();return 0;}
static void DestroyTask(u8 id){if(id)abort();gTasks[id].active=0;}
static void DestroySprite(struct Sprite*s){s->inUse=FALSE;}
static void FieldEffectFreeGraphicsResources(struct Sprite*s){DestroySprite(s);}
static void FieldEffectActiveListRemove(u8 id){if(id!=active_effect)abort();active_effect=0;}
static u8 IndexOfSpritePaletteTag(u16 tag){if(tag!=0x1007)abort();return 0;}
static void PlaySE(u16 id){if(id!=SE_BALL)abort();ball_sounds++;}
static void PlayFanfare(u16 id){if(id!=MUS_HEAL)abort();heal_sounds++;heal_frame=frame;}
static bool8 IsFanfareTaskInactive(void){int delay[]={0,160,300};return heal_frame>=0?frame>=heal_frame+delay[mode]:mode!=2;}
static void RequestSpriteFrameImageCopy(u16 image,u16 tile,void*images){((struct Sprite*)images)->image=image;}
static u8 CreateSpriteAt(u8 id,const struct SpriteTemplate*t,s16 x,s16 y,u8 subpriority){
 struct Sprite*s=&gSprites[id];memset(s,0,sizeof(*s));s->inUse=1;s->animBeginning=1;
 s->anims=t->anims;s->callback=t->callback;s->kind=t->kind;s->x=x;s->y=y;s->subpriority=subpriority;s->images=s;
 if(t->kind==1)placed++;if(t->kind==2||t->kind==3)monitor_id=id;return id;
}
static u8 CreateSpriteAtEnd(const struct SpriteTemplate*t,s16 x,s16 y,u8 subpriority){
 for(int i=63;i>=0;i--)if(!gSprites[i].inUse)return CreateSpriteAt(i,t,x,y,subpriority);abort();
}
static u8 CreateInvisibleSprite(void(*callback)(struct Sprite*));
'''
DISPATCH = r'''
static void(*sAnimCmdFuncs[])(struct Sprite*)={AnimCmd_loop,AnimCmd_jump,AnimCmd_end,AnimCmd_frame};
static void(*sAnimFuncs[])(struct Sprite*)={ContinueAnim,BeginAnim};
static void(*sAffineAnimFuncs[])(struct Sprite*)={no_affine,no_affine};
'''
TEMPLATES = r'''
static const union AnimCmd*const sAnims_Flicker[]={sAnim_Static,sAnim_Flicker};
static const union AnimCmd*const sAnims_HofMonitor[]={sAnim_HofMonitor};
static const struct SpriteTemplate sSpriteTemplate_PokeballGlow={sAnims_Flicker,SpriteCB_PokeballGlow,1};
static const struct SpriteTemplate sSpriteTemplate_PokecenterMonitor={sAnims_Flicker,SpriteCB_PokecenterMonitor,2};
static const struct SpriteTemplate sSpriteTemplate_HofMonitor={sAnims_HofMonitor,SpriteCB_HallOfFameMonitor,3};
static u8 CreateInvisibleSprite(void(*callback)(struct Sprite*)){
 struct SpriteTemplate t={sAnims_Flicker,callback,0};
 for(int i=0;i<64;i++)if(!gSprites[i].inUse){CreateSpriteAt(i,&t,0,0,31);gSprites[i].invisible=TRUE;glow_id=i;return i;}abort();
}
'''
MAIN = r'''
int main(void){
 printf("[");int comma=0;
 for(int kind=0;kind<2;kind++)for(party=1;party<=6;party++)for(mode=0;mode<3;mode++){
  memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));
  memcpy(gPlttBufferUnfaded,initial_palette,32);memcpy(gPlttBufferFaded,initial_palette,32);
  placed=ball_sounds=heal_sounds=0;heal_frame=monitor_id=glow_id=-1;
  active_effect=kind?FLDEFF_HALL_OF_FAME_RECORD:FLDEFF_POKECENTER_HEAL;
  if(kind)FldEff_HallOfFameRecord();else FldEff_PokecenterHeal();
  printf("%s{\"kind\":%d,\"party\":%d,\"sound_mode\":%d,\"frames\":[",comma++?",":"",kind,party,mode);
  for(frame=0;frame<800;frame++){
   if(gTasks[0].active)gTasks[0].func(0);
   AnimateSprites();
   struct Sprite*g=&gSprites[glow_id];struct Sprite*m=monitor_id<0?NULL:&gSprites[monitor_id];
   int balls=0;for(int i=0;i<64;i++)if(gSprites[i].inUse&&gSprites[i].kind==1)balls++;
   printf("%s[%d,%d,%d,%d",frame?",":"",frame,gTasks[0].active,gTasks[0].data[0],g->inUse);
   for(int i=0;i<8;i++)printf(",%d",g->data[i]);
   printf(",%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d",placed,balls,m?m->inUse:0,m?m->invisible:1,m?m->image:0,m?m->animCmdIndex:0,m?m->animDelayCounter:0,m?m->animLoopCounter:0,m?m->animEnded:0,active_effect!=0,ball_sounds);
   printf(",%d",heal_sounds);
   for(int i=0;i<16;i++)printf(",%u",gPlttBufferFaded[i]);
   printf("]");
   if(!active_effect&&!g->inUse&&!balls&&(!m||!m->inUse))break;
  }
  if(frame>=800)abort();printf("]}");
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
    effect = (ref / 'src/field_effect.c').read_text()
    header = (ref / 'include/sprite.h').read_text()
    types = header[header.index('struct AnimFrameCmd'):header.index('\nenum', header.index('struct AffineAnimState'))]
    names = ['AnimateSprites', 'AnimateSprite', 'BeginAnim', 'ContinueAnim', 'AnimCmd_frame', 'AnimCmd_end',
             'AnimCmd_jump', 'AnimCmd_loop', 'BeginAnimLoop', 'ContinueAnimLoop', 'JumpToTopOfAnimLoop',
             'DecrementAnimDelayCounter', 'SetSpriteOamFlipBits', 'StartSpriteAnim']
    chunks = [function(sprite, name) for name in names]
    declarations = '\n'.join(chunk.split('{', 1)[0].strip() + ';' for chunk in chunks)
    tables = []
    table_records = []
    for name in ['sAnim_Static', 'sAnim_Flicker', 'sAnim_HofMonitor']:
        raw = re.search(r'static const union AnimCmd ' + name + r'\[\] = \{(.*?)\n\};', effect, re.S)
        assert raw
        table_records.append({'name': name, 'sha256': hashlib.sha256(raw[0].encode()).hexdigest()})
        # Original JumpToTopOfAnimLoop reads table[-1] before its index==0 guard.
        # Supply allocated padding; all real command entries remain verbatim.
        tables.append('static const union AnimCmd padded_' + name + '[]={ANIMCMD_LOOP(0),' + raw[1] + '\n};\n#define ' + name + ' (padded_' + name + '+1)\n')
    block = effect[effect.index('static void PokecenterHealEffect_Init(struct Task *task);'):effect.index('static void FieldCallback_UseFly(void);')]
    palette_func = function(effect, 'MultiplyInvertedPaletteRGBComponents')
    palette_path = ref / 'graphics/field_effects/pics/pokeball_glow.png'
    pal = Image.open(palette_path).getpalette()[:48]
    palette = [(pal[i] >> 3) | ((pal[i + 1] >> 3) << 5) | ((pal[i + 2] >> 3) << 10) for i in range(0, 48, 3)]
    init = 'static const u16 initial_palette[16]={' + ','.join(map(str, palette)) + '};\n'
    unit = HOST + types + SERVICES + declarations + DISPATCH + '\n'.join(tables) + TEMPLATES + palette_func + '\n' + '\n'.join(chunks) + block + init + MAIN
    (out / 'healing-host-oracle.c').write_text(unit)
    outputs = []
    for opt in ['O0', 'O2']:
        exe = out / opt
        build = subprocess.run(['cc', '-std=gnu11', '-' + opt, '-fwrapv', '-fno-strict-aliasing', '-w', str(out / 'healing-host-oracle.c'), '-o', str(exe)], capture_output=True, text=True)
        (out / (opt + '-build.log')).write_text(build.stderr)
        assert build.returncode == 0, build.stderr
        outputs.append(subprocess.check_output([str(exe)]))
    assert outputs[0] == outputs[1]
    cases = json.loads(outputs[0])
    (out / 'healing-cases.json').write_text(json.dumps(cases, separators=(',', ':')) + '\n')
    effect_names = re.findall(r'^(?:static )?(?:void|bool8|u8) (\w+)\([^;]*?\)\n\{', block, re.M)
    records = [{'path': 'src/sprite.c', 'name': n, 'sha256': hashlib.sha256(c.encode()).hexdigest()} for n, c in zip(names, chunks)]
    records += [{'path': 'src/field_effect.c', 'name': n, 'sha256': hashlib.sha256(function(effect, n).encode()).hexdigest()} for n in [*effect_names, 'MultiplyInvertedPaletteRGBComponents']]
    manifest = dict(commit=COMMIT, functions=records, animation_tables=table_records, initial_palette=palette,
                    cases=len(cases), frames=sum(len(c['frames']) for c in cases), O0_O2_identical=True,
                    palette_source=str(palette_path.relative_to(ref)), palette_source_sha256=hashlib.sha256(palette_path.read_bytes()).hexdigest(),
                    host_sha256=hashlib.sha256(unit.encode()).hexdigest(), fixture_sha256=hashlib.sha256((out / 'healing-cases.json').read_bytes()).hexdigest(),
                    scope='Original tasks, glow/monitor/ball callbacks, normal image-animation interpreter and RGB555 palette writes. Controlled successful host allocations, one task, 64 sprite slots, image-index requests without VRAM/DMA, and supplied fanfare-inactive observations. Six party sizes, Center/Hall-of-Fame, immediate/160/300-frame audio gates; HoF mode2 has an unrelated active fanfare. Padded animation tables make original loop table[-1] access defined without changing real commands. No full scene OAM/priority, allocation failure, palette-fade/weather or original audio equivalence claim.')
    (out / 'healing-manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
    print(json.dumps({k: manifest[k] for k in ['cases', 'frames', 'O0_O2_identical']}))


if __name__ == '__main__':
    main()
