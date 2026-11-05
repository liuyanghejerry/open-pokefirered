#!/usr/bin/env python3
"""Execute original map buffer/icon/window calls, raster their source assets.

This is a settled-frame oracle, not an emulator or a flight-animation oracle.
The source C decides tile writes, flags, icon positions, name colours and text
calls. Python implements the GBA tile/OBJ/window raster using original PNGs.
"""
import argparse
import hashlib
import itertools
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile
from PIL import Image
from reproduce_tm_field_context_original import function

HOST=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int16_t s16;typedef uint8_t bool8;
#define TRUE 1
#define FALSE 0
#define MAP_WIDTH 22
#define MAP_HEIGHT 15
#define LAYER_COUNT 2
enum {REGIONMAP_KANTO,REGIONMAP_SEVII123,REGIONMAP_SEVII45,REGIONMAP_SEVII67,REGIONMAP_COUNT};
enum {MAPSECTYPE_NONE,MAPSECTYPE_ROUTE,MAPSECTYPE_VISITED,MAPSECTYPE_NOT_VISITED};
enum {LAYER_MAP,LAYER_DUNGEON};
enum {WIN_MAP_NAME,WIN_DUNGEON_NAME,WIN_MAP_PREVIEW,WIN_TOPBAR_LEFT,WIN_TOPBAR_RIGHT,CLEAR_NAME=2};
enum {MAPPERM_HAS_SWITCH_BUTTON,MAPPERM_HAS_MAP_PREVIEW,MAPPERM_HAS_OPEN_ANIM,MAPPERM_HAS_FLY_DESTINATIONS};
enum {COPYWIN_GFX,COPYWIN_FULL,FONT_SMALL=0,FONT_NORMAL=2};
#define PIXEL_FILL(n) (n)
#define NELEMS(a) (sizeof(a)/sizeof((a)[0]))
#define RGB2(r,g,b) ((r)|((g)<<5)|((b)<<10))
#define BG_PLTT_ID(n) ((n)*16)
#define PLTT_SIZEOF(n) ((n)*2)
#define CpuCopy16(a,b,n) memcpy(b,a,n)
static u16 palette[256];
static void LoadPalette(const void*p,int at,int n){memcpy(palette+at,p,n);}
static int selected,allflags,names;
static int FlagGet(int f){return allflags;}
static struct {int permissions[4];u16 bgTilemapBuffers[3][1024];int selectedRegion;
 u8 mapName[64],dungeonName[64];int dungeonWinTop,dungeonWinLeft,dungeonWinRight,dungeonWinBottom;} region,*sRegionMap=&region;
