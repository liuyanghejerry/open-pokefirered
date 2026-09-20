#!/usr/bin/env python3
"""Generate the move-animation sprite asset from the pret/pokefirered
checkout (M367 visual follow-up to M366).

Inputs (DECOMP):
  src/data/battle_anim.h    gBattleAnimPicTable (ordered tag table) and the
                            SpriteTemplate structs (tileTag/oam/anims).
  src/graphics.c            INCBIN symbol -> file path (only to locate PNGs).
  graphics/battle_anims/sprites/*.png  16-color indexed rasters, 32 px wide
                            (tile n at x=(n%4)*8, y=(n//4)*8).

Outputs (this repo):
  assets/move_anim_gfx.bin      per-tag indexed pixels (1 byte/px, row-major).
  assets/move_anim_sprites.json tag offsets+palettes and per-template
                                {oam size, anim variants} metadata.

The Rust side (firered-data::move_anim_gfx) include_bytes!/include_str!s
both files; battle.rs draws real tiles for AnimSprite instead of motes.
"""

import json
import os
import re
import sys
from pathlib import Path
from PIL import Image

DECOMP = Path("/Users/liuyanghe02/develop/pokefirered")
ROOT = Path(__file__).resolve().parent.parent
SPRITES_DIR = DECOMP / "graphics/battle_anims/sprites"
TILE_W = 8
SHEET_W_TILES = 4  # the PNG rasters are 32 px = 4 tiles wide


def parse_pic_and_pal_tables():
    text = (DECOMP / "src/data/battle_anim.h").read_text()
    pic = []
    m = re.search(r"CompressedSpriteSheet gBattleAnimPicTable\[\]\s*=\s*\{(.*?)\n\};", text, re.S)
    for mm in re.finditer(r"\{(\w+),\s*(0x[0-9A-Fa-f]+|\d+),\s*(ANIM_TAG_\w+)\}", m.group(1)):
        pic.append((mm.group(1), int(mm.group(2), 0), mm.group(3)))
    pal = {}
    m = re.search(r"CompressedSpritePalette gBattleAnimPaletteTable\[\]\s*=\s*\{(.*?)\n\};", text, re.S)
    for mm in re.finditer(r"\{(\w+),\s*(ANIM_TAG_\w+)\}", m.group(1)):
        pal[mm.group(2)] = mm.group(1)
    return pic, pal


def parse_incbin_map():
    sym2path = {}
    for fn in ["src/graphics.c"]:
        for mm in re.finditer(r"INCBIN_(?:U8|U16|U32)\(\"([^\"]+)\"\)", (DECOMP / fn).read_text()):
            path = mm.group(1)
            base = os.path.basename(path)
            sym = None
        # map via the declaration lines around each INCBIN instead
    text = (DECOMP / "src/graphics.c").read_text()
    for mm in re.finditer(r"(?:const\s+u(?:8|16|32)\s+(\w+)\[\]\s*=\s*INCBIN_\w+\(\"([^\"]+)\"\))", text):
        sym2path[mm.group(1)] = mm.group(2)
    return sym2path


def parse_templates():
    """template name -> {tileTag, oam, anims} from all src/*.c SpriteTemplate structs."""
    templates = {}
    pat = re.compile(r"(?:const |static const )struct SpriteTemplate (\w+)\s*=\s*\{(.*?)\};", re.S)
    for fn in sorted((DECOMP / "src").glob("*.c")):
        text = fn.read_text()
        for m in pat.finditer(text):
            seg = m.group(2)

            def field(k):
                mm = re.search(r"\." + k + r"\s*=\s*&?([\w]+)", seg)
                return mm.group(1) if mm else None

            templates[m.group(1)] = {
                "tileTag": field("tileTag"),
                "paletteTag": field("paletteTag"),
                "oam": field("oam"),
                "anims": field("anims"),
            }
    return templates


def oam_size(sym):
    m = re.search(r"_(\d+)x(\d+)$", sym or "")
    return (int(m.group(1)), int(m.group(2))) if m else (32, 32)


