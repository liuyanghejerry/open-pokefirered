#!/usr/bin/env python3
"""Replay all Fame messages with literal original printers and real font data.

The host supplies one 26x4 window, live-source deferred transfers, and input.
CPU pixels and queued transfers are observed separately from publication.
"""
import argparse
import hashlib
import json
import re
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "assets"
PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def function(source, name):
    match = re.search(r"^(?:static )?[^\n;{}]*\b" + name + r"\([^;{}]*\)\s*\n\{", source, re.M)
    assert match, name
    at = source.index("{", match.start()) + 1
    depth = 1
    while depth:
        depth += (source[at] == "{") - (source[at] == "}")
        at += 1
    return source[match.start():at]


HOST = r'''
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "text.h"
#include "quest_log_constants.h"
#define A_BUTTON 1
#define B_BUTTON 2
#define JOY_NEW(k) (new_keys & (k))
#define JOY_HELD(k) (held_keys & (k))
#define PIXEL_FILL(v) ((v)*17)
#define COPYWIN_GFX 2
#define SE_SELECT 5
#define ARRAY_COUNT(a) (sizeof(a)/sizeof((a)[0]))
#define CURSOR_DELAY 8
#define DARK_DOWN_ARROW_OFFSET 512
static u16 new_keys, held_keys;
u8 gQuestLogState;
TextFlags gTextFlags;
struct GlyphInfo gGlyphInfo;
static struct FontInfo fonts[8] = {[2]={.fontFunction=FontFunc_Normal,.maxLetterHeight=14}};
const struct FontInfo *gFonts = fonts;
struct Save2 {u8 optionsTextSpeed;} save2, *gSaveBlock2Ptr=&save2;
static const u8 sWindowVerticalScrollSpeeds[3]={1,2,4};
static const u8 sDownArrowYCoords[4]={0,16,32,16};
static u8 sDownArrowTiles[1024];
static int gMPlayInfo_BGM;
static struct TextPrinter sTempTextPrinter, sTextPrinters[NUM_TEXT_PRINTERS];
static u8 pixels[208*32], visible[3328];
static unsigned copies, pending, sounds;
void PlayBGM(u16 n){abort();}
void PlaySE(u16 n){if(n!=SE_SELECT)abort();sounds++;}
void m4aMPlayStop(void *p){abort();}
void m4aMPlayContinue(void *p){abort();}
bool8 IsSEPlaying(void){return FALSE;}
void FillWindowPixelBuffer(u8 id,u8 fill){if(id!=2)abort();memset(pixels,fill&15,sizeof(pixels));}
void CopyWindowToVram(u8 id,u8 mode){if(id!=2||(mode!=2&&mode!=3))abort();copies++;pending++;}
void FillWindowPixelRect(u8 id,u8 fill,u16 x,u16 y,u16 w,u16 h){
 if(id!=2)abort();for(unsigned yy=y;yy<y+h&&yy<32;yy++)for(unsigned xx=x;xx<x+w&&xx<208;xx++)pixels[yy*208+xx]=fill&15;
}
void BlitBitmapRectToWindow(u8 id,const u8 *src,u16 sx,u16 sy,u16 sw,u16 sh,u16 dx,u16 dy,u16 w,u16 h){
 if(id!=2||src!=sDownArrowTiles||sw!=128||sh!=16)abort();
 for(unsigned y=0;y<h&&dy+y<32;y++)for(unsigned x=0;x<w&&dx+x<208;x++){
  unsigned xx=sx+x,yy=sy+y,at=((yy/8)*(sw/8)+xx/8)*32+(yy%8)*4+xx%8/2;
  u8 q=(src[at]>>((xx&1)*4))&15;if(q)pixels[(dy+y)*208+dx+x]=q;
 }
}
void ScrollWindow(u8 id,u8 mode,u8 amount,u8 fill){
 if(id!=2||mode!=0||amount>32)abort();memmove(pixels,pixels+amount*208,(32-amount)*208);memset(pixels+(32-amount)*208,fill&15,amount*208);
}
void ClearTextSpan(struct TextPrinter *p,u32 width){abort();}
u8 DrawKeypadIcon(u8 a,u8 b,u16 c,u16 d){abort();}
void CopyGlyphToWindow(struct TextPrinter *p){
 for(unsigned y=0;y<gGlyphInfo.height;y++)for(unsigned x=0;x<gGlyphInfo.width;x++){
  unsigned xx=p->printerTemplate.currentX+x,yy=p->printerTemplate.currentY+y;
  unsigned at=(y/8)*64+(x/8)*32+(y%8)*4+(x%8)/2;
  u8 q=(gGlyphInfo.pixels[at]>>((x&1)*4))&15;
  if(q&&xx<208&&yy<32)pixels[yy*208+xx]=q;
 }
}
static void pack(u8 *out){
 memset(out,0,3328);for(unsigned y=0;y<32;y++)for(unsigned x=0;x<208;x++){
  unsigned at=((y/8)*26+x/8)*32+(y%8)*4+(x%8)/2;out[at]|=pixels[y*208+x]<<((x&1)*4);
 }
}
static u32 hash(const u8 *p,unsigned n){u32 h=2166136261u;for(unsigned i=0;i<n;i++)h=(h^p[i])*16777619u;return h;}
static void le32(u8 *p,u32 n){for(int i=0;i<4;i++)p[i]=(n>>(8*i))&255;}
'''