static struct {int currentSelection;}*sSwitchMapMenu=NULL;
static struct {int x,y,selectedMapsecType,selectedDungeonType;} cursor,*sMapCursor=&cursor;
struct GpuWindowParams {int left,top,right,bottom;};
static struct GpuWindowParams windows[2];static int window_enabled[2]={1,1};
static const struct GpuWindowParams sMapsecNameWindowDims[3]={{24,16,144,32},{24,32,144,48},{0,0,0,0}};
static const u8 sTextColor_White[]={0,1,2},green[]={0,7,2},red[]={0,10,2};
static const u8 *const sTextColorTable[]={green,red};
static const u8 sTextColors[]={15,1,2};
static int GetSelectedRegionMap(void){return selected;}
static int GetRegionMapPermission(int n){return region.permissions[n];}
static int GetSelectedMapsecType(int n){return n?cursor.selectedDungeonType:cursor.selectedMapsecType;}
static void FillBgTilemapBufferRect_Palette0(int bg,int tile,int x,int y,int w,int h){
 for(int yy=y;yy<y+h;yy++)for(int xx=x;xx<x+w;xx++)region.bgTilemapBuffers[bg][yy*32+xx]=tile;
}
static void WriteSequenceToBgTilemapBuffer(int a,int b,int c,int d,int e,int f,int g,int h){__builtin_trap();}
static void SetGpuWindowDims(int n,const struct GpuWindowParams*p){windows[n]=*p;}
static void SetDispCnt(int n,int disabled){window_enabled[n]=!disabled;}
static void ClearWindowTilemap(int n){} static void FillWindowPixelBuffer(int n,int p){}
static void PutWindowTilemap(int n){} static void CopyWindowToVram(int n,int mode){}
static void GetMapName(u8*out,int sec,int length){strcpy((char*)out,section_names[sec]);}
static int StringLength(const u8*p){return strlen((const char*)p);}
static void StringCopy(u8*out,const u8*in){strcpy((char*)out,(const char*)in);}
static int comma;
static void AddTextPrinterParameterized3(int win,int font,int x,int y,const u8*colors,int speed,const u8*text){
 printf("%s{\"window\":%d,\"font\":%d,\"x\":%d,\"y\":%d,\"colors\":[%d,%d,%d],\"text\":\"%s\"}",comma++?",":"",win,font,x,y,colors[0],colors[1],colors[2],text);
}
struct Sprite {int x,y,invisible,anim,kind;};static struct Sprite gSprites[128];static int count;
struct SpriteSheet {void*data;int size,tag;};struct SpritePalette {const void*data;int tag;};
struct SpriteTemplate {int tileTag,paletteTag;const void*oam;const void*anims;const void*images;const void*affineAnims;void(*callback)(void);};
static int sOamData_FlyIcon,sOamData_DungeonIcon,sAnims_FlyIcon[1],sAnims_DungeonIcon[1],gDummySpriteAffineAnimTable[1],sMiscIcon_Pal[1];
static void SpriteCallbackDummy(void){}static void LoadSpriteSheet(void*p){}static void LoadSpritePalette(void*p){}
static int CreateSprite(struct SpriteTemplate*t,int x,int y,int subpriority){
 int n=count++;gSprites[n]=(struct Sprite){x,y,0,0,subpriority};return n;
}
static void StartSpriteAnim(struct Sprite*s,int anim){s->anim=anim;}
static struct {u8 dungeonIconTiles[64],flyIconTiles[256];struct {int region;struct Sprite*sprite;} dungeonIcons[25],flyIcons[25];}icons,*sMapIcons=&icons;
#include "original-render.c"
int main(int argc,char**argv){
 selected=atoi(argv[1]);cursor.x=atoi(argv[2]);cursor.y=atoi(argv[3]);allflags=atoi(argv[4]);
 region.selectedRegion=selected;region.permissions[MAPPERM_HAS_FLY_DESTINATIONS]=1;
 memcpy(palette,sRegionMap_Pal,sizeof(sRegionMap_Pal));TintMapEdgesPalette();
 for(int i=0;i<5;i++)palette[i*16]=top_palette[15];
 BufferRegionMapBg(0,map_bytes[selected]);BufferRegionMapBg(1,background_map);
 cursor.selectedMapsecType=GetMapsecType(GetSelectedMapSection(selected,0,cursor.y,cursor.x));
 cursor.selectedDungeonType=GetDungeonMapsecType(GetSelectedMapSection(selected,1,cursor.y,cursor.x));
 windows[0]=sMapsecNameWindowDims[0];windows[1]=sMapsecNameWindowDims[1];
 printf("{\"prints\":[");DisplayCurrentMapName();DisplayCurrentDungeonName();
 PrintTopBarTextLeft((const u8*)"{DPAD_ANY}MOVE");PrintTopBarTextRight((const u8*)"{A_BUTTON}OK");
 printf("],\"windows\":[");for(int i=0;i<2;i++){struct GpuWindowParams w=window_enabled[i]?windows[i]:(struct GpuWindowParams){0};printf("%s[%d,%d,%d,%d]",i?",":"",w.left,w.top,w.right,w.bottom);}
 printf("],\"pal\":[");for(int i=0;i<80;i++)printf("%s%u",i?",":"",palette[i]);
 printf("],\"maps\":[");for(int k=0;k<2;k++){printf("%s[",k?",":"");for(int i=0;i<640;i++)printf("%s%u",i?",":"",region.bgTilemapBuffers[k][i]);printf("]");}
 CreateDungeonIcons();CreateFlyIcons();printf("],\"sprites\":[");comma=0;
 for(int i=0;i<25;i++){struct Sprite*s=icons.dungeonIcons[i].sprite;if(s&&icons.dungeonIcons[i].region==selected)printf("%s[%d,%d,%d,%d]",comma++?",":"",s->kind,s->x,s->y,s->anim);}
 for(int i=0;i<25;i++){struct Sprite*s=icons.flyIcons[i].sprite;if(s&&icons.flyIcons[i].region==selected)printf("%s[%d,%d,%d,%d]",comma++?",":"",s->kind,s->x,s->y,s->anim);}
 puts("]}");return 0;
}
'''

def array(name,values,ctype='u16'):
    return f'static const {ctype} {name}[]={{'+','.join(map(str,values))+'};\n'

def animation_frames(root, output, region_source):
    """Use sprite.c itself for ANIMCMD durations, including the load callback."""
    source=(root/'src/sprite.c').read_text()
    names=['BeginAnim','ContinueAnim','AnimCmd_frame','AnimCmd_jump','AnimCmd_end','DecrementAnimDelayCounter']
    original='\n\n'.join(function(source,n)for n in names)
    host=r'''
