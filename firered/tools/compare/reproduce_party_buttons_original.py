#!/usr/bin/env python3
"""Original C Party button tilemap edits, text/window calls and sprite placements."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
from PIL import Image
from reproduce_party_selection_original import function
from reproduce_coins_window_original import widths

ROOT = Path(__file__).resolve().parents[2]


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("reference", type=Path)
    p.add_argument("--output", type=Path, default=ROOT / "assets/party_choose_native")
    p.add_argument("--small-ball-output", type=Path)
    a = p.parse_args(); r = a.reference; g = r / "graphics/party_menu"
    source = (r / "src/party_menu.c").read_text()
    data = (r / "src/data/party_menu.h").read_text()
    strings = (r / "src/strings.c").read_text()
    charmap = dict((c, int(code, 16)) for c, code in re.findall(r"^'(.)'\s*=\s*([0-9A-Fa-f]{2})\s*$", (r / "charmap.txt").read_text(), re.M))
    names = ["DrawCancelConfirmButtons", "CreateCancelConfirmPokeballSprites", "AnimatePartySlot", "CreateCancelConfirmWindows", "DisplayPartyPokemonDescriptionText"]
    bodies = [function(source, n) for n in names]
    declarations = []
    for name in ["sCancelButtonWindowTemplate", "sMultiCancelButtonWindowTemplate", "sConfirmButtonWindowTemplate"]:
        declarations.append(re.search(r"static const struct WindowTemplate " + name + r"\s*=\s*\{.*?\};", data, re.S).group())
    for name in ["gText_PartyMenu_OK", "gFameCheckerText_Cancel", "gOtherText_Exit", "gText_Able", "gText_First_PM", "gText_Second_PM", "gText_Third_PM", "gText_NotAble"]:
        text = re.search(r"const u8 " + name + r'\[\] = _\("([^"\\]*)"\);', strings).group(1)
        codes = [charmap[ch] for ch in text] + [255]
        declarations.append("const u8 " + name + "[]={" + ",".join(map(str, codes)) + "};")
    w = widths((r / "src/text.c").read_text(), "sFontSmallLatinGlyphWidths")
    stub = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
#include "constants/party_menu.h"
#include "characters.h"
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef u8 bool8;
#define FALSE 0
#define TRUE 1
#define FONT_SMALL 0
#define COPYWIN_GFX 2
#define PIXEL_FILL(n) ((n)*17)
#define SLOT_CONFIRM 6
#define SLOT_CANCEL 7
#define MON_DATA_SPECIES 0
#define SPECIES_NONE 0
struct WindowTemplate {u8 bg,tilemapLeft,tilemapTop,width,height,paletteNum;u16 baseBlock;};
u16 bgmap[1024],original[1024],sConfirmButton_Tilemap[14],sCancelButton_Tilemap[14];
struct {unsigned menuType,layout,action,slotId;}gPartyMenu;
struct Internal {unsigned chooseMultiple;u8 spriteIdConfirmPokeball,spriteIdCancelPokeball;}internal,*sPartyMenuInternal=&internal;
#define DRAW_TEXT_ONLY 1
#define DRAW_MENU_BOX_ONLY 2
#define FONT_NORMAL_COPY_1 4
struct Info {void (*blitFunc)(u8,u8,u8,u8,u8,bool8);u8 descTextLeft,descTextTop,descTextWidth,descTextHeight;};
struct PartyMenuBox {u8 monSpriteId,pokeballSpriteId,windowId;struct Info*infoRects;}sPartyMenuBoxes[6];
int gPlayerParty[6];
unsigned GetMonData(int *p,unsigned f){return 0;}
void LoadPartyBoxPalette(void *p,unsigned f){}
unsigned GetPartyBoxPaletteFlags(u8 s,u8 a){return 0;}
void AnimateSelectedPartyIcon(u8 s,u8 a){}
struct Sprite {unsigned x,y,size,frame;}sprites[2];unsigned ns;
u8 CreateSmallPokeballButtonSprite(u8 x,u8 y){sprites[ns]=(struct Sprite){x,y,16,0};return ns++;}
u8 CreatePokeballButtonSprite(u8 x,u8 y){sprites[ns]=(struct Sprite){x,y,32,0};return ns++;}
void PartyMenuStartSpriteAnim(u8 s,u8 a){assert(s<ns);sprites[s].frame=a;}
void AnimatePartySlot(u8 slot,u8 animNum);
void CopyToBgTilemapBufferRect_ChangePalette(u8 bg,const void*src,u8 x,u8 y,u8 w,u8 h,u8 pal){
 assert(bg==1&&pal==17);const u16*p=src;for(unsigned j=0;j<h;j++)for(unsigned i=0;i<w;i++)bgmap[(y+j)*32+x+i]=p[j*w+i];
}
void SetBgTilemapPalette(u8 bg,u8 x,u8 y,u8 w,u8 h,u8 pal){
 assert(bg==1);for(unsigned j=0;j<h;j++)for(unsigned i=0;i<w;i++){unsigned k=(y+j)*32+x+i;bgmap[k]=(bgmap[k]&0xFFF)|(pal<<12);}
}
void FillBgTilemapBufferRect(u8 bg,u16 tile,u8 x,u8 y,u8 w,u8 h,u8 pal){}
void ScheduleBgCopyTilemapToVram(unsigned bg){}
struct Print {struct WindowTemplate win;unsigned font,x,y,n;u8 codes[32],colors[3];}prints[16];unsigned np,nw;
struct WindowTemplate windows[2];
u8 AddWindow(const struct WindowTemplate*t){assert(nw<2);windows[nw]=*t;return nw++;}
void FillWindowPixelBuffer(u8 id,u8 n){assert(n==0);}
void PutWindowTilemap(u8 id){}
void CopyWindowToVram(u8 id,unsigned mode){}
const u8 sFontColorTable[][3]={{TEXT_COLOR_TRANSPARENT,TEXT_COLOR_LIGHT_GRAY,TEXT_COLOR_DARK_GRAY}};
void AddTextPrinterParameterized3(u8 id,u8 font,u8 x,u8 y,const u8*c,int speed,const u8*s){
 assert(np<16&&(font==0||font==4)&&(speed==-1||speed==0));struct Print*p=&prints[np++];p->win=windows[id];p->font=font;p->x=x;p->y=y;memcpy(p->colors,c,3);p->n=0;while(*s!=255)p->codes[p->n++]=*s++;
}
void AddTextPrinterParameterized4(u8 id,u8 font,u8 x,u8 y,u8 ls,u8 vs,const u8*c,int speed,const u8*s){AddTextPrinterParameterized3(id,font,x,y,c,speed,s);}
'''
    stub += "static const u8 widths[]={" + ",".join(map(str, w)) + "};\n"
    stub += "unsigned GetStringWidth(u8 f,const u8*s,int spacing){unsigned n=0;while(*s!=255)n+=widths[*s++];return n;}\n"
    declarations.append("const u8*const sDescriptionStringTable[10]={[1]=gText_Able,[2]=gText_First_PM,[3]=gText_Second_PM,[4]=gText_Third_PM,[6]=gText_NotAble};")
    harness = stub + "\n".join(declarations + bodies) + r'''
int main(int argc,char**argv){
 assert(argc==4);FILE*f=fopen(argv[1],"rb");assert(f&&fread(original,2,1024,f)==1024);fclose(f);
 f=fopen(argv[2],"rb");assert(f&&fread(sConfirmButton_Tilemap,2,14,f)==14);fclose(f);
 f=fopen(argv[3],"rb");assert(f&&fread(sCancelButton_Tilemap,2,14,f)==14);fclose(f);
 unsigned configs[][2]={{0,0},{0,7},{1,0},{1,6},{1,7}};
 for(unsigned k=0;k<5;k++){
  memcpy(bgmap,original,sizeof(bgmap));memset(sprites,0,sizeof(sprites));ns=np=nw=0;internal.chooseMultiple=configs[k][0];gPartyMenu.menuType=internal.chooseMultiple?PARTY_MENU_TYPE_CHOOSE_MULTIPLE_MONS:PARTY_MENU_TYPE_FIELD;
  CreateCancelConfirmPokeballSprites();if(internal.chooseMultiple)AnimatePartySlot(6,0);AnimatePartySlot(7,0);if(configs[k][1]>=6)AnimatePartySlot(configs[k][1],1);CreateCancelConfirmWindows(internal.chooseMultiple);
  printf("{\"multiple\":%u,\"cursor\":%u,\"tilemap\":[",configs[k][0],configs[k][1]);for(unsigned i=0;i<1024;i++)printf("%s%u",i?",":"",bgmap[i]);printf("],\"sprites\":[");for(unsigned i=0;i<ns;i++)printf("%s{\"x\":%u,\"y\":%u,\"size\":%u,\"frame\":%u}",i?",":"",sprites[i].x,sprites[i].y,sprites[i].size,sprites[i].frame);printf("],\"prints\":[");
  for(unsigned i=0;i<np;i++){struct Print*p=&prints[i];printf("%s{\"left\":%u,\"top\":%u,\"width\":%u,\"height\":%u,\"x\":%u,\"y\":%u,\"colors\":[%u,%u,%u],\"codes\":[",i?",":"",p->win.tilemapLeft,p->win.tilemapTop,p->win.width,p->win.height,p->x,p->y,p->colors[0],p->colors[1],p->colors[2]);for(unsigned j=0;j<p->n;j++)printf("%s%u",j?",":"",p->codes[j]);printf("]}");}puts("]}");
 }
 struct Info info={0,0,0,64,16};struct PartyMenuBox box={0,0,0,&info};windows[0]=(struct WindowTemplate){0,0,0,8,2,3,0};
 unsigned labels[]={1,2,3,4,6};for(unsigned k=0;k<5;k++){np=0;DisplayPartyPokemonDescriptionText(labels[k],&box,DRAW_TEXT_ONLY);struct Print*p=&prints[0];
 printf("{\"description\":%u,\"font\":%u,\"colors\":[%u,%u,%u],\"codes\":[",labels[k],p->font,p->colors[0],p->colors[1],p->colors[2]);for(unsigned j=0;j<p->n;j++)printf("%s%u",j?",":"",p->codes[j]);puts("]}");}

}
'''
    with tempfile.TemporaryDirectory() as directory:
        c = Path(directory) / "oracle.c"; binary = Path(directory) / "oracle"; c.write_text(harness)
        subprocess.run(["cc", "-std=c11", "-O2", "-I", str(r / "include"), str(c), "-o", str(binary)], check=True)
        cases = [json.loads(line) for line in subprocess.check_output([str(binary), str(g / "bg.bin"), str(g / "confirm_button.bin"), str(g / "cancel_button.bin")], text=True).splitlines()]
    descriptions=[case for case in cases if "description" in case];cases=[case for case in cases if "description" not in case]
    background = Image.open(g / "bg.png"); palette = background.getpalette(); glyphs = Image.open(r / "graphics/fonts/latin_small.png")
    color = lambda index: tuple(palette[index*3:index*3+3]) + (255,)
    def bg(case):
        image = Image.new("RGBA", (240, 160))
        for y in range(160):
            for x in range(240):
                entry = case["tilemap"][y//8*32+x//8]; tile = entry & 1023; gx = 7-x%8 if entry & 1024 else x%8; gy = 7-y%8 if entry & 2048 else y%8
                nibble = background.getpixel((tile%(background.width//8)*8+gx, tile//(background.width//8)*8+gy)) & 15
                image.putpixel((x,y), color((entry>>12)*16+nibble))
        return image
    backgrounds = []; overlays = []
    for case in cases:
        image = bg(case); backgrounds.append(image.tobytes())
        for sprite in case["sprites"]:
            size = sprite["size"]; sheet = Image.open(g / ("pokeball_small.png" if size==16 else "pokeball.png")); pal=sheet.getpalette()
            for y in range(size):
                for x in range(size):
                    value=sheet.getpixel((x,sprite["frame"]*size+y)); px=sprite["x"]-size//2+x;py=sprite["y"]-size//2+y
                    if value and 0<=px<240 and 0<=py<160:image.putpixel((px,py),tuple(pal[value*3:value*3+3])+(255,))
        for call in case["prints"]:
            pen=call["x"]
            for code in call["codes"]:
                for y in range(16):
                    for x in range(w[code]):
                        shade=glyphs.getpixel((code%32*8+x,code//32*16+y));px=pen+x;py=call["y"]+y
                        if shade in [1,2] and 0<=px<call["width"]*8 and 0<=py<call["height"]*8:image.putpixel((call["left"]*8+px,call["top"]*8+py),color(3*16+call["colors"][shade]))
                pen+=w[code]
        overlays.append(image.crop((184,128,240,160)).tobytes())
    normal = Image.open(r/"graphics/fonts/latin_normal.png")
    normal_widths=widths((r/"src/text.c").read_text(),"sFontNormalCopy1LatinGlyphWidths")
    description_frames=[]
    for call in descriptions:
        assert call["font"]==4
        image=Image.new("RGBA",(64,16),(17,33,51,255));pen=0
        for code in call["codes"]:
            for y in range(14):
                for x in range(normal_widths[code]):
                    shade=normal.getpixel((code%16*16+x,code//16*16+y))
                    if shade in [1,2] and pen+x<64:image.putpixel((pen+x,y),color(48+call["colors"][shade]))
            pen+=normal_widths[code]
        description_frames.append(image.tobytes())
    a.output.mkdir(parents=True,exist_ok=True)
    (a.output/"descriptions.json").write_text(json.dumps(descriptions,indent=2)+"\n")
    (a.output/"descriptions.rgba").write_bytes(b"".join(description_frames))
    (a.output/"cases.json").write_text(json.dumps(cases,indent=2)+"\n")
    (a.output/"backgrounds.rgba").write_bytes(b"".join(backgrounds));(a.output/"buttons.rgba").write_bytes(b"".join(overlays))
    small=Image.open(g/"pokeball_small.png"); pal=small.getpalette(); raw=bytearray()
    for y in range(small.height):
        for x in range(small.width):
            value=small.getpixel((x,y));raw.extend(pal[value*3:value*3+3]+[255 if value else 0])
    (a.output/"small_pokeball.rgba").write_bytes(raw)
    if a.small_ball_output is not None:
        a.small_ball_output.write_bytes(raw)
    provenance={"reference_commit":subprocess.check_output(["git","rev-parse","HEAD"],cwd=r,text=True).strip(),"functions":{n:hashlib.sha256(b.encode()).hexdigest()for n,b in zip(names,bodies)},"sources":{str(p.relative_to(r)):hashlib.sha256(p.read_bytes()).hexdigest()for p in [r/"src/party_menu.c",r/"src/data/party_menu.h",r/"src/strings.c",r/"src/text.c",r/"charmap.txt",r/"include/characters.h",r/"tools/gbagfx/font.c",g/"bg.png",g/"bg.bin",g/"confirm_button.bin",g/"cancel_button.bin",g/"pokeball.png",g/"pokeball_small.png",r/"graphics/fonts/latin_small.png",r/"graphics/fonts/latin_normal.png"]},"cases":5,"background_bytes_per_case":240*160*4,"button_region":[184,128,56,32],"scope":"Original C tilemap/palette writes, sprite placement/frame and button window/text calls. Raster original indexed assets; does not cover chooser controller, summary or field return."}
    (a.output/"provenance.json").write_text(json.dumps(provenance,indent=2)+"\n");print(json.dumps({"cases":5,"scope":provenance["scope"]}))


if __name__=="__main__":main()
