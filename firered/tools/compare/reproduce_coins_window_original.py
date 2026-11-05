#!/usr/bin/env python3
"""Coins-window oracle: execute original coins.c, raster original font PNGs.

The frame comes from the existing original-C money-window oracle: both C
functions use the same standard frame tiles/palette. Font rasterization is
first checked against all 32 independent money-window frames.
"""
import argparse, hashlib, json, re, subprocess, tempfile
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[2]
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def function(source, name):
    start=source.index('u8 *'+name+'(');begin=source.index('{',start);depth=0
    for i in range(begin,len(source)):
        depth+=(source[i]=='{')-(source[i]=='}')
        if depth==0:return source[start:i+1]
    raise ValueError(name)
def widths(source,name):
    m=re.search(r'static const u8 '+name+r'\[\]\s*=\s*\{(.*?)\};',source,re.S)
    body=re.sub(r'/\*.*?\*/|//[^\n]*','',m.group(1),flags=re.S)
    return [int(x,0) for x in re.findall(r'0x[0-9A-Fa-f]+|\d+',body)]
def main():
    p=argparse.ArgumentParser();p.add_argument('reference',type=Path);p.add_argument('--output',type=Path,default=ROOT/'assets/coins_window_native');a=p.parse_args();r=a.reference;o=a.output;o.mkdir(parents=True,exist_ok=True)
    source=(r/'src/coins.c').read_text();text=(r/'src/text.c').read_text();util=(r/'src/string_util.c').read_text();w={0:widths(text,'sFontSmallLatinGlyphWidths'),2:widths(text,'sFontNormalLatinGlyphWidths')};fonts={0:Image.open(r/'graphics/fonts/latin_small.png'),2:Image.open(r/'graphics/fonts/latin_normal.png')}
    stub=r'''
#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;
#define EWRAM_DATA
#define MAX_COINS 9999
#define FALSE 0
#define TRUE 1
#define FONT_SMALL 0
#define FONT_NORMAL 2
#define BG_PLTT_ID(n) (n)
#define CHAR_SPACE 0
#define CHAR_QUESTION_MARK 0xAC
#define EOS 255
enum StringConvertMode {STR_CONV_MODE_LEFT_ALIGN,STR_CONV_MODE_RIGHT_ALIGN,STR_CONV_MODE_LEADING_ZEROS};
static const u8 sDigits[]={0xA1,0xA2,0xA3,0xA4,0xA5,0xA6,0xA7,0xA8,0xA9,0xAA};
static const s32 sPowersOfTen[]={1,10,100,1000,10000,100000,1000000,10000000,100000000,1000000000};
struct Save1{u16 coins;}save1,*gSaveBlock1Ptr=&save1;struct Save2{u32 encryptionKey;}save2,*gSaveBlock2Ptr=&save2;
struct WindowTemplate{u8 bg,tilemapLeft,tilemapTop,width,height,paletteNum;u16 baseBlock;};
static struct WindowTemplate win;
u8 gStringVar1[64],gStringVar4[128];
static const u8 gText_Coins[]={0xFD,1,0,0xBD,0xC9,0xC3,0xC8,0xCD,255};
static const u8 gText_Coins_2[]={0xBD,0xC9,0xC3,0xC8,0xCD,255};
static unsigned prints,fills[4],nfills,frame_tile,frame_pal;
static struct{u8 font,x,y,speed,codes[64];}calls[4];
struct WindowTemplate SetWindowTemplateFields(u8 bg,u8 x,u8 y,u8 w,u8 h,u8 pal,u16 base){return (struct WindowTemplate){bg,x,y,w,h,pal,base};}
u8 AddWindow(const struct WindowTemplate*t){win=*t;return 7;}
void FillWindowPixelBuffer(u8 id,u8 fill){assert(id==7);fills[nfills++]=fill;}
void PutWindowTilemap(u8 id){assert(id==7);}
void LoadStdWindowGfx(u8 id,u16 tile,u8 pal){assert(id==7);frame_tile=tile;frame_pal=pal;}
void DrawStdFrameWithCustomTileAndPalette(u8 id,bool8 copy,u16 tile,u8 pal){assert(tile==frame_tile&&pal==frame_pal);FillWindowPixelBuffer(id,0x11);PutWindowTilemap(id);}
void ClearWindowTilemap(u8 id){assert(id==7);}
void ClearStdWindowAndFrameToTransparent(u8 id,bool8 copy){assert(id==7&&copy);}
void RemoveWindow(u8 id){assert(id==7);}
'''
    # The only template here is STR_VAR_1 + literal COINS; expansion is observed
    # separately from the actual decimal conversion and PrintCoinsString calls.
    stub+=r'''
u8* StringExpandPlaceholders(u8*dest,const u8*src){assert(src==gText_Coins);u8*p=dest;for(const u8*s=gStringVar1;*s!=255;s++)*p++=*s;for(const u8*s=src+2;*s!=255;s++)*p++=*s;*p=255;return p;}
'''
    stub+='static const u8 small_widths[]={'+','.join(map(str,w[0]))+'};\n'+r'''
s32 GetStringWidth(u8 font,const u8*s,u8 spacing){assert(font==FONT_SMALL);s32 n=0;for(;*s!=255;s++)n+=small_widths[*s];return n;}
void AddTextPrinterParameterized(u8 id,u8 font,const u8*s,u8 x,u8 y,u8 speed,void*cb){assert(id==7);unsigned k=prints++;calls[k].font=font;calls[k].x=x;calls[k].y=y;calls[k].speed=speed;u8*p=calls[k].codes;do{*p++=*s;}while(*s++!=255);}
'''
    stub+=function(util,'ConvertIntToDecimalStringN')+'\n'+re.sub(r'^#include[^\n]*\n','',source,flags=re.M)
    stub+=r'''
int main(void){unsigned amounts[]={0,1,9,10,99,100,210,260,999,1000,9999,10000,65535};unsigned xy[][2]={{0,0},{0,5},{9,1},{18,14}};for(unsigned i=0;i<13;i++)for(unsigned j=0;j<4;j++){prints=nfills=0;ShowCoinsWindow(amounts[i],xy[j][0],xy[j][1]);assert(prints==2&&nfills==2&&fills[0]==0&&fills[1]==0x11);printf("{\"amount\":%u,\"x\":%u,\"y\":%u,\"window\":{\"bg\":%u,\"left\":%u,\"top\":%u,\"width\":%u,\"height\":%u,\"palette\":%u,\"base\":%u},\"frame_tile\":%u,\"frame_palette\":%u,\"prints\":[",amounts[i],xy[j][0],xy[j][1],win.bg,win.tilemapLeft,win.tilemapTop,win.width,win.height,win.paletteNum,win.baseBlock,frame_tile,frame_pal);for(unsigned k=0;k<prints;k++){if(k)printf(",");printf("{\"font\":%u,\"x\":%u,\"y\":%u,\"speed\":%u,\"codes\":[",calls[k].font,calls[k].x,calls[k].y,calls[k].speed);for(unsigned n=0;calls[k].codes[n]!=255;n++){if(n)printf(",");printf("%u",calls[k].codes[n]);}printf("]}");}printf("]}\n");HideCoinsWindow();}return 0;}
'''
    with tempfile.TemporaryDirectory()as d:
        c=Path(d)/'coins.c';c.write_text(stub);exe=Path(d)/'coins';subprocess.run(['cc','-std=c99','-Wall','-Wextra','-Wno-unused-parameter',str(c),'-o',str(exe)],check=True,capture_output=True);cases=[json.loads(l)for l in subprocess.check_output([str(exe)],text=True).splitlines()]
    money=ROOT.parent/'assets/recreation-photo-printer/oracle/money-002';mframes=(money/'frames.rgba').read_bytes();mcases=json.loads((money/'cases.json').read_text());base=Image.frombytes('RGBA',(240,160),mframes[:240*160*4]).crop((0,0,80,40));palette=[(255,255,255,255),(99,99,99,255),(214,214,206,255),(255,255,255,255)]
    def window(case):
        im=base.copy();im.paste((255,255,255,255),(8,8,72,32))
        for call in case['prints']:
            font=call['font'];pen=call['x'];gymax=13 if font==0 else 14;cell=8 if font==0 else 16;sheet=fonts[font];cols=sheet.width//cell
            for code in call['codes']:
                width=w[font][code]
                for gy in range(gymax):
                    for gx in range(width):
                        x,y=pen+gx,call['y']+gy
                        if 0<=x<64 and 0<=y<24:im.putpixel((8+x,8+y),palette[sheet.getpixel(((code%cols)*cell+gx,(code//cols)*16+gy))])
                pen+=width
        return im
    for i,c in enumerate(mcases):
        expected=Image.frombytes('RGBA',(240,160),mframes[i*240*160*4:(i+1)*240*160*4]);ours=window(c);ox,oy=c['x']*8,c['y']*8
        assert ours.tobytes()==expected.crop((ox,oy,ox+80,oy+40)).tobytes(),f'original money raster sanity {i}'
    raw=b''.join(window(c).tobytes()for c in cases);(o/'windows.rgba').write_bytes(raw);(o/'cases.json').write_text(json.dumps(cases,indent=2)+'\n')
    files=['src/coins.c','src/string_util.c','src/menu.c','src/text.c','graphics/fonts/latin_small.png','graphics/fonts/latin_normal.png'];(o/'provenance.json').write_text(json.dumps({'source':'pret/pokefirered BPRE rev0','oracle':'Original coins.c and ConvertIntToDecimalStringN compiled as C; original font PNGs and native width tables; standard frame from original money oracle','sources':{f:sha(r/f)for f in files},'money_raster_sanity_cases':len(mcases),'cases':len(cases),'window_rgba_size':[80,40],'windows_sha256':sha(o/'windows.rgba')},indent=2)+'\n');print('coins oracle:',len(cases),'cases; matched',len(mcases),'original money frames')
if __name__=='__main__':main()