#include <stdint.h>
#include <stdio.h>
typedef int16_t s16;typedef uint8_t u8;
#define FALSE 0
#define TRUE 1
#define ST_OAM_AFFINE_ON_MASK 1
union AnimCmd {s16 type;struct {s16 imageValue;u8 duration,hFlip,vFlip;}frame;struct {s16 type,target;}jump;};
struct Sprite {int animCmdIndex,animEnded,animLoopCounter,animBeginning,animNum,animDelayCounter,animPaused,usingSheet,sheetTileStart;struct {int affineMode,tileNum;}oam;const union AnimCmd*const*anims;const void*images;};
static void SetSpriteOamFlipBits(struct Sprite*s,int h,int v){}
static void RequestSpriteFrameImageCopy(int image,int tile,const void*p){}
static void DecrementAnimDelayCounter(struct Sprite*s);
static void AnimCmd_frame(struct Sprite*s);static void AnimCmd_jump(struct Sprite*s);static void AnimCmd_end(struct Sprite*s);
static void (*sAnimCmdFuncs[])(struct Sprite*)={NULL,AnimCmd_jump,AnimCmd_end,AnimCmd_frame};
#define ANIMCMD_FRAME(image,duration_) {.frame={image,duration_,0,0}}
#define ANIMCMD_JUMP(target_) {.jump={-2,target_}}
'''
    for name in ['sAnim_MapCursor','sAnim_FlyIcon']:
        host+=re.search(r'static const union AnimCmd '+name+r'\[\] = \{.*?\n\};',region_source,re.S)[0]+'\n'
    host+='static const union AnimCmd *cursor[]={sAnim_MapCursor},*fly[]={sAnim_FlyIcon};\n'+original
    host+=r'''
int main(void){puts("[");for(int k=0;k<2;k++){struct Sprite s={.usingSheet=TRUE,.anims=k?fly:cursor};
 printf("%s[",k?",":"");for(int i=0;i<200;i++){if(i==0)BeginAnim(&s);else ContinueAnim(&s);printf("%s%d",i?",":"",s.oam.tileNum);}printf("]");}puts("]");}
