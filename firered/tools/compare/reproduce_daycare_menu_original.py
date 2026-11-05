#!/usr/bin/env python3
"""Day-Care list: unchanged C input/print functions, original font pixels.

Box data, computed levels and resource/DMA APIs are declared service stubs.
This tests the menu, not growth calculation or complete ROM frame timing.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]


def function(source, name):
    m = re.search(r"^[^\n]*\b" + name + r"\([^\n]*\n\{", source, re.M)
    if not m:
        raise ValueError(name)
    depth = 0
    for i in range(source.index("{", m.start()), len(source)):
        depth += (source[i] == "{") - (source[i] == "}")
        if not depth:
            return source[m.start():i + 1]
    raise ValueError(name)


STUB = r'''
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;typedef int16_t s16;typedef u8 bool8;typedef u16 bool16;
#define TRUE 1
#define FALSE 0
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define DPAD_LEFT 32
#define DPAD_RIGHT 16
#define L_BUTTON 512
#define R_BUTTON 256
#define JOY_NEW(k) (gMain.newKeys&(k))
#define LIST_CANCEL -2
#define LIST_HEADER -3
#define LIST_NOTHING_CHOSEN -1
#define LIST_NO_MULTIPLE_SCROLL 0
#define LIST_MULTIPLE_SCROLL_DPAD 1
#define LIST_MULTIPLE_SCROLL_L_R 2
#define DAYCARE_LEVEL_MENU_EXIT 5
#define DAYCARE_EXITED_LEVEL_MENU 2
#define COPYWIN_GFX 2
#define SE_SELECT 5
#define tMenuListTaskId data[0]
#define tWindowId data[1]
struct {u16 newKeys,newAndRepeatedKeys;}gMain;
struct ListMenuItem {const u8*label;s32 index;};
struct ListMenuTemplate {const struct ListMenuItem*items;u16 totalItems,maxShowed;u8 windowId,scrollMultiple;};
struct ListMenu {struct ListMenuTemplate template;u16 cursorPos,itemsAbove;};
struct Task {s16 data[128];bool8 active;}gTasks[2];
static const struct ListMenuItem items[]={{NULL,0},{NULL,1},{NULL,5}};
u16 gSpecialVar_Result;
u8 sounds,windowLive,enabled;u16 lifecycle;
void PlaySE(u16 id){assert(id==SE_SELECT);sounds++;}
void CopyWindowToVram(u8 id,u8 mode){}
void ListMenuErasePrintedCursor(struct ListMenu*l,u16 row){}
void ListMenuDrawCursor(struct ListMenu*l){}
void ListMenuScroll(struct ListMenu*l,u8 count,bool8 down){assert(0);}
void ListMenuDefaultCursorMoveFunc(s32,bool8,struct ListMenu*);
static void ListMenuCallSelectionChangedCallback(struct ListMenu*l,u8 init){ListMenuDefaultCursorMoveFunc(0,init,l);}
static u8 ListMenuUpdateSelectedRowIndexAndScrollOffset(struct ListMenu*,bool8);
static bool8 ListMenuChangeSelection(struct ListMenu*,bool8,u8,bool8);
void DestroyListMenuTask(u8 id,void*a,void*b){assert(id==0&&gTasks[id].active);gTasks[id].active=0;lifecycle=lifecycle*10+1;}
void ClearStdWindowAndFrame(u8 id,bool8 copy){assert(copy);lifecycle=lifecycle*10+2;}
void RemoveWindow(u8 id){assert(windowLive);windowLive=0;lifecycle=lifecycle*10+3;}
void DestroyTask(u8 id){assert(id==1&&gTasks[id].active);gTasks[id].active=0;lifecycle=lifecycle*10+4;}
void ScriptContext_Enable(void){enabled=1;lifecycle=lifecycle*10+5;}
#define EOS 255
#define POKEMON_NAME_LENGTH 10
#define DAYCARE_MON_COUNT 2
#define GENDER_COUNT 2
#define MALE 0
#define FEMALE 1
#define MON_MALE 0
#define MON_FEMALE 254
#define CHAR_MALE 0xB5
#define CHAR_FEMALE 0xB6
#define MON_DATA_NICKNAME 2
#define FONT_NORMAL_COPY_2 3
#define STR_CONV_MODE_LEFT_ALIGN 0
#define REVISION 0
static const u8 gText_Lv[]={249,5,255,0},gText_MaleSymbol4[]={0xB5,255},gText_FemaleSymbol4[]={0xB6,255},gText_GenderlessSymbol[]={255};
struct BoxPokemon {u8 nickname[20];u8 gender,level;};
struct DayCareMon {struct BoxPokemon mon;u32 steps;};
struct DayCare {struct DayCareMon mons[2];};
struct {struct DayCare daycare;}save,*gSaveBlock1Ptr=&save;
struct TextPrinterTemplate {const u8*currentChar;u8 windowId,fontId,x,y,currentX,currentY,unk,letterSpacing,lineSpacing,fgColor,bgColor,shadowColor;};
struct {u8 useAlternateDownArrow;}gTextFlags;
struct TextPrinterTemplate calls[8];u8 strings[8][40],nprints;
u32 GetBoxMonData(struct BoxPokemon*m,int field,u8*dest){assert(field==MON_DATA_NICKNAME);memcpy(dest,m->nickname,20);return 0;}
u8 GetBoxMonGender(struct BoxPokemon*m){return m->gender;}
u8 GetLevelAfterDaycareSteps(struct BoxPokemon*m,u32 steps){return m->level;}
u8*StringAppend(u8*d,const u8*s){while(*d!=EOS)d++;while(*s!=EOS)*d++=*s++;*d=EOS;return d;}
void AddTextPrinter(struct TextPrinterTemplate*p,u8 speed,void*cb){assert(speed==255);calls[nprints]=*p;u8 i=0;do{strings[nprints][i]=p->currentChar[i];}while(p->currentChar[i++]!=EOS);nprints++;}
u8*ConvertIntToDecimalStringN(u8*d,u32 n,u8 mode,u8 digits){assert(mode==0&&digits==3);char s[16];sprintf(s,"%u",n);for(char*p=s;*p;p++)*d++=0xA1+(*p-'0');*d=255;return d;}
'''


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("reference", type=Path)
    ap.add_argument("--output", type=Path, default=ROOT / "crates/firered-app/tests/fixtures/daycare_menu")
    args = ap.parse_args()
    files = {n: (args.reference / n).read_text() for n in
             ("src/daycare.c", "src/list_menu.c", "src/string_util.c", "src/text.c", "charmap.txt")}
    width_body = re.search(r"sFontNormalLatinGlyphWidths\[\].*?\{(.*?)\};", files["src/text.c"], re.S)[1]
    width_body = re.sub(r"/\*.*?\*/|//[^\n]*", "", width_body, flags=re.S)
    widths = [int(v, 0) for v in re.findall(r"0x[0-9a-fA-F]+|\d+", width_body)]
    body = STUB + "\nstatic const u8 widths[]={" + ",".join(map(str, widths)) + "};\n"
    body += r'''
u32 GetStringWidth(u8 font,const u8*s,u8 spacing){assert(font==3&&spacing==0);u32 n=0;while(*s!=255){u16 c=*s++;if(c==249)c=256+*s++;n+=widths[c];}return n;}
'''
    names = {
        "src/list_menu.c": ["ListMenuUpdateSelectedRowIndexAndScrollOffset", "ListMenuChangeSelection", "ListMenu_ProcessInput", "ListMenuDefaultCursorMoveFunc"],
        "src/string_util.c": ["StringCopy_Nickname"],
        "src/daycare.c": ["Task_HandleDaycareLevelMenuInput", "DayCare_GetBoxMonNickname", "NameHasGenderSymbol", "AppendGenderSymbol", "AppendMonGenderSymbol", "DaycareAddTextPrinter", "DaycarePrintMonNickname", "DaycarePrintMonLvl", "DaycarePrintMonInfo"],
    }
    for file, functions in names.items():
        body += "\n" + "\n".join(function(files[file], f) for f in functions)
    charmap = {m[1]: int(m[2], 16) for m in re.finditer(r"^'(.*?)'\s*=\s*([0-9A-F]{2})\s*$", files["charmap.txt"], re.M)}
    cases = [
        [("FIRST",0,23),("SECOND",254,20)],
        [("NIDORAN♂",0,5),("NIDORAN♀",254,100)],
        [("MIX♂♀",0,99),("PORYGON2",255,1)],
        [("ABCDEFGHIJ",254,10),("MR. MIME",0,50)],
    ]
    body += r'''
void reset(u16 row){memset(gTasks,0,sizeof(gTasks));gTasks[0].active=gTasks[1].active=1;struct ListMenu*l=(void*)gTasks[0].data;l->template=(struct ListMenuTemplate){items,3,3,1,0};l->itemsAbove=row;gTasks[1].tMenuListTaskId=0;gTasks[1].tWindowId=1;windowLive=1;sounds=enabled=0;lifecycle=0;gSpecialVar_Result=77;}
void print_case(void){nprints=0;DaycarePrintMonInfo(1,0,0);DaycarePrintMonInfo(1,1,14);printf("[");for(u8 i=0;i<nprints;i++){if(i)printf(",");printf("{\"font\":%u,\"x\":%u,\"y\":%u,\"raw\":[",calls[i].fontId,calls[i].x,calls[i].y);for(u8 j=0;strings[i][j]!=255;j++)printf("%s%u",j?",":"",strings[i][j]);printf(",255]}");}puts("]");}
int main(int argc,char**argv){if(argc==1){u16 repeated[]={0,64,128,192};for(u16 row=0;row<3;row++)for(u16 keys=0;keys<1024;keys++)for(u8 r=0;r<4;r++){reset(row);gMain.newKeys=keys;gMain.newAndRepeatedKeys=repeated[r];Task_HandleDaycareLevelMenuInput(1);struct ListMenu*l=(void*)gTasks[0].data;u8 result[]={l->itemsAbove,gSpecialVar_Result,gTasks[0].active|(gTasks[1].active<<1)|(windowLive<<2)|(enabled<<3),sounds,lifecycle&255,lifecycle>>8};fwrite(result,1,6,stdout);}return 0;}
'''
    encoded = []
    for case in cases:
        raw_case = []
        for i, (nickname, gender, level) in enumerate(case):
            raw = [charmap[ch] for ch in nickname] + [255]
            raw_case.append({"nickname": nickname, "raw": raw, "gender": gender, "level": level})
            body += f"save.daycare.mons[{i}].mon=(struct BoxPokemon){{{{{','.join(map(str,raw))}}},{gender},{level}}};\n"
        body += "print_case();\n"
        encoded.append(raw_case)
    body += "}\n"
    with tempfile.TemporaryDirectory(prefix="firered-daycare-menu-") as tmp:
        c, exe = Path(tmp)/"probe.c", Path(tmp)/"probe"
        c.write_text(body)
        subprocess.run(["cc", "-std=c99", "-O0", str(c), "-o", str(exe)], check=True)
        input_bytes = subprocess.check_output([str(exe)])
        prints = [json.loads(line) for line in subprocess.check_output([str(exe), "render"], text=True).splitlines()]
    assert len(input_bytes)==3*1024*4*6
    font = Image.open(args.reference/"graphics/fonts/latin_normal.png")
    cols = font.width//16
    pixels = bytearray()
    for calls in prints:
        calls += [{"font":3,"x":8,"y":28,"raw":[charmap[ch] for ch in "EXIT"]+[255]},
                  {"font":3,"x":0,"y":0,"raw":[239,255]}]
        window = bytearray([1])*(136*40)
        for call in calls:
            pen, y, it = call["x"], call["y"], iter(call["raw"])
            for code in it:
                if code==255: break
                if code==249: code=256+next(it)
                width = widths[code]
                for gy in range(14):
                    for gx in range(width):
                        if 0<=pen+gx<136 and 0<=y+gy<40:
                            shade=font.getpixel(((code%cols)*16+gx,(code//cols)*16+gy))
                            window[(y+gy)*136+pen+gx]=(1,2,3,1)[shade]
                pen += width
        pixels.extend(window)
    args.output.mkdir(parents=True,exist_ok=True)
    (args.output/"input.bin").write_bytes(input_bytes)
    (args.output/"windows.bin").write_bytes(pixels)
    (args.output/"render.json").write_text(json.dumps([{"mons":m,"prints":p}for m,p in zip(encoded,prints)],indent=2)+"\n")
    sources=list(files)+["graphics/fonts/latin_normal.png"]
    (args.output/"provenance.json").write_text(json.dumps({
        "reference_commit":subprocess.check_output(["git","-C",str(args.reference),"rev-parse","HEAD"],text=True).strip(),
        "sources":{p:hashlib.sha256((args.reference/p).read_bytes()).hexdigest()for p in sources},
        "functions":names,"input_order":"cursor 0..3, newKeys 0..1024, repeat [0,64,128,192]",
        "record":"row,result,live bits(list/handler/window/enabled),SE count,lifecycle u16 LE",
        "boundary":"Original C menu functions; declared box nicknames/sex/levels and resource stubs. Pixel oracle uses recorded native printers and original font PNG/widths; no full-ROM timing claim.",
    },indent=2)+"\n")
    print("Day-Care menu: 12288 input cases and 4 original text windows")


if __name__=="__main__":main()
