#!/usr/bin/env python3
"""Verify the battle screen art against pret/pokefirered.

Independent re-parse of the decompilation sources the art is composed from:

  graphics/battle_terrain/<dir>/terrain.png|.bin|.pal   background screens
  graphics/battle_interface/textbox1|2.pal              bank-0 palette
  src/battle_bg.c                                       sBattleTerrainTable
  src/data/graphics/trainers.h                          front-pic INCBIN paths
  src/data/trainer_graphics/front_pic_tables.h          TRAINER_SPRITE mapping
  src/data/trainers.h                                   .trainerPic per trainer

It rebuilds every battle background with its own PIL image-based composition
(convert.py fills a flat RGBA buffer instead) and diffs the bytes against
assets/battle_terrain/<name>.bin, then re-derives the trainer portrait table
and diffs it against assets/trainer_pics/index.json + assets/trainers.json.

Usage:
  verify_battle_art.py [decomp_repo]
"""
import json
import re
import sys
from pathlib import Path

from PIL import Image

WORKSPACE = Path(__file__).resolve().parent.parent
ASSETS = WORKSPACE / "assets"
DEFAULT_DECOMP_REPO = "/Users/liuyanghe02/develop/pokefirered"
SCREEN_W, SCREEN_H = 240, 160
# M881: the battle background assets carry a margin on either side of the view
# (`convert.py`'s BATTLE_MARGIN): BG3 is a 64x32-tile map and the screen scrolls
# over it, so a non-zero `gBattle_BG3_X` (Earthquake's shake) shows the map's
# real neighbouring columns instead of a clamp.
ASSET_MARGIN = 16
ASSET_W = SCREEN_W + 2 * ASSET_MARGIN
# M1034: the vertical margin, the mirror of the horizontal one — `ASSET_VMARGIN`
# rows of the map above and below the view, the rows a non-zero `gBattle_BG3_Y`
# (ROCK_TOMB's terrain shake) scrolls into view. The largest `yOffset` any
# script asks for is 2.
ASSET_VMARGIN = 4
ASSET_H = SCREEN_H + 2 * ASSET_VMARGIN
TILE = 8

# src/battle_bg.c sBattleTerrainTable -> (asset name, tile dir, palette path).
TERRAINS = [
    ("grass", "grass", "grass/terrain.pal"),
    ("long_grass", "longgrass", "longgrass/terrain.pal"),
    ("sand", "sand", "sand/terrain.pal"),
    ("underwater", "underwater", "underwater/terrain.pal"),
    ("water", "water", "water/terrain.pal"),
    ("pond", "pond", "pond/terrain.pal"),
    ("mountain", "mountain", "mountain/terrain.pal"),
    ("cave", "cave", "cave/terrain.pal"),
    ("building", "building", "building/terrain.pal"),
    ("plain", "building", "indoor/plain.pal"),
    ("link", "building", "indoor/link.pal"),
    ("gym", "building", "indoor/gym.pal"),
    ("leader", "building", "indoor/leader.pal"),
    ("indoor_2", "indoor", "indoor/2.pal"),
    ("indoor_1", "indoor", "indoor/1.pal"),
    ("lorelei", "indoor", "indoor/lorelei.pal"),
    ("bruno", "indoor", "indoor/bruno.pal"),
    ("agatha", "indoor", "indoor/agatha.pal"),
    ("lance", "indoor", "indoor/lance.pal"),
    ("champion", "indoor", "indoor/champion.pal"),
]


def jasc(path):
    lines = path.read_text().splitlines()
    if lines[0] != "JASC-PAL":
        raise ValueError(f"not a JASC-PAL file: {path}")
    count = int(lines[2])
    return [tuple(int(v) for v in lines[3 + i].split()) for i in range(count)]


