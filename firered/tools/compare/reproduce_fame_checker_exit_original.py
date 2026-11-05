#!/usr/bin/env python3
"""Original Fame cleanup, window services and saved-callback handoff.

Successful post-loader resources, non-link field return, synchronous DMA and
no intervening heap reuse. Original window teardown queues pointers before
freeing them; the host arena retains bytes until the run ends. Sprite/allocator,
palette and parent-loader services are facades, not an OAM/heap/ROM timing oracle.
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
#include <assert.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef int32_t s32; typedef u8 bool8; typedef void(*MainCallback)(void);
#define TRUE 1
#define FALSE 0
#define WINDOWS_MAX 4
#define BG_TILE_FREE 0
#define COPYWIN_MAP 1
#define COPYWIN_GFX 2
#define COPYWIN_FULL 3
#define FCWINDOWID_LIST 0
#define FCWINDOWID_UIHELP 1
#define FCWINDOWID_MSGBOX 2
#define FCWINDOWID_ICONDESC 3
#define FAMECHECKER_OAK 0
#define FAMECHECKER_DAISY 1
#define FAMECHECKER_MRFUJI 12
#define FAMECHECKER_BILL 13
#define SPRITETAG_DAISY 0
#define SPRITETAG_FUJI 1
#define SPRITETAG_OAK 2
#define SPRITETAG_BILL 3
#define SPRITETAG_SPINNING_POKEBALL 4
#define SPRITETAG_SELECTOR_CURSOR 5
#define SPRITETAG_QUESTION_MARK 6
#define ITEMMENULOCATION_FIELD 0
#define ITEMMENULOCATION_LAST 255
#define ITEMMENULOCATION_ITEMPC 6
#define ITEMMENULOCATION_OLD_MAN 7
#define OPEN_BAG_LAST 255
#define OPEN_BAG_ITEMS 0
#define OPEN_BAG_KEYITEMS 1
#define OPEN_BAG_POKEBALLS 2
#define TASK_NONE 255
#define ITEM_NONE 0
struct WindowTemplate {u8 bg,tilemapLeft,tilemapTop,width,height,paletteNum;u16 baseBlock;};
struct Window {struct WindowTemplate window;u8 *tileData;};
static struct Window gWindows[4];
static const struct WindowTemplate sDummyWindowTemplate={255,0,0,0,0,0,0};
static void *gWindowBgTilemapBuffers[4];
static u8 gWindowTileAutoAllocEnabled;static u16 gWindowClearTile;
static u16 *maps[4],*sBg3TilemapBuffer,*sBg1TilemapBuffer,*sBg2TilemapBuffer;
static const unsigned map_size[]={2048,4096,2048,2048};
static const unsigned map_dest[]={0xf800,0xe000,0xd800,0xf000};
static u8 vram[65536];
static struct {void *p;unsigned size,live;} blocks[16];static unsigned block_count;
static void *allocate(unsigned n){void*p=calloc(1,n);blocks[block_count++]=(typeof(blocks[0])){p,n,1};return p;}
static unsigned live_size(const void*p){for(unsigned i=0;i<block_count;i++)if(blocks[i].p==p&&blocks[i].live)return blocks[i].size;return 0;}
static void Free(void*p){for(unsigned i=0;i<block_count;i++)if(blocks[i].p==p){assert(blocks[i].live);blocks[i].live=0;return;}abort();}
static void nullsub_8(void){}
static void BgTileAllocOp(unsigned bg,unsigned base,unsigned count,unsigned op){abort();}
static void CpuFastFill8(unsigned value,void*p,unsigned size){memset(p,value,size);}
static struct {const void*source;unsigned dest,size;} copies[32];static unsigned pending;
static void queue(const void*p,unsigned dest,unsigned size){copies[pending++]=(typeof(copies[0])){p,dest,size};}
static void LoadBgTiles(unsigned bg,const void*p,unsigned n,unsigned base){assert(bg==0);queue(p,base*32,n);}
static void CopyBgTilemapBufferToVram(unsigned bg){queue(maps[bg],map_dest[bg],map_size[bg]);}
static void FillBgTilemapBufferRect(unsigned bg,u16 value,unsigned x,unsigned y,unsigned w,unsigned h,unsigned pal){for(unsigned yy=0;yy<h;yy++)for(unsigned xx=0;xx<w;xx++)maps[bg][(y+yy)*32+x+xx]=value|(pal<<12);}
static void dma(void){for(unsigned i=0;i<pending;i++)memcpy(vram+copies[i].dest,copies[i].source,copies[i].size);pending=0;}
struct Sprite {unsigned live,affine;};static struct Sprite gSprites[64];
static struct {s16 data[16];} gTasks[1];
struct FameCheckerData {u8 inPickMode,numUnlockedPersons,unlockedPersons[17],spriteIds[6],listMenuTaskId,scrollIndicatorPairTaskId;MainCallback savedCallback;};
static struct FameCheckerData *sFameCheckerData;static void*sListMenuItems;
static struct {u8 active;}gPaletteFade;
static struct {MainCallback callback2,vblankCallback;}gMain;
static unsigned cursor,built,displayed,main_task,list_task,tile_tags,palette_tags,trainer_frees,affine_frees,vblanks,parent_calls;
static void DestroySprite(struct Sprite*s){s->live=0;}
static void FreeSpriteOamMatrix(struct Sprite*s){assert(s->affine);s->affine=0;affine_frees++;}
static void FreeAndDestroyTrainerPicSprite(u8 id){trainer_frees++;DestroySprite(&gSprites[id]);}
static void FreeSpriteTilesByTag(unsigned tag){tile_tags&=~(1u<<tag);}
static void FreeSpritePaletteByTag(unsigned tag){palette_tags&=~(1u<<tag);}
static void RemoveScrollIndicatorArrowPair(unsigned id){gSprites[8].live=gSprites[9].live=0;}
static u16 FameCheckerGetCursorY(void){return cursor;}
static void DestroyListMenuTask(unsigned id,void*a,void*b){list_task=0;}
static void DestroyTask(unsigned id){main_task=0;}
static void SetMainCallback2(MainCallback cb){gMain.callback2=cb;}
static void LoadOam(void){displayed=built;vblanks++;}
static void ProcessSpriteCopyRequests(void){}static void TransferPlttBuffer(void){}
static void AnimateSprites(void){}static void UpdatePaletteFade(void){}
static void BuildOamBuffer(void){built=0;for(unsigned i=0;i<64;i++)built+=gSprites[i].live;}
static void CB2_ReturnToFieldWithOpenMenu(void){}
static void CB2_ReturnToFieldLocal(void){parent_calls++;}
static void CB2_ReturnToFieldLink(void){abort();}
static bool8 IsUpdateLinkStateCBActive(void){return FALSE;}
static void FieldClearVBlankHBlankCallbacks(void){gMain.vblankCallback=NULL;}
static void CB2_OpenBagMenu(void){gMain.vblankCallback=NULL;parent_calls++;}
struct BagMenuAlloc {MainCallback exitCB;u8 itemOriginalLocation,itemMenuIcon,inhibitItemDescriptionPrint,pocketScrollArrowsTask,pocketSwitchArrowsTask,pocketSwitchMode;int data[4];};
static struct BagMenuAlloc bag_display,*sBagMenuDisplay;
static struct {MainCallback bagCallback;u8 location,pocket;}gBagMenuState;
static struct {u8 autoScroll;}gTextFlags;static u16 gSpecialVar_ItemId;
static void NullBagMenuBufferPtrs(void){parent_calls++;}
static void*Alloc(unsigned n){assert(n==sizeof(bag_display));return &bag_display;}
'''

TAIL = r'''
static void RunTasks(void){if(main_task)Task_DestroyAssetsAndCloseFameChecker(0);}
static u32 hash(const u8*p,unsigned size){u32 h=2166136261u;for(unsigned i=0;i<size;i++)h=(h^p[i])*16777619u;return h;}
static unsigned live_sprites(void){unsigned n=0;for(unsigned i=0;i<64;i++)n+=gSprites[i].live;return n;}
static void snapshot(unsigned scenario,unsigned stage,unsigned people,unsigned bag,unsigned pick){
 unsigned callback=gMain.callback2==MainCB2_FameCheckerMain?0:gMain.callback2==CB2_ReturnToField?1:gMain.callback2==CB2_BagMenuFromStartMenu?2:gMain.callback2==CB2_ReturnToFieldLocal?3:4;
 printf("%s{\"scenario\":%u,\"stage\":%u,\"people\":%u,\"bag\":%u,\"pick\":%u,\"callback\":%u,\"vblank\":%u,\"vblanks\":%u,\"sprites\":%u,\"built\":%u,\"displayed\":%u,\"main_task\":%u,\"list_task\":%u,\"trainer_frees\":%u,\"affine_frees\":%u,\"tags\":[%u,%u],\"map_sizes\":[%u,%u,%u,%u],\"window_sizes\":[",scenario||stage?",":"",scenario,stage,people,bag,pick,callback,gMain.vblankCallback!=NULL,vblanks,live_sprites(),built,displayed,main_task,list_task,trainer_frees,affine_frees,tile_tags,palette_tags,live_size(maps[0]),live_size(maps[1]),live_size(maps[2]),live_size(maps[3]));
 for(unsigned i=0;i<4;i++)printf("%s%u",i?",":"",live_size(gWindows[i].tileData));
 printf("],\"pending\":[");for(unsigned i=0;i<pending;i++)printf("%s[%u,%u,%u]",i?",":"",copies[i].dest,copies[i].size,hash(copies[i].source,copies[i].size));
 printf("],\"window_vram_hashes\":[");for(unsigned i=0;i<4;i++)printf("%s%u",i?",":"",hash(vram+templates[i].baseBlock*32,templates[i].width*templates[i].height*32));
 printf("],\"parent_calls\":%u}",parent_calls);
}
int main(void){
 puts("[");unsigned scenario=0;
 for(unsigned people=1;people<=8;people+=7)for(unsigned bag=0;bag<2;bag++)for(unsigned pick=0;pick<2;pick++){
  memset(gSprites,0,sizeof(gSprites));memset(gWindows,0,sizeof(gWindows));memset(vram,0,sizeof(vram));memset(gWindowBgTilemapBuffers,0,sizeof(gWindowBgTilemapBuffers));
  block_count=pending=trainer_frees=affine_frees=vblanks=parent_calls=0;tile_tags=127;palette_tags=(1<<4)|(1<<5);main_task=list_task=1;
  for(unsigned i=0;i<4;i++){maps[i]=allocate(map_size[i]);for(unsigned j=0;j<map_size[i]/2;j++)maps[i][j]=0xaaaa;}
  sBg1TilemapBuffer=maps[1];sBg2TilemapBuffer=maps[2];sBg3TilemapBuffer=maps[3];gWindowBgTilemapBuffers[0]=maps[0];
  sFameCheckerData=allocate(sizeof(*sFameCheckerData));sListMenuItems=allocate((people+1)*8);
  sFameCheckerData->inPickMode=pick;sFameCheckerData->numUnlockedPersons=people+1;sFameCheckerData->savedCallback=bag?CB2_BagMenuFromStartMenu:CB2_ReturnToField;
  for(unsigned i=0;i<people;i++)sFameCheckerData->unlockedPersons[i]=i;cursor=people;
  for(unsigned i=0;i<6;i++){sFameCheckerData->spriteIds[i]=i;gSprites[i].live=1;}
  if(pick){gTasks[0].data[2]=6;gTasks[0].data[3]=7;gSprites[6].live=gSprites[7].live=1;gSprites[7].affine=1;}
  if(people+1>5)gSprites[8].live=gSprites[9].live=1;
  for(unsigned i=0;i<4;i++){gWindows[i].window=templates[i];unsigned n=templates[i].width*templates[i].height*32;gWindows[i].tileData=allocate(n);memset(gWindows[i].tileData,17*(i+1),n);memcpy(vram+templates[i].baseBlock*32,gWindows[i].tileData,n);}
  BuildOamBuffer();displayed=built;gMain.callback2=MainCB2_FameCheckerMain;gMain.vblankCallback=FC_VBlankCallback;
  gPaletteFade.active=1;gMain.callback2();snapshot(scenario,0,people,bag,pick);
  gPaletteFade.active=0;gMain.callback2();snapshot(scenario,1,people,bag,pick);
  gMain.vblankCallback();dma();snapshot(scenario,2,people,bag,pick);
  gMain.callback2();snapshot(scenario,3,people,bag,pick);
  if(gMain.vblankCallback)gMain.vblankCallback();dma();snapshot(scenario,4,people,bag,pick);
  gMain.callback2();snapshot(scenario,5,people,bag,pick);
  for(unsigned i=0;i<block_count;i++){assert(!blocks[i].live);free(blocks[i].p);}scenario++;
 }
 puts("]");
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--decomp', type=Path, default=Path('/tmp/open-pokefirered-audit-reference'))
    parser.add_argument('--out', type=Path, default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original')
    args = parser.parse_args()
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=args.decomp, text=True).strip() == COMMIT
    args.out.mkdir(parents=True, exist_ok=True)
    groups = [
        ('src/fame_checker.c', ['Task_DestroyAssetsAndCloseFameChecker', 'FC_DestroyWindow', 'DestroyPersonPicSprite', 'FreeNonTrainerPicTiles', 'FreeSpinningPokeballSpriteResources', 'FreeSelectionCursorSpriteResources', 'FreeQuestionMarkSpriteResources', 'FreeListMenuSelectorArrowPairResources', 'MainCB2_FameCheckerMain', 'FC_VBlankCallback']),
        ('src/window.c', ['FillWindowPixelBuffer', 'ClearWindowTilemap', 'CopyWindowToVram', 'RemoveWindow', 'FreeAllWindowBuffers', 'GetNumActiveWindowsOnBg']),
        ('src/item_menu.c', ['CB2_BagMenuFromStartMenu', 'GoToBagMenu']),
        ('src/overworld.c', ['CB2_ReturnToField']),
    ]
    chunks, functions = [], []
    for path, names in groups:
        source = (args.decomp/path).read_text()
        for name in names:
            chunk = function(source, name)
            chunks.append(chunk)
            functions.append(dict(path=path, name=name, sha256=hashlib.sha256(chunk.encode()).hexdigest()))
    assets = Path(__file__).resolve().parents[2]/'assets/fame_checker_native/ui-data.json'
    windows = json.loads(assets.read_text())['windows']
    templates = 'static const struct WindowTemplate templates[]={'+','.join('{'+','.join(str(w[k]) for k in ['bg','tilemapLeft','tilemapTop','width','height','paletteNum','baseBlock'])+'}' for w in windows)+'};\n'
    unit = HOST + templates + '\n'.join(c.split('{', 1)[0].strip()+';' for c in chunks) + '\nstatic void RunTasks(void);\n' + '\n\n'.join(chunks) + TAIL
    source = args.out/'exit-host-oracle.c'
    source.write_text(unit)
    with tempfile.TemporaryDirectory(prefix='fame-exit-') as tmp:
        exe = Path(tmp)/'oracle'
        subprocess.run(['cc','-std=gnu11','-O2',str(source),'-o',str(exe)], check=True)
        cases = json.loads(subprocess.check_output([str(exe)], text=True))
    (args.out/'exit-cases.json').write_text(json.dumps(cases, indent=2)+'\n')
    manifest = dict(commit=COMMIT, functions=functions, observations=len(cases), scenarios=8, scope=__doc__, facade_sha256=hashlib.sha256(unit.encode()).hexdigest(), asset_sha256=hashlib.sha256(assets.read_bytes()).hexdigest())
    (args.out/'exit-manifest.json').write_text(json.dumps(manifest, indent=2)+'\n')
    print(json.dumps(dict(observations=len(cases), scenarios=8)))


if __name__ == '__main__':
    main()