'''
    (output/'original-sprite-animation.c').write_text(original+'\n')
    (output/'host-sprite-animation.c').write_text(host)
    with tempfile.TemporaryDirectory(prefix='fly-map-animation-')as tmp:
        exe=Path(tmp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(output/'host-sprite-animation.c'),'-o',str(exe)],check=True)
        result=json.loads(subprocess.check_output([str(exe)],text=True))
    (output/'sprite-animation.json').write_text(json.dumps(result)+'\n')
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--source',type=Path,required=True)
    p.add_argument('--output',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fly_map_native/original/render')
    a=p.parse_args();r=a.source;o=a.output;o.mkdir(parents=True,exist_ok=True)
    source=(r/'src/region_map.c').read_text();rows=json.loads((r/'src/data/region_map/region_map_sections.json').read_text())['map_sections']
    definitions='#include <stdlib.h>\n'
    definitions+=''.join(f'#define {row["id"]} {i}\n' for i,row in enumerate(rows))
    definitions+='#define KANTO_MAPSEC_START MAPSEC_PALLET_TOWN\n#define MAPSEC_NONE 255\n'
    flags=sorted(set(re.findall(r'FLAG_\w+',source)));definitions+=''.join(f'#define {name} {i}\n'for i,name in enumerate(flags))
    names=[row.get('name','')for row in rows]
    definitions+='static const char*section_names[]={'+','.join(json.dumps(n,ensure_ascii=False)for n in names)+'};\n'
    definitions+='static const unsigned char *sMapNames[]={'+','.join('(const unsigned char*)'+json.dumps(n,ensure_ascii=False)for n in names[88:])+'};\n'
    g=r/'graphics/region_map'
    def pal(name):
        colors=[tuple(map(int,l.split()))for l in (g/(name+'.pal')).read_text().splitlines()[3:]]
        return [(c[0]//8)|((c[1]//8)<<5)|((c[2]//8)<<10)for c in colors]
    definitions+=array('sRegionMap_Pal',pal('region_map'),'unsigned short')+array('top_palette',pal('top_bar'),'unsigned short')
    for k,name in enumerate(['kanto','sevii_123','sevii_45','sevii_67']):definitions+=array(f'map{k}',struct.unpack('<600H',(g/(name+'.bin')).read_bytes()),'unsigned short')
    definitions+='static const unsigned short*map_bytes[]={map0,map1,map2,map3};\n'
    definitions+=array('background_map',struct.unpack('<600H',(g/'background.bin').read_bytes()),'unsigned short')
    funcs=['RegionMap_DarkenPalette','TintMapEdgesPalette','BufferRegionMapBg','GetSelectedMapSection','GetMapsecType','GetDungeonMapsecType','GetMapsecUnderCursor','GetDungeonMapsecUnderCursor','DisplayCurrentMapName','DisplayCurrentDungeonName','PrintTopBarTextLeft','PrintTopBarTextRight','CreateFlyIconSprite','CreateDungeonIconSprite','CreateFlyIcons','CreateDungeonIcons']
    bodies='\n'.join((r/f'src/data/region_map/region_map_layout_{n}.h').read_text()for n in ['kanto','sevii_123','sevii_45','sevii_67'])+'\n'
    bodies+='\n\n'.join(function(source,n)for n in funcs)
    (o/'original-render.c').write_text(bodies)
    (o/'host-render.c').write_text(definitions+HOST.replace('u16 *map)', 'u16 *map)'))
    cases=[]
    with tempfile.TemporaryDirectory(prefix='fly-render-') as temp:
        exe=Path(temp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(o/'host-render.c'),'-o',str(exe)],check=True)
        for region,x,y in [(0,11,6),(0,18,3),(0,13,6),(0,21,13),(0,14,2),(1,18,12),(1,2,3),(2,3,4),(2,10,8),(3,17,5),(3,18,13)]:
            for flags,female in itertools.product([0,1],[0,1]):
                d=json.loads(subprocess.check_output([str(exe),str(region),str(x),str(y),str(flags)],text=True))
                d.update(region=region,x=x,y=y,flags=flags,female=female,age=[0,21,31][len(cases)%3]);cases.append(d)
    animations=animation_frames(r,o,source)
    # Raster from source PNGs, original C output and the GBA transparency/window rules.
    images={n:Image.open(g/(n+'.png'))for n in ['region_map','background','cursor','fly_icon','dungeon_icon','player_icon_red','player_icon_leaf']}
    palettes={n:pal(n)for n in ['top_bar','cursor','misc_icon','player_icon_red','player_icon_leaf']}
    text=(r/'src/text.c').read_text()
    def widths(name):
        body=re.search(r'\b'+name+r'\[.*?\]\s*=\s*\{(.*?)\};',text,re.S)[1]
        return [int(n,0)for n in re.findall(r'\b(?:0x[0-9A-Fa-f]+|\d+)\b',re.sub(r'//[^\n]*|/\*.*?\*/','',body,flags=re.S))]
    fonts={0:Image.open(r/'graphics/fonts/latin_small.png'),2:Image.open(r/'graphics/fonts/latin_normal.png')}
    ws={0:widths('sFontSmallLatinGlyphWidths'),2:widths('sFontNormalLatinGlyphWidths')}
    charmap={}
    for line in (r/'charmap.txt').read_text().splitlines():
        m=re.match(r"'(.+)'\s*=\s*([0-9A-F]{2})\s*(?:@.*)?$",line)
        if m:charmap[m[1]]=int(m[2],16)
    keypad=Image.open(r/'graphics/fonts/keypad_icons.png')
    def rgb(raw,dark=False):
        values=[(raw>>n)&31 for n in [0,5,10]]
        if dark:values=[v-v*6//16 for v in values]
        return tuple((v<<3)|(v>>2)for v in values)+(255,)
    def tile(sheet,entry,x,y):
        idx=entry&1023;xx=7-x if entry&1024 else x;yy=7-y if entry&2048 else y
        return sheet.getpixel((idx%(sheet.width//8)*8+xx,idx//(sheet.width//8)*8+yy))&15
    all_pixels=bytearray()
    for i,c in enumerate(cases):
        im=Image.new('RGBA',(240,160));
        def dark(x,y):return any(l<=x<rr and t<=y<b for l,t,rr,b in c['windows'])
        for y in range(160):
            for x in range(240):
                entry=c['maps'][0][y//8*32+x//8];q=tile(images['region_map'],entry,x%8,y%8)
                if q:color=rgb(c['pal'][(entry>>12)*16+q],dark(x,y))
                elif dark(x,y):color=rgb(c['pal'][0])
                else:
                    e=c['maps'][1][y//8*32+x//8];qq=tile(images['background'],e,x%8,y%8);color=rgb(c['pal'][(e>>12)*16+qq if qq else 0])
                im.putpixel((x,y),color)
        sprites=[(3,'dungeon_icon','misc_icon',8,int(anim==0),x,y)for kind,x,y,anim in c['sprites']if kind==3]
        name='player_icon_leaf'if c['female']else'player_icon_red'
        sprites.append((2,name,name,16,0,c['x']*8+36,c['y']*8+36))
        # BeginAnim/AnimCmd_frame/AnimCmd_jump subtract one on the loading
        # callback. Cursor is created in Task_FlyMap0; Fly icons three task
        # callbacks later in LoadMapIcons2. age counts completed sprite passes.
        sprites.extend((1,'fly_icon','misc_icon',16,animations[1][max(0,c['age']-4)]//4,x,y)for kind,x,y,anim in c['sprites']if kind==1)
        sprites.append((0,'cursor','cursor',16,animations[0][max(0,c['age']-1)]//4,c['x']*8+36,c['y']*8+36))
        for _,name,palname,size,frame,cx,cy in sprites:
            for y in range(size):
                for x in range(size):
                    q=images[name].getpixel((x,frame*size+y));xx=cx-size//2+x;yy=cy-size//2+y
                    if q and 0<=xx<240 and 0<=yy<160:im.putpixel((xx,yy),rgb(palettes[palname][q],dark(xx,yy)))
        templates=[(24,16,120,16),(24,32,120,16),(24,48,200,88),(144,0,40,16),(192,0,40,16)]
        for call in c['prints']:
            left,top,w,h=templates[call['window']];pen=call['x'];y0=call['y'];font=call['font'];s=call['text']
            if call['window']>=3:
                for yy in range(h):
                    for xx in range(w):im.putpixel((left+xx,top+yy),rgb(palettes['top_bar'][15]))
            for token in re.findall(r'\{[^}]+\}|.',s):
                if token.startswith('{'):
                    # charmap DPAD_ANY is CHAR_DPAD_NONE (0x0c) in sKeypadIcons.
                    tileid,gw,gh=(0,8,12)if token=='{A_BUTTON}'else(0x22,8,12)
                    for yy in range(gh):
                        for xx in range(gw):
                            q=keypad.getpixel((tileid%16*8+xx,tileid//16*8+yy))
                            if q and pen+xx<w and y0+yy<h:im.putpixel((left+pen+xx,top+y0+yy),rgb(palettes['top_bar'][q]))
                    pen+=gw;continue
                code=charmap[token];gw=ws[font][code];sheet=fonts[font];cell=8 if font==0 else 16
                for yy in range(12 if font==0 else 16):
                    for xx in range(gw):
                        shade=sheet.getpixel((code%(sheet.width//cell)*cell+xx,code//(sheet.width//cell)*16+yy))
                        if shade in [1,2] and pen+xx<w and y0+yy<h:im.putpixel((left+pen+xx,top+y0+yy),rgb(palettes['top_bar'][call['colors'][shade]]))
                pen+=gw
        im.save(o/f'case-{i:02}.png');all_pixels.extend(im.tobytes())
    runs=bytearray()
    for value,group in itertools.groupby(struct.iter_unpack('<I',all_pixels)):
        runs.extend(struct.pack('<II',sum(1 for _ in group),value[0]))
    (o/'frames.rgba.rle').write_bytes(runs)
    (o/'cases.json').write_text(json.dumps(cases,separators=(',',':'))+'\n')
    (o/'manifest.json').write_text(json.dumps({'functions':funcs,'source_sha256':hashlib.sha256(source.encode()).hexdigest(),'cases':len(cases),'scope':__doc__},indent=2)+'\n')
    print(len(cases),'original map render cases')

if __name__=='__main__':main()