def compose(ref, gfx_dir, pal_rel, hofs=0, width=SCREEN_W, vofs=0, height=SCREEN_H):
    """`width` x `height` RGB of one battle background (PIL-image path).

    `hofs` is the map column the output's left edge shows: the terrain maps are
    64x32 tiles (`gBattleBgTemplates`' BG3 screen size), so a scroll walks into
    the map's *second* screen block rather than wrapping at 240 px. The
    evolution scene runs BG3 at `gBattle_BG3_X = 256` (src/evolution_scene.c:238)
    and its page is that view; the battle assets are `ASSET_W` wide at
    `hofs = -ASSET_MARGIN` (M881).

    `vofs` is the same thing vertically (M1034): the map row the top edge shows.
    The map is 32 tiles (256 px) tall and the hardware's vertical reference
    point wraps there, so `vofs = -ASSET_VMARGIN` starts with the map's own last
    rows — the rows a negative `gBattle_BG3_Y` scrolls into view."""
    base = ref / "graphics" / "battle_terrain" / gfx_dir
    source = Image.open(base / "terrain.png")
    sheet = source.convert("RGB")  # indices resolved later from tobytes()
    sheet_px = source.tobytes()
    tiles_w = source.width // TILE
    pal = jasc(ref / "graphics" / "battle_terrain" / pal_rel)
    textbox = jasc(ref / "graphics" / "battle_interface" / "textbox1.pal") + jasc(
        ref / "graphics" / "battle_interface" / "textbox2.pal"
    )
    tilemap = (base / "terrain.bin").read_bytes()
    # 4096 bytes = the 64x32 screen's two 32x32 screen blocks, one after the
    # other (`terrain.bin`'s own layout); a shorter file is a single block.
    blocks = max(1, len(tilemap) // 0x800)

    def pixel(tile, gx, gy):
        tx, ty = tile % tiles_w, tile // tiles_w
        return sheet_px[(ty * TILE + gy) * source.width + tx * TILE + gx]

    out = Image.new("RGB", (width, height))
    px = out.load()
    for oy in range(height):
        ty, py = divmod((oy + vofs) % (32 * TILE), TILE)
        for tx in range((width + TILE - 1) // TILE):
            col = (tx * TILE + hofs) // TILE
            blk, c = divmod(col, 32)
            off = (blk % blocks) * 0x800 + (ty * 32 + c % 32) * 2
            e = int.from_bytes(tilemap[off : off + 2], "little")
            tile, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
            colors = pal[(bank - 2) * 16 : (bank - 1) * 16] if bank >= 2 else textbox[bank * 16 : (bank + 1) * 16]
            for x in range(TILE):
                ox = tx * TILE + x
                if ox >= width:
                    break
                sx = ox + hofs
                gx = TILE - 1 - sx % TILE if hf else sx % TILE
                gy = TILE - 1 - py if vf else py
                pi = pixel(tile, gx, gy)
                px[ox, oy] = colors[pi] if pi else (0, 0, 0)
    del sheet
    return out


# The same backgrounds at a layer scroll the *screen* shows somewhere other than
# (0, 0) — (asset name, tile dir, palette path, horizontal scroll).
TERRAIN_VIEWS = [
    # The evolution cutscene's page: `EvolutionScene` forces
    # `gBattleTerrain = BATTLE_TERRAIN_PLAIN` and sets `gBattle_BG3_X = 256`
    # (src/evolution_scene.c:238), and `RestoreBgAfterAnim` leaves BG3 at that
    # scroll — so the page is the plain terrain seen 256 px in, over the map's
    # second screen block.
    ("plain_evolution", "building", "indoor/plain.pal", 256),
]


# src/battle_interface.c names the element strips in gBattleInterface_Gfx by
# tile index; the strip lengths come from the copies in MoveBattleBarGraphically
# (HP bars: 6 tiles + 3 fill levels each = 9) and the status-icon consumers
# (3 tiles per badge). The party-summary ball is the 4-tile sheet
# sPartySummaryBallSpriteSheets copies, and the caught ball the 1 tile
# TryAddPokeballIconToHealthbox stamps in.
IFACE_ELEMENTS = [
    ("hp_bar_green", "B_INTERFACE_GFX_HP_BAR_GREEN", 9),
    ("exp_bar", "B_INTERFACE_GFX_EXP_BAR", 9),
    ("status_psn", "B_INTERFACE_GFX_STATUS_PSN_BATTLER0", 3),
    ("status_par", "B_INTERFACE_GFX_STATUS_PAR_BATTLER0", 3),
    ("status_slp", "B_INTERFACE_GFX_STATUS_SLP_BATTLER0", 3),
    ("status_frz", "B_INTERFACE_GFX_STATUS_FRZ_BATTLER0", 3),
    ("status_brn", "B_INTERFACE_GFX_STATUS_BRN_BATTLER0", 3),
    ("hp_bar_yellow", "B_INTERFACE_GFX_HP_BAR_YELLOW", 9),
    ("hp_bar_red", "B_INTERFACE_GFX_HP_BAR_RED", 9),
    ("hp_bar_left_border", "B_INTERFACE_GFX_HP_BAR_LEFT_BORDER", 1),
    ("ball_party_summary", "B_INTERFACE_GFX_BALL_PARTY_SUMMARY", 4),
    ("ball_caught", "B_INTERFACE_GFX_BALL_CAUGHT", 1),
]


def verify_interface(ref, diffs):
    """Message-box frame, healthbox element strips, shadow and palettes."""
    src = ref / "graphics" / "battle_interface"
    iface = ASSETS / "battle_interface"
    hpal = jasc(src / "healthbox.pal")

    # ── BG0 message-box frame (tilemap over the textbox sheet) ──
    pal = jasc(src / "textbox1.pal") + jasc(src / "textbox2.pal")
    sheet = Image.open(src / "textbox.png")
    sheet_px = sheet.tobytes()
    tiles_w = sheet.width // TILE
    tilemap = (src / "textbox.bin").read_bytes()
    want = bytearray(SCREEN_W * SCREEN_H * 4)
    for ty in range(SCREEN_H // TILE):
        for tx in range(SCREEN_W // TILE):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little")
            tile, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
            for y in range(TILE):
                for x in range(TILE):
                    gx = TILE - 1 - x if hf else x
                    gy = TILE - 1 - y if vf else y
                    stx, sty = tile % tiles_w, tile // tiles_w
                    pi = sheet_px[(sty * TILE + gy) * sheet.width + stx * TILE + gx]
                    o = ((ty * TILE + y) * SCREEN_W + tx * TILE + x) * 4
                    if pi:
                        r, g, b = pal[bank * 16 + pi]
                        want[o : o + 4] = bytes((r, g, b, 255))
    got = (iface / "textbox_frame.bin").read_bytes()
    if bytes(want) != got:
        diffs.append(f"textbox_frame.bin: {sum(1 for i in range(0, len(got), 4) if got[i:i+4] != want[i:i+4])} px differ")

    # ── element strips (tile ranges from battle_interface.c) ──
    source = (ref / "src" / "battle_interface.c").read_text()
    defines = {
        m.group(1): int(m.group(2))
        for m in re.finditer(r"#define (B_INTERFACE_GFX_\w+)\s+(\d+)", source)
    }
    elements = json.loads((iface / "elements.json").read_text())["elements"]
    blob = (iface / "elements.bin").read_bytes()
    elems_img = Image.open(src / "healthbox_elements.png")
    epal = elems_img.getpalette() or []
    esheet = elems_img.tobytes()
    ew = elems_img.width
    for name, define, count in IFACE_ELEMENTS:
        if define not in defines:
            diffs.append(f"{name}: {define} not found in battle_interface.c")
            continue
        meta = elements.get(name)
        if meta is None:
            diffs.append(f"{name}: missing from elements.json")
            continue
        if meta["tiles"] != count:
            diffs.append(f"{name}: {meta['tiles']} tiles, expected {count}")
            continue
        first = defines[define]
        want = bytearray()
        for k in range(first, first + count):
            tx, ty = (k % 40) * TILE, (k // 40) * TILE
            for y in range(TILE):
                for x in range(TILE):
                    pi = esheet[(ty + y) * ew + tx + x]
                    o = pi * 3
                    want += bytes((epal[o], epal[o + 1], epal[o + 2], 255 if pi else 0))
        off = meta["offset"]
        got = blob[off : off + count * 256]
        if bytes(want) != got:
            diffs.append(f"{name}: strip at {off} differs ({count} tiles)")

    # ── healthbox art (tile-ordered sheets: re-wrap to the sprites' layout) ──
    # Tiles the game pastes rendered text over at runtime: TextIntoHealthboxObject
    # writes the window's second row into `width` tiles at `start + 8` and only
    # the bottom three rows of the `width` tiles at `start`; the fill is the
    # window's PIXEL_FILL(2), so the sheet's own content there is scratch.
    scratch = {
        "healthbox_opponent": ((1, 7), (32, 3)),
        "healthbox_player": ((2, 6), (23, 1), (64, 1), (65, 3), (80, 2), (82, 2)),
        "healthbox_safari": (),
    }
    for name, png, sprite_w, sprite_h, sprites in (
        ("healthbox_opponent", "healthbox_singles_opponent.png", 8, 4, 2),
        ("healthbox_player", "healthbox_singles_player.png", 8, 8, 2),
        # The safari box is the same two-64x64-sprite layout with its two
        # runtime text tiles (UpdateSafariBallsTextOnHealthbox /
        # UpdateLeftNoOfBallsTextOnHealthbox) blanked to the panel fill.
        ("healthbox_safari", "healthbox_safari.png", 8, 8, 2),
    ):
        sheet = Image.open(src / png)
        sw = sheet.width // TILE
        tiles = sheet.tobytes()
        want = bytearray(sprite_w * sprites * TILE * sprite_h * TILE * 4)
        w = sprite_w * sprites * TILE
        for sp in range(sprites):
            for ly in range(sprite_h):
                for lx in range(sprite_w):
                    k = sp * sprite_w * sprite_h + ly * sprite_w + lx
                    tx, ty = (k % sw) * TILE, (k // sw) * TILE
                    for y in range(TILE):
                        for x in range(TILE):
                            pi = tiles[(ty + y) * sheet.width + tx + x]
                            o = (((ly * TILE + y) * w) + sp * sprite_w * TILE + lx * TILE + x) * 4
                            if pi:
                                r, g, b = hpal[pi]
                                want[o : o + 4] = bytes((r, g, b, 255))
        fill = bytes((*hpal[2], 255))
        if name == "healthbox_safari":
            # The safari box's two runtime texts land on explicit sheet tiles
            # (battle_interface.c writes 2 tiles at 0x40 + 6 at 0x800 and 2 at
            # 0x2C0 + 4 at 0xA00) rather than the other boxes' window layout.
            for tile in (2, 3, 64, 65, 66, 67, 68, 69, 22, 23, 80, 81, 82, 83):
                r = tile % (sprite_w * sprite_h)
                sc, lx, ly = tile // (sprite_w * sprite_h), r % sprite_w, r // sprite_w
                for y in range(TILE):
                    for x in range(TILE):
                        o = (((ly * TILE + y) * w) + sc * sprite_w * TILE + lx * TILE + x) * 4
                        want[o : o + 4] = fill
        for start, width in scratch[name]:
            for j in range(width):
                for tile, y0 in ((start + j, 5), (start + 8 + j, 0)):
                    r = tile % (sprite_w * sprite_h)
                    sc, lx, ly = tile // (sprite_w * sprite_h), r % sprite_w, r // sprite_w
                    for y in range(y0, TILE):
                        for x in range(TILE):
                            o = (((ly * TILE + y) * w) + sc * sprite_w * TILE + lx * TILE + x) * 4
                            want[o : o + 4] = fill
        got = (iface / f"{name}.bin").read_bytes()
        if bytes(want) != got:
            diffs.append(
                f"{name}.bin: {sum(1 for i in range(0, len(got), 4) if got[i:i+4] != want[i:i+4])} px differ"
            )

    # ── shadow + palettes ──
    shadow = Image.open(src / "enemy_mon_shadow.png")
    spal = shadow.getpalette() or []
    want = bytearray()
    for pi in shadow.tobytes():
        o = pi * 3
        want += bytes((spal[o], spal[o + 1], spal[o + 2], 255 if pi else 0)) if pi else bytes(4)
    if bytes(want) != (iface / "shadow.bin").read_bytes():
        diffs.append("shadow.bin differs from enemy_mon_shadow.png")
    hb = bytes(c for r, g, b in hpal for c in (r, g, b, 255))
    if hb != (iface / "palette.bin").read_bytes():
        diffs.append("palette.bin differs from healthbox.pal")
    # Party-summary tray: same indexing as the sheet, drawn with healthbox.pal.
    bar = Image.open(src / "party_summary_bar.png")
    want = bytearray()
    for pi in bar.tobytes():
        r, g, b = hpal[pi] if pi else (0, 0, 0)
        want += bytes((r, g, b, 255 if pi else 0))
    if bytes(want) != (iface / "party_summary_bar.bin").read_bytes():
        diffs.append("party_summary_bar.bin differs from party_summary_bar.png")
    native = bytearray()
    for ty in range(0, bar.height, 8):
        for tx in range(0, bar.width, 8):
            for y in range(8):
                for x in range(0, 8, 2):
                    native.append(bar.getpixel((tx + x, ty + y))
                                  | bar.getpixel((tx + x + 1, ty + y)) << 4)
    if bytes(native) != (iface / "party_summary_bar.4bpp").read_bytes():
        diffs.append("native party_summary_bar.4bpp differs from source indices")
    tb = bytes(c for r, g, b in pal for c in (r, g, b, 255))
    if tb != (iface / "textbox_pal.bin").read_bytes():
        diffs.append("textbox_pal.bin differs from textbox1+2.pal")


def verify_mon_coords(ref, diffs):
    """assets/mon_coords.json vs the decomp's MonCoords + elevation tables."""
    data = json.loads((ASSETS / "mon_coords.json").read_text())
    want = {}
    for key, name in (("front", "front_pic_coordinates.h"), ("back", "back_pic_coordinates.h")):
        text = (ref / "src" / "data" / "pokemon_graphics" / name).read_text()
        for m in re.finditer(
            r"\[SPECIES_(\w+)\]\s*=\s*\{\s*\.size\s*=\s*MON_COORDS_SIZE\((\d+),\s*(\d+)\),\s*"
            r"\.y_offset\s*=\s*(\d+),",
            text,
        ):
            e = want.setdefault(m.group(1), {})
            e[f"{key}_w"] = int(m.group(2))
            e[f"{key}_h"] = int(m.group(3))
            e[f"{key}_y"] = int(m.group(4))
    elev = (ref / "src" / "data" / "pokemon_graphics" / "enemy_mon_elevation.h").read_text()
    want_elev = {m.group(1): int(m.group(2)) for m in re.finditer(r"\[SPECIES_(\w+)\]\s*=\s*(\d+)", elev)}
    got = data["species"]
    if set(got) != set(want):
        diffs.append(
            f"mon_coords species mismatch: missing {sorted(set(want) - set(got))[:5]}, "
            f"extra {sorted(set(got) - set(want))[:5]}"
        )
    else:
        for sp, w in want.items():
            if got[sp] != w:
                diffs.append(f"mon_coords[{sp}]: {got[sp]} != {w}")
    if data["elevation"] != want_elev:
        diffs.append(
            f"mon_coords elevation differs: {len(data['elevation'])} vs {len(want_elev)} entries"
        )
    print(f"mon coords: {len(got)} species, {len(want_elev)} elevations")


def verify_small_font(ref, diffs):
    """assets/font/latin_small.bin: 512 codes x 32 B (8x16 glyphs), re-derived
    from graphics/fonts/latin_small.png. The sheet's cells are 16x16 holding two
    codes stacked vertically; a code's glyph rows 0..7 come from the cell's left
    8-px column and rows 8..15 from the right one (verified against the ROM
    image, where the gbagfx output matches byte-for-byte)."""
    blob = (ASSETS / "font" / "latin_small.bin").read_bytes()
    if len(blob) != 512 * 32:
        diffs.append(f"latin_small.bin: {len(blob)} bytes, expected 512*32")
        return
    sheet = Image.open(ref / "graphics" / "fonts" / "latin_small.png")
    px = sheet.load()
    want = bytearray()
    for code in range(512):
        cell = code // 2
        row, col = cell // 16, cell % 16
        base_x, base_y = col * 16, row * 16
        half = code % 2
        for gy in range(16):
            src_y = base_y + half * 8 + (gy % 8)
            src_x = base_x + (0 if gy < 8 else 8)
            b0 = b1 = 0
            for x in range(4):
                v = px[src_x + x, src_y] & 3
                b0 |= v << ((3 - x) * 2)
                v = px[src_x + 4 + x, src_y] & 3
                b1 |= v << ((3 - x) * 2)
            want += bytes((b0, b1))
    if bytes(want) != blob:
        diffs.append(
            f"latin_small.bin: {sum(1 for i in range(len(blob)) if blob[i] != want[i])} bytes differ"
        )
    widths = (ASSETS / "font" / "small_widths.bin").read_bytes()
    text = (ref / "src" / "text.c").read_text()
    seg = text.split("sFontSmallLatinGlyphWidths[] =")[1].split("};")[0]
    want_w = bytes(int(x) for x in re.findall(r"\d+", seg))
    if widths != want_w:
        diffs.append("small_widths.bin differs from sFontSmallLatinGlyphWidths")
    print(f"small font: {len(blob) // 32} glyphs, {len(widths)} widths")


def verify_shiny(ref, diffs):
    """Every map entry must land on a colour of the species' shiny.pal, and the
    map must actually change the baked front sprite."""
    maps = json.loads((ASSETS / "shiny_map.json").read_text())
    fronts = json.loads((ASSETS / "battle_fronts.json").read_text())
    blob = (ASSETS / "battle_fronts.bin").read_bytes()
    checked = 0
    for dir_name, entry in maps.items():
        shiny = ref / "graphics" / "pokemon" / dir_name / "shiny.pal"
        if not shiny.exists():
            diffs.append(f"{dir_name}: shiny_map entry without shiny.pal")
            continue
        want = {tuple(c) for c in jasc(shiny)}
        for pair in entry["map"]:
            if tuple(pair["to"]) not in want:
                diffs.append(f"{dir_name}: map target {pair['to']} is not in shiny.pal")
        if dir_name not in fronts:
            continue
        off = fronts[dir_name]
        sprite = blob[off : off + 64 * 64 * 4]
        remap = {tuple(p["from"]): tuple(p["to"]) for p in entry["map"]}
        changed = 0
        for i in range(0, len(sprite), 4):
            if sprite[i + 3] == 0:
                continue
            rgb = (sprite[i], sprite[i + 1], sprite[i + 2])
            if rgb in remap:
                changed += 1
        if changed == 0 and entry["map"]:
            diffs.append(f"{dir_name}: map matches none of the baked sprite's colours")
        checked += 1
    print(f"shiny maps: {len(maps)} ({checked} checked against the baked fronts)")


def verify_opening(ref, diffs):
    """Native trainer IDs, real indexed portraits/palettes and Tower lookups."""
    native = ASSETS / "battle_sendout_native"
    trainers = json.loads((native / "trainers.json").read_text())
    catalog = json.loads((native / "catalog.json").read_text())
    tiles = (native / "graphics.4bpp").read_bytes()
    palettes = (native / "palettes.u16le").read_bytes()
    constants = (ref / "include/constants/trainers.h").read_text()
    tables = (ref / "src/data/trainer_graphics/front_pic_tables.h").read_text()
    graphics = (ref / "src/data/graphics/trainers.h").read_text()
    symbols = dict(re.findall(r'(gTrainer\w+)\[\] = INCBIN_U32\("([^"]+)"\)', graphics))
    pictures = dict(re.findall(r"TRAINER_SPRITE\((\w+),\s*(gTrainer\w+),", tables))
    colors = dict(re.findall(r"TRAINER_PAL\((\w+),\s*(gTrainer\w+)\)", tables))
    coords = re.findall(r"\.size\s*=\s*(\d+)", tables.split("};", 1)[0])
    if set(trainers) != {"TRAINER_PIC_" + name for name in pictures}:
        diffs.append("native opening portrait coverage")
    for name, entry in trainers.items():
        suffix = name.removeprefix("TRAINER_PIC_")
        ident = int(re.search(r"^#define\s+" + name + r"\s+(\d+)\s*$", constants, re.M)[1])
        if entry["id"] != ident or entry["size"] != int(coords[ident]):
            diffs.append(f"native opening identity/size: {name}")
        source = Image.open(ref / (symbols[pictures[suffix]].removesuffix(".4bpp.lz") + ".png"))
        packed = catalog[entry["key"]]
        raw = tiles[packed["offset"]:packed["offset"] + packed["bytes"]]
        for y in range(source.height):
            for x in range(source.width):
                offset = ((y//8)*(source.width//8) + x//8)*32 + (y%8)*4 + (x%8)//2
                if (raw[offset] >> ((x%2)*4)) & 15 != source.getpixel((x, y)):
                    diffs.append(f"native opening indexed pixel: {name} at {x},{y}")
                    break
        color_path = symbols[colors[suffix]].removesuffix(".gbapal.lz") + ".pal"
        expected = b"".join(((r//8) | (g//8)<<5 | (b//8)<<10).to_bytes(2, "little")
                            for r, g, b in jasc(ref / color_path))
        packed = catalog["palette/" + entry["key"]]
        if palettes[packed["offset"]:packed["offset"] + packed["bytes"]] != expected:
            diffs.append(f"native opening palette: {name}")
    # Repeated designators in the #else branch override BUGFIX entries here,
    # independently selecting the original retail lookup.
    lookups = (ref / "src/data/pokemon/trainer_class_lookups.h").read_text()
    pics = dict(re.findall(r"\[FACILITY_CLASS_(\w+)\]\s*=\s*(TRAINER_PIC_\w+)", lookups))
    classes = dict(re.findall(r"\[FACILITY_CLASS_(\w+)\]\s*=\s*(TRAINER_CLASS_\w+)", lookups))
    labels = dict(re.findall(r'\[(TRAINER_CLASS_\w+)\]\s*=\s*_\("([^"]*)"\)',
                            (ref / "src/data/text/trainer_class_names.h").read_text()))
    appearances = json.loads((ASSETS / "trainer_tower_appearance.json").read_text())
    if appearances != {key: {"picture": pic, "class_display": labels[classes[key]]} for key, pic in pics.items()}:
        diffs.append("native Trainer Tower appearance table")
    print(f"native opening: {len(trainers)} indexed portraits and {len(appearances)} facility identities")


def verify_entry_backgrounds(ref: Path, diffs: list) -> None:
    from fractions import Fraction
    dest = ASSETS / "battle_entry"
    names = ("grass", "longgrass", "sand", "underwater", "water", "pond", "mountain", "cave", "building")
    for name in names:
        source = ref / "graphics/battle_terrain" / name
        image = Image.open(source / "anim.png")
        tiles = (dest / (name + ".4bpp")).read_bytes()
        assert image.mode == "P"
        if len(tiles) != image.width * image.height // 2:
            diffs.append(f"entry tile count: {name}")
            continue
        for y in range(image.height):
            for x in range(image.width):
                tile = (y // 8) * (image.width // 8) + x // 8
                at = tile * 32 + (y % 8) * 4 + (x % 8) // 2
                if (tiles[at] >> ((x % 2) * 4)) & 15 != image.getpixel((x, y)):
                    diffs.append(f"entry index: {name} at {x},{y}")
        if (dest / (name + ".bin")).read_bytes() != (source / "anim.bin").read_bytes():
            diffs.append(f"entry map: {name}")
    source = (ref / "src/trig.c").read_text().split("const s16 gSineDegreeTable[]", 1)[1].split("};", 1)[0]
    values = [int(Fraction(v) * 4096) for v in re.findall(r"Q_4_12\(([^)]+)\)", source)]
    raw = (dest / "sine_degrees.u16le").read_bytes()
    if len(raw) != 360 or [int.from_bytes(raw[i:i+2], "little") for i in range(0, len(raw), 2)] != values:
        diffs.append("entry degree sine table")
    print("native entry: nine indexed sheets/maps and 180 degree samples")


def main():
    ref = Path(sys.argv[1] if len(sys.argv) > 1 else DEFAULT_DECOMP_REPO)
    diffs = []

    # ── backgrounds ──
    index = json.loads((ASSETS / "battle_terrain" / "index.json").read_text())["terrains"]
    known = sorted(name for name, _, _ in TERRAINS)
    if sorted(n for n in index if n in known) != known:
        diffs.append(f"index.json terrain set {sorted(index)} != {known}")
    for name, gfx_dir, pal_rel in TERRAINS:
        want = (ASSETS / "battle_terrain" / f"{name}.bin").read_bytes()
        meta = index[name]
        width = meta["width"]
        if width != ASSET_W or meta["height"] != ASSET_H:
            diffs.append(f"{name}: index.json says {width}x{meta['height']}, want {ASSET_W}x{ASSET_H}")
        # The whole asset, both margins included: column c is map column c - 16
        # (wrapping through the map's screen blocks) and row r is map row
        # r - ASSET_VMARGIN (wrapping at the map's own 32-tile height).
        img = compose(ref, gfx_dir, pal_rel, hofs=-ASSET_MARGIN, width=width,
                      vofs=-ASSET_VMARGIN, height=meta["height"])
        got = bytearray()
        for y in range(meta["height"]):
            for x in range(width):
                r, g, b = img.getpixel((x, y))
                got += bytes((r, g, b, 255))
        if bytes(got) != want:
            first = next(
                (i for i in range(0, len(want), 4) if bytes(got[i : i + 3]) != want[i : i + 3]),
                None,
            )
            px = first // 4
            diffs.append(
                f"{name}.bin: {sum(1 for i in range(0, len(want), 4) if bytes(got[i:i+3]) != want[i:i+3])} px differ"
                f" (first at {px % width},{px // width})"
            )
    # …and the same art at the layer scrolls a screen of its own displays it at.
    for name, gfx_dir, pal_rel, hofs in TERRAIN_VIEWS:
        want = (ASSETS / "battle_terrain" / f"{name}.bin").read_bytes()
        img = compose(ref, gfx_dir, pal_rel, hofs=hofs)
        got = bytearray()
        for y in range(SCREEN_H):
            for x in range(SCREEN_W):
                r, g, b = img.getpixel((x, y))
                got += bytes((r, g, b, 255))
        n = sum(1 for i in range(0, len(want), 4) if bytes(got[i : i + 3]) != want[i : i + 3])
        print(f"{name}: bg scroll {hofs} ({n} px differ)")
        if bytes(got) != want:
            diffs.append(f"{name}.bin: {n} px differ at scroll {hofs}")

    # ── trainer portraits ──
    pics = json.loads((ASSETS / "trainer_pics" / "index.json").read_text())["pics"]
    graphics = (ref / "src" / "data" / "graphics" / "trainers.h").read_text()
    symbols = {
        m.group(1): m.group(2).removesuffix(".4bpp.lz") + ".png"
        for m in re.finditer(r'(gTrainerFrontPic_\w+)\[\]\s*=\s*INCBIN_U32\("([^"]+)"\)', graphics)
    }
    tables = (ref / "src" / "data" / "trainer_graphics" / "front_pic_tables.h").read_text()
    want_pics = {}
    for m in re.finditer(r"TRAINER_SPRITE\((\w+),\s*(gTrainerFrontPic_\w+),", tables):
        pic, sym = f"TRAINER_PIC_{m.group(1)}", m.group(2)
        if sym not in symbols:
            diffs.append(f"{pic}: no INCBIN for {sym}")
            continue
        want_pics[pic] = symbols[sym]
    if set(want_pics) != set(pics):
        missing = sorted(set(want_pics) - set(pics))[:5]
        extra = sorted(set(pics) - set(want_pics))[:5]
        diffs.append(f"portrait table mismatch: missing {missing}, extra {extra}")
    else:
        for pic, png_rel in want_pics.items():
            entry = pics[pic]
            png = ref / png_rel
            pixels = entry["file"]
            blob = (ASSETS / "trainer_pics" / pixels).read_bytes()
            img = Image.open(png)
            if (entry["width"], entry["height"]) != (img.width, img.height):
                diffs.append(f"{pic}: index says {entry['width']}x{entry['height']}, png is {img.width}x{img.height}")
            if len(blob) != img.width * img.height * 4:
                diffs.append(f"{pic}: {pixels} is {len(blob)} bytes, expected {img.width * img.height * 4}")
                continue
            pal = img.getpalette()
            src = img.tobytes()
            for i, idx in enumerate(src):
                o = i * 4
                want_px = (0, 0, 0, 0) if idx == 0 else (pal[idx * 3], pal[idx * 3 + 1], pal[idx * 3 + 2], 255)
                if tuple(blob[o : o + 4]) != want_px:
                    diffs.append(f"{pic}: pixel {i % img.width},{i // img.width} {tuple(blob[o:o+4])} != {want_px}")
                    break

    # ── trainers.json .trainerPic ──
    roster = json.loads((ASSETS / "trainers.json").read_text())
    trainers_src = (ref / "src" / "data" / "trainers.h").read_text()
    want_pic = {}
    for m in re.finditer(r"\[(TRAINER_\w+)\]\s*=\s*\{(.*?)\n    \},", trainers_src, re.S):
        pic = re.search(r"\.trainerPic\s*=\s*(TRAINER_PIC_\w+)", m.group(2))
        want_pic[m.group(1).removeprefix("TRAINER_")] = pic.group(1) if pic else None
    for row in roster:
        want = want_pic.get(row["id"], "<missing>")
        if row.get("pic") != want:
            diffs.append(f"{row['id']}.pic: decomp={want} json={row.get('pic')}")
        elif want is not None and want not in pics:
            diffs.append(f"{row['id']}.pic {want} is not in the portrait table")

    # ── shiny recolour map ──
    verify_shiny(ref, diffs)

    # ── battler sprite placement tables ──
    verify_mon_coords(ref, diffs)

    # ── battle font (FONT_SMALL) ──
    verify_small_font(ref, diffs)

    # ── battle interface chrome ──
    verify_interface(ref, diffs)
    verify_opening(ref, diffs)
    verify_entry_backgrounds(ref, diffs)

    # ── palette coverage ──
    used = sorted({row["pic"] for row in roster})
    unused = sorted(set(pics) - set(used))
    print(
        f"terrains: {len(TERRAINS)}  portraits: {len(pics)} ({len(used)} used by the roster)"
        f"  interface elements: {len(IFACE_ELEMENTS)}"
    )
    if unused:
        print(f"note: {len(unused)} portraits unreferenced by the roster (RS leftovers): {unused[:6]}")

    if diffs:
        for line in diffs[:40]:
            print("DIFF", line)
        if len(diffs) > 40:
            print(f"... {len(diffs) - 40} more")
        print(f"\nRESULT: {len(diffs)} diff(s)")
        return 1
    print("\nRESULT: 0 diffs — battle art matches the decompilation")
    return 0


if __name__ == "__main__":
    sys.exit(main())