def oam_blend(sym, cache={}):
    """Whether a template's OAM is in the hardware's semi-transparent mode
    (`objMode = ST_OAM_OBJ_BLEND`): those sprites are alpha-blended against
    what is behind them at the live BLDALPHA coefficients, while
    `ST_OAM_OBJ_NORMAL` ones draw opaque.  `setalpha 12, 8` only *sets* those
    coefficients (Cmd_setalpha writes BLDCNT's second target and the blend
    effect, leaving the first target empty), so the OAM mode is what decides
    who mixes with the background — M857 measured it on the ROM's own needle
    (ObjNormal, raw palette pixels) against SCRATCH's slash (ObjBlend,
    mixed)."""
    if sym is None:
        return False
    if sym in cache:
        return cache[sym]
    text = (DECOMP / "src" / "data" / "battle_anim.h").read_text()
    m = re.search(re.escape(sym) + r"\s*=\s*\{(.*?)\n\};", text, re.S)
    blend = bool(m) and "ST_OAM_OBJ_BLEND" in m.group(1)
    cache[sym] = blend
    return blend


def resolve_anim_table(sym, cache):
    """anim-table symbol -> (variants, loops); variant = list of frame dicts."""
    if sym is None:
        return ([[{"off": 0, "dur": 1, "hf": False, "vf": False}]], False)
    if sym in cache:
        return cache[sym]
    if "Dummy" in sym:
        cache[sym] = ([[{"off": 0, "dur": 1, "hf": False, "vf": False}]], False)
        return cache[sym]
    files = [f for f in sorted((DECOMP / "src").glob("*.c")) if sym in f.read_text()]
    for fn in files:
        text = fn.read_text()
        m = re.search(re.escape(sym) + r"\[\]\s*=\s*\{(.*?)\n\};", text, re.S)
        if not m:
            continue
        ptrs = [p.strip().rstrip(",") for p in m.group(1).split("\n") if p.strip() and not p.strip().startswith("//")]
        variants = []
        loops = False
        for ptr in ptrs:
            if not ptr or ptr.startswith("&"):
                ptr = ptr.lstrip("&")
            vm = re.search(re.escape(ptr) + r"\[\]\s*=\s*\{(.*?)\n\};", text, re.S)
            if not vm:
                continue
            frames = []
            for fm in re.finditer(r"ANIMCMD_(FRAME|JUMP|LOOP|END)\(([^)]*)\)", vm.group(1)):
                kind, args = fm.group(1), fm.group(2)
                kv = {}

                def cval(v):
                    v = v.strip()
                    if v in ("TRUE", "1"):
                        return 1
                    if v in ("FALSE", "0"):
                        return 0
                    return int(v, 0)

                for part in args.split(","):
                    if "=" in part:
                        k, v = part.split("=", 1)
                        kv[k.strip()] = cval(v)
                if kind == "FRAME":
                    first = args.split(",")[0]
                    frames.append({
                        "off": int(first, 0),
                        "dur": kv.get("duration", int(args.split(",")[1], 0) if "," in args else 1),
                        "hf": bool(kv.get("hFlip", False)),
                        "vf": bool(kv.get("vFlip", False)),
                    })
                elif kind == "JUMP":
                    loops = True
                elif kind == "END":
                    break
            variants.append(frames)
        cache[sym] = (variants, loops)
        return cache[sym]
    cache[sym] = (None, False)
    return cache[sym]