MAIN = r'''
int main(int argc,char **argv){if(argc!=6)return 1;
LOAD_FONTS
 load(argv[3],"down-arrow.4bpp",sDownArrowTiles,sizeof(sDownArrowTiles));
 FILE *in=fopen(argv[4],"rb"),*trace=fopen(argv[5],"wb");if(!in||!trace)return 2;
 puts("[");unsigned cases=0;
 for(unsigned text=0;text<128;text++){
  int lo=fgetc(in),hi=fgetc(in);if(lo<0||hi<0)abort();unsigned len=lo+256*hi;u8 raw[1024];
  if(len>sizeof(raw)||fread(raw,1,len,in)!=len)abort();
  for(unsigned speed=0;speed<3;speed++)for(unsigned mode=0;mode<2;mode++){
   memset(sTextPrinters,0,sizeof(sTextPrinters));memset(&sTempTextPrinter,0,sizeof(sTempTextPrinter));
   memset(&gTextFlags,0,sizeof(gTextFlags));gTextFlags.canABSpeedUpPrint=TRUE;save2.optionsTextSpeed=speed;
   copies=pending=sounds=0;memset(visible,0x11,sizeof(visible));FillWindowPixelBuffer(2,0x11);
   static const u8 speeds[3]={8,4,1};AddTextPrinterParameterized2(2,2,raw,speeds[speed],NULL,2,1,3);
   CopyWindowToVram(2,3);u8 records[10000][48];unsigned count=0,waiting=0;uint64_t digest=14695981039346656037ull;
   struct TextPrinter *p=&sTextPrinters[2];
   do {
    unsigned f=count;int wait=p->state>=1&&p->state<=3;waiting=wait?waiting+1:0;
    held_keys=mode?(f%11<7):0;new_keys=mode?(f%11==0):(wait&&waiting%23==0);if(!mode)held_keys=new_keys;
    RunTextPrinters();u8 cpu[3328];pack(cpu);
    int hold=mode&&f%7<3&&p->active,callback=!(mode&&f%13<3);
    u8 *r=records[count];r[0]=new_keys;r[1]=held_keys;r[2]=hold;r[3]=callback;
    r[4]=p->state;r[5]=p->active;r[6]=p->delayCounter;r[7]=p->subUnion.sub.hasPrintBeenSpedUp;
    r[8]=p->printerTemplate.currentX;r[9]=p->printerTemplate.currentY;r[10]=p->subUnion.sub.downArrowDelay;r[11]=p->subUnion.sub.downArrowYPosIdx;
    r[12]=p->scrollDistance;r[13]=p->subUnion.sub.autoScrollDelay;r[14]=p->printerTemplate.fgColor;r[15]=p->printerTemplate.bgColor;r[16]=p->printerTemplate.shadowColor;r[17]=p->textSpeed;
    unsigned offset=p->printerTemplate.currentChar-raw;r[18]=offset&255;r[19]=offset>>8;
    le32(r+20,copies);le32(r+24,sounds);le32(r+28,hash(cpu,3328));le32(r+32,hash(visible,3328));le32(r+36,pending);
    // DMA reads the current CPU source even if this scene's VBlank callback is paused.
    if(pending&&!hold){memcpy(visible,cpu,3328);pending=0;}
    le32(r+40,hash(visible,3328));le32(r+44,pending);
    for(unsigned i=0;i<48;i++)digest=(digest^r[i])*1099511628211ull;
    if(++count==10000)abort();
   }while(p->active);
   u8 header[8]={text,speed,mode,0};le32(header+4,count);fwrite(header,1,8,trace);fwrite(records,48,count,trace);
   printf("%s{\"text\":%u,\"speed\":%u,\"mode\":%u,\"frames\":%u,\"digest\":\"%016llx\",\"first\":[",cases?",\n":"",text,speed,mode,count,(unsigned long long)digest);
   for(unsigned f=0;f<4&&f<count;f++){printf("%s[",f?",":"");for(unsigned i=0;i<48;i++)printf("%s%u",i?",":"",records[f][i]);putchar(']');}
   printf("],\"cpu\":%u,\"visible\":%u,\"copies\":%u,\"sounds\":%u}",hash(visible,3328),hash(visible,3328),copies,sounds);cases++;
  }
 }
 if(fgetc(in)!=EOF||cases!=768)abort();puts("\n]");return fclose(trace)||fclose(in)||ferror(stdout);
}
'''


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    assert not args.output.exists(), args.output
    args.output.mkdir(parents=True)
    assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
    records = []

    def original(path, name):
        body = function((args.reference / path).read_text(), name)
        records.append({"source": path, "name": name, "sha256": sha(body.encode())})
        return body

    font_path = ASSETS / "field_message_native/font-oracle/glyph.original.c"
    font_source = font_path.read_text()
    font_provenance = json.loads(font_path.with_name("provenance.json").read_text())
    assert sha(font_path.read_bytes()) == font_provenance["oracle_sha256"]
    for rel, digest in font_provenance["input_sha256"].items():
        assert sha((ROOT.parent / rel).read_bytes()) == digest, rel
    headers = ["text.h", "global.h", "characters.h", "quest_log_constants.h"]
    for name in headers:
        (args.output / name).write_bytes((ASSETS / "field_message_native/terminal-eos-native" / name).read_bytes())
        if name != "global.h":
            reference = "constants/quest_log.h" if name == "quest_log_constants.h" else name
            assert (args.output / name).read_bytes() == (args.reference / "include" / reference).read_bytes()
    font = font_source[font_source.index("static u16 sFontHalfRowLookupTable"):font_source.index("static void load(")]
    loader = font_source[font_source.index("static void load("):font_source.index("int main(")]
    loads = "#define FIELD" + font_source.split("#define FIELD")[1].split("int fonts[]")[0]
    functions = []
    for name in ["TextPrinterInitDownArrowCounters", "TextPrinterDrawDownArrow", "TextPrinterClearDownArrow", "TextPrinterWaitAutoMode", "TextPrinterWaitWithDownArrow", "TextPrinterWait", "RenderText", "FontFunc_Normal"]:
        functions.append(original("src/text.c", name))
    for name in ["AddTextPrinter", "RunTextPrinters", "RenderFont"]:
        functions.append(original("src/text_printer.c", name))
    functions.append(original("src/new_menu_helpers.c", "AddTextPrinterParameterized2"))
    driver = HOST + font + "\nvoid DecompressGlyph_NormalCopy1(u16 c,bool32 j){DecompressGlyph_Normal(c,j);}\nvoid DecompressGlyph_NormalCopy2(u16 c,bool32 j){DecompressGlyph_Normal(c,j);}\n"
    driver += "\n".join(functions) + "\n" + loader + MAIN.replace("LOAD_FONTS", loads)
    (args.output / "printer-host-oracle.c").write_text(driver)
    # Input bytes are the separately ROM-verified Fame table; expand only the
    # two placeholders present, with controlled fixture names RED and BLUE.
    ui_path = ASSETS / "fame_checker_native/ui-data.json"
    ui = json.loads(ui_path.read_text())
    names = ui["tables"]["sFameCheckerNameAndQuotesPointers"] + ui["tables"]["sFameCheckerFlavorTextPointers"]
    assert len(names) == len(set(names)) == 128
    inputs = bytearray()
    for name in names:
        source = ui["texts"][name]
        raw, at = bytearray(), 0
        while at < len(source):
            if source[at] == 253:
                raw.extend({1: [0xcc, 0xbf, 0xbe], 6: [0xbc, 0xc6, 0xcf, 0xbf]}[source[at + 1]])
                at += 2
            else:
                raw.append(source[at])
                at += 1
        inputs.extend(struct.pack("<H", len(raw)))
        inputs.extend(raw)
    (args.output / "inputs.bin").write_bytes(inputs)
    arrow = (ASSETS / "teachy_tv_native/down_arrows.shades").read_bytes()
    assert len(arrow) == 128 * 16
    packed = bytearray(1024)
    for y in range(16):
        for x in range(128):
            at = ((y // 8) * 16 + x // 8) * 32 + y % 8 * 4 + x % 8 // 2
            packed[at] |= arrow[y * 128 + x] << ((x & 1) * 4)
    (args.output / "down-arrow.4bpp").write_bytes(packed)
    outputs = []
    for opt in ["O0", "O2"]:
        exe = args.output / opt
        result = subprocess.run(["cc", "-std=gnu11", "-" + opt, "-fwrapv", "-fno-strict-aliasing", "-w", str(args.output / "printer-host-oracle.c"), "-o", str(exe)], capture_output=True, text=True)
        assert result.returncode == 0, result.stderr
        command = [str(exe), str(ASSETS / "field_message_native/fonts"), str(ASSETS / "mailbox_native"), str(args.output), str(args.output / "inputs.bin"), str(args.output / (opt + "-trace.bin"))]
        result = subprocess.run(command, capture_output=True)
        assert result.returncode == 0, (result.returncode, result.stderr)
        outputs.append(result.stdout)
    assert outputs[0] == outputs[1]
    assert (args.output / "O0-trace.bin").read_bytes() == (args.output / "O2-trace.bin").read_bytes()
    cases = json.loads(outputs[0])
    fixture = {"names": names, "cases": cases}
    (args.output / "printer-cases.json").write_text(json.dumps(fixture, separators=(",", ":")) + "\n")
    manifest = {
        "pin": PIN, "cases": len(cases), "frames": sum(case["frames"] for case in cases),
        "O0_O2_identical": True, "literal_functions": records,
        "ui_sha256": sha(ui_path.read_bytes()), "font_provenance": font_provenance,
        "arrow_shades_sha256": sha(arrow), "host_sha256": sha(driver.encode()),
        "host_input_sha256": {name: sha((args.output / name).read_bytes()) for name in headers + ["inputs.bin", "down-arrow.4bpp"]},
        "trace_sha256": sha((args.output / "O0-trace.bin").read_bytes()),
        "fixture_sha256": sha((args.output / "printer-cases.json").read_bytes()),
        "scope": "128 ROM-extracted Fame streams, 3 options, idle/prompt and held/fresh A. Literal registration, RenderFont/RunTextPrinters, RenderText and arrow/wait callbacks; qualified original glyph decompression. Typed 208x32 window/blit/scroll and deferred live-source DMA host leaves. Controlled RED/BLUE placeholder expansion; canAB=true, autoScroll=false, QL=0. Second input mode holds DMA and gates scene VBlank independently. No parent flag inheritance, full-screen, audio, ABI or ROM subframe proof. Unused glyph/icon/music leaves abort.",
    }
    (args.output / "printer-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({k: manifest[k] for k in ["cases", "frames", "O0_O2_identical", "trace_sha256"]}))


if __name__ == "__main__":
    main()
