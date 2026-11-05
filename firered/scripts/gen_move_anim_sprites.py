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
                                {oam size, anim variants, affine table} metadata.

The Rust side (firered-data::move_anim_gfx) include_bytes!/include_str!s
both files; battle.rs draws real tiles for AnimSprite instead of motes.

M866 added the `affine` field: each template's `.affineAnims` table — its
symbol plus the command lists (frame/jump/loop/end), or `null` for
`gDummySpriteAffineAnimTable` (no affine animation). `--check` re-derives the
assets and diffs them against the ones on disk instead of writing.
"""

import json
import os
import re
import sys
from pathlib import Path
from PIL import Image

DECOMP = Path(os.environ.get("POKEFIRERED_DECOMP", "/Users/liuyanghe02/develop/pokefirered"))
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


def load_jasc_pal(path):
    """A JASC-PAL text palette (the decomp's `*.pal` sources) as a flat
    RGB list, the shape `Image.getpalette()` returns."""
    lines = path.read_text().splitlines()
    count = int(lines[2])
    flat = []
    for ln in lines[3:3 + count]:
        r, g, b = (int(v) for v in ln.split()[:3])
        flat += [r, g, b]
    return flat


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
                "affineAnims": field("affineAnims"),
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


def resolve_affine_table(sym, cache):
    """affine-table symbol -> (table name, variants) or (None, None) for the
    dummy table.

    Each variant is the decomp's own command list — `{"op": "frame", x, y,
    rot, dur}` / `{"op": "jump", target}` / `{"op": "loop", count}` /
    `{"op": "end"}` — because the runner (`RunSpriteAffineAnim`'s port,
    crates/firered-app/src/move_anim.rs) walks them command by command:
    `duration != 0` adds the scales, `duration == 0` *sets* them, `jump`
    moves the cursor, `loop` jumps back to the matching `loop` command.

    `gDummySpriteAffineAnimTable` is the no-op table (`{ &sDummyAffineAnim }`,
    whose one command is `AFFINEANIMCMD_END`, src/sprite.c:183): the template
    answers `None`, which is what keeps "no affine animation" apart from "a
    one-command one".
    """
    if sym is None or "Dummy" in sym:
        return (None, None)
    if sym in cache:
        return cache[sym]
    files = [f for f in sorted((DECOMP / "src").glob("*.c")) if sym in f.read_text()]
    for fn in files:
        text = fn.read_text()
        m = re.search(
            re.escape(sym) + r"\[\]\s*=\s*\{(.*?)\n\};", text, re.S)
        if not m:
            continue
        variants = []
        for ptr in [p.strip().rstrip(",") for p in m.group(1).split("\n")]:
            ptr = ptr.strip()
            if not ptr or ptr.startswith("//") or ptr in ("{}", "NULL"):
                continue
            ptr = ptr.lstrip("&")
            vm = re.search(re.escape(ptr) + r"\[\]\s*=\s*\{(.*?)\n\};", text, re.S)
            if not vm:
                continue
            ops = []
            # `AFFINEANIMCMD_END` is the one command that takes no argument
            # (its macro is a bare `{.type = AFFINEANIMCMDTYPE_END}`,
            # include/sprite.h:136), so it needs its own branch: 187 of the
            # source's tables end with it and dropping them would make the
            # runner run off the list's end instead of stopping where the
            # decomp says (`AffineAnimCmd_end`, src/sprite.c:1164-1170).
            for cm in re.finditer(
                    r"AFFINEANIMCMD_(FRAME|JUMP|LOOP)\(([^)]*)\)|AFFINEANIMCMD_END\b",
                    vm.group(1)):
                kind = cm.group(1)
                if kind is None:
                    ops.append({"op": "end"})
                    break
                args = [a.strip() for a in cm.group(2).split(",")]
                if kind == "FRAME":
                    ops.append({"op": "frame", "x": int(args[0], 0),
                                "y": int(args[1], 0), "rot": int(args[2], 0),
                                "dur": int(args[3], 0) if len(args) > 3 else 0})
                elif kind == "JUMP":
                    ops.append({"op": "jump", "target": int(args[0], 0)})
                elif kind == "LOOP":
                    ops.append({"op": "loop", "count": int(args[0], 0) if args else 0})
            variants.append(ops)
        if variants:
            cache[sym] = (sym, variants)
            return cache[sym]
    cache[sym] = (None, None)
    return cache[sym]


def main(check=False):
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
    # General/Special/status scripts are also animation entry points. Their
    # sprites (including Safari bait and rocks) need the same original sheets
    # and template tables even though no move points at those labels.
    for stream in labels.values():
        for cmd in stream:
            if cmd[0] == "createsprite":
                used.add(cmd[1])
    # This visual task creates its orb from C rather than a createsprite
    # command (battle_anim_psychic.c:AnimTask_SkillSwap_Step).
    if any(cmd[:2] == ["createvisualtask", "AnimTask_SkillSwap"]
           for stream in labels.values() for cmd in stream):
        used.add("sSkillSwapOrbSpriteTemplate")
    print(f"used templates: {len(used)}")

    pic, pal = parse_pic_and_pal_tables()
    sym2path = parse_incbin_map()
    templates = parse_templates()

    # tag -> palette source (`gBattleAnimPaletteTable`).  The pic table's PNG
    # only carries the palette that shipped inside that *raster*, and several
    # tags share one raster while their palettes differ — the three powders are
    # all `poison_powder.png` (`gBattleAnimSpriteGfx_PoisonPowder`) but take
    # `poison_powder.pal` / `sleep_powder.pal` / `stun_spore.pal` (M874 found
    # the bug: all three came out poison-magenta).
    tag_pal = {}
    for tag, pal_sym in pal.items():
        path = sym2path.get(pal_sym)
        if path is None:
            continue
        for cand in (path.replace(".gbapal.lz", ".pal"),
                     path.replace(".gbapal.lz", ".png")):
            f = DECOMP / cand
            if f.exists():
                tag_pal[tag] = f
                break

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
    affine_cache = {}
    out_templates = {}
    needed_tags = {}
    missing_tpl, missing_tag, dummy_anims, dummy_affine = [], [], 0, 0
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
        aff_name, aff_variants = resolve_affine_table(info.get("affineAnims"), affine_cache)
        if aff_variants is None:
            dummy_affine += 1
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
            # `affineAnims`: the table's symbol and its command lists, or
            # `null` for `gDummySpriteAffineAnimTable` (no affine animation at
            # all — see resolve_affine_table).
            "affine": (None if aff_variants is None
                       else {"table": aff_name, "variants": aff_variants}),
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
        pal_file = tag_pal.get(tag)
        if pal_file is not None and pal_file.suffix == ".pal":
            pal = load_jasc_pal(pal_file)
        flat = bytearray()
        for t in tiles:
            flat += bytes(v & 0x0F for v in t)
        tags_out[tag] = {"off": len(blob), "tiles": len(tiles),
                         "pal": [list(pal[i:i + 3])[:3] for i in range(0, min(len(pal), 16 * 3), 3)]}
        blob += flat

    meta = {"tile_w": TILE_W, "tags": tags_out, "templates": out_templates}
    payload = (bytes(blob), json.dumps(meta, separators=(",", ":")))
    if check:
        bad = 0
        for path, want in ((ROOT / "assets/move_anim_gfx.bin", payload[0]),
                           (ROOT / "assets/move_anim_sprites.json",
                            payload[1].encode())):
            got = path.read_bytes()
            if got != want:
                print(f"DIFF {path}: {len(want)} bytes expected, {len(got)} on disk")
                bad += 1
        print("checked" if not bad else f"{bad} differing")
        return 1 if bad else 0
    (ROOT / "assets/move_anim_gfx.bin").write_bytes(payload[0])
    (ROOT / "assets/move_anim_sprites.json").write_text(payload[1])
    print(f"templates emitted: {len(out_templates)}; tags: {len(tags_out)}; "
          f"gfx blob: {len(blob)} bytes")
    print(f"dummy-anim fallbacks: {dummy_anims}; templates with no affine "
          f"animation (gDummySpriteAffineAnimTable): {dummy_affine}")
    if missing_tpl:
        print("missing template structs:", missing_tpl)
    if missing_tag:
        print("missing tag gfx:", missing_tag)


if __name__ == "__main__":
    sys.exit(main(check="--check" in sys.argv[1:]))
