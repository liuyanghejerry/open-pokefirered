#!/usr/bin/env python3
"""Freeze original Pouch window/print geometry and independently verify indexed art.

This executes original C layout/print-call bodies with explicit service stubs.
It does not claim a GBA framebuffer or resource-lifetime oracle.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

from PIL import Image

COMMIT = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
ROOT = Path(__file__).resolve().parents[3]
ASSETS = ROOT / "assets/recreation-storage-items/effects/baggraphics/assets"


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def original(root, path, inputs):
    raw = (root / path).read_bytes()
    frozen = subprocess.check_output(["git", "-C", str(root), "show", f"{COMMIT}:{path}"])
    if raw != frozen:
        # .gitattributes checks JASC palettes out as CRLF. Consume the exact
        # commit blob only after proving that line endings are the sole delta.
        if path.endswith(".pal") and raw.replace(b"\r\n", b"\n") == frozen:
            inputs[path] = {"git_sha256": sha(frozen), "disk_sha256": sha(raw), "checkout_difference": "CRLF only"}
            return frozen
        raise ValueError(f"original input differs: {path}")
    inputs[path] = sha(raw)
    return raw


def block(source, name, function=False):
    pattern = (rf"^static [^\n;]*\b{name}\([^;]*?\)\s*\{{" if function
               else rf"^static const [^\n;]*\b{name}\[.*?=\s*\{{")
    match = re.search(pattern, source, re.M | re.S if not function else re.M)
    if match is None:
        raise ValueError(name)
    start = source.index("{", match.start())
    depth = 0
    for end in range(start, len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[match.start():end + (1 if function else 2)]
    raise ValueError(name)


def tile_bytes(image):
    if image.mode != "P" or image.width % 8 or image.height % 8:
        raise ValueError("expected indexed tiled image")
    out = bytearray()
    for ty in range(0, image.height, 8):
        for tx in range(0, image.width, 8):
            for y in range(8):
                for x in range(0, 8, 2):
                    lo, hi = image.getpixel((tx + x, ty + y)), image.getpixel((tx + x + 1, ty + y))
                    # Original gbagfx ConvertBitDepth masks to the destination
                    # nibble; palette-bank bits in the indexed PNG are separate.
                    out.append((lo & 15) | (hi & 15) << 4)
    return bytes(out)


def palette_bytes(colors):
    return b"".join(((r >> 3) | (g >> 3) << 5 | (b >> 3) << 10).to_bytes(2, "little")
                    for r, g, b in colors)


HOST = r'''
#include <stdio.h>
#include <stdint.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int32_t s32;
struct WindowTemplate {unsigned bg,tilemapLeft,tilemapTop,width,height,paletteNum,baseBlock;};
union AffineAnimCmd {struct {int x,y,angle,duration;} frame;};
#define DUMMY_WIN_TEMPLATE {0}
#define AFFINEANIMCMD_FRAME(x,y,a,n) {{x,y,a,n}}
#define AFFINEANIMCMD_END {{0,0,0,-1}}
#define FONT_NORMAL 2
#define POCKET_BERRY_POUCH 5
#define PIXEL_FILL(n) ((n)|((n)<<4))
static struct {unsigned listMenuNumItems;} resources={43}, *sResources=&resources;
static const int sSpriteTemplate_BerryPouch=0;
static u8 sBerryPouchSpriteId;
static const u8 gText_TheBerryPouchWillBePutAway[]={255};
static u8 descriptions[375][1];
static unsigned selected, fill_window, fill_value;
static u16 BagGetItemIdByPocketPosition(int pocket,int index){(void)pocket;return 133+index;}
static const u8 *ItemId_GetDescription(u16 item){selected=item;return descriptions[item];}
static void FillWindowPixelBuffer(unsigned w,unsigned f){fill_window=w;fill_value=f;}
static void AddTextPrinterParameterized4(unsigned w,unsigned font,unsigned x,unsigned y,
 unsigned letter,unsigned line,const u8 *colors,unsigned speed,const u8 *str){
 printf("[%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u]",w,font,x,y,letter,line,
  speed,colors[0],colors[1],colors[2],fill_window,fill_value,str==gText_TheBerryPouchWillBePutAway?375:selected);
}
static u8 CreateSprite(const int *t,int x,int y,unsigned priority){
 (void)t;printf("[%d,%d,%u]",x,y,priority);return 19;
}
'''
MAIN = r'''
static void windows(const struct WindowTemplate *w,unsigned count){
 putchar('[');for(unsigned i=0;i<count;i++){
 if(i)putchar(',');printf("[%u,%u,%u,%u,%u,%u,%u]",w[i].bg,w[i].tilemapLeft,
 w[i].tilemapTop,w[i].width,w[i].height,w[i].paletteNum,w[i].baseBlock);}
 putchar(']');
}
int main(void){
 printf("{\"main_windows\":");windows(sWindowTemplates_Main,3);
 printf(",\"variable_windows\":");windows(sWindowTemplates_Variable,14);
 printf(",\"sprite\":");CreateBerryPouchSprite();
 printf(",\"description_calls\":[");for(int i=0;i<=43;i++){
 if(i)putchar(',');PrintSelectedBerryDescription(i);}putchar(']');
 printf(",\"wobble_program\":[");for(unsigned i=0;i<5;i++){
 if(i)putchar(',');printf("[%d,%d,%d,%d]",sSpriteAffineAnim_Wobble[i].frame.x,
 sSpriteAffineAnim_Wobble[i].frame.y,sSpriteAffineAnim_Wobble[i].frame.angle,sSpriteAffineAnim_Wobble[i].frame.duration);}
 puts("]}");return 0;
}
'''


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--decomp", type=Path, required=True)
    p.add_argument("--out", type=Path, default=ROOT / "firered/assets/berry_pouch_render_native")
    args = p.parse_args()
    inputs = {}
    source = original(args.decomp, "src/berry_pouch.c", inputs).decode()
    original(args.decomp, "tools/gbagfx/convert_png.c", inputs)
    rules = original(args.decomp, "graphics_file_rules.mk", inputs).decode()
    if not re.search(r"\$\(BERRYPOUCHGFXDIR\)/background\.4bpp:[^\n]*\n\s*\$\(GFX\)[^\n]*-num_tiles 52 -Wnum_tiles", rules):
        raise ValueError("original pouch tile count rule changed")
    names = ["sWindowTemplates_Main", "sWindowTemplates_Variable", "sTextColors", "sSpriteAffineAnim_Wobble"]
    bodies = [block(source, name) for name in names]
    bodies += [block(source, name, True) for name in ["BerryPouchPrint", "PrintSelectedBerryDescription", "CreateBerryPouchSprite"]]
    original_c = "\n\n".join(bodies) + "\n"
    verified = {}
    def check(name, data):
        raw = (ASSETS / name).read_bytes()
        if raw != data:
            raise ValueError(f"indexed native art mismatch: {name}")
        verified[str((ASSETS / name).relative_to(ROOT))] = sha(raw)
    for filename, tiles, pal, count in [
        ("background.png", "gBerryPouchBgGfx.4bpp", "gBerryPouchBgPals.gbapal", 48),
        ("berry_pouch.png", "gBerryPouchSpriteTiles.4bpp", "gBerryPouchSpritePalette.gbapal", 16),
    ]:
        path = "graphics/berry_pouch/" + filename
        original(args.decomp, path, inputs)
        im = Image.open(args.decomp / path)
        pixels = tile_bytes(im)
        if filename == "background.png":
            if any(pixels[52 * 32:]):
                raise ValueError("original background -Wnum_tiles would retain nonempty tail")
            pixels = pixels[:52 * 32]
        check(tiles, pixels)
        palette = im.getpalette()[:count * 3]
        check(pal, palette_bytes(zip(palette[::3], palette[1::3], palette[2::3])))
    check("gBerryPouchBg1Tilemap.bin", original(args.decomp, "graphics/berry_pouch/background.bin", inputs))
    female = original(args.decomp, "graphics/berry_pouch/background_female.pal", inputs).decode().splitlines()
    check("gBerryPouchBgPal0FemaleOverride.gbapal", palette_bytes(tuple(map(int, line.split())) for line in female[3:] if line.strip()))
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "original-functions.c").write_text(original_c)
    (args.out / "host-oracle.c").write_text(HOST + '\n#include "original-functions.c"\n' + MAIN)
    with tempfile.TemporaryDirectory(prefix="pouch-render-original-") as temp:
        binary = Path(temp) / "oracle"
        subprocess.run(["cc", "-std=c99", "-O2", str(args.out / "host-oracle.c"), "-o", str(binary)], check=True)
        cases = json.loads(subprocess.check_output([str(binary)]))
    (args.out / "cases.json").write_text(json.dumps(cases, indent=2) + "\n")
    manifest = {"original_commit": COMMIT, "original_inputs": inputs, "verified_native_art": verified,
                "scope": "Original window and print-call geometry with explicit service stubs; PNG/palette-to-indexed art equality, not a GBA machine or full-frame oracle"}
    (args.out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({"windows": 17, "description_calls": len(cases["description_calls"]), "verified_art_files": len(verified)}))


if __name__ == "__main__":
    main()