def main():
    used = set()
    db = json.load(open(ROOT / "assets/move_anims.json"))
    labels = db["labels"]

    def walk(label, seen, depth=0):
        if depth > 8:
            return
        for cmd in labels.get(label, []):
            if cmd[0] == "createsprite":
                seen.add(cmd[1])
            elif cmd[0] in ("goto", "call", "choosetwoturnanim", "jumpifmoveturn",
                            "jumpargeq", "jumpreteq", "jumprettrue", "jumpretfalse"):
                for a in cmd[1:]:
                    if isinstance(a, str):
                        walk(a, seen, depth + 1)

    for name, meta in db["moves"].items():
        walk(meta["entry"], used)
    print(f"used templates: {len(used)}")

    pic, _pal = parse_pic_and_pal_tables()
    sym2path = parse_incbin_map()
    templates = parse_templates()

    # tag -> (gfxSymbol, png path, size)
    tag_png = {}
    for gfx_sym, size, tag in pic:
        if tag in tag_png:
            continue
        path = sym2path.get(gfx_sym)
        if path is None:
            continue
        png = DECOMP / path.replace(".4bpp.lz", ".png").replace(".gbapal.lz", ".png")
        tag_png[tag] = png
    # graphics.c may declare with different quoting; fall back to snake_case name
    if not tag_png:
        sys.exit("pic table parse failed")

    anim_cache = {}
    out_templates = {}
    needed_tags = {}
    missing_tpl, missing_tag, dummy_anims = [], [], 0
    for name in sorted(used):
        info = templates.get(name)
        if info is None or info["tileTag"] is None:
            missing_tpl.append(name)
            continue
        tag = info["tileTag"]
        w, h = oam_size(info["oam"])
        variants, loops = resolve_anim_table(info["anims"], anim_cache)
        if variants is None:
            variants = [[{"off": 0, "dur": 1, "hf": False, "vf": False}]]
            dummy_anims += 1
        if tag not in tag_png:
            missing_tag.append((name, tag))
            continue
        out_templates[name] = {
            "tag": tag,
            "w": w,
            "h": h,
            "blend": oam_blend(info["oam"]),
            "variants": variants,
            "loop": loops,
        }
        needed_tags.setdefault(tag, tag_png[tag])

    # encode: per-tag linear 8x8 tile array (indices) + 16-color palette.
    # Source PNGs are either one full-sheet raster (<base>.png) or numbered
    # slices (<base>_0.png ...) whose tiles concatenate in order.
    def image_tiles(im):
        w, h = im.size
        px = im.load()
        tiles = []
        for ty in range(h // 8):
            for tx in range(w // 8):
                tiles.append([px[tx * 8 + x, ty * 8 + y] for y in range(8) for x in range(8)])
        return tiles, im.getpalette() or []

    tags_out = {}
    blob = bytearray()
    for tag in sorted(needed_tags):
        png = needed_tags[tag]
        base = str(png.with_suffix(""))  # .../sprites/<name>
        if png.exists():
            im = Image.open(png)
            tiles, pal = image_tiles(im.convert("P"))
        else:
            tiles, pal = [], []
            i = 0
            while Path(f"{base}_{i}.png").exists():
                im = Image.open(f"{base}_{i}.png").convert("P")
                t, p = image_tiles(im)
                tiles += t
                if pal == []:
                    pal = p
                i += 1
            if not tiles:
                raise FileNotFoundError(png)
        flat = bytearray()
        for t in tiles:
            flat += bytes(v & 0x0F for v in t)
        tags_out[tag] = {"off": len(blob), "tiles": len(tiles),
                         "pal": [list(pal[i:i + 3])[:3] for i in range(0, min(len(pal), 16 * 3), 3)]}
        blob += flat

    (ROOT / "assets/move_anim_gfx.bin").write_bytes(bytes(blob))
    meta = {"tile_w": TILE_W, "tags": tags_out, "templates": out_templates}
    (ROOT / "assets/move_anim_sprites.json").write_text(json.dumps(meta, separators=(",", ":")))
    print(f"templates emitted: {len(out_templates)}; tags: {len(tags_out)}; "
          f"gfx blob: {len(blob)} bytes")
    print(f"dummy-anim fallbacks: {dummy_anims}")
    if missing_tpl:
        print("missing template structs:", missing_tpl)
    if missing_tag:
        print("missing tag gfx:", missing_tag)


if __name__ == "__main__":
    main()
