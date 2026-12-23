#!/usr/bin/env python3
"""Convert pokefirered decomp data into this repo's asset format.

Reads (read-only) from the decomp checkout:
  data/maps/<Name>/map.json          — layout id + events + connections
  data/layouts/layouts.json          — layout table (dims, tilesets, file paths)
  data/layouts/<Name>/{map,border}.bin
  data/tilesets/{primary,secondary}/<ts>/  — metatiles.bin, metatile_attributes.bin,
                                             palettes/*.pal (JASC-PAL), tiles.png (4bpp indexed)

Writes, per map, into <out>/maps/<Name>/:
  tiles.bin           combined indexed tiles: primary (padded to 640) + secondary, 64 B each
  palettes.bin        13 banks x 16 colors x RGBA (primary pal 00-06, secondary 00-05);
                      color 0 has alpha 0, others 255; 8-bit RGB passed through unquantized
  metatiles_{primary,secondary}.bin   verbatim decomp metatile data (u16 x 8 per metatile)
  attributes_{primary,secondary}.bin  verbatim decomp attributes (u32 LE per metatile)
  map.bin / border.bin                verbatim decomp blockdata / border
  meta.json           dims + counts + identifiers
  events.json         warp/object/coord/bg events + connections (dest maps de-prefixed)

Also writes <out>/maps/index.json and a generated Rust table
<firered-data-src>/maps_gen.rs embedding every converted map via include_bytes!.

Usage:
  convert.py --ref /path/to/pokefirered --out firered/assets \
      --gen-src firered/crates/firered-data/src MAP_NAME...
"""

import argparse
import hashlib
import json
import math
import os
import re
import shutil
import struct
import sys
import tempfile
import wave
from pathlib import Path

from PIL import Image

NUM_TILES_IN_PRIMARY = 640
NUM_METATILES_IN_PRIMARY = 640
NUM_PALETTES = 13
NUM_PALS_IN_PRIMARY = 7
TILE = 8


def snake_case(name: str) -> str:
    """gTileset_GenericBuilding1 -> generic_building_1 (matches decomp dir names)."""
    s = re.sub(r"([A-Z])([A-Z][a-z])", r"\1_\2", name)  # SSAnne -> SS_Anne
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    s = re.sub(r"([A-Za-z])(\d)", r"\1_\2", s)
    return s.lower()


# Tileset symbols whose graphics come from another tileset. FRLG's
# gTileset_SilphCo reuses the Condominiums tiles/palettes (see
# src/data/tilesets/headers.h in the decomp: gTileset_SilphCo sets
# .tiles = gTilesetTiles_Condominiums, .palettes = gTilesetPalettes_Condominiums;
# only metatiles/attributes/animation are SilphCo-specific), and the decomp
# repo ships no silph_co/tiles.png for that reason.
TILESET_GFX_ALIASES = {
    "gTileset_SilphCo": "gTileset_Condominiums",
}


def tileset_dir(ref: Path, kind: str, sym: str) -> Path:
    """Directory holding the tileset GRAPHICS (tiles.png + palettes/)."""
    name = snake_case(sym.removeprefix("gTileset_"))
    # Regular tilesets: data/tilesets/<kind>/<name>. Combined tilesets (SilphCo
    # and friends) live in data/tilesets/<name>/{primary,secondary}.
    for d in (ref / "data" / "tilesets" / kind / name, ref / "data" / "tilesets" / name / kind):
        if d.is_dir() and (d / "tiles.png").is_file():
            return d
    if sym in TILESET_GFX_ALIASES:
        return tileset_dir(ref, kind, TILESET_GFX_ALIASES[sym])
    raise FileNotFoundError(f"tileset dir not found for {sym}")


def tileset_meta_dir(ref: Path, kind: str, sym: str) -> Path:
    """Directory holding the tileset METATILES (metatiles.bin + attributes).

    SilphCo-family tilesets share the Condominiums graphics but keep their own
    metatiles/attributes, so this must not follow TILESET_GFX_ALIASES.
    """
    name = snake_case(sym.removeprefix("gTileset_"))
    for d in (ref / "data" / "tilesets" / kind / name, ref / "data" / "tilesets" / name / kind):
        if d.is_dir() and (d / "metatiles.bin").is_file():
            return d
    raise FileNotFoundError(f"tileset metatile dir not found for {sym}")


def load_layouts(ref: Path) -> dict:
    table = json.loads((ref / "data" / "layouts" / "layouts.json").read_text())
    return {l["id"]: l for l in table["layouts"] if l.get("id")}


def read_jasc_pal_all(path: Path) -> list[tuple[int, int, int]]:
    """Every colour a JASC-PAL file declares (the card's own palettes are 48
    — three banks — where most assets are 16)."""
    lines = path.read_text().splitlines()
    if lines[0] != "JASC-PAL":
        raise ValueError(f"unexpected palette header in {path}")
    count = int(lines[2])
    return [tuple(int(v) for v in lines[3 + i].split()) for i in range(count)]


def parse_jasc_pal(path: Path) -> list[tuple[int, int, int]]:
    lines = path.read_text().splitlines()
    if lines[0] != "JASC-PAL":
        raise ValueError(f"unexpected palette header in {path}")
    count = int(lines[2])
    out = []
    for i in range(count):
        r, g, b = (int(v) for v in lines[3 + i].split())
        out.append((r, g, b))
    while len(out) < 16:
        out.append((0, 0, 0))
    return out[:16]


def png_tiles(path: Path, num_tiles: int) -> bytes:
    """Decode a 4bpp indexed tiles.png into num_tiles x 64 index bytes."""
    img = Image.open(path)
    if img.mode != "P":
        raise ValueError(f"{path}: expected indexed PNG, got mode {img.mode}")
    raw = img.tobytes()  # one byte per pixel, value = palette index 0..15
    w = img.width
    if w % TILE or img.height % TILE:
        raise ValueError(f"{path}: dimensions not tile-aligned ({img.width}x{img.height})")
    tiles_w = w // TILE
    out = bytearray()
    for k in range(num_tiles):
        tx, ty = k % tiles_w, k // tiles_w
        for row in range(TILE):
            o = (ty * TILE + row) * w + tx * TILE
            out += raw[o : o + TILE]
    return bytes(out)


def indexed_png_to_rgba(img: Image.Image) -> bytes:
    """RGBA bytes of an indexed PNG using its own palette (transparent stays
    transparent when the palette marks index 0 — object-event convention)."""
    pal = img.getpalette() or []
    px = img.tobytes()
    out = bytearray()
    for i in px:
        if i == 0:
            out += bytes((0, 0, 0, 0))
        else:
            o = i * 3
            out += bytes((pal[o], pal[o + 1], pal[o + 2], 255))
    return bytes(out)


NPC_GFX_NAMES = {
    # graphics_id constant -> people/<name>.png (snake of the suffix)
}


# graphics_id constant -> explicit asset path (the constant suffix doesn't
# always match the png name).
NPC_GFX_ALIASES = {
    "OBJ_EVENT_GFX_METEORITE": "misc/birth_island_stone.png",
    "OBJ_EVENT_GFX_PUSHABLE_BOULDER": "misc/strength_boulder.png",
    "OBJ_EVENT_GFX_FOSSIL": "misc/fossil.png",
    "OBJ_EVENT_GFX_ITEM_BALL": "misc/item_ball.png",
    "OBJ_EVENT_GFX_CUT_TREE": "misc/cut_tree.png",
    "OBJ_EVENT_GFX_STORAGE_ITEM_BALL": "misc/item_ball.png",
    "OBJ_EVENT_GFX_ROCKET_BALL": "misc/item_ball.png",
    "OBJ_EVENT_GFX_NOTE_BALL": "misc/item_ball.png",
    "OBJ_EVENT_GFX_PUSHABLE_BOULDER": "misc/strength_boulder.png",
}


def npc_png_name(ref: Path, graphics_id: str) -> Path:
    """OBJ_EVENT_GFX_WOMAN_1 -> graphics/object_events/pics/people/woman_1.png."""
    if graphics_id in NPC_GFX_ALIASES:
        return ref / "graphics" / "object_events" / "pics" / NPC_GFX_ALIASES[graphics_id]
    name = graphics_id.removeprefix("OBJ_EVENT_GFX_").lower()
    for sub in ("people", "misc", "pokemon"):
        p = ref / "graphics" / "object_events" / "pics" / sub / f"{name}.png"
        if p.is_file():
            return p
    raise FileNotFoundError(f"no sprite png for {graphics_id}")


def convert_palettes(primary: Path, secondary: Path) -> bytes:
    """13 banks: primary .pal 00..06 -> banks 0..6, secondary .pal 07..12 -> banks 7..12.

    The secondary source offset is `palettes[NUM_PALS_IN_PRIMARY]` — see
    LoadTilesetPalette in the decomp's src/fieldmap.c. Color 0 of every bank is
    forced to transparent black (GBA BG color 0 is hardware-transparent).
    """
    out = bytearray()
    for base, start, count in ((primary, 0, NUM_PALS_IN_PRIMARY),
                               (secondary, NUM_PALS_IN_PRIMARY,
                                NUM_PALETTES - NUM_PALS_IN_PRIMARY)):
        for i in range(count):
            for ci, (r, g, b) in enumerate(parse_jasc_pal(base / "palettes" / f"{start + i:02}.pal")):
                if ci == 0:
                    out += bytes((0, 0, 0, 0))
                else:
                    out += bytes((r, g, b, 255))
    assert len(out) == NUM_PALETTES * 16 * 4
    return bytes(out)


def de_map_id(map_id: str) -> str:
    """MAP_PALLET_TOWN_PLAYERS_HOUSE_1F -> PalletTown_PlayersHouse_1F is done via the
    maps index; here we just strip the prefix and keep the constant for reference."""
    return map_id


def load_map_ids(ref: Path) -> dict:
    """MAP_* constant -> maps directory name (== this repo's asset map name)."""
    out = {}
    for d in sorted((ref / "data" / "maps").iterdir()):
        mj = d / "map.json"
        if mj.is_file():
            out[json.loads(mj.read_text())["id"]] = d.name
    return out


def convert_map(ref: Path, out_root: Path, map_name: str, layouts: dict, map_ids: dict) -> dict:
    map_dir = ref / "data" / "maps" / map_name
    map_json = json.loads((map_dir / "map.json").read_text())

    layout_id = map_json["layout"]
    if isinstance(layout_id, list):  # alternate layouts share the same events
        layout_id = layout_id[0]
    layout = layouts.get(layout_id)
    if layout is None:
        raise KeyError(f"layout {layout_id} not found for map {map_name}")

    prim = tileset_dir(ref, "primary", layout["primary_tileset"])
    sec = tileset_dir(ref, "secondary", layout["secondary_tileset"])
    prim_m = tileset_meta_dir(ref, "primary", layout["primary_tileset"])
    sec_m = tileset_meta_dir(ref, "secondary", layout["secondary_tileset"])

    w, h = layout["width"], layout["height"]
    dest = out_root / "maps" / map_name
    dest.mkdir(parents=True, exist_ok=True)

    # ── graphics ──
    sec_tile_count = (Image.open(sec / "tiles.png").width // TILE) * (
        Image.open(sec / "tiles.png").height // TILE
    )
    tiles = png_tiles(prim / "tiles.png", NUM_TILES_IN_PRIMARY) + png_tiles(
        sec / "tiles.png", sec_tile_count
    )
    (dest / "tiles.bin").write_bytes(tiles)
    (dest / "palettes.bin").write_bytes(convert_palettes(prim, sec))
    shutil.copyfile(prim_m / "metatiles.bin", dest / "metatiles_primary.bin")
    shutil.copyfile(sec_m / "metatiles.bin", dest / "metatiles_secondary.bin")
    shutil.copyfile(prim_m / "metatile_attributes.bin", dest / "attributes_primary.bin")
    shutil.copyfile(sec_m / "metatile_attributes.bin", dest / "attributes_secondary.bin")
    shutil.copyfile(ref / layout["blockdata_filepath"], dest / "map.bin")
    shutil.copyfile(ref / layout["border_filepath"], dest / "border.bin")

    meta = {
        "map_name": map_name,
        "map_id": map_json["id"],
        "layout_id": layout_id,
        "map_width": w,
        "map_height": h,
        "border_width": layout["border_width"],
        "border_height": layout["border_height"],
        "num_tiles_in_primary": NUM_TILES_IN_PRIMARY,
        "secondary_tile_count": sec_tile_count,
        "primary_metatile_count": NUM_METATILES_IN_PRIMARY,
        "secondary_metatile_count": len((sec_m / "metatiles.bin").read_bytes()) // 16,
        "num_palettes": NUM_PALETTES,
        "num_pals_in_primary": NUM_PALS_IN_PRIMARY,
        "primary_tileset": layout["primary_tileset"],
        "secondary_tileset": layout["secondary_tileset"],
        "music": map_json.get("music"),
        "weather": map_json.get("weather"),
        "map_type": map_json.get("map_type"),
        "battle_scene": map_json.get("battle_scene"),
        "allow_running": map_json.get("allow_running"),
        "allow_cycling": map_json.get("allow_cycling"),
        "allow_escaping": map_json.get("allow_escaping"),
        "show_map_name": map_json.get("show_map_name"),
        "floor_number": map_json["floor_number"],
    }
    (dest / "meta.json").write_text(json.dumps(meta, indent=1) + "\n")

    events = {
        # dest_map_name: None when the destination map wasn't converted — the
        # runtime skips those warps (out-of-scope maps stay unreachable).
        "warps": [
            {
                "x": w["x"],
                "y": w["y"],
                "elevation": w.get("elevation", 0),
                "dest_map_name": map_ids.get(w["dest_map"]),
                "dest_warp_id": (
                    int(w["dest_warp_id"])
                    if str(w["dest_warp_id"]).isdigit()
                    else 0
                ),
            }
            for w in map_json.get("warp_events", [])
        ],
        "objects": map_json.get("object_events", []),
        "coord_events": map_json.get("coord_events", []),
        "bg_events": map_json.get("bg_events", []),
        "connections": [
            {
                "direction": c["direction"],
                "offset": c["offset"],
                "map_name": map_ids.get(c["map"]),
            }
            for c in map_json.get("connections") or []
        ],
    }
    (dest / "events.json").write_text(json.dumps(events, indent=1) + "\n")
    return meta


def extract_map_numbers(ref: Path, out_root: Path) -> None:
    """Preserve original group/number identities independently of sorted assets."""
    groups = json.loads((ref / "data/maps/map_groups.json").read_text())
    numbers = {}
    for group, key in enumerate(groups["group_order"]):
        for number, name in enumerate(groups[key]):
            header = json.loads((ref / "data/maps" / name / "map.json").read_text())
            numbers[header["id"]] = [group, number]
    out_root.mkdir(parents=True, exist_ok=True)
    (out_root / "map_numbers.json").write_text(json.dumps(numbers, indent=1) + "\n")


def extract_deoxys_rock(ref: Path, out_root: Path) -> None:
    """Native 32x32 rock and all eleven hardware-quantized stage palettes."""
    image = Image.open(ref / "graphics/object_events/pics/misc/birth_island_stone.png")
    if image.mode != "P" or image.size != (32, 32):
        raise ValueError("unexpected Deoxys rock source")
    pixels = list(image.getdata())
    if any(i > 3 for i in pixels):
        raise ValueError("Deoxys rock must use the four recolored indices")
    dest = out_root / "deoxys_rock"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "indices.bin").write_bytes(bytes(pixels))
    frames = bytearray()
    for stage in range(11):
        colors = read_jasc_pal_all(ref / f"graphics/field_specials/deoxys_rock_{stage}.pal")
        colors = [tuple(((v >> 3) << 3) | ((v >> 3) >> 2) for v in rgb) for rgb in colors]
        frames.extend(v for i in pixels for v in (*colors[i], 255 if i else 0))
    (dest / "stages.bin").write_bytes(frames)
    fragments = bytearray()
    colors = read_jasc_pal_all(ref / "graphics/field_specials/deoxys_rock_10.pal")
    colors = [tuple(((v >> 3) << 3) | ((v >> 3) >> 2) for v in rgb) for rgb in colors]
    for corner in ("top_left", "top_right", "bottom_left", "bottom_right"):
        fragment = Image.open(ref / f"graphics/field_effects/pics/deoxys_rock_fragment_{corner}.png")
        if fragment.mode != "P" or fragment.size != (8, 8):
            raise ValueError("unexpected Deoxys fragment source")
        fragments.extend(v for i in fragment.getdata() for v in (*colors[i], 255 if i else 0))
    (dest / "fragments.bin").write_bytes(fragments)



def object_graphics_sizes(ref: Path) -> dict:
    base = ref / "src/data/object_events"
    pointers = (base / "object_event_graphics_info_pointers.h").read_text()
    info = (base / "object_event_graphics_info.h").read_text()
    bodies = dict(re.findall(r"const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\};", info, re.S))
    result = {}
    for constant, symbol in re.findall(r"\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)", pointers):
        body = bodies.get(symbol, "")
        width = re.search(r"\.width\s*=\s*(\d+)", body)
        height = re.search(r"\.height\s*=\s*(\d+)", body)
        if width and height:
            result[constant.removeprefix("OBJ_EVENT_GFX_").lower()] = [int(width[1]), int(height[1])]
    return result


def object_graphics_numbers(ref: Path) -> dict:
    text = (ref / "include/constants/event_objects.h").read_text()
    return {name: int(value) for name, value in re.findall(r"^#define\s+(OBJ_EVENT_GFX_\w+)\s+(\d+)\s*$", text, re.M) if int(value) < 152}


def extract_npc_sprites(ref: Path, out_root: Path, metas: list[dict], map_ids: dict) -> None:
    """Every object-event sprite used by the converted maps -> assets/sprites/.
    Frames are 16x32, laid out across the sheet like the player's (standard
    anim table): 0=south 1=north 2=west idle, 3..8 walk."""
    sprites_dir = out_root / "sprites"
    sprites_dir.mkdir(parents=True, exist_ok=True)
    numbers = object_graphics_numbers(ref)
    (out_root / "object_graphics_sizes.json").write_text(json.dumps(object_graphics_sizes(ref), indent=1) + "\n")
    (out_root / "object_graphics_numbers.json").write_text(json.dumps(numbers, indent=1) + "\n")
    gfx_ids = set(numbers)

    for meta in metas:
        ev = json.loads((out_root / "maps" / meta["map_name"] / "events.json").read_text())
        for o in ev["objects"]:
            gfx_ids.add(o["graphics_id"])
    # Tower maps use variable graphics, so their facility-class sprites never
    # appear as static graphics IDs in map events. Include both native tables.
    tower_source = (ref / "src/trainer_tower.c").read_text()
    for symbol in ("sSingleBattleTrainerInfo", "sDoubleBattleTrainerInfo"):
        body = re.search(r"\b" + symbol + r"\[\]\s*=\s*\{(.*?)\n\};", tower_source, re.S)
        if body is None:
            raise ValueError(f"native tower graphics table missing: {symbol}")
        gfx_ids.update(re.findall(r"OBJ_EVENT_GFX_\w+", body[1]))
    index = {}
    for gid in sorted(gfx_ids):
        if gid in ("0", "", "NONE"):
            # No-sprite objects (e.g. journal tiles) — nothing to extract.
            continue
        name = gid.removeprefix("OBJ_EVENT_GFX_").lower()
        if gid.startswith("OBJ_EVENT_GFX_VAR_"):
            # Variable placeholders have no PNG. Actual tower class sheets
            # are collected above; runtime resolves the variable's value.
            index[name] = {"skipped": True}
            continue
        try:
            png = npc_png_name(ref, gid)
            img = Image.open(png)
        except FileNotFoundError:
            # Reference checkout misses the odd sprite source (meteorite etc.) —
            # hide that gfx instead of aborting the whole batch.
            index[name] = {"skipped": True}
            print(f"note: sprite source missing for {gid}")
            continue
        if img.mode != "P":
            raise ValueError(f"{png}: expected indexed PNG")
        out = sprites_dir / f"{name}.bin"
        out.write_bytes(indexed_png_to_rgba(img))
        index[name] = {"width": img.width, "height": img.height}
    (sprites_dir / "npc_index.json").write_text(json.dumps(index, indent=1) + "\n")


def _camel_to_snake(name: str) -> str:
    """sDoorAnimTiles_SlidingSingle -> sliding_single (graphics/ file naming;
    digit runs separate too: Sevii123 -> sevii_123)."""
    out = []
    for i, c in enumerate(name):
        prev = name[i - 1] if i > 0 else ""
        nxt = name[i + 1] if i + 1 < len(name) else ""
        boundary = (
            (c.isupper() and prev and (not prev.isupper() or (nxt and nxt.islower())))
            or (c.isdigit() and prev and not prev.isdigit())
        )
        if i > 0 and boundary:
            out.append("_")
        out.append(c.lower())
    return "".join(out)


def extract_door_anims(ref: Path, out_root: Path) -> None:
    """Door open/close anim frames (field_door.c) -> assets/door_anims/.

    sDoorGraphics maps each warp-door metatile to its anim sheet (3 stacked
    16x16 / 16x32 frames in an indexed PNG, frame 0 = slightly open) plus a
    per-tile secondary-palette bank table. Emitted as raw palette indices —
    colors resolve against the map's own tileset palettes at runtime, exactly
    like the decomp copying the anim tiles into VRAM.
    """
    door_src = (ref / "src" / "field_door.c").read_text()
    labels_src = (ref / "include" / "constants" / "metatile_labels.h").read_text()
    labels = {
        m.group(1): int(m.group(2), 0)
        for m in re.finditer(r"#define (METATILE_\w+)\s+(0x[0-9A-Fa-f]+|\d+)", labels_src)
    }
    # Per-door palette banks: sDoorAnimPalettes_X[] = {8 literals}.
    palettes = {
        m.group(1): [int(v) for v in re.findall(r"\d+", m.group(2))]
        for m in re.finditer(
            r"static const u8 sDoorAnimPalettes_(\w+)\[\]\s*=\s*\{([^}]*)\};", door_src
        )
    }
    anim_dir = out_root / "door_anims"
    anim_dir.mkdir(parents=True, exist_ok=True)
    table_seg = door_src.split("static const struct DoorGraphics sDoorGraphics[] = {")[1]
    index = []
    for m in re.finditer(
        r"\{(METATILE_\w+),\s*DOOR_SOUND_(\w+),\s*DOOR_SIZE_(1x1|1x2),"
        r"\s*sDoorAnimTiles_(\w+),\s*sDoorAnimPalettes_(\w+)\}",
        table_seg,
    ):
        label, sound, size, tile_name, pal_name = m.groups()
        stem = _camel_to_snake(tile_name)
        png_path = ref / "graphics" / "door_anims" / f"{stem}.png"
        img = Image.open(png_path)
        if img.mode != "P":
            raise ValueError(f"{png_path}: expected indexed PNG")
        frame_h = img.height // 3  # 3 stacked frames (16 or 32 rows)
        px = img.load()
        out = bytearray()
        for y in range(img.height):
            for x in range(img.width):
                # Match gbagfx ConvertBitDepth for 4bpp: indexed PNG palette
                # pages are preview information, not a BG color index.
                out.append(px[x, y] & 15)
        (anim_dir / f"{stem}.bin").write_bytes(out)
        pal = palettes[pal_name]
        index.append(
            {
                "metatile_id": labels[label],
                "label": label,
                "file": f"{stem}.bin",
                "sliding": sound == "SLIDING",
                "double": size == "1x2",
                "frame_h": frame_h,
                "palettes": pal,
            }
        )
    (anim_dir / "index.json").write_text(json.dumps({"doors": index}, indent=1) + "\n")


def extract_deoxys(ref: Path, out: Path):
    """Original indexed meteorite/fragments and all eleven puzzle palettes."""
    dest = out / "deoxys"
    dest.mkdir(parents=True, exist_ok=True)
    rock = Image.open(ref / "graphics/object_events/pics/misc/birth_island_stone.png")
    assert rock.mode == "P" and rock.size == (32, 32)
    (dest / "rock.bin").write_bytes(bytes(rock.getdata()))
    parts = []
    for name in ("top_left", "top_right", "bottom_left", "bottom_right"):
        pic = Image.open(ref / f"graphics/field_effects/pics/deoxys_rock_fragment_{name}.png")
        assert pic.mode == "P" and pic.size == (8, 8)
        parts.extend(pic.getdata())
    (dest / "fragments.bin").write_bytes(bytes(parts))
    pals = bytearray()
    for stage in range(11):
        for index, rgb in enumerate(read_jasc_pal_all(ref / f"graphics/field_specials/deoxys_rock_{stage}.pal")):
            pals.extend((*(((c >> 3) << 3) | ((c >> 3) >> 2) for c in rgb), 0 if index == 0 else 255))
    assert len(pals) == 704
    (dest / "palettes.bin").write_bytes(pals)


def extract_font(ref: Path, out_root: Path) -> None:
    """latin_normal font -> 2bpp glyphs + widths + charmap.

    Glyph for char code N is at PNG row N//16, column N%16 (gbagfx
    ConvertToLatinFont order — codes index cells directly; the width table
    in src/text.c confirms it). Each glyph is 16x16; palette index 0 is the
    background, 1..3 are ink shades. Output per glyph: 16 rows x 4 bytes,
    2 bits per pixel (MSB-first pairs)."""
    img = Image.open(ref / "graphics" / "fonts" / "latin_normal.png")
    if img.mode != "P":
        raise ValueError("latin_normal.png: expected indexed PNG")

    fdir = out_root / "font"
    fdir.mkdir(parents=True, exist_ok=True)
    num_rows = img.height // 16
    px = img.load()
    out = bytearray()
    for row in range(num_rows):
        for col in range(16):
            for gy in range(16):
                for half in range(2):
                    # 8 px x 2bpp = 2 bytes, MSB-first pixel pairs
                    b0 = b1 = 0
                    for gx in range(4):
                        v = px[col * 16 + half * 8 + gx, row * 16 + gy] & 3
                        b0 |= v << ((3 - gx) * 2)
                    for gx in range(4, 8):
                        v = px[col * 16 + half * 8 + gx, row * 16 + gy] & 3
                        b1 |= v << ((7 - gx) * 2)
                    out += bytes((b0, b1))
    assert len(out) == num_rows * 16 * 64, len(out)
    (fdir / "latin_normal.bin").write_bytes(out)

    # FONT_BRAILLE: all 64 dot patterns, normalized to the same row-major
    # 16x16 / 2bpp cells as the Latin font. The ROM uses fwjpnfont tile
    # interleaving, but the pixels are directly available in its source PNG.
    braille = Image.open(ref / "graphics" / "fonts" / "braille.png")
    dots = bytearray()
    for row in range(braille.height // 16):
        for col in range(braille.width // 16):
            for y in range(16):
                for x in range(0, 16, 4):
                    dots.append(sum((braille.getpixel((col * 16 + x + i, row * 16 + y)) & 3)
                                    << (6 - 2 * i) for i in range(4)))
    assert len(dots) == 64 * 64
    (fdir / "braille.bin").write_bytes(dots)

    # The keypad icons (`gKeypadIconTiles`, graphics/fonts/keypad_icons.png,
    # 128x32 = 64 8x8 4bpp tiles). `DrawKeypadIcon` (src/text.c:1334) blits a
    # `sKeypadIcons[id]`-sized rect from `tileOffset * 0x20` bytes, treating
    # the sheet as a 128-px-wide bitmap — so icon k starts at pixel
    # ((k % 2) * 16, (k // 2) * 8).
    keypad = Image.open(ref / "graphics" / "fonts" / "keypad_icons.png")
    (fdir / "keypad_icons.bin").write_bytes(_png_4bpp(keypad))

    # Glyph widths from the game's own table (src/text.c
    # sFontNormalLatinGlyphWidths — indexed by char code).
    src = (ref / "src" / "text.c").read_text()
    seg = src.split("sFontNormalLatinGlyphWidths[] =")[1].split("};")[0]
    widths = bytes(int(x) for x in re.findall(r"\d+", seg))
    (fdir / "latin_widths.bin").write_bytes(widths)

    # FONT_NORMAL_COPY_1: the same latin_normal glyphs with their own width
    # table (the battle action menu prints with it, sBattleTextColors
    # [B_WIN_ACTION_MENU].fontId).
    seg = src.split("sFontNormalCopy1LatinGlyphWidths[] =")[1].split("};")[0]
    (fdir / "latin_widths_copy1.bin").write_bytes(
        bytes(int(x) for x in re.findall(r"\d+", seg))
    )

    # FONT_SMALL uses .hwlatfont, not .latfont. Original gbagfx/font.c
    # ConvertToHalfWidthLatinFont walks 32 columns of 8x16 glyphs; text.c
    # DecompressGlyph_Small reads the two consecutive 8x8 tiles per code.
    small = Image.open(ref / "graphics" / "fonts" / "latin_small.png")
    if small.mode != "P" or small.size != (256, 256):
        raise ValueError("latin_small.png: expected indexed 32x16 glyph sheet")
    spx = small.load()
    out = bytearray()
    for code in range(512):
        base_x, base_y = (code % 32) * 8, (code // 32) * 16
        for gy in range(16):
            b0 = b1 = 0
            for x in range(4):
                b0 |= (spx[base_x + x, base_y + gy] & 3) << ((3 - x) * 2)
                b1 |= (spx[base_x + 4 + x, base_y + gy] & 3) << ((3 - x) * 2)
            out += bytes((b0, b1))
    assert len(out) == 512 * 32, len(out)
    (fdir / "latin_small.bin").write_bytes(bytes(out))
    seg = src.split("sFontSmallLatinGlyphWidths[] =")[1].split("};")[0]
    (fdir / "small_widths.bin").write_bytes(bytes(int(x) for x in re.findall(r"\d+", seg)))

    # charmap.txt: 'X' = HEX -> byte code. The key is a quoted literal, and two
    # of them do not survive a plain split on "=": `'\''` (the ASCII apostrophe,
    # B4) is escaped like the decomp's own scanner writes it, and `'='` (35)
    # *contains* the separator. So the key is taken off the front of the line
    # first, escapes and all, and only then is the code read.
    #
    # The unquoted keys are the decomp's *named* tokens — control codes
    # (`FILL_WINDOW = FC 0F`), their arguments (`MUS_OBTAIN_BADGE = 04 01`,
    # `FONT_MALE = FC 06 04`, `RED = 04`), and the {PKMN} ligatures. They go to
    # a second table: a text's `{NAME}` tokens resolve through it.
    charmap = {}
    names = {}
    for line in (ref / "charmap.txt").read_text().splitlines():
        line = line.split("#")[0].strip()
        m = (
            re.match(r"^'((?:\\.|[^'\\])*)'\s*=\s*([0-9A-Fa-f ]+)", line)
            or re.match(r'^"((?:\\.|[^"\\])*)"\s*=\s*([0-9A-Fa-f ]+)', line)
            or re.match(r"^([A-Z_][A-Z_0-9]*)\s*=\s*([0-9A-Fa-f ]+)", line)
        )
        if not m:
            continue
        # Only the escapes that can spell a key survive (`\'` -> `'`, `\"`, `\\`);
        # the control escapes (`\n`, `\p`, `\l`) stay two characters and are
        # dropped by the single-character test below, as they always were.
        key = re.sub(r"\\([\\'\"])", r"\1", m.group(1))
        value = [int(b, 16) for b in m.group(2).split()]
        if len(key) == 1:
            charmap[key] = value[0]
        elif key.startswith("B_") or key.isupper():
            names[key] = value
    (fdir / "charmap.json").write_text(json.dumps(charmap, indent=1) + "\n")
    (fdir / "charmap_names.json").write_text(json.dumps(names, indent=1) + "\n")



TEXT_CMDS = ("msgbox", "showtext")


def extract_dialogues(ref: Path, out_root: Path, metas: list[dict]) -> None:
    """Follow each NPC's script to its first msgbox text label, then pull the
    strings from text.inc. Escape codes kept: \\n (newline), \\p (page break);
    $ (end) dropped; {TOKEN} placeholders substituted plainly.

    Also binds trainers and ground items to their objects, so the runtime can
    start sight battles and item pickups:
      - `trainerbattle_single TRAINER_X`    -> o["trainer_id"] = "X"
      - `finditem ITEM_X` / `giveitem_msg L, ITEM_X` -> o["item"] = "X"
    Scripts live in the map's scripts.inc or in the shared data/scripts/*.inc
    (trainer / item-ball scripts live there, not per-map)."""
    import re as _re

    # Named capture-free patterns kept simple on purpose (asm macros).
    # `trainerbattle_double` too: the couple on Route 12 is the one map object
    # fought by a double-battle script (trainers.inc), and dropping the id
    # would leave it a plain NPC.
    TB_SINGLE = _re.compile(r"trainerbattle_(?:single|no_intro|double)\s+TRAINER_(\w+)")
    FIND_ITEM = _re.compile(r"(?:finditem|giveitem\w*)\s+(?:[A-Za-z0-9_]+,?\s*)?ITEM_(\w+)")

    for meta in metas:
        map_name = meta["map_name"]
        ev_path = out_root / "maps" / map_name / "events.json"
        ev = json.loads(ev_path.read_text())
        # script blobs: the map's scripts.inc first, then shared data/scripts/*.inc
        script_blobs = []
        scripts_inc = ref / "data" / "maps" / map_name / "scripts.inc"
        if scripts_inc.is_file():
            script_blobs.append(scripts_inc.read_text())
        scripts_dir = ref / "data" / "scripts"
        if scripts_dir.is_dir():
            script_blobs += [p.read_text() for p in sorted(scripts_dir.glob("*.inc"))]
        # texts live both in the map's text.inc and shared data/text/*.inc
        text_blobs = []
        text_inc = ref / "data" / "maps" / map_name / "text.inc"
        if text_inc.is_file():
            text_blobs.append(text_inc.read_text())
        shared = ref / "data" / "text"
        if shared.is_dir():
            text_blobs += [p.read_text() for p in sorted(shared.glob("*.inc"))]

        # label -> concatenated strings
        texts: dict[str, str] = {}
        cur = None
        for text_inc in text_blobs:
            for line in text_inc.splitlines():
                lab = line.strip()
                if lab.endswith("::"):
                    cur = lab[:-2]
                    texts[cur] = ""
                elif line.strip().startswith(".string") and cur:
                    s = line.strip().split('"')[1] if '"' in line else ""
                    texts[cur] += s

        def script_block(label: str) -> str:
            for blob in script_blobs:
                out, inside = [], False
                for line in blob.splitlines():
                    s = line.strip()
                    if s.endswith("::"):
                        inside = s[:-2] == label
                        continue
                    if inside:
                        if not s or s == "end":
                            break
                        out.append(s)
                if inside:
                    # label found in this blob (loop ended inside it)
                    return "\n".join(out)
            return ""

        for o in ev["objects"]:
            script = o.get("script") or ""
            if script in ("0", "", None):
                continue
            block = script_block(script)
            tb = TB_SINGLE.search(block)
            if not tb:
                # One level of indirection: `call Something_EventScript_Battle`
                # style scripts hold the trainerbattle token (elite four etc.).
                seen_labels = set()
                for sub_label in _re.findall(r"([A-Za-z0-9_]+_EventScript_[A-Za-z0-9_]+)", block):
                    if sub_label in seen_labels:
                        continue
                    seen_labels.add(sub_label)
                    sub = script_block(sub_label)
                    if not sub:
                        continue
                    tb = TB_SINGLE.search(sub)
                    if tb:
                        break
            if tb:
                o["trainer_id"] = tb.group(1)
                # Post-defeat talk shows the defeat line ("...'s knocked out!"
                # style) — that's the trainer's second battle label. The 5-arg
                # gym form has intro, defeat, script, music after the id.
                m2 = _re.search(
                    r"trainerbattle_single\s+TRAINER_\w+\s*,\s*(\w+)\s*,\s*(\w+)",
                    block,
                )
                if m2 and m2.group(2) in texts:
                    o["text"] = texts[m2.group(2)].replace("$", "")
                    continue
            item_m = FIND_ITEM.search(block)
            if item_m:
                o["item"] = item_m.group(1)
            m_label = _re.search(r"pokemart (\w+)", block)
            if m_label:
                o["mart_label"] = m_label.group(1)
            label = None
            for cmd in TEXT_CMDS:
                for ln in block.splitlines():
                    parts = ln.split()
                    if parts and parts[0] == cmd and len(parts) > 1:
                        # `msgbox Label, MSGBOX_NPC` — strip the comma.
                        label = parts[1].rstrip(",")
                        break
                if label:
                    break
            if label is None:
                # fall back: any known text label mentioned in the block
                for w in block.split():
                    if w.rstrip(",") in texts:
                        label = w.rstrip(",")
                        break
            if label and label in texts:
                o["text"] = texts[label].replace("$", "")

        # BG events (signs, tips): same extraction, same scripts/blobs.
        for b in ev.get("bg_events") or []:
            script = b.get("script") or ""
            if script in ("0", "", None):
                continue
            block = script_block(script)
            label = None
            for cmd in TEXT_CMDS:
                for ln in block.splitlines():
                    parts = ln.split()
                    if parts and parts[0] == cmd and len(parts) > 1:
                        label = parts[1].rstrip(",")
                        break
                if label:
                    break
            if label is None:
                for w in block.split():
                    if w.rstrip(",") in texts:
                        label = w.rstrip(",")
                        break
            if label and label in texts:
                b["text"] = texts[label].replace("$", "")
        ev_path.write_text(json.dumps(ev, indent=1) + "\n")


def extract_footprints(ref: Path, out_root: Path) -> None:
    """graphics/pokemon/<species>/footprint.png (16x16 1-bit grayscale),
    one per species -> assets/dex_footprints.json
    {SPECIES: [32 u8]}: 8 row-bytes packed MSB-first (bit 1 = ink)."""
    from PIL import Image

    dex_src = (out_root / "pokedex.json").read_text()
    names = set()
    for e in json.loads(dex_src)["species"]:
        names.add(e["name"])
    out = {}
    skipped = []
    for d in sorted((ref / "graphics" / "pokemon").iterdir()):
        png = d / "footprint.png"
        if not png.is_file():
            continue
        sp = d.name.upper().replace("-", "_")
        if sp not in names:
            skipped.append(sp)
            continue
        img = Image.open(png).convert("L")
        if img.size != (16, 16):
            skipped.append(sp)
            continue
        px = img.load()
        rows = []
        for y in range(16):
            hi = 0
            lo = 0
            for x in range(16):
                bit = 1 if px[x, y] < 128 else 0
                if x < 8:
                    hi = (hi << 1) | bit
                else:
                    lo = (lo << 1) | bit
            rows += [hi, lo]
        out[sp] = rows
    (out_root / "dex_footprints.json").write_text(json.dumps(out) + "\n")
    if skipped:
        print(f"footprints: skipped {len(skipped)} unlisted: {', '.join(sorted(skipped)[:20])}")


def extract_icons(ref: Path, out_root: Path) -> None:
    """graphics/pokemon/<species>/icon.png (32x64 4bpp colormap; two 32x32
    frames — the menu icon and its bounce pose) -> assets/pokemon_icons.bin
    in Pokedex species-table order (NONE at 0 stays zeroed): 2 * 32*32*4
    RGBA each, frame 0 first.

    Also writes the **egg**'s icon (graphics/pokemon/egg/icon.png, the
    `gMonIconTable[SPECIES_EGG]` entry) as assets/egg_icon.bin: the egg has no
    national dex number, so it is not part of the species-ordered sheet, and
    the storage system shows it for every unhatched mon
    (`MON_DATA_SPECIES_OR_EGG`, M887)."""
    from PIL import Image

    dex = json.loads((out_root / "pokedex.json").read_text())
    buf = bytearray()
    missing = []
    for e in dex["species"]:
        sp = e["name"]
        if sp == "NONE":
            buf += bytes(2 * 32 * 32 * 4)
            continue
        png = ref / "graphics" / "pokemon" / sp.lower() / "icon.png"
        alt = ref / "graphics" / "pokemon" / sp.lower().replace("_", "-") / "icon.png"
        p = png if png.is_file() else alt
        if not p.is_file():
            missing.append(sp)
            buf += bytes(2 * 32 * 32 * 4)
            continue
        img = Image.open(p).convert("RGBA")
        if img.size[0] != 32 or img.size[1] < 32:
            missing.append(sp)
            buf += bytes(2 * 32 * 32 * 4)
            continue
        buf += img.crop((0, 0, 32, 32)).tobytes()
        # The bounce frame (party menu's selected-icon animation); sheets
        # without it (older rips) repeat frame 0.
        if img.size[1] >= 64:
            buf += img.crop((0, 32, 32, 64)).tobytes()
        else:
            buf += img.crop((0, 0, 32, 32)).tobytes()
    (out_root / "pokemon_icons.bin").write_bytes(bytes(buf))
    egg = ref / "graphics" / "pokemon" / "egg" / "icon.png"
    if egg.is_file():
        source = Image.open(egg)
        img = source.convert("RGBA")
        # GBA icon index zero is transparent even when PNG has no tRNS chunk.
        if source.mode == "P":
            img.putalpha(source.point(lambda index: 0 if index == 0 else 255, mode="L"))
        buf = img.crop((0, 0, 32, 32)).tobytes()
        buf += img.crop((0, 32, 32, 64)).tobytes() if img.size[1] >= 64 else img.crop((0, 0, 32, 32)).tobytes()
        (out_root / "egg_icon.bin").write_bytes(buf)
    else:
        print("icons: no egg icon at graphics/pokemon/egg/icon.png")
    if missing:
        print(f"icons: skipped {len(missing)}: {', '.join(sorted(missing)[:20])}")


def extract_title_logo(ref: Path, out_root: Path) -> None:
    """graphics/title_screen/firered/game_title_logo.png (256x64 colormap)
    -> assets/title_logo.bin (RGBA)."""
    from PIL import Image

    img = Image.open(ref / "graphics" / "title_screen" / "firered" / "game_title_logo.png")
    img = img.convert("RGBA")
    if img.size != (256, 64):
        img = img.resize((256, 64))
    (out_root / "title_logo.bin").write_bytes(img.tobytes())


# `sRoundedDownGrayscaleMap` (src/palette.c:70-79): the thirty-two greys
# `TintPalette_GrayScale2` snaps its result to. Only the port needs it — the
# tint itself is applied at runtime, at the frame the ROM applies it.
GRAYSCALE_MAP = [0] * 5 + [5] * 5 + [11] * 5 + [16] * 5 + [21] * 5 + [27] * 5 + [31] * 2

# `sBorderBgTiles` (`graphics/title_screen/border_bg.4bpp.lz`): four 8x8 tiles,
# 32 bytes each, of solid palette indices — 15 (the bars' orange) on tile 0, 6
# (black) on tile 1, teal-grey rows on tile 2 and 11 (the teal field) on tile
# 3. The reference repo's `border_bg.png` is a *stale* greyscale rendition
# (it offers indices 4/9 where the ROM's tiles carry 6/11/15), so the indices
# are written out here; the ROM's own blob for the layered look is at file
# offset 3929484 of the retail cartridge, and the map it goes with matches the
# repo's `firered/border_bg.bin` byte for byte.
BORDER_TILE_INDICES = [
    [15] * 8,
    [6] * 8,
    [6] * 6 + [11] * 2,
    [11] * 8,
]

TITLE_LAYER_W, TITLE_LAYER_H = 256, 160


def _layer_tiles(png: Path, bpp: int) -> bytes:
    """A tile sheet as index nibbles/bytes: one byte a pixel, tile-major."""
    from PIL import Image

    img = Image.open(png)
    if img.mode not in ("P", "L"):
        raise ValueError(f"{png}: expected indexed or greyscale, got {img.mode}")
    raw = img.tobytes()
    if img.mode == "L":
        raw = bytes(v // 17 for v in raw)
    out = bytearray()
    for ty in range(img.height // TILE):
        for tx in range(img.width // TILE):
            for y in range(TILE):
                o = (ty * TILE + y) * img.width + tx * TILE
                out += raw[o : o + TILE]
    return bytes(out)


def _tile_map(bin_path: Path, tiles: bytes, out: bytearray, bpp: int) -> None:
    """Paint a 32x20 tilemap's tiles into a 256x160 index image."""
    tilemap = Path(bin_path).read_bytes()
    per_tile = TILE * TILE
    for ty in range(20):
        for tx in range(32):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little")
            tile, hflip, vflip = e & 0x3FF, e & 0x400, e & 0x800
            if (tile + 1) * per_tile > len(tiles):
                continue
            for y in range(TILE):
                for x in range(TILE):
                    gx = tx * TILE + (TILE - 1 - x if hflip else x)
                    gy = ty * TILE + (TILE - 1 - y if vflip else y)
                    out[gy * TITLE_LAYER_W + gx] = tiles[tile * per_tile + y * TILE + x]


def _u16_pal(colours: list[tuple[int, int, int]]) -> bytes:
    return b"".join(
        ((r >> 3) | ((g >> 3) << 5) | ((b >> 3) << 10)).to_bytes(2, "little")
        for r, g, b in colours
    )


def extract_title_layers(ref: Path, out_root: Path) -> None:
    """The four BG layers `CB2_InitTitleScreen` case 1 loads, as index images
    (one byte a pixel, 0 = transparent — a BG layer's colour 0 is its
    transparent one) plus each layer's palette:

      title_box_art.bin   BG1, the box art (4bpp, palette slot 13)
      title_box_pal.bin   its 16 colours (box_art_mon.pal)
      title_copy_art.bin  BG2, the copyright line and PRESS START (slot 15)
      title_field_art.bin BG3, the border — the teal field and its bars (slot 14)
      title_bg_pal.bin    background.pal, which both of those slots hold
      title_logo_art.bin  BG0, the wordmark (8bpp, slots 0-12)
      title_logo_pal.bin  its 13 slots of colours
      title_slash_mask.bin  the 64x64 OBJ window `SpriteCallback_Slash` sweeps

    The port replays the startup's own palette work on these (the grey tint,
    the fades, the sweeps and the per-slot blends), so the indices — not
    pre-blended pixels — are what has to be right. They are: the box art's and
    the logo's match the cartridge's compressed blobs byte for byte, the
    copyright layer's index histogram does, and the border's stale PNG is
    replaced by the ROM's own tile indices (see BORDER_TILE_INDICES).
    """
    src = ref / "graphics" / "title_screen"
    fr = src / "firered"
    box = bytearray(TITLE_LAYER_W * TITLE_LAYER_H)
    logo = bytearray(TITLE_LAYER_W * TITLE_LAYER_H)
    copy = bytearray(TITLE_LAYER_W * TITLE_LAYER_H)
    field = bytearray(TITLE_LAYER_W * TITLE_LAYER_H)
    _tile_map(fr / "box_art_mon.bin", _layer_tiles(fr / "box_art_mon.png", 4), box, 4)
    _tile_map(fr / "game_title_logo.bin", _layer_tiles(fr / "game_title_logo.png", 8), logo, 8)
    _tile_map(src / "copyright_press_start.bin",
              _layer_tiles(src / "copyright_press_start.png", 4), copy, 4)
    border_tiles = bytes(
        index for rows in BORDER_TILE_INDICES for row in rows for index in [row] * TILE
    )
    _tile_map(fr / "border_bg.bin", border_tiles, field, 4)
    (out_root / "title_box_art.bin").write_bytes(bytes(box))
    (out_root / "title_copy_art.bin").write_bytes(bytes(copy))
    (out_root / "title_field_art.bin").write_bytes(bytes(field))
    (out_root / "title_logo_art.bin").write_bytes(bytes(logo))
    (out_root / "title_box_pal.bin").write_bytes(_u16_pal(parse_jasc_pal(fr / "box_art_mon.pal")))
    (out_root / "title_bg_pal.bin").write_bytes(_u16_pal(parse_jasc_pal(fr / "background.pal")))
    (out_root / "title_logo_pal.bin").write_bytes(
        _u16_pal(read_jasc_pal_all(fr / "game_title_logo.pal"))
    )
    # The slash (sSlashSpriteTemplate, objMode ST_OAM_OBJ_WINDOW): it is never
    # drawn — no colour reaches the screen through it — it is the OAM window
    # the run scene turns on (`DISPCNT_OBJWIN_ON`) and `WINOUT` gives its
    # inside the colour effect, so `BLDCNT`'s lighten of BG0 only lights the
    # wordmark where this mask is. One byte a pixel, 1 = the sprite's own
    # non-transparent pixels.
    slash = Image.open(src / "slash.png").convert("P")
    (out_root / "title_slash_mask.bin").write_bytes(
        bytes(1 if slash.getpixel((x, y)) else 0 for y in range(64) for x in range(64))
    )


def extract_pokedex_entries(ref: Path, out_root: Path) -> None:
    """pokedex_entries.h (species -> category/description pointer) + the
    FR text blocks -> assets/pokedex_entries.json {SPECIES: {cat, desc}}."""
    import re as _re

    entries_src = (ref / "src" / "data" / "pokemon" / "pokedex_entries.h").read_text()
    text_src = (ref / "src" / "data" / "pokemon" / "pokedex_text_fr.h").read_text()
    texts = {}
    Q = chr(34)
    # A description is a run of adjacent string literals (`_(` "line\n"
    # "line\n" "line.")`) — the whole run has to be captured and joined, or
    # every entry is left with just its first line.
    lit = Q + "((?:[^" + Q + "\\\\]|\\\\.)*)" + Q
    text_pat = (
        "const u8 (g\\w+PokedexText)\\[\\]\\s*=\\s*_\\(\\s*"
        + "((?:" + lit + "\\s*)+)\\)"
    )
    for m in _re.finditer(text_pat, text_src):
        parts = _re.findall(lit, m.group(2))
        # The blocks' only escape is `\n` (the printer's CHAR_NEWLINE); it
        # lands in the JSON as a real newline.
        texts[m.group(1)] = "".join(parts).replace("\\n", "\n")
    out = {}
    for m in _re.finditer(
        r"\[NATIONAL_DEX_(\w+)\]\s*=\s*\{(.*?)\},",
        entries_src,
        _re.S,
    ):
        body = m.group(2)
        cat_pat = r"\.categoryName\s*=\s*_\(\s*" + Q + "([^" + Q + "]+)"
        cat = _re.search(cat_pat, body)
        desc = _re.search(r"\.description\s*=\s*(g\w+PokedexText)", body)
        if desc and desc.group(1) in texts:
            # Height/weight (pokedex_entries.h: decimeters / tenths of kg).
            h = _re.search(r"\.height\s*=\s*(\d+)", body)
            w = _re.search(r"\.weight\s*=\s*(\d+)", body)
            # The habitat page's size comparison scales the two silhouettes by
            # these (`DexScreen_DrawMonAreaPage`'s `SetOamMatrix` calls):
            # 1/256 units, the offsets signed.
            def num(field: str) -> int:
                m = _re.search(r"\." + field + r"\s*=\s*(-?\d+)", body)
                return int(m.group(1)) if m else 0

            out[m.group(1)] = {
                "category": cat.group(1) if cat else "",
                "desc": texts[desc.group(1)],
                "height": int(h.group(1)) if h else 0,
                "weight": int(w.group(1)) if w else 0,
                "pokemon_scale": num("pokemonScale"),
                "pokemon_offset": num("pokemonOffset"),
                "trainer_scale": num("trainerScale"),
                "trainer_offset": num("trainerOffset"),
            }
    (out_root / "pokedex_entries.json").write_text(json.dumps(out, indent=1) + "\n")


def extract_dex_areas(ref: Path, out_root: Path) -> None:
    """The habitat page's two tables -> assets/pokedex/dex_areas.json.

    - `sAreaMarkers` (src/pokedex_area_markers.c:101): each DEX_AREA's marker
      shape and its position inside the map window;
    - `sDexAreas_Kanto` (src/wild_pokemon_area.c:26): MAPSEC -> DEX_AREA, the
      table that turns a wild-encounter map into the marker to light up.
    """
    import re as _re

    markers_src = (ref / "src" / "pokedex_area_markers.c").read_text()
    seg = markers_src.split("static const s8 sAreaMarkers[][4] = {")[1].split("};")[0]
    areas = []
    for m in _re.finditer(r"\[(DEX_AREA_\w+)\]\s*=\s*\{([^}]*)\}", seg):
        body = m.group(2).strip()
        if not body:
            areas.append({"name": m.group(1), "shape": "", "x": 0, "y": 0})
            continue
        shape, x, y = (v.strip() for v in body.split(","))
        areas.append({"name": m.group(1), "shape": shape, "x": int(x), "y": int(y)})

    area_src = (ref / "src" / "wild_pokemon_area.c").read_text()
    seg = area_src.split("sDexAreas_Kanto[][2] = {")[1].split("};")[0]
    kanto = [
        {"mapsec": m.group(1), "area": m.group(2)}
        for m in _re.finditer(
            r"\{\s*(MAPSEC_\w+),\s*(DEX_AREA_\w+)\s*\}", seg)
    ]
    (out_root / "pokedex" / "dex_areas.json").write_text(
        json.dumps({"areas": areas, "kanto": kanto}, indent=1) + "\n")


def _firered_lines(blob: str) -> list[str]:
    """The script's lines with the conditional assembly already resolved for
    the FireRed branch (`.ifdef FIRERED` taken, `.ifdef LEAFGREEN` dropped) —
    the prize room lists both revisions side by side."""
    out = []
    stack = []  # each entry: True while the enclosing branch is live

    def live() -> bool:
        return all(stack)

    for line in blob.splitlines():
        stripped = line.strip()
        if stripped.startswith(".ifdef "):
            cond = stripped.split(None, 1)[1].strip()
            stack.append(live() and cond == "FIRERED")
            continue
        if stripped.startswith(".ifndef "):
            cond = stripped.split(None, 1)[1].strip()
            stack.append(live() and cond != "FIRERED")
            continue
        if stripped == ".else":
            if stack:
                stack[-1] = not stack[-1]
            continue
        if stripped == ".endif":
            if stack:
                stack.pop()
            continue
        if live():
            out.append(line)
    return out


def extract_prizes(ref: Path, out_root: Path, metas: list[dict]) -> None:
    """Game Corner prize counters: each clerk's `setvar VAR_TEMP_1, ITEM_X /
    SPECIES_X` + `setvar VAR_TEMP_2, <coins>` pair on the FireRed branch, split
    by what the id names — SPECIES_* are the monster prizes (their level comes
    from the `givemon VAR_TEMP_1, <level>` in the counter's own Give block),
    ITEM_TM* the five TMs and every other ITEM_* the battle-item counter.
    -> assets/prizes.json."""
    import re as _re

    out = {}
    for meta in metas:
        map_name = meta["map_name"]
        scripts_inc = ref / "data" / "maps" / map_name / "scripts.inc"
        if not scripts_inc.is_file():
            continue
        lines = _firered_lines(scripts_inc.read_text())
        blob = "\n".join(lines)

        # `label::` -> body, so a prize can find its own Give block.
        blocks: dict[str, str] = {}
        label = None
        body: list[str] = []
        for line in lines:
            m = _re.match(r"\s*([A-Za-z0-9_]+)::\s*$", line)
            if m:
                if label:
                    blocks[label] = "\n".join(body)
                label, body = m.group(1), []
            elif label:
                body.append(line)
        if label:
            blocks[label] = "\n".join(body)

        level_of: dict[str, int] = {}
        for name, text in blocks.items():
            gv = _re.search(r"givemon VAR_TEMP_1,\s*(\d+)", text)
            if gv:
                # `…_EventScript_GiveAbra` -> "GiveAbra".
                level_of[name.rsplit("_", 1)[-1]] = int(gv.group(1))

        tms: dict[str, int] = {}
        items: dict[str, int] = {}
        mons: dict[str, dict] = {}
        for m in _re.finditer(
            r"([A-Za-z0-9_]+)::{1}\s*\n((?:\s*setvar VAR_TEMP_1,\s*(\w+)\s*\n\s*setvar VAR_TEMP_2,\s*(\d+)\s*\n)+)",
            blob,
        ):
            name, value, coins = m.group(1), m.group(3), int(m.group(4))
            if value.startswith("SPECIES_"):
                species = value.removeprefix("SPECIES_")
                # `…_EventScript_DratiniPinsir` still finds its
                # `…_EventScript_GiveDratini`.
                named = species[0] + species[1:].lower()
                level = next(
                    (
                        lv
                        for key, lv in level_of.items()
                        if key.startswith("Give") and named in key
                    ),
                    5,
                )
                mons.setdefault(species, {"coins": coins, "level": level})
            elif value.startswith("ITEM_TM"):
                tms.setdefault(value.removeprefix("ITEM_"), coins)
            else:
                items.setdefault(value.removeprefix("ITEM_"), coins)
        if items or tms or mons:
            out[map_name] = {"mons": mons, "tms": tms, "items": items}
    if out:
        (out_root / "prizes.json").write_text(json.dumps(out, indent=1) + "\n")


def extract_marts(ref: Path, out_root: Path, metas: list[dict]) -> None:
    """Shop stock per map: `pokemart <label>` in the map's script, then the
    `.2byte ITEM_X` list under `<label>::` — written into events.json as
    `mart: [...]` (ITEM_NONE ends the list)."""
    import re as _re

    for meta in metas:
        map_name = meta["map_name"]
        ev_path = out_root / "maps" / map_name / "events.json"
        ev = json.loads(ev_path.read_text())
        scripts_inc = ref / "data" / "maps" / map_name / "scripts.inc"
        if not scripts_inc.is_file():
            continue
        blob = scripts_inc.read_text()
        marts = {}
        for m in _re.finditer(r"pokemart (\w+)", blob):
            seg = blob.split(f"{m.group(1)}::")
            if len(seg) < 2:
                continue
            items = []
            for line in seg[1].splitlines():
                im = _re.search(r"\.2byte\s+ITEM_(\w+)", line.strip())
                if not im:
                    if items:
                        break
                    continue
                if im.group(1) == "NONE":
                    break
                items.append(im.group(1))
            if items:
                marts[m.group(1)] = items
        if marts:
            # The first list is the map's default shop (clerk A-press fallback).
            ev.setdefault("mart", list(marts.values())[0])
            ev["marts"] = marts
            ev_path.write_text(json.dumps(ev, indent=1) + "\n")


def extract_npc_text_colors(ref: Path, out_root: Path) -> None:
    """NPC text colours -> `npc_text_colors.json`: `{OBJ_EVENT_GFX_X: COLOR}`.

    The English release changes an NPC line's *colour* where the Japanese
    builds switched fonts (`AddTextPrinterDiffStyle`, new_menu_helpers.c:422-437:
    FONT_MALE + TEXT_COLOR_BLUE for male speakers, FONT_FEMALE + TEXT_COLOR_RED
    for female, FONT_NORMAL + TEXT_COLOR_DARK_GRAY for mons and neutral).
    Which side of that a speaker takes comes from its sprite:
    `sTextColorTable` (dynamic_placeholder_text_util.c:11-126) stores two
    nibbles per *pair* of graphics ids — low nibble for the even id — and
    `GetColorFromTextColorTable` (:128-137) reads them back.

    Keyed by the *asset sprite name* this port uses for an object event
    (`OBJ_EVENT_GFX_WOMAN_1` -> `woman_1`, `ObjectEvent::sprite_name`), so the
    NPC record's own `sprite_name` looks the colour up directly.
    """
    constants = (ref / "include" / "constants" / "event_objects.h").read_text()
    ids = {
        m.group(1): int(m.group(2))
        for m in re.finditer(r"#define\s+(OBJ_EVENT_GFX_[A-Z0-9_]+)\s+(\d+)\b", constants)
    }
    src = (ref / "src" / "dynamic_placeholder_text_util.c").read_text()
    body = src.split("sTextColorTable[] =")[1].split("};")[0]
    names = {"NPC_TEXT_COLOR_MALE": "MALE", "NPC_TEXT_COLOR_FEMALE": "FEMALE",
             "NPC_TEXT_COLOR_MON": "NEUTRAL", "NPC_TEXT_COLOR_NEUTRAL": "NEUTRAL"}
    colors = {}
    for line in body.splitlines():
        m = re.match(
            r"\[\s*(OBJ_EVENT_GFX_[A-Z0-9_]+)\s*/\s*2\s*\]\s*=\s*COLORS\(\s*"
            r"(NPC_TEXT_COLOR_[A-Z_]+)\s*,\s*(NPC_TEXT_COLOR_[A-Z_]+)\s*\)",
            line.strip(),
        )
        if not m:
            continue
        base = ids.get(m.group(1))
        if base is None:
            continue
        # The table's index is `graphicsId / 2` and the two nibbles are the
        # even and the odd id of that pair.
        colors[m.group(1).removeprefix("OBJ_EVENT_GFX_").lower()] = names[m.group(2)]
        # The odd twin is the *next* `#define`, whatever it is called.
        for name, value in ids.items():
            key = name.removeprefix("OBJ_EVENT_GFX_").lower()
            if value == base + 1 and key not in colors:
                colors[key] = names[m.group(3)]
    (out_root / "npc_text_colors.json").write_text(
        json.dumps(dict(sorted(colors.items())), indent=1) + "\n"
    )


def write_font_gen(gen_dir: Path, out_root: Path) -> None:
    """font_gen.rs — embedded 2bpp glyphs, widths, and the ASCII->code table."""
    fdir = out_root / "font"
    rel = os.path.relpath(fdir, gen_dir).replace(os.sep, "/")
    cm = json.loads((fdir / "charmap.json").read_text())
    rows = []
    for code in range(0x20, 0x7F):
        ch = chr(code)
        esc = {"\\": "\\\\", "'": "\\'"}.get(ch, ch)
        val = f"Some({cm[ch]})" if ch in cm else "None"
        rows.append(f"    b'{esc}' => {val},")
    pairs = []
    for ch, code in sorted(cm.items(), key=lambda kv: kv[1]):
        esc = ch.replace("\\", "\\\\").replace("'", "\\'")
        pairs.append(f"    ('{esc}', {code}),")
    named = json.loads((fdir / "charmap_names.json").read_text())
    name_rows = []
    for name, value in sorted(named.items()):
        bytes_ = ", ".join(f"0x{b:02X}" for b in value)
        name_rows.append(f"    (\"{name}\", &[{bytes_}]),")
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        f"pub const GLYPHS: &[u8] = include_bytes!(\"{rel}/latin_normal.bin\");",
        f"pub const WIDTHS: &[u8] = include_bytes!(\"{rel}/latin_widths.bin\");",
        "",
        "/// Every charmap.txt entry (single-character keys), so non-ASCII glyphs",
        "/// (é, ♂, ...) can be looked up by char as well as by ASCII byte.",
        "pub static CHAR_TO_CODE: &[(char, u16)] = &[",
        *pairs,
        "];",
        "",
        "/// The charmap's *named* entries — the decomp writes them as `{NAME}`",
        "/// tokens, control codes and their arguments both: `FILL_WINDOW` is",
        "/// 0xFC 0x0F, `MUS_OBTAIN_BADGE` 0x04 0x01, `FONT_MALE` 0xFC 0x06 0x04,",
        "/// `RED` 0x04, `PKMN` the 0x53 0x54 ligature pair.",
        "pub static CHARMAP_NAMES: &[(&str, &[u8])] = &[",
        *name_rows,
        "];",
        f"pub const WIDTHS_COPY1: &[u8] = include_bytes!(\"{rel}/latin_widths_copy1.bin\");",
        f"pub const SMALL_GLYPHS: &[u8] = include_bytes!(\"{rel}/latin_small.bin\");",
        f"pub const SMALL_WIDTHS: &[u8] = include_bytes!(\"{rel}/small_widths.bin\");",
        "",
        "/// ASCII byte -> font char code (charmap.txt). None = unmapped.",
        "pub fn ascii_to_code(b: u8) -> Option<u16> {",
        "    match b {",
        *rows,
        "        _ => None,",
        "    }",
        "}",
        "",
    ])
    src += "\n".join([
        "",
        "/// `gKeypadIconTiles`: `graphics/fonts/keypad_icons.png` as raw 4bpp",
        "/// (128x32, a bitmap — `DrawKeypadIcon`, src/text.c:1334, blits an",
        "/// `8x12`-ish rect out of it at `tileOffset * 0x20` bytes).",
        f"pub const KEYPAD_ICONS: &[u8] = include_bytes!(\"{rel}/keypad_icons.bin\");",
        "",
    ])
    (gen_dir / "font_gen.rs").write_text(src)


def write_sprites_gen(gen_dir: Path, out_root: Path) -> None:
    """sprites_gen.rs — NPC sprite sheets embedded (RGBA, frame-major 16x32)."""
    sdir = out_root / "sprites"
    rel = os.path.relpath(sdir, gen_dir).replace(os.sep, "/")
    index = json.loads((sdir / "npc_index.json").read_text())
    entries = []
    for name, meta in sorted(index.items()):
        if meta.get("skipped"):
            continue
        entries += [
            "    NpcSprite {",
            f"        name: \"{name}\",",
            f"        width: {meta['width']},",
            f"        height: {meta['height']},",
            f"        pixels: include_bytes!(\"{rel}/{name}.bin\"),",
            "    },",
        ]
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "pub struct NpcSprite {",
        "    pub name: &'static str,",
        "    pub width: usize,",
        "    pub height: usize,",
        "    pub pixels: &'static [u8],",
        "}",
        "",
        "pub static NPC_SPRITES: &[NpcSprite] = &[",
        *entries,
        "];",
        "",
    ])
    (gen_dir / "sprites_gen.rs").write_text(src)


SPECIES_INFO_RE = None  # set below
MOVE_RE = None


def extract_wild_encounters(ref: Path, out_root: Path, metas: list[dict], map_ids: dict) -> None:
    """src/data/wild_encounters.json -> assets/encounters.json keyed by asset
    map name. Land slots keep the game's weights (fields metadata: 20,20,10,
    10,10,10,5,5,4,4,1,1 of 100). Water and Rock Smash also keep their
    weights (60,30,5,4,1). FireRed variant preferred over LeafGreen.
    Fishing: each map's table is 10 slots; the fields metadata also carries
    the per-rod slot groups + slot weights (decomp ChooseWildMonIndex_Fishing:
    old 0-1, good 2-4, super 5-9 with their weights)."""
    src = json.loads((ref / "src" / "data" / "wild_encounters.json").read_text())
    weights = None
    water_weights = None
    rock_weights = None
    fishing_rates = None
    fishing_groups = None
    for g in src["wild_encounter_groups"]:
        for f in g.get("fields", []):
            if f["type"] == "land_mons":
                weights = f["encounter_rates"]
            if f["type"] == "water_mons":
                water_weights = f["encounter_rates"]
            if f["type"] == "rock_smash_mons":
                rock_weights = f["encounter_rates"]
            if f["type"] == "fishing_mons":
                fishing_rates = f["encounter_rates"]
                fishing_groups = f.get("groups")
    out = {
        "land_slot_weights": weights,
        "water_slot_weights": water_weights,
        "rock_smash_slot_weights": rock_weights,
        "fishing_slot_rates": fishing_rates,
        "fishing_groups": fishing_groups,
        "maps": {},
    }
    want = {m["map_id"] for m in metas}
    for g in src["wild_encounter_groups"]:
        for e in g["encounters"]:
            if e["map"] not in want:
                continue
            name = map_ids[e["map"]]
            lm = e.get("land_mons")
            wm = e.get("water_mons")
            if not lm and not wm:
                continue
            if "LeafGreen" in e["base_label"]:
                continue
            entry = {
                "rate": lm["encounter_rate"] if lm else 0,
                "mons": [
                    {
                        "species": m["species"].removeprefix("SPECIES_"),
                        "min_level": m["min_level"],
                        "max_level": m["max_level"],
                    }
                    for m in (lm["mons"] if lm else [])
                ],
            }
            wm = e.get("water_mons")
            if wm:
                entry["water"] = {
                    "rate": wm["encounter_rate"],
                    "mons": [
                        {
                            "species": m["species"].removeprefix("SPECIES_"),
                            "min_level": m["min_level"],
                            "max_level": m["max_level"],
                        }
                        for m in wm["mons"]
                    ],
                }
            rs = e.get("rock_smash_mons")
            if rs:
                entry["rock_smash"] = {
                    "rate": rs["encounter_rate"],
                    "mons": [
                        {
                            "species": m["species"].removeprefix("SPECIES_"),
                            "min_level": m["min_level"],
                            "max_level": m["max_level"],
                        }
                        for m in rs["mons"]
                    ],
                }
            fm = e.get("fishing_mons")
            if fm:
                entry["fishing"] = {
                    "rate": fm["encounter_rate"],
                    "mons": [
                        {
                            "species": m["species"].removeprefix("SPECIES_"),
                            "min_level": m["min_level"],
                            "max_level": m["max_level"],
                        }
                        for m in fm["mons"]
                    ],
                }
            # GetCurrentMapWildMonHeaderId offsets the first cave header by a
            # saved variable. Keep the following eight headers in source order.
            if e["map"] == "MAP_SIX_ISLAND_ALTERING_CAVE" and name in out["maps"]:
                out.setdefault("altering_cave_sets", []).append(entry)
            else:
                out["maps"][name] = entry
    (out_root / "encounters.json").write_text(json.dumps(out, indent=1) + "\n")


def extract_silph_doors(ref: Path, out_root: Path) -> None:
    """data/scripts/silphco_doors.inc -> assets/silph_doors.json.

    Each locked door is a `SilphCo_<F>_EventScript_Door[N]` bg event; the
    paired Close/Open scripts list `setmetatile x, y, METATILE_*, imp` calls.
    The decomp writes `metatile_id | MAPGRID_COLLISION_MASK` when `imp` is 1
    (locked) and the bare id when 0 (unlocked), and `FLAG_HIDE_SILPH_CO_5F_
    CARD_KEY` gates every door open. Emit per door: (map, x, y) tile edits for
    both states plus the flag id."""
    import re as _re

    blob = (ref / "data" / "scripts" / "silphco_doors.inc").read_text()
    # METATILE_* name -> id from include/constants/metatile_labels.h.
    labels = {}
    for line in (ref / "include" / "constants" / "metatile_labels.h").read_text().splitlines():
        m = _re.search(r"define\s+(METATILE_\w+)\s+0x([0-9A-Fa-f]+)", line)
        if m:
            labels[m.group(1)] = int(m.group(2), 16)

    def parse_tiles(label: str):
        # label:: ... setmetatile x, y, METATILE_X, imp ...
        seg = blob.split(f"{label}::")
        if len(seg) < 2:
            return None
        tiles = []
        for line in seg[1].splitlines():
            m = _re.search(r"setmetatile\s+(\d+),\s*(\d+),\s*(\w+),\s*(\d+)", line)
            if not m:
                if tiles:
                    break
                continue
            x, y, mt, imp = m.groups()
            tiles.append(
                {
                    "x": int(x),
                    "y": int(y),
                    "meta": mt,
                    "id": labels.get(mt),
                    "imp": int(imp),
                }
            )
        return tiles or None

    doors = []
    # floor -> (door index -> (close label, open label))
    for floor in range(2, 12):
        count = 3 if floor in (5, 7, 9) else 2
        if floor > 9:
            count = 4 if floor == 9 else (1 if floor in (6, 8, 10, 11) else count)
        # normalize: 2F..5F have Door1..N; 6F/8F/10F/11F single `Door`.
        if floor in (6, 8, 10, 11):
            names = [""]
        else:
            names = [str(i + 1) for i in range(count if floor != 9 else 4)]
        for n in names:
            door_script = f"SilphCo_{floor}F_EventScript_Door{n}"
            close = parse_tiles(f"EventScript_Close{floor}FDoor{n}")
            open_ = parse_tiles(f"EventScript_Open{floor}FDoor{n}")
            if not close or not open_:
                continue
            flag = f"FLAG_SILPH_{floor}F_DOOR_{n}" if n else f"FLAG_SILPH_{floor}F_DOOR"
            doors.append(
                {
                    "map": f"SilphCo_{floor}F",
                    "flag": flag,
                    "lock_script": door_script,
                    "close": close,
                    "open": open_,
                }
            )
    (out_root / "silph_doors.json").write_text(json.dumps(doors, indent=1) + "\n")


def extract_type_chart(ref: Path, out_root: Path) -> None:
    """gTypeEffectiveness triples from src/battle_main.c -> assets/typechart.json.
    Multiplier values: 0 immune, 5 not very (x0.5), 20 super (x2) — /10 applied."""
    import re as _re

    src = (ref / "src" / "battle_main.c").read_text()
    seg = src.split("gTypeEffectiveness[336] =")[1].split("};")[0]
    mul_names = {
        "TYPE_MUL_NO_EFFECT": 0,
        "TYPE_MUL_NOT_EFFECTIVE": 5,
        "TYPE_MUL_NORMAL": 10,
        "TYPE_MUL_SUPER_EFFECTIVE": 20,
    }
    triples = []
    vals = _re.findall(r"TYPE_\w+|\d+", seg)
    for i in range(0, len(vals) - 2, 3):
        a, d, m = vals[i], vals[i + 1], vals[i + 2]
        if a in ("TYPE_FORESIGHT", "TYPE_ENDTABLE"):
            continue
        if m in mul_names:
            mul = mul_names[m]
        else:
            try:
                mul = int(m)
            except ValueError:
                continue
        triples.append([a, d, mul])
    (out_root / "typechart.json").write_text(json.dumps(triples, indent=1) + "\n")


def _wild_held_items(body: str) -> list:
    if not body:  # The NONE species is the original zero-filled entry.
        return [None, None]
    items = []
    for field in ("itemCommon", "itemRare"):
        match = re.search(rf"\.{field}\s*=\s*ITEM_(\w+)", body)
        if not match:
            raise ValueError(f"Missing original species field {field}")
        items.append(None if match[1] == "NONE" else match[1])
    return items


def _update_species_fields(ref: Path, out_root: Path, fields: tuple[str, ...]) -> None:
    """Refresh selected original fields without replacing other imported data."""
    with tempfile.TemporaryDirectory(prefix="firered-species-fields-") as temporary:
        extracted = extract_pokedex_moves(ref, Path(temporary))
    originals = {row["name"]: row for row in extracted["species"]}
    path = out_root / "pokedex.json"
    raw = path.read_text()
    dex = json.loads(raw)
    for species in dex["species"]:
        for field in fields:
            species[field] = originals[species["name"]][field]
    compact = "\n" not in raw.rstrip("\n")
    path.write_text(json.dumps(dex, indent=None if compact else 1,
                               separators=(",", ":") if compact else None)
                    + ("\n" if raw.endswith("\n") else ""))


def update_wild_held_items(ref: Path, out_root: Path) -> None:
    """Refresh only the held-item fields, preserving all other imported data."""
    _update_species_fields(ref, out_root, ("wild_held_items",))


def update_gender_ratios(ref: Path, out_root: Path) -> None:
    """Refresh species gender bytes from the original table."""
    _update_species_fields(ref, out_root, ("gender_ratio",))


def extract_pokedex_moves(ref: Path, out_root: Path) -> dict:
    """Parse species base stats/types (species_info.h) and battle moves
    (battle_moves.h) into assets/pokedex.json. Only fields the battle sim
    needs: stats, types; move power/type/accuracy/pp."""
    import re as _re

    species_src = (ref / "src" / "data" / "pokemon" / "species_info.h").read_text()
    species = []

    # Each species block: `[SPECIES_\w+] = {` ... an indented `},` closer.
    # The NONE dummy is an inline `{0},`, whose embedded digits MUST NOT be
    # parsed as stats (a blanket regex also swallows the next block — that
    # used to drop BULBASAUR entirely).
    for m in _re.finditer(r"\[(SPECIES_\w+)\]\s*=\s*\{", species_src):
        name = m.group(1)
        if species_src[m.end() : m.end() + 2] == "0}":
            body = ""
        else:
            endb = species_src.find("\n    },", m.end())
            body = species_src[m.end() : endb] if endb != -1 else ""

        def num(field: str) -> int:
            mm = _re.search(rf"\.{field}\s*=\s*(\d+)", body)
            return int(mm.group(1)) if mm else 0

        types_m = _re.search(r"\.types\s*=\s*\{([^}]*)\}", body)
        types = _re.findall(r"TYPE_\w+", types_m.group(1)) if types_m else []
        abilities_m = _re.search(r"\.abilities\s*=\s*\{([^}]*)\}", body)
        gender_m = _re.search(r"\.genderRatio\s*=\s*(\w+)(?:\(([\d.]+)\))?", body)
        if gender_m and gender_m.group(1) == "PERCENT_FEMALE" and gender_m.group(2) is not None:
            gender_ratio = min(254, int(int(float(gender_m.group(2)) * 255 / 100)))
        elif gender_m and gender_m.group(1) in ("MON_MALE", "MON_FEMALE", "MON_GENDERLESS"):
            # include/constants/pokemon.h: fixed-sex species do not use a
            # percentage. Names such as JYNX or TAUROS carry no suffix hint.
            gender_ratio = {"MON_MALE": 0, "MON_FEMALE": 254,
                            "MON_GENDERLESS": 255}[gender_m.group(1)]
        else:
            gender_ratio = 255
        abilities = (
            _re.findall(r"ABILITY_\w+", abilities_m.group(1)) if abilities_m else []
        )
        species_name = name.removeprefix("SPECIES_")
        species.append(
            {
                "name": species_name,
                "base_hp": num("baseHP"),
                "base_atk": num("baseAttack"),
                "base_def": num("baseDefense"),
                "base_speed": num("baseSpeed"),
                "base_spatk": num("baseSpAttack"),
                "base_spdef": num("baseSpDefense"),
                "types": types,
                "catch_rate": num("catchRate"),
                "exp_yield": num("expYield"),
                "wild_held_items": _wild_held_items(body),
                "flee_rate": num("safariZoneFleeRate"),
                "abilities": [a.removeprefix("ABILITY_") for a in abilities],
                "gender_ratio": gender_ratio,
            }
        )

    moves_src = (ref / "src" / "data" / "battle_moves.h").read_text()
    type_names = {}
    poke_h = (ref / "include" / "constants" / "pokemon.h").read_text()
    for tm in _re.finditer(r"#define (TYPE_\w+)\s+(\d+)", poke_h):
        type_names[tm.group(1)] = int(tm.group(2))

    moves = []
    for m in _re.finditer(r"\[(MOVE_\w+)\]\s*=\s*\{(.*?)\n    \},", moves_src, _re.S):
        name, body = m.group(1), m.group(2)
        power = _re.search(r"\.power\s*=\s*(\d+)", body)
        acc = _re.search(r"\.accuracy\s*=\s*(\d+)", body)
        pp = _re.search(r"\.pp\s*=\s*(\d+)", body)
        mtype = _re.search(r"\.type\s*=\s*(TYPE_\w+)", body)
        prio = _re.search(r"\.priority\s*=\s*(-?\d+)", body)
        flags_m = _re.search(r"\.flags\s*=\s*([A-Z0-9_ ||]+)", body)
        flags = flags_m.group(1) if flags_m else ""
        target_m = _re.search(r"\.target\s*=\s*(MOVE_TARGET_\w+)", body)
        target = target_m.group(1) if target_m else "MOVE_TARGET_SELECTED"
        effect = _re.search(r"\.effect\s*=\s*(\w+)", body)
        chance = _re.search(r"\.secondaryEffectChance\s*=\s*(\d+)", body)
        moves.append(
            {
                "name": name.removeprefix("MOVE_"),
                "power": int(power.group(1)) if power else 0,
                "move_type": mtype.group(1) if mtype else "TYPE_MYSTERY",
                "type_id": type_names.get(mtype.group(1), 0) if mtype else 0,
                "accuracy": int(acc.group(1)) if acc else 0,
                "pp": int(pp.group(1)) if pp else 0,
                "effect": effect.group(1) if effect else "EFFECT_HIT",
                "secondary_effect_chance": int(chance.group(1)) if chance else 0,
                "priority": int(prio.group(1)) if prio else 0,
                "protect_affected": "FLAG_PROTECT_AFFECTED" in flags,
                "makes_contact": "FLAG_MAKES_CONTACT" in flags,
                "target_user": target == "MOVE_TARGET_USER",
            }
        )

    out = {"types": type_names, "species": species, "moves": moves}
    (out_root / "pokedex.json").write_text(json.dumps(out, indent=1) + "\n")
    return out


# Move names by their underscore-stripped form ("ROCKSMASH" -> "ROCK_SMASH").
MOVES_BY_STRIPPED: dict[str, str] = {}


def extract_items(ref: Path, out_root: Path) -> None:
    """src/data/items.json -> assets/items.json (subset the game needs):
    name/price/battleUsage for POTION..ball types. Healing amounts come from
    the decomp's ItemBattleEffects (POTION = 20 HP); ball multipliers from
    sBallCatchBonuses (x10: POKE 10, GREAT 15, ULTRA 20)."""
    if not MOVES_BY_STRIPPED:
        battle_src = (ref / "src" / "data" / "battle_moves.h").read_text()
        for mv in re.findall(r"MOVE_(\w+)", battle_src):
            MOVES_BY_STRIPPED.setdefault(mv.replace("_", ""), mv)
    src = json.loads((ref / "src" / "data" / "items.json").read_text())
    heal_amount = {
        "ITEM_POTION": 20,
        "ITEM_SUPER_POTION": 50,
        "ITEM_HYPER_POTION": 200,
        "ITEM_FULL_RESTORE": 999,
    }
    ball_bonus = {
        "ITEM_POKE_BALL": 10,
        "ITEM_GREAT_BALL": 15,
        "ITEM_ULTRA_BALL": 20,
        "ITEM_SAFARI_BALL": 15,
    }
    status_cure = {
        "ITEM_ANTIDOTE": "POISON",
        "ITEM_PARALYZE_HEAL": "PARALYSIS",
        "ITEM_AWAKENING": "SLEEP",
        "ITEM_BURN_HEAL": "BURN",
        "ITEM_ICE_HEAL": "FREEZE",
    }
    out = []
    for it in src["items"]:
        iid = it["itemId"]
        entry = {
            "name": iid.removeprefix("ITEM_"),
            "price": it.get("price", 0),
            "battle_usage": it.get("battleUsage", 0),
        }
        # Bag pocket (FRLG tabs): POCKET_ITEMS / POCKET_BALLS /
        # POCKET_BERRIES / POCKET_LETTERS / POCKET_KEY_ITEMS / POCKET_TM_HM.
        if it.get("pocket"):
            entry["pocket"] = it["pocket"].removeprefix("POCKET_")
        if iid in heal_amount:
            entry["heal"] = heal_amount[iid]
        if iid in ball_bonus:
            entry["ball_bonus"] = ball_bonus[iid]
        if iid in status_cure:
            entry["cures"] = status_cure[iid]
        if it.get("moveId"):
            # HM/TM teach a move when used from the bag ("Cut" -> "CUT").
            # The items table spells some moves without underscores
            # ("ROCKSMASH" for MOVE_ROCK_SMASH): normalize against the real
            # move names from battle_moves.h.
            raw = it["moveId"].replace(" ", "_").upper()
            move_by_stripped = MOVES_BY_STRIPPED
            entry["teach"] = (
                move_by_stripped.get(raw.replace("_", ""), raw)
            )
        out.append(entry)
    (out_root / "items.json").write_text(json.dumps(out, indent=1) + "\n")


def _firered_c_branches(blob: str) -> str:
    """Resolve the C learnset header's version branches before parsing tables.

    Keep macro calls intact. Unknown conditions must fail rather than silently
    combine both versions or let the last duplicate table win.
    """
    import re as _re

    out = []
    stack = []  # (parent active, any branch taken, else already seen)
    active = True
    for number, line in enumerate(blob.splitlines(), 1):
        directive = _re.fullmatch(r"\s*#\s*(if|ifdef|ifndef|elif|else|endif)\b(.*)", line)
        if directive is None:
            if active:
                out.append(line)
            continue
        kind, argument = directive.group(1), directive.group(2).strip()
        if kind in ("if", "elif"):
            condition = _re.fullmatch(r"defined\s*\(\s*(FIRERED|LEAFGREEN)\s*\)", argument)
            if condition is None:
                raise ValueError(f"Unsupported learnset condition at line {number}: {line}")
            take = condition.group(1) == "FIRERED"
            if kind == "if":
                stack.append((active, take, False))
                active = active and take
                continue
            if not stack or stack[-1][2]:
                raise ValueError(f"Unexpected #elif at line {number}")
            parent, taken, _ = stack[-1]
            active = parent and not taken and take
            stack[-1] = (parent, taken or take, False)
        elif kind == "else" and not argument and stack and not stack[-1][2]:
            parent, taken, _ = stack[-1]
            active = parent and not taken
            stack[-1] = (parent, True, True)
        elif kind == "endif" and not argument and stack:
            active = stack.pop()[0]
        else:
            raise ValueError(f"Unsupported learnset directive at line {number}: {line}")
    if stack:
        raise ValueError("Unclosed learnset version branch")
    return "\n".join(out)


def extract_growth(ref: Path, out_root: Path) -> None:
    """Learnsets (level_up_learnsets.h, LEVEL_UP_MOVE = (lvl<<9)|move),
    evolutions (evolution.h, EVO_LEVEL/EVO_ITEM), and growth rates
    (species_info.h GROWTH_*). -> assets/growth.json."""
    import re as _re

    species_src = (ref / "src" / "data" / "pokemon" / "species_info.h").read_text()
    growth_rate = {}
    # Multi-line blocks, then one-line placeholders: `[SPECIES_NONE] = {0},`
    # must be consumed on its own or it swallows BULBASAUR's block (the
    # non-greedy body would run to the next `},`). Rows without a growthRate
    # are not species entries and are dropped (the Rust side defaults).
    rows = list(_re.finditer(r"\[(SPECIES_\w+)\]\s*=\s*\{\n(.*?)\n    \},", species_src, _re.S))
    rows += list(_re.finditer(r"\[(SPECIES_\w+)\]\s*=\s*\{([^{}]*)\},", species_src))
    for m in rows:
        gr = _re.search(r"\.growthRate\s*=\s*(GROWTH_\w+)", m.group(2))
        if not gr:
            continue
        growth_rate[m.group(1).removeprefix("SPECIES_")] = gr.group(1)

    learn_src = _firered_c_branches(
        (ref / "src" / "data" / "pokemon" / "level_up_learnsets.h").read_text()
    )
    moves = {}
    for m in _re.finditer(r"s(\w+)LevelUpLearnset\[\]\s*=\s*\{(.*?)\};", learn_src, _re.S):
        entries = []
        for lvl, mv in _re.findall(r"LEVEL_UP_MOVE\((\d+),\s*(MOVE_\w+)\)", m.group(2)):
            entries.append([int(lvl), mv.removeprefix("MOVE_")])
        moves[m.group(1).lower()] = entries

    # species name key: sCharmander -> CHARMANDER (snake upper)
    by_species = {}
    for m in _re.finditer(r"\[(SPECIES_\w+)\]\s*=\s*s\w+LevelUpLearnset", learn_src):
        pass
    ptr_src = (ref / "src" / "data" / "pokemon" / "level_up_learnset_pointers.h").read_text()
    # pointers: [SPECIES_X] = sXLevelUpLearnset
    for sp, ptr in _re.findall(r"\[(SPECIES_\w+)\]\s*=\s*(s\w+LevelUpLearnset)", ptr_src):
        tbl = ptr[1:].replace("LevelUpLearnset", "")
        by_species[sp.removeprefix("SPECIES_")] = moves.get(tbl.lower(), [])

    evo_src = (ref / "src" / "data" / "pokemon" / "evolution.h").read_text()
    evolutions = {}
    # Species blocks vary in shape: `[...] = {{EVO_X...}},` (single) or a
    # multi-line `[...] = {{...},\n {...}},\n` list. Find each species'
    # assignment and scan its closing `}},` (the next block is `[SPECIES_`).
    for m in _re.finditer(r"\[(SPECIES_\w+)\]\s*=\s*", evo_src):
        sp = m.group(1).removeprefix("SPECIES_")
        # Take the slice up to (but excluding) the next species assignment.
        nxt = evo_src.find("[SPECIES_", m.end())
        slice_ = evo_src[m.end(): nxt if nxt != -1 else len(evo_src)]
        for im in _re.finditer(
            r"\{\s*(EVO_\w+)\s*,\s*(\w+|\d+)\s*,\s*(SPECIES_\w+)\s*\}", slice_
        ):
            evolutions.setdefault(sp, []).append(
                {
                    "kind": im.group(1),
                    "param": im.group(2),
                    "to": im.group(3).removeprefix("SPECIES_"),
                }
            )

    out = {
        "learnsets": by_species,
        "evolutions": evolutions,
        "growth_rate": growth_rate,
    }
    (out_root / "growth.json").write_text(json.dumps(out, indent=1) + "\n")


def _trainer_party_entries(body):
    """Top-level member bodies; a moves array is nested inside its member."""
    depth=0;start=None
    for i,char in enumerate(body):
        if char=='{':
            if depth==0:start=i+1
            depth+=1
        elif char=='}':
            depth-=1
            if depth<0:raise ValueError('unbalanced trainer party initializer')
            if depth==0:yield body[start:i]
    if depth:raise ValueError('unclosed trainer party initializer')


def extract_trainers(ref: Path, out_root: Path) -> None:
    """The trainer roster: parse trainers.h entries that reference sParty_*
    tables, then those party tables (lvl/species/moves).
    -> assets/trainers.json. Also folds in the prize multiplier per class
    (gTrainerMoneyTable in src/battle_main.c: prize = 4 * lastLevel * mult),
    the AI script flags (include/constants/battle_ai.h), the .items list,
    .doubleBattle, and the class's battle-text string
    (src/data/text/trainer_class_names.h, `gTrainerClassNames` — "RIVAL" for
    both rival classes, "POKéMON TRAINER" for the {PKMN} placeholder rows)."""
    import re as _re

    trainers_src = (ref / "src" / "data" / "trainers.h").read_text()
    parties_src = (ref / "src" / "data" / "trainer_parties.h").read_text()
    parties_src = _re.sub(r"/\*.*?\*/|//[^\n]*", "", parties_src, flags=_re.S)
    # The class string the battle text prints before the trainer's name
    # (battle_message.c:2048 `gTrainerClassNames[gTrainers[...].trainerClass]`).
    class_names = {
        name: display
        for name, display in _re.findall(
            r"\[(TRAINER_CLASS_\w+)\]\s*=\s*_\("
            r'"([^"]*)"\)',
            (ref / "src" / "data" / "text" / "trainer_class_names.h").read_text(),
        )
    }
    # The RS-leftover rows reuse three placeholder mons through macros
    # (trainer_parties.h:4-19); expand them so those parties are not empty.
    for macro, body in (
        ("DUMMY_TRAINER_MON_IV",
         "{ .iv = 100, .lvl = 5, .species = SPECIES_EKANS }"),
        ("DUMMY_TRAINER_MON", "{ .lvl = 5, .species = SPECIES_EKANS }"),
        ("DUMMY_TRAINER_STARMIE",
         "{ .lvl = 38, .species = SPECIES_STARMIE }"),
    ):
        parties_src = parties_src.replace(macro, body)

    # AI_SCRIPT_FOO -> bit index (the flags are stored as a bitfield).
    ai_bits = {
        name: int(bit)
        for name, bit in _re.findall(
            r"#define AI_SCRIPT_(\w+)\s+\(1 << (\d+)\)",
            (ref / "include" / "constants" / "battle_ai.h").read_text(),
        )
    }

    # Prize multipliers by class id (battle_main.c gTrainerMoneyTable).
    money = {}
    battle_main = (ref / "src" / "battle_main.c").read_text()
    seg = battle_main.split("gTrainerMoneyTable[] =")[1].split("};")[0]
    for tm in _re.finditer(r"\{(TRAINER_CLASS_\w+),\s*(\d+)\}", seg):
        money[tm.group(1)] = int(tm.group(2))

    # party tables: [name][] = { .lvl, .species, .moves, .iv }
    parties = {}
    for m in _re.finditer(r"static const struct TrainerMon\w+ (s\w+)\[\]\s*=\s*\{(.*?)\};", parties_src, _re.S):
        table = []
        for body in _trainer_party_entries(m.group(2)):
            lvl = _re.search(r"\.lvl\s*=\s*(\d+)", body)
            sp = _re.search(r"\.species\s*=\s*SPECIES_(\w+)", body)
            moves = _re.findall(r"MOVE_(\w+)", body)
            iv = _re.search(r"\.iv\s*=\s*(\d+)", body)
            held = _re.search(r"\.heldItem\s*=\s*ITEM_(\w+)", body)
            if sp:
                table.append({
                    "level": int(lvl.group(1)) if lvl else 5,
                    "species": sp.group(1),
                    "moves": [mv for mv in moves if mv != "NONE"],
                    "iv": int(iv.group(1)) if iv else 0,
                    "held_item": held.group(1) if held else "NONE",
                })
        if table:
            parties[m.group(1)] = table

    roster = []
    for m in _re.finditer(r"\[(TRAINER_\w+)\]\s*=\s*\{(.*?)\n    \},", trainers_src, _re.S):
        tid, body = m.group(1), m.group(2)
        party_ref = _re.search(r"\.party\s*=\s*\w+\((s\w+)\)", body)
        if not party_ref:
            continue
        name_m = _re.search(r"\.trainerName\s*=\s*_\(\s*\"\s*([^\"]+)\s*\"\s*\)", body)
        class_m = _re.search(r"\.trainerClass\s*=\s*(TRAINER_CLASS_\w+)", body)
        ai_m = _re.search(r"\.aiFlags\s*=\s*([^,\n]+)", body)
        ai_flags = 0
        for flag in _re.findall(r"AI_SCRIPT_(\w+)", ai_m.group(1) if ai_m else ""):
            if flag not in ai_bits:
                raise KeyError(f"{tid}: unknown AI_SCRIPT_{flag}")
            ai_flags |= 1 << ai_bits[flag]
        items_m = _re.search(r"\.items\s*=\s*\{([^}]*)\}", body)
        pic_m = _re.search(r"\.trainerPic\s*=\s*(TRAINER_PIC_\w+)", body)
        double_battle = ".doubleBattle = TRUE" in body
        roster.append({
            "id": tid.removeprefix("TRAINER_"),
            "name": name_m.group(1) if name_m else tid,
            "class": class_m.group(1) if class_m else "",
            "class_display": class_names.get(class_m.group(1), "") if class_m else "",
            "pic": pic_m.group(1) if pic_m else None,
            "money_mult": money.get(class_m.group(1), 0) if class_m else 0,
            "party": parties.get(party_ref.group(1), []),
            "items": _re.findall(r"ITEM_(\w+)", items_m.group(1)) if items_m else [],
            "ai_flags": ai_flags,
            "double_battle": double_battle,
            # F_TRAINER_FEMALE (include/constants/trainers.h:442) — read by
            # CreateNPCTrainerParty to pick the personality's gender lean.
            "female": "F_TRAINER_FEMALE" in body,
        })
    (out_root / "trainers.json").write_text(json.dumps(roster, indent=1) + "\n")


def extract_move_anim_bgs(ref: Path, out_root: Path) -> None:
    """The battle-animation effect backgrounds (gBattleAnimBackgroundTable,
    src/data/battle_anim.h) -> assets/move_anim_bgs.{bin,json}.

    Each row is {image, palette, tilemap}; LoadMoveBg (src/battle_anim.c:1102)
    decompresses the tilemap into BG3's screen block, the image into its char
    block and the palette into its bank. The sources are the same
    `graphics/battle_anims/backgrounds/*` the build compiles (the INCBIN lines
    in src/graphics.c name them), so this composes them directly: the tiles
    PNG (`*.png`), the 32x32 screen entries (`*.bin`) and the palette
    (`*.pal` when the checkout has one, otherwise the PNG's own).

    The battle shows BG3 through the same scroll as the field, which is the
    screen's own top-left 240x112 — the rows the message box does not cover.
    """
    import re as _re

    gfx_src = (ref / "src" / "graphics.c").read_text()
    files = {}
    for symbol, path in _re.findall(
        r'const u32 (\w+)\[\] = INCBIN_U32\("graphics/([^"]+)"\);', gfx_src
    ):
        files[symbol] = path

    table_src = (ref / "src" / "data" / "battle_anim.h").read_text()
    seg = table_src.split("gBattleAnimBackgroundTable[] =")[1].split("};")[0]
    rows = {}
    for m in _re.finditer(
        r"\[(BG_\w+)\]\s*=\s*\{\s*(\w+)\s*,\s*(\w+)\s*,\s*(\w+)\s*\}", seg
    ):
        rows[m.group(1)] = (m.group(2), m.group(3), m.group(4))
    # The script's argument is the enum value (include/constants/battle_anim.h
    # spells them as plain #defines).
    const_src = (ref / "include" / "constants" / "battle_anim.h").read_text()
    values = {
        name: int(value)
        for name, value in _re.findall(r"#define (BG_\w+)\s+(\d+)", const_src)
    }
    by_value = {values[name]: name for name in rows if name in values}
    order = [by_value[i] for i in sorted(by_value)]

    def compose(name: str, entry: tuple) -> bytes:
        image, palette, tilemap = entry
        img_path = files.get(image, "")
        bin_path = files.get(tilemap, "")
        pal_path = files.get(palette, "")
        png = ref / "graphics" / img_path.replace(".4bpp.lz", ".png")
        binf = ref / "graphics" / bin_path.replace(".bin.lz", ".bin")
        pal_src = ref / "graphics" / pal_path.replace(".gbapal.lz", ".pal")
        tiles_img = Image.open(png)
        if tiles_img.mode != "P":
            raise ValueError(f"{png}: expected indexed PNG")
        tiles = png_tiles(png, (tiles_img.width // TILE) * (tiles_img.height // TILE))
        if pal_src.exists():
            values = []
            for line in pal_src.read_text().split("\n"):
                parts = line.split()
                if len(parts) == 3 and all(x.isdigit() for x in parts):
                    values.append(tuple(int(x) for x in parts))
            pal = values[:16]
        else:
            raw = tiles_img.getpalette()[: 16 * 3]
            pal = [(raw[i * 3], raw[i * 3 + 1], raw[i * 3 + 2]) for i in range(16)]
        tilemap = binf.read_bytes()
        out = bytearray(BATTLE_SCREEN_W * 112 * 4)
        indices = bytearray(BATTLE_SCREEN_W * 112)
        for ty in range(112 // TILE):
            for tx in range(BATTLE_SCREEN_W // TILE):
                off = (ty * 32 + tx) * 2
                e = int.from_bytes(tilemap[off : off + 2], "little")
                idx, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
                if idx * 64 >= len(tiles):
                    continue
                for y in range(TILE):
                    for x in range(TILE):
                        gx = TILE - 1 - x if hf else x
                        gy = TILE - 1 - y if vf else y
                        pi = tiles[idx * 64 + gy * TILE + gx] & 15
                        indices[(ty*TILE+y)*BATTLE_SCREEN_W+tx*TILE+x]=pi
                        if pi == 0:
                            continue
                        o = ((ty * TILE + y) * BATTLE_SCREEN_W + tx * TILE + x) * 4
                        # LoadMoveBg loads exactly BG palette 2; all visible
                        # opaque pixels in these 27 native maps use bank 2.
                        if bank != 2:
                            raise ValueError(f"{name}: opaque pixel uses unexpected palette bank {bank}")
                        r, g, b = pal[pi]
                        out[o : o + 4] = bytes((r, g, b, 255))
        palette555 = [(r>>3)|((g>>3)<<5)|((b>>3)<<10) for r,g,b in pal]
        # BG3 screen-size 0 uses the entire first 32x32 screen block.
        # Short maps are retained as short maps; their unuploaded VRAM tail
        # must not be invented by padding or repeating the visible crop.
        screen = bytearray()
        if len(tilemap)>=2048:
            screen=bytearray(256*256)
            for ty in range(32):
                for tx in range(32):
                    e=int.from_bytes(tilemap[(ty*32+tx)*2:(ty*32+tx)*2+2],"little")
                    idx,hf,vf,bank=e&0x3FF,e&0x400,e&0x800,(e>>12)&15
                    if idx*64>=len(tiles):
                        raise ValueError(f"{name}: full screen references unavailable tile {idx}")
                    for y in range(8):
                        for x in range(8):
                            pi=tiles[idx*64+(7-y if vf else y)*8+(7-x if hf else x)]&15
                            screen[(ty*8+y)*256+tx*8+x]=(bank<<4)|pi
        return bytes(out),bytes(indices),palette555,bytes(screen)

    blob = bytearray()
    indexed_blob = bytearray()
    screen_blob = bytearray()
    index = []
    for i, bg in enumerate(order):
        entry = rows[bg]
        data,indices,palette,screen = compose(bg, entry)
        index.append({"id": i, "name": bg, "offset": len(blob), "len": len(data), "palette_bank": 2,
                      "indexed_offset":len(indexed_blob),"palette":palette,
                      "screen_offset":len(screen_blob),"screen_len":len(screen)})
        blob += data
        indexed_blob += indices
        screen_blob += screen
    (out_root / "move_anim_bgs.bin").write_bytes(bytes(blob))
    (out_root / "move_anim_bgs_indexed.bin").write_bytes(bytes(indexed_blob))
    (out_root / "move_anim_bgs_screen.bin").write_bytes(bytes(screen_blob))
    (out_root / "move_anim_bgs.json").write_text(json.dumps(index, indent=1) + "\n")
    # The General ghost animation uses the same physical BG VRAM, including
    # tile offsets and palette relocation. Retain its native indexed sources.
    native = out_root / "battle_anim_native"
    native.mkdir(parents=True, exist_ok=True)
    source = ref / "graphics/battle_anims/backgrounds"
    for name, map_name in [("ghost", "ghost"), ("scary_face", "scary_face_player")]:
        png = source / (name + ".png")
        image = Image.open(png)
        pixels = png_tiles(png, image.width * image.height // 64)
        (native / (name + ".4bpp")).write_bytes(bytes(pixels[i] | (pixels[i+1] << 4) for i in range(0, len(pixels), 2)))
        palfile = source / (name + ".pal")
        if palfile.exists():
            palette = jasc_pal_all(palfile)[:16]
        else:
            values = image.getpalette()[:48]
            palette = [values[i:i+3] for i in range(0,48,3)]
        (native / (name + ".gbapal")).write_bytes(b"".join(((r>>3)|((g>>3)<<5)|((b>>3)<<10)).to_bytes(2,"little") for r,g,b in palette))
        (native / (name + ".bin")).write_bytes((source / (map_name + ".bin")).read_bytes())
    print(f"move_anim_bgs: {len(index)} backgrounds, {len(blob)} bytes")


def extract_bag_screen(ref: Path, out_root: Path) -> None:
    """The bag screen's background (graphics/item_menu): BG1's tilemap
    (`bg.bin`) + tiles (`bg.png`) + the palette, composed into a 240x160 RGBA
    image -> assets/bag/bg.bin.

    The male palette file (`bg.pal`) is missing from the reference checkout
    (the build generates `bg.gbapal` from it), so the boy-only slots come from
    the ROM's own rendering (docs/regression-m396, derived by matching the
    composed tilemap against its frame): slot 3 is (66,181,165), slot 6
    (107,206,198). Slots 7..15 are identical to `bg_female.pal` and are read
    from it; slots 0..2/4/5 never appear on this screen and fall back to the
    female values as well.
    """
    import re as _re

    dest = out_root / "bag"
    dest.mkdir(parents=True, exist_ok=True)

    def jasc(path: Path):
        out = []
        for line in path.read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                out.append(tuple(int(x) for x in parts))
        return out

    female = jasc(ref / "graphics" / "item_menu" / "bg_female.pal")
    boy = {
        3: (66, 181, 165),
        6: (107, 206, 198),
    }
    bank0 = [boy.get(i, female[i]) for i in range(16)]
    # Bank 1 (the bottom bar's blues) is not in the female palette either; the
    # values below are the ROM frame's.
    bank1 = [(0, 0, 0)] * 16
    bank1[7] = (189, 214, 214)
    bank1[10] = (255, 255, 255)
    bank1[12] = (16, 173, 222)
    bank1[13] = (0, 82, 115)
    bank1[14] = (0, 115, 140)
    bank1[15] = (0, 123, 198)
    # Three banks are loaded (3 * PLTT_SIZE_4BPP); the third is unused on this
    # screen, so it stays zeroed.
    pal = bank0 + bank1 + [(0, 0, 0)] * 16

    img = Image.open(ref / "graphics" / "item_menu" / "bg.png")
    if img.mode != "P":
        raise ValueError("item_menu/bg.png: expected indexed PNG")
    tiles_w = img.width // TILE
    tiles = png_tiles(ref / "graphics" / "item_menu" / "bg.png", tiles_w * (img.height // TILE))
    tilemap = (ref / "graphics" / "item_menu" / "bg.bin").read_bytes()
    out = bytearray(BATTLE_SCREEN_W * BATTLE_SCREEN_H * 4)
    out_female = bytearray(len(out))
    female_pal = female + bank1 + [(0, 0, 0)] * 16
    for ty in range(BATTLE_SCREEN_H // TILE):
        for tx in range(BATTLE_SCREEN_W // TILE):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little")
            idx, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
            if idx * 64 >= len(tiles):
                continue
            for y in range(TILE):
                for x in range(TILE):
                    gx = TILE - 1 - x if hf else x
                    gy = TILE - 1 - y if vf else y
                    pi = tiles[idx * 64 + gy * TILE + gx] & 15
                    o = ((ty * TILE + y) * BATTLE_SCREEN_W + tx * TILE + x) * 4
                    if pi:
                        r, g, b = pal[bank * 16 + pi]
                        out[o : o + 4] = bytes((r, g, b, 255))
                        fr, fg, fb = female_pal[bank * 16 + pi]
                        out_female[o : o + 4] = bytes((fr, fg, fb, 255))
    (dest / "bg.bin").write_bytes(bytes(out))
    (dest / "bg_female.bin").write_bytes(bytes(out_female))

    # The backpack artwork (`bag_male.png`, 64x256 = four 64x64 frames). The
    # ITEMS pocket draws frame 2 at (8, 36) — matched against the ROM's frame
    # in docs/regression-m396 with a 1.000 ratio — with `bag.pal`.
    bag_pal = [tuple(c) for c in jasc(ref / "graphics" / "interface" / "bag.pal")]
    art = Image.open(ref / "graphics" / "interface" / "bag_male.png")
    if art.mode != "P":
        raise ValueError("bag_male.png: expected indexed PNG")
    apx = art.load()
    frame = 2
    sprite = bytearray(64 * 64 * 4)
    for y in range(64):
        for x in range(64):
            pi = apx[x, frame * 64 + y] & 15
            o = (y * 64 + x) * 4
            if pi:
                r, g, b = bag_pal[pi]
                sprite[o : o + 4] = bytes((r, g, b, 255))
    (dest / "bag_male.bin").write_bytes(bytes(sprite))


    female_art = Image.open(ref / "graphics" / "interface" / "bag_female.png")
    if female_art.mode != "P":
        raise ValueError("bag_female.png: expected indexed PNG")
    sprite = bytearray(64 * 64 * 4)
    for y in range(64):
        for x in range(64):
            pi = female_art.getpixel((x, frame * 64 + y)) & 15
            if pi:
                o = (y * 64 + x) * 4
                sprite[o:o+4] = bytes((*bag_pal[pi], 255))
    (dest / "bag_female.bin").write_bytes(sprite)


def extract_item_pc_screen(ref: Path, out_root: Path) -> None:
    """The item PC's own background (M883): `graphics/item_pc/bg.png` (the
    tiles) + `bg.bin` (BG1's 32x32 tilemap) + the art's own 48-colour palette,
    composed into a 240x160 RGBA image -> assets/item_pc/bg.bin.

    The reference checkout has no `bg.pal` (the build generates `bg.gbapal`
    from it), so the three palette banks come from the *PNG's* palette —
    converted the way the GBA hands 5-bit channels back
    (`(c >> 3) << 3 | (c >> 5)`), which is what `graphics/item_pc/bg.png`
    carries.  Verified against the ROM's own frame (docs/regression-m883): the
    composed screen is pixel-identical outside the text and the sprites the
    ROM draws over it (the plaque's label, the list rows, the description).
    """
    dest = out_root / "item_pc"
    dest.mkdir(parents=True, exist_ok=True)

    art = Image.open(ref / "graphics" / "item_pc" / "bg.png")
    if art.mode != "P":
        raise ValueError("item_pc/bg.png: expected indexed PNG")
    colours = art.getpalette()
    pal = []
    for i in range(len(colours) // 3):
        r, g, b = (colours[i * 3 + c] >> 3 for c in range(3))
        pal.append(((r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2)))
    apx = art.load()
    tiles_w = art.width // TILE
    tilemap = (ref / "graphics" / "item_pc" / "bg.bin").read_bytes()
    out = bytearray(BATTLE_SCREEN_W * BATTLE_SCREEN_H * 4)
    for ty in range(BATTLE_SCREEN_H // TILE):
        for tx in range(BATTLE_SCREEN_W // TILE):
            e = int.from_bytes(
                tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little"
            )
            idx, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
            ttx, tty = idx % tiles_w, idx // tiles_w
            if ttx * TILE >= art.width or tty * TILE >= art.height:
                continue
            for y in range(TILE):
                for x in range(TILE):
                    sx = ttx * TILE + (TILE - 1 - x if hf else x)
                    sy = tty * TILE + (TILE - 1 - y if vf else y)
                    pi = apx[sx, sy]
                    # The art's own indices are already the bank's, but the
                    # tile's 4bpp index is the low nibble: the tilemap's bank
                    # picks which palette bank that nibble reads through.
                    r, g, b = pal[bank * 16 + (pi % 16)]
                    o = ((ty * TILE + y) * BATTLE_SCREEN_W + tx * TILE + x) * 4
                    out[o : o + 4] = bytes((r, g, b, 255))
    (dest / "bg.bin").write_bytes(bytes(out))


def extract_pokemon_storage_screen(ref: Path, out_root: Path) -> None:
    """The storage screen's own backdrop (M885, corrected M886)
    -> assets/pokemon_storage/screen.bin + assets/pokemon_storage/scroll_pattern.bin.

    Every pixel the ROM paints that is *still* while the cursor is on a box
    slot (the texts, the cursor, the mon icons and the box name are drawn over
    it):

    * **BG3** `graphics/pokemon_storage/scrolling_bg.{png,bin}` — the patterned
      backdrop (priority 3, `SetScrollingBackground`, pokemon_storage_system_tasks.c:2107-2112).
      It is **not** baked into `screen.bin`: `CB2_PokeStorage` calls
      `ScrollBackground()` every frame (`ChangeBgX(3, 128, 1)` /
      `ChangeBgY(3, 128, 2)`, :2118-2122, :405), so the plane drifts half a
      pixel a frame — +x, -y — which the 16-color BG rounds to a whole pixel
      every second frame.  Those pixels come out of `screen.bin` with **alpha
      0** and the port tiles `scroll_pattern.bin` under them instead (M886);
    * **BG2** the box's **wallpaper** — `wallpapers/<name>/{tiles.png,tilemap.bin}`
      copied as a 20x18-tile rect at tile (10,2)
      (`DrawWallpaper`, pokemon_storage_system_graphics.c:1225-1230; Box 1's
      default is `WALLPAPER_FOREST`, `SetBoxWallpaper(boxId, boxId % 4)`,
      pokemon_storage_system_menu.c:420). All sixteen wallpaper planes are also
      extracted separately, with a clean interface plane for runtime switching.
      Its art is one 32-colour palette for
      both of its banks, so a pixel is read at its *global* index (M885) — and
      an index whose **bank-local** value is 0 (0 and 16) is transparent, the
      layer the drifting plane shows through (M886: those were painted white
      before, which is what M885's "cream" residue was);
    * **BG1** the interface — `menu.{png,bin}` at its char base 256 + palette 0
      (`LoadPokeStorageMenuGfx` / `InitPalettesAndSprites`,
      pokemon_storage_system_tasks.c:2124-2151) with `interface.pal`;
    * the **PKMN DATA panel** — `pkmn_data.bin`'s bottom half (its rows 2-3,
      the 「no display mon」 copy of the same text tiles in palette bank 2 =
      `interface_no_display_mon.pal`) written at tile (1,0)
      (`TilemapUtil_SetTilemap(TILEMAP_PKMN_DATA, 1, …, 8, 4)` :472-473 +
      `SetRect(…, 0, 2, 8, 2)` when nothing is displayed, `UpdateWaveformAnimation`
      :2322-2333).  The port never displays a mon, so this is the copy it wants;
    * `party_menu.bin`'s **last two rows** (the 「PARTY POKéMON」 bar) at tile
      (10,0) and `close_box_button.bin`'s first two rows (「CLOSE BOX」) at tile
      (21,0) — both drawn on BG1 (`TilemapUtil_SetPos`, :2343-2344);
    * the two **waveform** sprites (`waveform.png`, 16x8, `PALTAG_MISC_2` =
      `misc2.pal`) at the centers (8, 9) and (71, 9) — with no mon displayed
      they hold the 「off」 frames 0 and 4 (`AnimateWaveform`'s
      `StartSpriteAnim(sprite, i * 2)`, :2322-2333).  They are sprites, but
      nothing moves them while the panel shows no mon, so they are baked here
      (the port draws no display mon either);
    * the two **box scroll arrows** (box_scroll_arrow.png, 8x16) at the centers
      `CreateBoxScrollArrows` puts them at — (92, 28) left in anim 0 and
      (228, 28) right in anim 1, pokemon_storage_system_graphics.c:1405-1423.
      They only bounce while the cursor is on the box title
      (`AnimateBoxScrollArrows`, :1468), so they are baked too.

    The palettes come from the art's own PNGs / the `.pal` files the ROM loads
    (`interface.pal`, `party_menu.pal`, `interface_no_display_mon.pal`,
    `misc2.pal`), expanded to the GBA's 5-bit channels; the composition was
    verified against the ROM's own frame (docs/regression-m886/notes.md): the
    only pixels it leaves out are the box name, the cursor and its shadow —
    all three drawn by the port.
    """
    dest = out_root / "pokemon_storage"
    dest.mkdir(parents=True, exist_ok=True)

    def jasc(path: Path, n: int = 16):
        out = []
        for line in path.read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                v = [int(x) for x in parts]
                out.append(tuple((c >> 3) << 3 | (c >> 5) for c in v))
        return out[:n]

    def png_pal(img, n: int = 32):
        raw = img.getpalette() or []
        return [
            tuple((v >> 3) << 3 | (v >> 5) for v in raw[i * 3 : i * 3 + 3])
            for i in range(min(n, len(raw) // 3))
        ]

    def lay(png: Path, binp: Path, pal, w: int, h: int, base: int, tmw: int,
            skip0: bool, org_fallback=None):
        src = Image.open(png)
        px = src.load()
        tw = src.width // TILE
        tm = binp.read_bytes()
        out = {}
        for ty in range(h):
            for tx in range(w):
                e = int.from_bytes(tm[(ty * tmw + tx) * 2 : (ty * tmw + tx) * 2 + 2], "little")
                idx, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
                local = idx - base
                if local < 0:
                    continue
                ttx, tty = local % tw, local // tw
                if ttx * TILE >= src.width or tty * TILE >= src.height:
                    continue
                p = pal if org_fallback is None else org_fallback
                for y in range(TILE):
                    for x in range(TILE):
                        sx = ttx * TILE + (TILE - 1 - x if hf else x)
                        sy = tty * TILE + (TILE - 1 - y if vf else y)
                        pi = px[sx, sy]
                        # Index 0 of *either* 16-colour bank is the transparent
                        # one (the wallpaper's art is read at its global
                        # index).
                        if skip0 and pi % 16 == 0:
                            continue
                        j = (pi % 16) if org_fallback is None else pi
                        if j >= len(p):
                            continue
                        out[(tx * TILE + x, ty * TILE + y)] = p[j]
        return out

    gfx = ref / "graphics" / "pokemon_storage"
    menu = Image.open(gfx / "menu.png")
    mpx = menu.load()
    mtw = menu.width // TILE
    iface = jasc(gfx / "interface.pal")
    banks = {
        0: iface,
        1: jasc(gfx / "party_menu.pal"),
        2: jasc(gfx / "interface_no_display_mon.pal"),
    }

    def panel(binp: Path, w: int, h: int, row0: int = 0, rows=None):
        """A `TilemapUtil_*` panel (tiles out of `menu.png`'s char base 256,
        each entry's own palette bank).  `rows` picks the source rows the
        utility's `SetRect` reveals; the row listed first lands on the
        destination's own top row."""
        tm = binp.read_bytes()
        out = {}
        src_rows = list(rows) if rows is not None else list(range(row0, h))
        for ty in src_rows:
            for tx in range(w):
                e = int.from_bytes(tm[(ty * w + tx) * 2 : (ty * w + tx) * 2 + 2], "little")
                idx, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
                local = idx - 256
                if local < 0:
                    continue
                ttx, tty = local % mtw, local // mtw
                if ttx * TILE >= menu.width or tty * TILE >= menu.height:
                    continue
                pal = banks.get(bank, banks[0])
                for y in range(TILE):
                    for x in range(TILE):
                        sx = ttx * TILE + (TILE - 1 - x if hf else x)
                        sy = tty * TILE + (TILE - 1 - y if vf else y)
                        pi = mpx[sx, sy]
                        if pi == 0 or pi % 16 >= len(pal):
                            continue
                        out[(tx * TILE + x, (ty - src_rows[0]) * TILE + y)] = pal[pi % 16]
        return out

    def sprite(png: Path, pal, w: int, h: int, frame: int):
        """One `w`x`h` frame of an indexed sprite sheet, painted with its own
        palette (the ROM's sprites use `PALTAG_MISC_2` = `misc2.pal`), index 0
        transparent."""
        src = Image.open(png)
        px = src.load()
        out = {}
        for y in range(h):
            for x in range(w):
                pi = px[x, frame * h + y]
                if pi:
                    out[(x, y)] = pal[pi % 16]
        return out

    # The wallpaper's art is one 32-colour palette for both of its banks, so
    # its pixels are read at their *global* index (the same `org_fallback`
    # trick the item PC's icons need, M883).
    wall_pal = png_pal(Image.open(gfx / "wallpapers" / "forest" / "tiles.png"))
    misc2 = jasc(gfx / "misc2.pal")
    layers = [
        (lay(gfx / "wallpapers" / "forest" / "tiles.png",
             gfx / "wallpapers" / "forest" / "tilemap.bin",
             wall_pal, 20, 18, 0, 20, True, org_fallback=wall_pal),
         10 * TILE, 2 * TILE),
        (lay(gfx / "menu.png", gfx / "menu.bin", iface, 30, 20, 256, 32, True), 0, 0),
        # PKMN DATA: the 「no display mon」 half of the panel (rows 2-3, bank 2)
        # at tile (1,0) — `TilemapUtil_SetRect(…, 0, 2, 8, 2)`.
        (panel(gfx / "pkmn_data.bin", 8, 4, rows=[2, 3]), TILE, 0),
        (panel(gfx / "party_menu.bin", 12, 22, row0=20), 10 * TILE, 0),
        (panel(gfx / "close_box_button.bin", 9, 2), 21 * TILE, 0),
        # The waveform sprites' 「off」 pair (centers (8, 9) and (71, 9), 16x8).
        (sprite(gfx / "waveform.png", misc2, 16, 8, 0), 0, 5),
        (sprite(gfx / "waveform.png", misc2, 16, 8, 4), 63, 5),
        # The box scroll arrows (centers (92, 28) and (228, 28), 8x16).
        (sprite(gfx / "box_scroll_arrow.png", misc2, 8, 16, 0), 88, 20),
        (sprite(gfx / "box_scroll_arrow.png", misc2, 8, 16, 1), 224, 20),
    ]
    # Keep the complete native tilemap, not a repeated sample of its atlas.
    wallpaper_names = ["forest", "city", "desert", "savanna", "crag", "volcano", "snow", "cave", "beach", "seafloor", "river", "sky", "stars", "pokecenter", "tiles", "simple"]
    wallpaper_dest = dest / "wallpapers"
    wallpaper_dest.mkdir(exist_ok=True)
    for name in wallpaper_names:
        png = gfx / "wallpapers" / name / "tiles.png"
        pal = png_pal(Image.open(png))
        cells = lay(png, png.parent / "tilemap.bin", pal, 20, 18, 0, 20, True, org_fallback=pal)
        plane = bytearray(160 * 144 * 4)
        for (x, y), color in cells.items():
            start = (y * 160 + x) * 4
            plane[start:start + 4] = bytes((*color, 255))
        (wallpaper_dest / (name + ".bin")).write_bytes(plane)

    # The drifting plane goes down first with alpha 0: the port tiles
    # `scroll_pattern.bin` under it at the frame's own offset (M886).  Its RGB
    # is the phase-0 rendering, so the asset still looks like the screen.
    bg3 = lay(gfx / "scrolling_bg.png", gfx / "scrolling_bg.bin",
              png_pal(Image.open(gfx / "scrolling_bg.png")), 30, 20, 0, 32, False)
    out = bytearray(BATTLE_SCREEN_W * BATTLE_SCREEN_H * 4)

    def blit(cells, ox, oy, alpha):
        for (x, y), c in cells.items():
            X, Y = ox + x, oy + y
            if 0 <= X < BATTLE_SCREEN_W and 0 <= Y < BATTLE_SCREEN_H:
                o = (Y * BATTLE_SCREEN_W + X) * 4
                out[o : o + 4] = bytes((c[0], c[1], c[2], alpha))

    blit(bg3, 0, 0, 0)
    for index, (cells, ox, oy) in enumerate(layers):
        if index not in (0, 5, 6):
            blit(cells, ox, oy, 255)
    (dest / "interface_base.bin").write_bytes(bytes(out))
    # Rebuild the legacy Forest composition for existing global overrides.
    out = bytearray(BATTLE_SCREEN_W * BATTLE_SCREEN_H * 4)
    blit(bg3, 0, 0, 0)
    # Keep waveform sprites separate so edited transparent pixels expose
    # the real background instead of a baked copy of the original pose.
    for index, (cells, ox, oy) in enumerate(layers):
        if index not in (5, 6):
            blit(cells, ox, oy, 255)
    (dest / "screen_base.bin").write_bytes(bytes(out))
    for cells, ox, oy in layers[5:7]:
        blit(cells, ox, oy, 255)
    # Retain the original composed image for native-reference checks.
    (dest / "screen.bin").write_bytes(bytes(out))

    # The scrolling plane's own patch: the tilemap's first 32x32 pixels, which
    # tile it exactly (its rows repeat every two tiles and its columns every
    # four, and a 16-pixel step in y carries a 16-pixel step in x — M886).
    sb = Image.open(gfx / "scrolling_bg.png")
    sb_px = sb.load()
    sb_pal = png_pal(sb)
    sb_tw = sb.width // TILE
    sb_tm = (gfx / "scrolling_bg.bin").read_bytes()
    patch = bytearray(32 * 32 * 4)
    for y in range(32):
        for x in range(32):
            e = int.from_bytes(
                sb_tm[((y // TILE) * 32 + (x // TILE)) * 2 :][:2], "little")
            idx = e & 0x3FF
            ttx, tty = idx % sb_tw, idx // sb_tw
            r, g, b = sb_pal[sb_px[ttx * TILE + x % TILE, tty * TILE + y % TILE]]
            o = (y * 32 + x) * 4
            patch[o : o + 4] = bytes((r, g, b, 255))
    (dest / "scroll_pattern.bin").write_bytes(bytes(patch))

    # The *display mon* state's own pieces (M888) — what the screen shows when
    # the cursor sits on a slot that has a mon:
    #
    # * `pkmn_data_display.bin`: the PKMN DATA panel's **other half** — the
    #   same 8x2 text tiles again, but written from `pkmn_data.bin`'s rows 0-1
    #   (palette bank 0, `interface.pal`) instead of rows 2-3 (`SetRect(…, 0, 0,
    #   8, 2)` while `displayMonSpecies != SPECIES_NONE`,
    #   `UpdateWaveformAnimation` :2319-2333).  The port blits it over the
    #   backdrop's no-display half — the tiles are the same art, so their
    #   transparent pixels line up and the rest of the bar stays put;
    # * `waveform.bin`: all seven 16x8 waveform frames (`waveform.png`, tiles
    #   0..13, `PALTAG_MISC_2`).  With a mon displayed the two sprites run
    #   `sAnim_Waveform_{Left,Right}On` — tiles 2/4/6 and 10/4/12, eight frames
    #   each, looping — while the backdrop carries the static 「off」 pair
    #   (frames 0/4) the no-display state uses;
    # * `markings.bin`: the marking combo's 16 pre-composed 32x8 images
    #   (`graphics/misc/mon_markings.{png,gbapal}`, one per marking nibble,
    #   `UpdateMonMarkingTiles` copies image `markings` into the sprite's own
    #   tiles, mon_markings.c:601-604).  The storage draws the combo at the
    #   center (40, 150) with `PALTAG_MARKING_COMBO` = that palette
    #   (`CreateMonMarkingComboSprite`, pokemon_storage_system_tasks.c:2185).
    display_half = panel(gfx / "pkmn_data.bin", 8, 4, rows=[0, 1])
    out = bytearray(64 * 16 * 4)
    for (x, y), c in display_half.items():
        if 0 <= x < 64 and 0 <= y < 16:
            o = (y * 64 + x) * 4
            out[o : o + 4] = bytes((c[0], c[1], c[2], 255))
    (dest / "pkmn_data_display.bin").write_bytes(bytes(out))

    wave = Image.open(gfx / "waveform.png")
    wave_px = wave.load()
    blob = bytearray(7 * 16 * 8 * 4)
    for frame in range(7):
        for y in range(8):
            for x in range(16):
                pi = wave_px[x, frame * 8 + y]
                if pi:
                    r, g, b = misc2[pi % 16]
                    o = (frame * 16 * 8 + y * 16 + x) * 4
                    blob[o : o + 4] = bytes((r, g, b, 255))
    (dest / "waveform.bin").write_bytes(bytes(blob))

    marks = Image.open(ref / "graphics" / "misc" / "mon_markings.png")
    marks_px = marks.load()
    marks_pal = png_pal(marks)
    blob = bytearray(16 * 32 * 8 * 4)
    for image in range(16):
        for y in range(8):
            for x in range(32):
                pi = marks_px[x, image * 8 + y]
                if pi == 0:
                    continue
                r, g, b = marks_pal[pi % 16]
                o = (image * 32 * 8 + y * 32 + x) * 4
                blob[o : o + 4] = bytes((r, g, b, 255))
    (dest / "markings.bin").write_bytes(bytes(blob))


def extract_pokemon_storage_sprites(ref: Path, out_root: Path) -> None:
    """The storage screen's own sprites (M886) -> assets/pokemon_storage/
    cursor.bin and assets/pokemon_storage/cursor_shadow.bin.

    `cursor.png` is four 32x32 frames of the hand, `cursor_shadow.png` its
    16x16 drop shadow; both are drawn with `PALTAG_MISC_2` (`misc2.pal`,
    `CreateCursorSprites`, pokemon_storage_system_data.c:1861-1973).  The hand
    bounces while it sits still — `sAnim_Cursor_Bouncing` holds tile 0 for 30
    frames then tile 16 for 30, and a fresh screen opens with that anim because
    only a *move* starts the still one (`StartSpriteAnim(cursorSprite, 1)`,
    :279) — so both of those frames are what the port cycles.  32/48 are the
    open hand and the fist the grab/place paths use.

    The ROM places the hand at the slot's center (`GetCursorCoordsByPos`:
    `(pos % 6) * 24 + 100`, `(pos / 6) * 24 + 32`, :95-99) — sprite coordinates
    are centers, so the 32x32 frame's own top-left is center - (16, 16) — and
    the shadow at `(x, y + 20)` of the same point (:1855-1858).
    """
    dest = out_root / "pokemon_storage"
    dest.mkdir(parents=True, exist_ok=True)

    def jasc(path: Path, n: int = 16):
        out = []
        for line in path.read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                v = [int(x) for x in parts]
                out.append(tuple((c >> 3) << 3 | (c >> 5) for c in v))
        return out[:n]

    gfx = ref / "graphics" / "pokemon_storage"
    misc2 = jasc(gfx / "misc2.pal")

    def sheet(png: Path, w: int, h: int, count: int) -> bytes:
        src = Image.open(png)
        px = src.load()
        blob = bytearray(w * h * 4 * count)
        for frame in range(count):
            for y in range(h):
                for x in range(w):
                    pi = px[x, frame * h + y]
                    if pi:
                        r, g, b = misc2[pi % 16]
                        o = frame * w * h * 4 + (y * w + x) * 4
                        blob[o : o + 4] = bytes((r, g, b, 255))
        return bytes(blob)

    (dest / "cursor.bin").write_bytes(sheet(gfx / "cursor.png", 32, 32, 4))
    (dest / "cursor_shadow.bin").write_bytes(sheet(gfx / "cursor_shadow.png", 16, 16, 1))


def extract_scroll_arrows(ref: Path, out_root: Path) -> None:
    """The list menus' scroll arrows (graphics/interface/red_arrow_other.png
    + red_arrow.pal): the sheet is two 16x16 cells — the top one the
    right-pointing triangle and the bottom one the barbed up arrow, each
    mirrored for the opposite direction by the anim's h/v flip
    (`sSpriteAnimTable_ScrollArrowIndicator`). -> assets/interface/
    scroll_arrows.bin, four 16x16 RGBA frames in anim order:
    left (tile 0), right (tile 0 h-flipped), up (tile 4), down (tile 4
    v-flipped)."""
    from PIL import Image

    def jasc(path):
        out = []
        for line in path.read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                # JASC stores approximations of RGB5. Compile the palette as
                # GBA does (channel>>3), then expand the actual5bit value.
                out.append(tuple(((int(x) >> 3) << 3) | (int(x) >> 5) for x in parts))
        return out

    pal = jasc(ref / "graphics" / "interface" / "red_arrow.pal")
    img = Image.open(ref / "graphics" / "interface" / "red_arrow_other.png")
    if img.mode != "P":
        raise ValueError("red_arrow_other.png: expected indexed PNG")
    px = img.load()
    dest = out_root / "interface"
    dest.mkdir(parents=True, exist_ok=True)
    blob = bytearray()
    for cell, hf, vf in ((0, False, False), (0, True, False), (16, False, False), (16, False, True)):
        frame = bytearray(16 * 16 * 4)
        for y in range(16):
            for x in range(16):
                sx = 15 - x if hf else x
                sy = 15 - y if vf else y
                pi = px[sx, cell + sy] & 15
                if pi == 0:
                    continue
                r, g, b = pal[pi]
                o = (y * 16 + x) * 4
                frame[o : o + 4] = bytes((r, g, b, 255))
        blob += frame
    (dest / "scroll_arrows.bin").write_bytes(bytes(blob))
    print(f"scroll_arrows: {len(blob)} bytes")


def extract_menu_descs(ref: Path, out_root: Path) -> None:
    """The START menu's help-bar descriptions (src/strings.c): the bar shows
    `sStartMenuDescPointers[sStartMenuOrder[cursor]]` in the bottom help
    window (help_message.c; window template tilemapTop 15, 30x5 tiles).
    -> assets/menu_descs.json, in `sStartMenuOrder`'s fixed order.
    """
    import re as _re

    src = (ref / "src" / "strings.c").read_text()
    order = [
        "gStartMenuDesc_Pokedex",
        "gStartMenuDesc_Pokemon",
        "gStartMenuDesc_Bag",
        "gStartMenuDesc_Player",
        "gStartMenuDesc_Save",
        "gStartMenuDesc_Option",
        "gStartMenuDesc_Exit",
        "gStartMenuDesc_Retire",
    ]
    found = {}
    for name, text in _re.findall(
        r"const u8 (gStartMenuDesc_\w+)\[\] = _\(\"((?:[^\"\\]|\\.)*)\"\);", src
    ):
        found[name] = text.replace("\\n", "\n").replace('\\"', '"')
    missing = [n for n in order if n not in found]
    if missing:
        raise KeyError(f"strings.c is missing {missing}")
    (out_root / "menu_descs.json").write_text(
        json.dumps([found[n] for n in order], indent=1) + "\n"
    )


def extract_tileset_anims(ref: Path, out_root: Path) -> None:
    """Tileset animations (src/tileset_anims.c + data/tilesets/*/<ts>/anim/*).

    Every frame is a run of 8x8 tiles the engine copies into a fixed tile
    range, and each tileset's dispatcher decides when: `timer % period ==
    phase` selects the animation, `timer / period` the frame (mod frame
    count), all inside a `counter_max`-frame cycle the tileset resets on map
    load. -> assets/tileset_anims.json + assets/tileset_anims.bin (64 bytes
    per tile, palette indices — the same layout as the map tiles.bin).
    """
    import re as _re

    src = (ref / "src" / "tileset_anims.c").read_text()
    # Frame tables: sTilesetAnims_<Tileset>_<Name>_FrameN[] = INCBIN_U16("<path>")
    frames = {}
    for m in _re.finditer(
        r'sTilesetAnims_(\w+?)_(\w+)_Frame(\d+)\[\]\s*=\s*INCBIN_U16\("([^"]+)"\)', src
    ):
        key = (m.group(1), m.group(2))
        frames.setdefault(key, {})[int(m.group(3))] = m.group(4)

    # Queue functions: the VRAM tile offset and how many tiles a frame is.
    queue = {}
    for m in _re.finditer(
        r"static void QueueAnimTiles_(\w+?)_(\w+)\(u16 timer\)\s*\{(.*?)\n\}", src, _re.S
    ):
        body = m.group(3)
        off = _re.search(r"TILE_OFFSET_4BPP\((\d+)\)", body)
        cnt = _re.search(r"(\d+)\s*\*\s*TILE_SIZE_4BPP", body)
        if off and cnt:
            queue[(m.group(1), m.group(2))] = (int(off.group(1)), int(cnt.group(1)))

    # Dispatchers: `if (timer % period == phase) QueueAnimTiles_<Ts>_<Name>(...)`.
    tilesets = {}
    for m in _re.finditer(
        r"static void TilesetAnim_(\w+)\(u16 timer\)\s*\{(.*?)\n\}", src, _re.S
    ):
        name, body = m.group(1), m.group(2)
        entries = []
        for mm in _re.finditer(
            r"if \(timer % (\d+) == (\d+)\)\s*\n\s*QueueAnimTiles_\w+?_\w+", body
        ):
            entries.append((int(mm.group(1)), int(mm.group(2))))
        calls = _re.findall(r"QueueAnimTiles_(\w+?)_(\w+)\(timer", body)
        if len(entries) != len(calls):
            raise ValueError(f"TilesetAnim_{name}: {len(entries)} conditions for {len(calls)} calls")
        tilesets[name] = (entries, calls)

    # Registration: which cycle length, primary or secondary.
    cycles, kinds = {}, {}
    for m in _re.finditer(
        r"void Init(Secondary)?TilesetAnim_(\w+)\(void\)\s*\{(.*?)\n\}", src, _re.S
    ):
        secondary, name, body = bool(m.group(1)), m.group(2), m.group(3)
        cm = _re.search(r"s(?:Primary|Secondary)TilesetAnimCounterMax = (\d+)", body)
        cycles[name] = int(cm.group(1)) if cm else 0
        kinds[name] = "secondary" if secondary else "primary"

    out = {"tilesets": {}}
    blob = bytearray()
    frame_cache = {}
    for ts, (entries, calls) in tilesets.items():
        anims = []
        for (period, phase), call in zip(entries, calls):
            key = (call[0], call[1])
            tiles, count = queue.get(key, (0, 0))
            paths = frames.get(key)
            if not paths or not count:
                continue
            frame_list = [paths[i] for i in sorted(paths)]
            blob_offset = len(blob)
            for path in frame_list:
                png = ref / path.replace(".4bpp", ".png")
                tile_bytes = png_tiles(png, count)
                blob += tile_bytes
            anims.append({
                "name": call[1],
                "tile_offset": tiles,
                "tiles": count,
                "period": period,
                "phase": phase,
                "frames": len(frame_list),
                "frame_bytes": count * 64,
                "blob_offset": blob_offset,
            })
            frame_cache[key] = len(frame_list)
        out["tilesets"][ts.lower()] = {
            "kind": kinds.get(ts, "primary"),
            "cycle": cycles.get(ts, 0),
            "anims": anims,
        }
    (out_root / "tileset_anims.json").write_text(json.dumps(out, indent=1) + "\n")
    (out_root / "tileset_anims.bin").write_bytes(bytes(blob))


BATTLE_SCREEN_W = 240
BATTLE_SCREEN_H = 160
# M881: every battle background asset carries this many pixels of margin on
# either side of the 240-px view. BG3 is a 64x32-tile map (512x256 px) and the
# screen scrolls over it — `AnimTask_HorizontalShake` (Earthquake/Fissure/
# Magnitude) walks `gBattle_BG3_X` by up to +/-13, and the frame then shows the
# map's *real* neighbouring columns, not a clamp. `battle.rs`'s `blit_bg` takes
# the margin as `(width - 240) / 2`, so the composition starts `BATTLE_MARGIN`
# pixels to the left of the view (wrapping through the map's screen blocks).
BATTLE_MARGIN = 16
BATTLE_ASSET_W = BATTLE_SCREEN_W + 2 * BATTLE_MARGIN
# M1034: the same idea vertically, for the *terrain* shake
# (`AnimTask_ShakeBattleTerrain`, ROCK_TOMB/BLAST_BURN/HYPER_VOICE) which
# walks `gBattle_BG3_Y` instead. BG3's map is 32 tiles (256 px) tall and the
# hardware's vertical reference point wraps there, so a *negative* scroll
# shows the map's own last rows above the view (the register holds -2 as
# 0xFFFE: the 9-bit point 510, i.e. map row 254) exactly as a positive one
# shows the rows below it. The largest `yOffset` any script passes is 2
# (ROCK_TOMB's four `0,2,3,1`; BLAST_BURN and HYPER_VOICE pass 0), so the
# margin is that plus two rows of slack. `battle.rs`'s `blit_bg` takes it as
# `(height - 160) / 2`, the mirror of the horizontal margin above.
BATTLE_VMARGIN = 4
BATTLE_ASSET_H = BATTLE_SCREEN_H + 2 * BATTLE_VMARGIN

# src/battle_bg.c sBattleTerrainTable: asset name (the BATTLE_TERRAIN_*
# constant lowercased) -> (tile graphic dir, palette file). Each tile dir holds
# terrain.png (an 8-tile-wide 4bpp sheet), terrain.bin (a 32x32 tilemap) and
# terrain.pal (three 16-colour banks); the table shares the building/indoor
# sheets between several terrains and only swaps the palette.
BATTLE_TERRAINS = [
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


def jasc_pal_all(path: Path) -> list[tuple[int, int, int]]:
    """JASC-PAL with every colour (the battle palettes carry 3 x 16 banks)."""
    lines = path.read_text().splitlines()
    if lines[0] != "JASC-PAL":
        raise ValueError(f"unexpected palette header in {path}")
    count = int(lines[2])
    return [tuple(int(v) for v in lines[3 + i].split()) for i in range(count)]


def compose_battle_bg(ref: Path, gfx_dir: str, pal_rel: str,
                      width: int = BATTLE_SCREEN_W, hofs: int = 0,
                      height: int = BATTLE_SCREEN_H, vofs: int = 0) -> bytes:
    """One `width` x `height` RGBA screen of a battle background.

    The 32x32 tilemap picks per 8x8 cell: a tile index into terrain.png, H/V
    flips and a palette bank. Banks 2..4 are the terrain palette
    (src/battle_bg.c loads it at BG_PLT_ID(2)); entries pointing at bank 0/1
    render through the *textbox* palette (BG_PLT_ID(0), textbox1+textbox2) —
    those cells sit under the message box frame, and their index-0 pixels are
    transparent, falling through to the backdrop.

    `hofs` is the map column the output's *left* edge shows, for the views that
    are not the scroll-0 screen. The default asset is `BATTLE_ASSET_W` wide with
    `hofs = -BATTLE_MARGIN`: column *c* of the asset is map column `c - 16`, and
    the columns left of the map's origin wrap through its screen blocks (the
    map is 32x32 tiles = one block, or 64x32 = two, `terrain.bin`'s own size).

    `vofs` is the same thing vertically (M1034): the map *row* the output's top
    edge shows. The map is 32 tiles (256 px) tall — the hardware's own vertical
    reference point wraps there — so the default asset's `-BATTLE_VMARGIN`
    starts with the map's *last* rows, exactly the rows a negative
    `gBattle_BG3_Y` brings into view, and the rows below the view are the map's
    real rows 160+.
    """
    base = ref / "graphics" / "battle_terrain"
    img = Image.open(base / gfx_dir / "terrain.png")
    if img.mode != "P":
        raise ValueError(f"{gfx_dir}/terrain.png: expected indexed PNG")
    tiles_w = img.width // TILE
    tiles = png_tiles(base / gfx_dir / "terrain.png", tiles_w * (img.height // TILE))
    pal = jasc_pal_all(base / pal_rel)
    if len(pal) < 48:
        raise ValueError(f"{pal_rel}: expected 3 palette banks, got {len(pal)}")
    textbox = jasc_pal_all(ref / "graphics" / "battle_interface" / "textbox1.pal") + \
        jasc_pal_all(ref / "graphics" / "battle_interface" / "textbox2.pal")
    tilemap = (base / gfx_dir / "terrain.bin").read_bytes()
    blocks = max(1, len(tilemap) // 0x800)
    out = bytearray(width * height * 4)
    # One output row at a time: `vofs` moves the map row under each of them and
    # wraps at the map's own height (32 tiles = 256 px), so one output tile row
    # can straddle two map rows — `-BATTLE_VMARGIN` is not a multiple of 8.
    for oy in range(height):
        ty, py = divmod((oy + vofs) % (32 * TILE), TILE)
        for tx in range((width + TILE - 1) // TILE):
            col = (tx * TILE + hofs) // TILE
            blk, c = divmod(col, 32)
            off = (blk % blocks) * 0x800 + (ty * 32 + c % 32) * 2
            e = int.from_bytes(tilemap[off:off + 2], "little")
            idx, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
            if idx * 64 + 64 > len(tiles):
                raise ValueError(f"{gfx_dir}/terrain.bin: tile {idx} out of range")
            colors = pal[(bank - 2) * 16:(bank - 1) * 16] if bank >= 2 else textbox[bank * 16:(bank + 1) * 16]
            for x in range(TILE):
                ox = tx * TILE + x
                if ox >= width:
                    break
                sx = ox + hofs
                gx = TILE - 1 - sx % TILE if hf else sx % TILE
                gy = TILE - 1 - py if vf else py
                pi = tiles[idx * 64 + gy * TILE + gx]
                # BG palette index 0 is transparent: below the message box
                # frame that shows the (black) battle backdrop.
                r, g, b = colors[pi] if pi else (0, 0, 0)
                o = (oy * width + ox) * 4
                out[o:o + 4] = bytes((r, g, b, 255))
    return bytes(out)


def extract_battle_terrain(ref: Path, out_root: Path) -> None:
    """Compose every battle background screen -> assets/battle_terrain/.

    One `BATTLE_ASSET_W` x `BATTLE_ASSET_H` RGBA frame per BATTLE_TERRAIN_*
    constant — the 240x160 view the ROM shows with BG3 scrolled to 0,0 plus
    `BATTLE_MARGIN` pixels of the map's real neighbouring columns on either side
    (M881) and `BATTLE_VMARGIN` rows of its real rows above and below it
    (M1034) — plus index.json naming the files.
    """
    dest = out_root / "battle_terrain"
    dest.mkdir(parents=True, exist_ok=True)
    index = {}
    for name, gfx_dir, pal_rel in BATTLE_TERRAINS:
        dest.joinpath(f"{name}.bin").write_bytes(
            compose_battle_bg(ref, gfx_dir, pal_rel, BATTLE_ASSET_W, -BATTLE_MARGIN,
                              BATTLE_ASSET_H, -BATTLE_VMARGIN)
        )
        index[name] = {
            "file": f"{name}.bin",
            "width": BATTLE_ASSET_W,
            "height": BATTLE_ASSET_H,
            "tiles": gfx_dir,
            "palette": pal_rel,
        }
    (dest / "index.json").write_text(json.dumps({"terrains": index}, indent=1) + "\n")


def extract_trainer_pics(ref: Path, out_root: Path) -> None:
    """Trainer battle portraits -> assets/trainer_pics/<file>.bin (64x64 RGBA).

    The mapping is gTrainers[].trainerPic -> gTrainerFrontPicTable
    (src/data/trainer_graphics/front_pic_tables.h) -> INCBIN path
    (src/data/graphics/trainers.h). Palette index 0 is transparent, like every
    other object sprite.
    """
    import re as _re

    tables = (ref / "src" / "data" / "trainer_graphics" / "front_pic_tables.h").read_text()
    graphics = (ref / "src" / "data" / "graphics" / "trainers.h").read_text()
    symbols = {
        m.group(1): m.group(2)
        for m in _re.finditer(
            r'(gTrainerFrontPic_\w+)\[\]\s*=\s*INCBIN_U32\("([^"]+)"\)', graphics
        )
    }
    dest = out_root / "trainer_pics"
    dest.mkdir(parents=True, exist_ok=True)
    index, written = {}, {}
    for m in _re.finditer(r"TRAINER_SPRITE\((\w+),\s*(gTrainerFrontPic_\w+),\s*(0x[0-9A-Fa-f]+)\)", tables):
        pic, sym = f"TRAINER_PIC_{m.group(1)}", m.group(2)
        if sym not in symbols:
            raise KeyError(f"{pic}: no INCBIN for {sym}")
        png_rel = symbols[sym].removesuffix(".4bpp.lz") + ".png"
        stem = Path(png_rel).stem
        if stem not in written:
            img = Image.open(ref / png_rel)
            if img.mode != "P":
                raise ValueError(f"{png_rel}: expected indexed PNG")
            dest.joinpath(f"{stem}.bin").write_bytes(indexed_png_to_rgba(img))
            written[stem] = {
                "file": f"{stem}.bin",
                "width": img.width,
                "height": img.height,
                "size": m.group(3),
            }
        index[pic] = written[stem]
    (dest / "index.json").write_text(json.dumps({"pics": index}, indent=1) + "\n")


# graphics/battle_interface/healthbox_elements.png is one sheet of 8x8 tiles
# (40 per row). src/battle_interface.c names the strips by tile index:
#   HP bar elements are 9 tiles — tile k is one bar tile filled k pixels from
#   the left (HP bars are 48px = 6 tiles wide), status icons are 3 tiles.
BATTLE_IFACE_ELEMENTS = [
    ("hp_bar_hp_text", 1, 2),
    ("hp_bar_green", 3, 9),
    ("exp_bar", 12, 9),
    ("status_psn", 21, 3),
    ("status_par", 24, 3),
    ("status_slp", 27, 3),
    ("status_frz", 30, 3),
    ("status_brn", 33, 3),
    ("hp_bar_yellow", 47, 9),
    ("hp_bar_red", 56, 9),
    ("hp_bar_left_border", 65, 1),
    # The party-summary ball, four 8x8 frames: plain, empty slot, statused,
    # fainted (CreatePartyStatusSummarySprites adds 0..3 to the tile number).
    ("ball_party_summary", 66, 4),
    # The "already caught" ball stamped into the foe's healthbar strip
    # (TryAddPokeballIconToHealthbox).
    ("ball_caught", 70, 1),
]


def extract_battle_entry(ref: Path, out_root: Path) -> None:
    """Original BG1 entry tiles/maps and the degree sine table, without RGBA conversion."""
    dest = out_root / "battle_entry"
    dest.mkdir(parents=True, exist_ok=True)
    for name in ("grass", "longgrass", "sand", "underwater", "water", "pond", "mountain", "cave", "building"):
        source = ref / "graphics/battle_terrain" / name
        image = Image.open(source / "anim.png")
        # Existing UI exporter stores the opposite nibble order. Hardware
        # BG VRAM needs the left pixel in the low nibble.
        tiles = bytes((b >> 4) | ((b & 15) << 4) for b in _png_4bpp_tiles(image))
        (dest / (name + ".4bpp")).write_bytes(tiles)
        (dest / (name + ".bin")).write_bytes((source / "anim.bin").read_bytes())
    source = (ref / "src/trig.c").read_text().split("const s16 gSineDegreeTable[]", 1)[1].split("};", 1)[0]
    values = [int(float(v) * 4096) for v in re.findall(r"Q_4_12\(([^)]+)\)", source)]
    assert len(values) == 180
    (dest / "sine_degrees.u16le").write_bytes(b"".join(v.to_bytes(2, "little") for v in values))


def extract_battle_opening(ref: Path, out_root: Path) -> None:
    """Native trainer identity/coordinates and non-link opening texts."""
    tables = (ref / "src/data/trainer_graphics/front_pic_tables.h").read_text()
    graphics = (ref / "src/data/graphics/trainers.h").read_text()
    constants = (ref / "include/constants/trainers.h").read_text()
    ids = {name: int(value) for name, value in re.findall(
        r"^#define\s+(TRAINER_PIC_\w+)\s+(\d+)\s*$", constants, re.M)}
    sizes = [int(value) for value in re.findall(r"\.size\s*=\s*(\d+)", tables.split("};", 1)[0])]
    symbols = dict(re.findall(r'(gTrainerFrontPic_\w+)\[\]\s*=\s*INCBIN_U32\("([^"]+)"\)', graphics))
    trainers = {}
    for suffix, symbol in re.findall(r"TRAINER_SPRITE\((\w+),\s*(gTrainerFrontPic_\w+),", tables):
        name = "TRAINER_PIC_" + suffix
        ident = ids[name]
        stem = Path(symbols[symbol]).name.removesuffix("_front_pic.4bpp.lz")
        trainers[name] = {"id": ident, "key": "trainer_front/" + stem, "size": sizes[ident]}
    dest = out_root / "battle_sendout_native"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "trainers.json").write_text(json.dumps(trainers, sort_keys=True, indent=1) + "\n")

    # Trainer Tower uses facility IDs rather than either of the trainer IDs.
    # Keep the retail (non-BUGFIX) lookup, not a guessed symbolic-name match.
    lookups = (ref / "src/data/pokemon/trainer_class_lookups.h").read_text()
    lookups = re.sub(r"#ifdef BUGFIX\n.*?#else\n(.*?)#endif", r"\1", lookups, flags=re.S)
    pictures = dict(re.findall(r"\[FACILITY_CLASS_(\w+)\]\s*=\s*(TRAINER_PIC_\w+)", lookups))
    classes = dict(re.findall(r"\[FACILITY_CLASS_(\w+)\]\s*=\s*(TRAINER_CLASS_\w+)", lookups))
    labels = dict(re.findall(r'\[(TRAINER_CLASS_\w+)\]\s*=\s*_\("([^"]*)"\)',
                            (ref / "src/data/text/trainer_class_names.h").read_text()))
    facility_ids = {name: int(value) for name, value in re.findall(
        r"^#define\s+FACILITY_CLASS_(\w+)\s+(\d+)\s*$", constants, re.M)}
    appearances = {key: {"id": facility_ids[key], "picture": picture, "class_display": labels[classes[key]]}
                   for key, picture in pictures.items()}
    assert all(row["picture"] in trainers for row in appearances.values())
    (out_root / "trainer_tower_appearance.json").write_text(json.dumps(appearances, sort_keys=True, indent=1) + "\n")

    extract_battle_native_text(ref, out_root)


def extract_battle_native_text(ref: Path, out_root: Path) -> None:
    """Original battle strings, preserving placeholders and printer controls."""
    charmap = {}
    for line in (ref / "charmap.txt").read_text().splitlines():
        match = re.match(r"^'((?:\\.|[^'\\])*)'\s*=\s*([0-9A-Fa-f ]+)", line)
        if match:
            charmap[match[1].replace("\\'", "'")] = bytes(int(b, 16) for b in match[2].split())
            continue
        match = re.match(r"^([A-Z_][A-Z_0-9]*)\s*=\s*([0-9A-Fa-f ]+)", line)
        if match:
            charmap[match[1]] = bytes(int(b, 16) for b in match[2].split())
    source = (ref / "src/battle_message.c").read_text()
    dest = out_root / "battle_native_text"
    dest.mkdir(parents=True, exist_ok=True)
    for output, label in [("intro_trainer", "sText_Trainer1WantsToBattle"),
                          ("intro_wild", "sText_WildPkmnAppeared"),
                          ("intro_ghost_concealed", "sText_GhostAppearedCantId"),
                          ("intro_ghost", "sText_TheGhostAppeared"),
                          ("ghost_unveiled", "sText_SilphScopeUnveil"),
                          ("ghost_marowak", "sText_TheGhostWas"),
                          ("ghost_scared", "sText_TooScaredToMove"),
                          ("ghost_get_out", "sText_GetOutGetOut"),
                          ("escape_speed", "sText_GotAwaySafely"),
                          ("escape_item", "sText_PkmnFledUsingIts"),
                          ("escape_ability", "sText_PkmnFledUsing"),
                          ("escape_forbidden", "sText_CantEscape"),
                          ("escape_prevented", "sText_PreventsEscape"),
                          ("escape_trainer", "sText_NoRunningFromTrainers"),
                          ("escape_tutorial", "sText_DontLeaveBirch"),
                          ("escape_opponent", "sText_WildPkmnFled"),
                          ("escape_opponent_failed", "sText_AttackerCantEscape"),
                          ("oak_no_running", "gText_OakNoRunningFromATrainer"),
                          ("learn_intro", "sText_TryToLearnMove1"),
                          ("learn_full", "sText_TryToLearnMove2"),
                          ("learn_replace", "sText_TryToLearnMove3"),
                          ("learn_stop", "sText_StopLearningMove"),
                          ("learn_hm", "sText_HMMovesCantBeForgotten"),
                          ("learn_poof", "sText_123Poof"),
                          ("learn_forgot", "sText_PkmnForgotMove"),
                          ("learn_and", "sText_AndEllipsis"),
                          ("learn_learned", "sText_PkmnLearnedMove"),
                          ("learn_declined", "sText_DidNotLearnMove"),
                          ("go_opponent_single", "sText_Trainer1SentOutPkmn"),
                          ("go_player_double", "sText_GoTwoPkmn"),
                          ("go_opponent_double", "sText_Trainer1SentOutTwoPkmn")]:
        literal = re.search(r"(?:static )?const u8 " + label + r'\[\] = _\("(.*?)"\);', source)[1]
        raw = bytearray()
        for token in re.findall(r"\{[^}]+\}|\\.|.", literal):
            if token.startswith("{"):
                name, *args = token[1:-1].split()
                raw += charmap[name]
                if name == "PLAY_SE":
                    assert len(args) == 1
                    sounds = (ref / "include/constants/songs.h").read_text()
                    sound = int(re.search(r"^#define\s+" + args[0] + r"\s+(\d+)", sounds, re.M)[1])
                    raw += sound.to_bytes(2, "little")
                else:
                    raw += bytes(int(value) for value in args)
            else:
                raw += charmap[token]
        raw += b"\xff"
        (dest / (output + ".bin")).write_bytes(raw)


def extract_trainer_back_pics(ref: Path, out_root: Path) -> None:
    """The player's battle back pictures -> assets/trainer_back_pics/<file>.bin.

    `gTrainerBackPicTable` (src/data/trainer_graphics/back_pic_tables.h) holds
    the six 64x320 sheets (five stacked 64x64 frames: the idle plus the throw
    animation — `sAnimCmd_Red_1` = `FRAME(1, 20) FRAME(2, 6) FRAME(3, 6)
    FRAME(4, 24) FRAME(0, 1)`); the whole sheet is exported so the throw's own
    frames come along. The player's own pic is Red/Leaf by gender
    (`trainerPicId = gSaveBlock2Ptr->playerGender`), placed at the
    single-battle sprite centre (80, 80) — art top-left (48, 48), which the
    ROM's own intro frame confirms pixel-for-pixel (docs/regression-m412).
    """
    src = ref / "graphics" / "trainers" / "back_pics"
    dest = out_root / "trainer_back_pics"
    dest.mkdir(parents=True, exist_ok=True)
    for name, png in (("red", "red_back_pic.png"), ("leaf", "leaf_back_pic.png"), ("old_man", "old_man_back_pic.png")):
        img = Image.open(src / png)
        if img.mode != "P":
            raise ValueError(f"{png}: expected indexed PNG")
        pal = img.getpalette() or []
        px = img.tobytes()
        out = bytearray()
        for y in range(img.height):
            for x in range(64):
                pi = px[y * img.width + x]
                if pi:
                    out += bytes((pal[pi * 3], pal[pi * 3 + 1], pal[pi * 3 + 2], 255))
                else:
                    out += bytes(4)
        (dest / f"{name}_back_pic.bin").write_bytes(bytes(out))


def extract_learn_move(ref: Path, out_root: Path) -> None:
    """The move-relearner / learn-move screen -> assets/learn_move/.

      bg_tiles.bin   the 16x2-tile 4bpp sheet (learn_move.png, row-major nibbles)
      bg_pal.bin     its palette as RGBA (the same 16 colours `gMoveRelearner_Pal`
                     loads at BG_PLT_ID(0))
      bg_map.bin     the screen's 32x32 u16 tilemap (learn_move.bin, verbatim)

    The screen is a BG tilemap screen like the summary's: the tilemap carries the
    panels' plates and the code prints the move list, the info values and the
    message over it (src/learn_move.c).
    """
    src = ref / "graphics" / "interface"
    dest = out_root / "learn_move"
    dest.mkdir(parents=True, exist_ok=True)

    img = Image.open(src / "learn_move.png")
    if img.mode != "P":
        raise ValueError("learn_move.png: expected indexed PNG")
    pal = img.getpalette() or []
    (dest / "bg_pal.bin").write_bytes(
        bytes(c for i in range(len(pal) // 3) for c in (*pal[i * 3 : i * 3 + 3], 255))
    )
    pixels = img.load()
    tiles = bytearray()
    for ty in range(img.height // TILE):
        for tx in range(img.width // TILE):
            for y in range(TILE):
                for x in range(TILE):
                    tiles.append(pixels[tx * TILE + x, ty * TILE + y] & 0xF)
    (dest / "bg_tiles.bin").write_bytes(bytes(tiles))
    shutil.copyfile(src / "learn_move.bin", dest / "bg_map.bin")

    # The list's scroll indicators ride the screen's own sprite sheet
    # (`sLearnMoveInterfaceSpritesTiles` / `…Palette`,
    # graphics/learn_move/interface_sprites.{png,gbapal}): 12 8x8 tiles, the
    # down arrow at tiles 4-5 and the up arrow at 6-7 (`sAnimCmd_ScrollIndicatorDown`
    # / `…Up`'s ANIMCMD_FRAME(4 / 6) on an 16x8 sprite).
    sprites = Image.open(ref / "graphics" / "learn_move" / "interface_sprites.png")
    if sprites.mode != "P":
        raise ValueError("interface_sprites.png: expected indexed PNG")
    # The checkout carries no `interface_sprites.gbapal` (the build generates
    # it from the PNG), so the palette comes from the picture itself — the
    # same fallback the bag screen uses.
    spal = sprites.getpalette() or []
    (dest / "sprite_pal.bin").write_bytes(
        bytes(c for i in range(len(spal) // 3) for c in (*spal[i * 3 : i * 3 + 3], 255))
    )
    spx = sprites.load()
    stiles = bytearray()
    for ty in range(sprites.height // TILE):
        for tx in range(sprites.width // TILE):
            for y in range(TILE):
                for x in range(TILE):
                    stiles.append(spx[tx * TILE + x, ty * TILE + y] & 0xF)
    (dest / "sprite_tiles.bin").write_bytes(bytes(stiles))


def extract_bag_swap(ref: Path, out_root: Path) -> None:
    """The item menus' swap line (graphics/interface/bag_swap.png +
    `gBagSwapSpriteSheet` / `gBagSwapSpritePalette`): the sheet is two 16x16
    cells — the left cap (`ANIM_SWAP_LINE_START`, h-flipped for the right cap)
    and the plain middle segment (`ANIM_SWAP_LINE_MID`) — nine of which
    `CreateSwapLine` lays across the list. -> assets/interface/bag_swap.bin,
    two 16x16 RGBA frames (cap, middle)."""
    img = Image.open(ref / "graphics" / "interface" / "bag_swap.png")
    if img.mode != "P":
        raise ValueError("bag_swap.png: expected indexed PNG")
    pal = img.getpalette() or []
    px = img.load()
    dest = out_root / "interface"
    dest.mkdir(parents=True, exist_ok=True)
    blob = bytearray()
    for cell in (0, 16):
        frame = bytearray(16 * 16 * 4)
        for y in range(16):
            for x in range(16):
                pi = px[x, cell + y] & 15
                if pi == 0:
                    continue
                r, g, b = pal[pi * 3 : pi * 3 + 3]
                o = (y * 16 + x) * 4
                frame[o : o + 4] = bytes((r, g, b, 255))
        blob += frame
    (dest / "bag_swap.bin").write_bytes(bytes(blob))
    print(f"bag_swap: {len(blob)} bytes")


def extract_red_arrow(ref: Path, out_root: Path) -> None:
    """The list menus' red-arrow cursor (`sRedArrowGfx` / `sRedArrowPal`,
    graphics/interface/red_arrow.png + red_arrow.pal): one 16x16 cell the
    `LISTFIELD_CURSORKIND` 1 cursor draws at its row — the item PC's move mode
    (`ListMenuAddRedArrowCursorObject`). -> assets/interface/red_arrow.bin,
    one 16x16 RGBA frame."""
    img = Image.open(ref / "graphics" / "interface" / "red_arrow.png")
    if img.mode != "P":
        raise ValueError("red_arrow.png: expected indexed PNG")
    pal = img.getpalette() or []
    px = img.load()
    dest = out_root / "interface"
    dest.mkdir(parents=True, exist_ok=True)
    frame = bytearray(16 * 16 * 4)
    for y in range(16):
        for x in range(16):
            pi = px[x, y] & 15
            if pi == 0:
                continue
            r, g, b = pal[pi * 3 : pi * 3 + 3]
            o = (y * 16 + x) * 4
            frame[o : o + 4] = bytes((r, g, b, 255))
    (dest / "red_arrow.bin").write_bytes(bytes(frame))
    print(f"red_arrow: {len(frame)} bytes")


def _png_4bpp(img: "Image.Image") -> bytes:
    """A 4bpp indexed PNG as the GBA stores it: 8 px per 4 bytes, the
    leftmost pixel in the high nibble."""
    if img.mode != "P":
        raise ValueError(f"{img.filename}: expected indexed PNG")
    px = img.load()
    out = bytearray()
    for y in range(img.height):
        for x0 in range(0, img.width, 2):
            hi = px[x0, y] & 15
            lo = px[x0 + 1, y] & 15 if x0 + 1 < img.width else 0
            out.append((hi << 4) | lo)
    return bytes(out)



def extract_museum_fossil_pics(ref: Path, out_root: Path) -> None:
    """The Pewter Museum's fossil pictures -> assets/script_menu/.

      aerodactyl_fossil.bin  `sMuseumAerodactylSprTiles`
                             (graphics/script_menu/aerodactyl_fossil.png,
                             64x64 = 512 bytes of 4bpp).
      kabutops_fossil.bin    the Kabutops twin.
      fossil_pal.bin         the two PNGs' own 16-colour palettes, GBA-expanded
                             the same way the window frames' are.

    `OpenMuseumFossilPic` (src/script_menu.c:1151-1177) loads one of the two by
    `gSpecialVar_0x8004`, then `CloseMuseumFossilPic` takes it down; the two
    bg events in PewterCity_Museum_1F are the callers.
    """
    dest = out_root / "script_menu"
    dest.mkdir(parents=True, exist_ok=True)
    pal = bytearray()
    for name in ("aerodactyl", "kabutops"):
        img = Image.open(ref / "graphics" / "script_menu" / f"{name}_fossil.png")
        (dest / f"{name}_fossil.bin").write_bytes(_png_4bpp(img))
        colours = img.getpalette()
        for i in range(16):
            for c in range(3):
                v5 = colours[i * 3 + c] >> 3
                pal.append((v5 << 3) | (v5 >> 2))
    (dest / "fossil_pal.bin").write_bytes(bytes(pal))

def extract_text_window(ref: Path, out_root: Path) -> None:
    """The field dialogue box's own furniture -> assets/text_window/.

      frame.bin   the DLG window's `menu_message` tiles
                  (`gMenuMessageWindow_Gfx`, src/new_menu_helpers.c:23 —
                  graphics/text_window/menu_message.png, 48x24 = 18 8x8 4bpp
                  tiles). `WindowFunc_DrawDialogueFrame`
                  (src/new_menu_helpers.c:520) composes the box out of tiles
                  0..13 and their vertical flips: two 3x3 rounded corners at
                  either end of a full-width bar, mirrored top and bottom.
                  The indices are the box palette's — `GetTextWindowPalette(0)`
                  = graphics/text_window/stdpal_0.pal, the port's
                  `text_codes::WINDOW_PALETTE`.
      signpost.bin  the same box as a *signpost* plaque (`gSignpostWindow_Gfx`,
                   src/text_window_graphics.c:4 — graphics/text_window/
                   signpost.png, 40x32 = 20 8x8 4bpp tiles), which
                   `LoadSignpostWindowFrameGfx` (:712) loads instead when
                   `IsMsgSignpost()` is set — the player pressed A facing a
                   sign metatile (src/field_control_avatar.c:509). Colours are
                   `GetTextWindowPalette(1)` = stdpal_1, the port's
                   `text_codes::SIGNPOST_PALETTE`.
      down_arrows.bin  the printer's waiting cursor (`sDownArrowTiles`,
                  src/text.c:31 — graphics/fonts/down_arrows.png, 128x16 = 8
                  16x16 4bpp cells). `TextPrinterDrawDownArrow` (src/text.c:471)
                  blits a 10x12 rect at source x = `sDownArrowYCoords[idx]`
                  (0, 16, 32, 16 — src/text.c:35) to the printer's pen, so the
                  four phases are the cells at x = 0, 16 and 32.
      down_arrow_3.bin / down_arrow_4.bin
                  the text-cursor *sprite*'s two sheets (`sDoubleArrowTiles1/2`,
                  src/text.c:32-33 — graphics/fonts/down_arrow_3.png and
                  down_arrow_4.png, one 16x16 4bpp cell each).
                  `CreateTextCursorSprite` (:1313-1323) loads
                  `sSpriteSheets_TextCursor[sheetId & 1]`, and all three call
                  sites in the reference pass sheetId 0 (oak_speech.c:779 the
                  Controls Guide, :968 the Pikachu page, field_specials.c:2488
                  the braille slab) — **down_arrow_4 is never loaded**. Its
                  colours are `gStandardMenuPalette` (src/new_menu_helpers.c:25)
                  = the port's `text_codes::WINDOW_PALETTE`; the *shape* differs
                  from the printer's `down_arrows` cells: this arrow sits on
                  rows 3-8 of the 16x16 cell (the printer's 10x12 rects carry
                  their own bob), and the sprite's `y2` is what moves it.
      std.bin     the *standard* window tiles (`gStdTextWindow_Gfx`,
                  src/text_window_graphics.c:31 — graphics/text_window/std.png,
                  24x24 = 9 8x8 4bpp tiles). `LoadStdWindowTiles` (:690) loads
                  them for the map-name popup, whose frame is
                  `DrawTextBorderOuter` over this art: two transparent pixels,
                  two dark rings, one light ring, then the field — the popup's
                  palette is `GetTextWindowPalette(3)` = stdpal_3, whose 13 and
                  11 are the dark/light rings (M628).
    """
    dest = out_root / "text_window"
    dest.mkdir(parents=True, exist_ok=True)
    frame = _png_4bpp(Image.open(ref / "graphics" / "text_window" / "menu_message.png"))
    (dest / "frame.bin").write_bytes(frame)
    signpost = _png_4bpp(Image.open(ref / "graphics" / "text_window" / "signpost.png"))
    (dest / "signpost.bin").write_bytes(signpost)
    arrows = _png_4bpp(Image.open(ref / "graphics" / "fonts" / "down_arrows.png"))
    (dest / "down_arrows.bin").write_bytes(arrows)
    # The text-cursor sprite's two sheets (see the docstring): 16x16 4bpp,
    # one cell each. Sheet 1 is never loaded by the reference but is stored so
    # the pair stays together.
    for name in ("down_arrow_3", "down_arrow_4"):
        cursor = _png_4bpp(Image.open(ref / "graphics" / "fonts" / f"{name}.png"))
        (dest / f"{name}.bin").write_bytes(cursor)
    std = _png_4bpp(Image.open(ref / "graphics" / "text_window" / "std.png"))
    (dest / "std.bin").write_bytes(std)
    # The player's ten frame designs (`gUserFrames`, src/text_window_graphics.c:42):
    # type1.png … type10.png, each a 24x24 rounded box that `DrawTextBorderOuter`
    # lays out as a 3x3 tile set. All ten carry the *same* palette in their PNGs
    # (`typeN.gbapal`, the frame half of the window palette), so only the tiles
    # need storing — the palette is emitted as a const.
    user = b"".join(
        _png_4bpp(Image.open(ref / "graphics" / "text_window" / f"type{n}.png"))
        for n in range(1, 11))
    (dest / "user_frames.bin").write_bytes(user)
    # Each design's own palette (`typeN.gbapal`), as the GBA hands it back:
    # the PNG's 8-bit channels are the 5-bit ones (gbagfx's own approximation),
    # and the port draws the values the hardware would expand them to (the
    # `WINDOW_PALETTE` convention, docs/regression-m605). Type 1's is the
    # window palette's frame half; the later ones recolour it (type 10 is the
    # pink set), so all ten are stored — 16 colours each.
    pal = bytearray()
    for n in range(1, 11):
        pal_img = Image.open(ref / "graphics" / "text_window" / f"type{n}.png").getpalette()
        for i in range(16):
            for c in range(3):
                v5 = pal_img[i * 3 + c] >> 3
                pal.append((v5 << 3) | (v5 >> 2))
    (dest / "user_frame_pal.bin").write_bytes(bytes(pal))
    print(f"text_window: frame {len(frame)}, signpost {len(signpost)}, "
          f"arrows {len(arrows)}, std {len(std)}, user frames {len(user)} bytes")


# The top menu's sixteen category icons, in the order `ICON_NAMES` lists them
# in pokedex_gen.rs: the fourteen selectable modes as `sTopMenuSelectionIconGfxPtrs`
# (src/pokedex_screen.c:437) orders them — the AtoZ row drawn from
# `cat_icon_abc.png` — then the selection cursor's Cancel icon and the
# QuestionMark placeholder.
POKEDEX_ICONS = [
    "grassland", "forest", "waters_edge", "sea", "cave", "mountain",
    "rough_terrain", "urban", "rare", "numerical", "abc", "type",
    "lightest", "smallest", "cancel", "qmark",
]


def extract_pokedex(ref: Path, out_root: Path) -> None:
    """The Pokédex screens' background art -> assets/pokedex/.

      dex_tiles.bin  `sKantoDexTiles`, the 32 8x8 tiles
                 (graphics/pokedex/kanto_dex_bgtiles.png, stacked vertically)
                 that every dex screen's four BG layers are filled from — the
                 table of contents is literally three rectangles
                 (`FillBgTilemapBufferRect`, src/pokedex_screen.c:928-933:
                 BG3 all tile 1, BG2/BG1 tile 0, BG0 rows 0-1 and 18-19 tile 3
                 and rows 2-17 tile 0).
      dex_pal.bin  `sKantoDexPalette` (`kanto_dex_bgpals.pal`, 16 palettes of
                 16 colours) as the GBA hands it back.
      icons.bin  the top menu's sixteen category icons as raw 4bpp: 64x48 =
                 1536 bytes each, stacked in `sTopMenuSelectionIconGfxPtrs`
                 order (src/pokedex_screen.c:437) — `sTopMenuIconTiles_Grassland`
                 … `sTopMenuIconTiles_Smallest` plus the AtoZ pair
                 `gDexScreen_TopMenuIconTiles_AtoZ` (cat_icon_abc.png) — with
                 the Cancel cursor (`sTopMenuSelectionIconTiles_Cancel`) and
                 the QuestionMark placeholder (`sTopMenuIconTiles_QuestionMark`)
                 last, matching `ICON_NAMES` (graphics/pokedex/cat_icon_*.png).
      icons_pal.bin  those icons' own palettes (`sTopMenuIconPals_*`, 16
                 colours each), same order, as the GBA hands them back.
    The tiles' *use* was read off the ROM's own frame: matching each 8x8 cell
    of it against (tile, palette, flips) reproduces the screen exactly
    (docs/regression-m658).
    """
    dest = out_root / "pokedex"
    dest.mkdir(parents=True, exist_ok=True)
    tiles = _png_4bpp(Image.open(ref / "graphics" / "pokedex" / "kanto_dex_bgtiles.png"))
    (dest / "dex_tiles.bin").write_bytes(tiles)
    raw = (ref / "graphics" / "pokedex" / "kanto_dex_bgpals.pal").read_text().split()
    if raw[0] != "JASC-PAL":
        raise ValueError("kanto_dex_bgpals.pal: expected JASC-PAL")
    count = int(raw[2])
    vals = [int(v) for v in raw[3:3 + count * 3]]
    pal = bytearray()
    for i in range(count):
        for c in range(3):
            v5 = vals[i * 3 + c] >> 3
            pal.append((v5 << 3) | (v5 >> 2))
    (dest / "dex_pal.bin").write_bytes(bytes(pal))
    # Every icon is its own little picture with its own palette, so both are
    # stacked — the port's `mode_icon` slices the blob by mode. The palette is
    # the PNG's own colour map (the `.gbapal` the Makefile's `%.gbapal: %.png`
    # rule derives from it), expanded the way the hardware does.
    icons = bytearray()
    icons_pal = bytearray()
    for name in POKEDEX_ICONS:
        img = Image.open(ref / "graphics" / "pokedex" / f"cat_icon_{name}.png")
        icons += _png_4bpp(img)
        cmap = img.getpalette()
        for i in range(16):
            for c in range(3):
                v5 = cmap[i * 3 + c] >> 3
                icons_pal.append((v5 << 3) | (v5 >> 2))
    # The habitat page's own three pieces (M669):
    #
    #   map_kanto.bin  `sTilemap_AreaMap_Kanto` (graphics/pokedex/map_kanto.png,
    #                  96x72 = 12x9 tiles) copied straight into the map
    #                  window, drawn with the Kanto dex palette's bank 0.
    #   area_markers.bin  `sMarkerTiles`: the seven marker shapes
    #                  (graphics/pokedex/area_markers/marker_{0..6}.png)
    #                  concatenated in `sSubsprites` order — 8x8, 16x8, 8x16,
    #                  32x16, 16x32, 32x16, 16x32 = 37 tiles = 0x4A0 bytes,
    #                  the ROM's own `spriteSheet.size`. Only their shapes
    #                  matter: the markers are an *object window* whose colour
    #                  comes from BG1 (see the notes).
    #   wide_ellipse.bin  `sBlitTiles_WideEllipse` (blit_wide_ellipse.png,
    #                  88x16) — the white ellipse the AREA UNKNOWN text sits
    #                  in. The source is a grayscale PNG; its three tones map
    #                  to the dex palette's slots 5 / 3 / 0, read off the
    #                  reference frame (docs/regression-m669): the body is
    #                  white, the outline the text's own cream slot, and the
    #                  corners are index 0, i.e. the map shows through.
    # The category pages' own three pieces (M671):
    #
    #   page_icon_tilemap.bin  `sCategoryPageIconWindowBg`
    #                 (graphics/pokedex/page_icon_tilemap.bin, 64 u16 = an 8x8
    #                 tilemap): the rounded plate each of the four slots draws
    #                 into BG3, its tiles taken from `sKantoDexTiles` and its
    #                 palette bank swapped to `slot + 5`.
    #   mini_page.bin  `sCategoryMonInfoBgTiles`
    #                 (graphics/pokedex/mini_page.png, 64x40 = 8x5 tiles): the
    #                 name plate's own background, which the info window is
    #                 filled with.
    #   cursor_pals.bin  `sDexScreen_CategoryCursorPals` (12 RGB entries, as
    #                 the GBA hands them back): the plate palette's two
    #                 overwritten slots — entry 2 is the plate's fill (the
    #                 pulsing colour while a slot is selected) and entry 8 its
    #                 second tone.
    #   selector_outline.bin  `sSelectorOutlineGfx`
    #                 (graphics/interface/selector_outline.png, 24x24 = 8
    #                 used tiles) + red_arrow.pal (the same palette the list
    #                 menus' arrows load): the red outline cursor
    #                 (`ListMenuAddRedOutlineCursorObject`, cursorKind 0) the
    #                 habitat pages draw around their selected slot.
    (dest / "selector_outline.bin").write_bytes(
        _png_4bpp(Image.open(ref / "graphics" / "interface" / "selector_outline.png")))
    #   caught_marker.bin  `sDexScreen_CaughtIcon`
    #                 (graphics/pokedex/caught_marker.png, 12x12 4bpp): the
    #                 ball the category page's name plates blit (its top-left
    #                 8x8) — *with the dex palette*, unlike the list rows'
    #                 `BlitMenuInfoIcon` copy.
    (dest / "caught_marker.bin").write_bytes(
        _png_4bpp(Image.open(ref / "graphics" / "pokedex" / "caught_marker.png")))
    (dest / "page_icon_tilemap.bin").write_bytes(
        (ref / "graphics" / "pokedex" / "page_icon_tilemap.bin").read_bytes())
    (dest / "mini_page.bin").write_bytes(
        _png_4bpp(Image.open(ref / "graphics" / "pokedex" / "mini_page.png")))
    cursor_src = (ref / "src" / "pokedex_screen.c").read_text()
    seg = cursor_src.split("sDexScreen_CategoryCursorPals[] = {")[1].split("};")[0]
    pals = bytearray()
    for m in __import__("re").finditer(r"RGB\((\d+),\s*(\d+),\s*(\d+)\)", seg):
        for v in m.groups():
            v5 = int(v)
            pals.append((v5 << 3) | (v5 >> 2))
    (dest / "cursor_pals.bin").write_bytes(bytes(pals))
    print(f"pokedex: page icon tilemap {64 * 2} bytes, mini page {8 * 5 * 32}, "
          f"cursor pals {len(pals)} bytes")
    (dest / "map_kanto.bin").write_bytes(
        _png_4bpp(Image.open(ref / "graphics" / "pokedex" / "map_kanto.png")))
    markers = bytearray()
    for i in range(7):
        img = Image.open(ref / "graphics" / "pokedex" / "area_markers" / f"marker_{i}.png")
        if img.mode != "P":
            raise ValueError(f"marker_{i}.png: expected indexed PNG")
        markers += _png_4bpp(img)
    (dest / "area_markers.bin").write_bytes(bytes(markers))
    ellipse = Image.open(ref / "graphics" / "pokedex" / "blit_wide_ellipse.png")
    if ellipse.mode != "L":
        raise ValueError("blit_wide_ellipse.png: expected grayscale")
    gray_to_slot = {170: 5, 204: 3, 255: 0}
    ep = ellipse.load()
    out = bytearray()
    for y in range(ellipse.height):
        for x0 in range(0, ellipse.width, 2):
            hi = gray_to_slot[ep[x0, y]]
            lo = gray_to_slot[ep[x0 + 1, y]]
            out.append((hi << 4) | lo)
    (dest / "wide_ellipse.bin").write_bytes(bytes(out))
    print(f"pokedex: map {96 * 72 // 2} bytes, markers {len(markers)}, "
          f"ellipse {len(out)} bytes")
    (dest / "icons.bin").write_bytes(bytes(icons))
    (dest / "icons_pal.bin").write_bytes(bytes(icons_pal))
    print(f"pokedex: tiles {len(tiles)}, pal {len(pal)} bytes, "
          f"icons {len(icons)}, icon pals {len(icons_pal)} bytes")


def extract_player_field_move(ref: Path, out_root: Path) -> None:
    """The player's own field-move art -> assets/sprites/.

    `player_field_move.bin` is the toss, `player_surf.bin` the riding avatar
    (`FLDEFF_USE_SURF`) and `surf_blob.bin` the foam it rides on.

    `sAnim_FieldMove` (src/data/object_events/object_event_anims.h:633-640) is
    `ANIMCMD_FRAME(0..3, 4)` then `ANIMCMD_FRAME(4, 8)` — the 24 frames the
    player holds while a field move is used (`MOVEMENT_ACTION_START_ANIM_IN_
    DIRECTION`, the toss the show-mon beat opens with). Its pictures are the
    first five of `graphics/object_events/pics/people/red_item.png` (144x32,
    the same 16x32 layout as `red_normal.png`), RGBA like every other sprite.
    """
    dest = out_root / "sprites"
    dest.mkdir(parents=True, exist_ok=True)
    # The sheet's first five 16x32 pictures, i.e. the PNG *cropped* to them —
    # the RGBA buffer is row-major, so its head is not a run of frames.
    img = Image.open(ref / "graphics" / "object_events" / "pics" / "people" / "red_item.png")
    (dest / "player_field_move.bin").write_bytes(indexed_png_to_rgba(img.crop((0, 0, 5 * 16, 32))))
    print(f"player_field_move: 5 frames of 16x32 ({(dest / 'player_field_move.bin').stat().st_size} bytes)")

    # Green's native pictures share the same frame order and palette encoding.
    for filename, output, frames in [("green_normal.png", "player_female", 9),
                                     ("green_item.png", "player_female_field_move", 5),
                                     ("green_surf_run.png", "player_female_surf", 3)]:
        image = Image.open(ref / "graphics/object_events/pics/people" / filename)
        (dest / (output + ".bin")).write_bytes(indexed_png_to_rgba(image.crop((0, 0, frames * 16, 32))))

    # The surfer and the water blob. The riding avatar
    # (`OBJ_EVENT_GFX_RED_SURF`) draws from `gObjectEventPic_RedSurfRun`, not
    # from `gObjectEventPic_RedSurf`: `sPicTable_RedSurf` (src/data/object_
    # events/object_event_pic_tables.h:71-84) is twelve entries over
    # red_surf_run.png's pictures 0,1,2 — `sAnimTable_RedGreenSurf`'s facing
    # pictures (south 0, north 1, west 2, east 2 flipped) and its get-on/off
    # ones (9/10/11, which that table maps to the *same* three, so the hop's
    # `ANIM_GET_ON_OFF_POKEMON_*` shows the riding picture).
    # red_surf.png carries `gObjectEventPic_RedSurf`, which nothing references.
    # Only those three pictures are kept. The blob is `gObjectEventPic_SurfBlob`
    # (graphics/object_events/pics/misc/surf_blob.png, 192x32 = six 32x32
    # pictures, `sPicTable_SurfBlob`'s six frames). Both ride the player's own
    # OBJ palette, and the PNGs carry it (`surf_blob.png`'s entry for entry).
    surf = indexed_png_to_rgba(
        Image.open(ref / "graphics" / "object_events" / "pics" / "people" / "red_surf_run.png")
        .crop((0, 0, 3 * 16, 32))
    )
    (dest / "player_surf.bin").write_bytes(surf)
    print(f"player_surf: 3 frames of 16x32 ({(dest / 'player_surf.bin').stat().st_size} bytes)")
    blob = indexed_png_to_rgba(
        Image.open(ref / "graphics" / "object_events" / "pics" / "misc" / "surf_blob.png")
    )
    (dest / "surf_blob.bin").write_bytes(blob)
    print(f"surf_blob: 6 frames of 32x32 ({(dest / 'surf_blob.bin').stat().st_size} bytes)")


def extract_field_effects(ref: Path, out_root: Path) -> None:
    """The Poké Center's healing animation art -> assets/field_effects/.

      pokecenter.bin  the glowing poké balls (`sPokeballGlow_Gfx`,
                  graphics/field_effects/pics/pokeball_glow.4bpp, 8x8 = 32
                  bytes) followed by the counter's monitor
                  (`sPokecenterMonitor_Gfx`, pokemoncenter_monitor.4bpp, 32x64
                  = four 32x16 frames of 0x100 bytes each — 1024 bytes).
                  `FldEff_PokecenterHeal` (src/field_effect.c:756-769) draws
                  up to six balls at (93,36)+`sPokeballCoordOffsets` one every
                  25 frames with `SE_BALL`, plus the monitor at (128,24)
                  (`CreatePokecenterMonitorSprite`, :1051) whose frames
                  flicker while the balls land.
      pokecenter.pal  the balls' palette (`sPokeballGlow_Pal`, the shared
                  palette tag 4103 the monitor borrows too), as the GBA hands
                  it back.

      hof_monitor.bin / hof_monitor.pal  the Hall of Fame record's own screen
                  (`sHofMonitor_Gfx`, graphics/field_effects/pics/hof_monitor
                  .4bpp, 16x64 = four 16x16 frames of 0x80 bytes each — 512
                  bytes) and its palette (`sHofMonitor_Pal`, the separate
                  sprite palette tag 4112, `loadfadedpal_callnative
                  gSpritePalette_HofMonitor, FldEff_HallOfFameRecord`,
                  data/field_effect_scripts.s:315-318). It lands at (120,25)
                  once the balls are placed (`HallOfFameRecordEffect_
                  WaitForBallPlacement`, src/field_effect.c:836-844) and
                  animates `sAnim_HofMonitor` (:309-320).

      dust.bin / dust.pal  the ground-impact dust (`FldEff_Dust`,
                  src/field_effect_helpers.c:1112-1128): the strength push's
                  puff, three 16x8 pictures (`sPicTable_GroundImpactDust`,
                  src/data/field_effects/field_effect_objects.h:288-293 —
                  `ANIMCMD_FRAME(i, 8)`, so 24 frames in all) drawn 8px right
                  and 12px down from a tile's top-left
                  (`SetSpritePosToOffsetMapCoords(&x, &y, 8, 12)`), in the
                  shared `gFieldEffectObjectPalette0` — the ROM's own
                  graphics/field_effects/palettes/general_0.pal, tag
                  FLDEFF_PAL_TAG_GENERAL_0
                  (src/data/object_events/object_event_graphics.h:200).

      tall_grass.bin / tall_grass.pal
                  the tall grass rustle (`FldEff_TallGrass`,
                  src/field_effect_helpers.c:262-289) an object event's step
                  spawns on the tile it is entering: `sPicTable_TallGrass`'s
                  five 2x2-tile pictures (16x16 px, 0x80 bytes each — that
                  template's own oam is `gObjectEventBaseOam_16x16`) from
                  graphics/field_effects/pics/tall_grass.png, drawn 8px right
                  and 8px down from the tile's top-left
                  (`SetSpritePosToOffsetMapCoords(&x, &y, 8, 8)`). Its palette
                  is the shared `FLDEFF_PAL_TAG_GENERAL_1` (= 0x1005,
                  src/constants/field_effects.h:76), i.e. the ROM's own
                  graphics/field_effects/palettes/general_1.pal — the same
                  file ripples and long grass load.
    """
    pal_of = lambda n: Image.open(ref / "graphics" / "field_effects" / "pics" / n).getpalette()
    dest = out_root / "field_effects"
    dest.mkdir(parents=True, exist_ok=True)
    ball = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / "pokeball_glow.png"))
    monitor = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / "pokemoncenter_monitor.png"))
    (dest / "pokecenter.bin").write_bytes(ball + monitor)
    pal_img = pal_of("pokeball_glow.png")
    pal = bytearray()
    for i in range(16):
        for c in range(3):
            v5 = pal_img[i * 3 + c] >> 3
            pal.append((v5 << 3) | (v5 >> 2))
    (dest / "pokecenter.pal").write_bytes(bytes(pal))
    hof = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / "hof_monitor.png"))
    (dest / "hof_monitor.bin").write_bytes(hof)
    hof_pal_img = pal_of("hof_monitor.png")
    hof_pal = bytearray()
    for i in range(16):
        for c in range(3):
            v5 = hof_pal_img[i * 3 + c] >> 3
            hof_pal.append((v5 << 3) | (v5 >> 2))
    (dest / "hof_monitor.pal").write_bytes(bytes(hof_pal))
    # The dust's palette is the shared general_0 one (the ROM's own file, not
    # the PNG's embedded copy — they agree, but the tag is what loads).
    dust = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / "ground_impact_dust.png"))
    (dest / "dust.bin").write_bytes(dust)
    # The tall grass rustle (`FldEff_TallGrass`, src/field_effect_helpers.c:
    # 262-289): `sPicTable_TallGrass`'s five pictures, 2x2 tiles each
    # (`overworld_frame(gFieldEffectObjectPic_TallGrass, 2, 2, i)` = 0x80
    # bytes = 16x16 px), straight off graphics/field_effects/pics/
    # tall_grass.png (a 16x80 strip, one frame every 16 rows). Its palette is
    # the shared `FLDEFF_PAL_TAG_GENERAL_1` (= 0x1005, src/constants/
    # field_effects.h:76), graphics/field_effects/palettes/general_1.pal —
    # the ROM's own file, as with the dust's general_0.
    grass = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / "tall_grass.png"))
    (dest / "tall_grass.bin").write_bytes(grass)
    jump_grass = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / "jump_tall_grass.png"))
    (dest / "jump_tall_grass.bin").write_bytes(jump_grass)
    for name in ("jump_big_splash", "jump_small_splash", "jump_long_grass"):
        raw = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / (name + ".png")))
        if name == "jump_long_grass":
            # BPRE's pic table skips picture 5 and addresses picture 6 past
            # this six-picture array. The linked ROM puts unused_grass next;
            # retain its first picture, as verified against address 0x08399788.
            adjacent = _png_4bpp(Image.open(ref / "graphics" / "field_effects" / "pics" / "unused_grass.png"))
            assert len(raw) == 6 * 128 and len(adjacent) >= 128
            raw = raw[:5 * 128] + adjacent[:128]
        (dest / (name + ".bin")).write_bytes(raw)
    grass_pal = bytearray()
    for r, g, b in jasc_pal_all(
        ref / "graphics" / "field_effects" / "palettes" / "general_1.pal"
    )[:16]:
        for v in (r, g, b):
            v5 = v >> 3
            grass_pal.append((v5 << 3) | (v5 >> 2))
    (dest / "tall_grass.pal").write_bytes(bytes(grass_pal))
    # The field move's "show mon" streaks (M814): the 32x32 pattern sheet and
    # the 10x32 tilemap the effect writes into BG0 (`sFieldMoveStreaksOutdoors_Gfx`
    # / `_Tilemap`, src/field_effect.c:73-75, :2744-2749 — every tile takes
    # palette bank 15 via the `| 0xF000`). The colours come from the PNG's own
    # palette (`field_move_streaks_outdoors.gbapal` in the ROM, embedded here).
    streaks = _png_4bpp(
        Image.open(ref / "graphics" / "field_effects" / "pics" / "field_move_streaks_outdoors.png")
    )
    (dest / "field_move_streaks.bin").write_bytes(streaks)
    (dest / "field_move_streaks_map.bin").write_bytes(
        (ref / "graphics" / "field_effects" / "pics" / "field_move_streaks_outdoors.bin").read_bytes()
    )
    streaks_pal_img = (
        Image.open(ref / "graphics" / "field_effects" / "pics" / "field_move_streaks_outdoors.png")
        .getpalette()
    )
    streaks_pal = bytearray()
    for i in range(16):
        for c in range(3):
            v5 = streaks_pal_img[i * 3 + c] >> 3
            streaks_pal.append((v5 << 3) | (v5 >> 2))
    (dest / "field_move_streaks.pal").write_bytes(bytes(streaks_pal))
    # …and the indoor variant (`sFieldMoveStreaksIndoors_Gfx` / `_Tilemap` /
    # `_Pal`, src/field_effect.c:71-72, :2774-2781): an 8x32 sheet (four tiles)
    # and its own 10x32 map, which the indoor task slides in as a banner.
    indoors = _png_4bpp(
        Image.open(ref / "graphics" / "field_effects" / "pics" / "field_move_streaks_indoors.png")
    )
    (dest / "field_move_streaks_indoors.bin").write_bytes(indoors)
    (dest / "field_move_streaks_indoors_map.bin").write_bytes(
        (ref / "graphics" / "field_effects" / "pics" / "field_move_streaks_indoors.bin").read_bytes()
    )
    indoors_pal_img = (
        Image.open(ref / "graphics" / "field_effects" / "pics" / "field_move_streaks_indoors.png")
        .getpalette()
    )
    indoors_pal = bytearray()
    for i in range(16):
        for c in range(3):
            v5 = indoors_pal_img[i * 3 + c] >> 3
            indoors_pal.append((v5 << 3) | (v5 >> 2))
    (dest / "field_move_streaks_indoors.pal").write_bytes(bytes(indoors_pal))
    dust_pal = bytearray()
    for r, g, b in jasc_pal_all(
        ref / "graphics" / "field_effects" / "palettes" / "general_0.pal"
    )[:16]:
        for v in (r, g, b):
            v5 = v >> 3
            dust_pal.append((v5 << 3) | (v5 >> 2))
    (dest / "dust.pal").write_bytes(bytes(dust_pal))
    print(f"field_effects: pokecenter {len(ball) + len(monitor)} bytes, hof {len(hof)} "
          f"bytes, dust {len(dust)} bytes, tall_grass {len(grass)} bytes, "
          f"streaks {len(streaks)} + map "
          f"{ (dest / 'field_move_streaks_map.bin').stat().st_size } bytes, pals 16 each")


def _png_4bpp_tiles(img: "Image.Image") -> bytes:
    """A 4bpp indexed PNG as `per-tile contiguous` 32-byte cells, 16 tiles to
    a row: tile k is bytes 32k..32k+32, its 8 rows of 8 pixels (leftmost pixel
    in the high nibble). `_png_4bpp` packs the *image* row-major instead, which
    only coincides with this when the sheet is one tile wide (the dex's strip);
    sheets like `graphics/trainer_card/tiles.png` are 16 tiles across.
    """
    if img.mode != "P":
        raise ValueError(f"{img.filename}: expected indexed PNG")
    px = img.load()
    cols = img.width // 8
    out = bytearray()
    for k in range((img.width // 8) * (img.height // 8)):
        bx, by = (k % cols) * 8, (k // cols) * 8
        for y in range(8):
            for x0 in range(0, 8, 2):
                hi = px[bx + x0, by + y] & 15
                lo = px[bx + x0 + 1, by + y] & 15
                out.append((hi << 4) | lo)
    return bytes(out)


def extract_trainer_card(ref: Path, out_root: Path) -> None:
    """The TRAINER CARD's art -> assets/trainer_card/.

      tiles.bin   `gKantoTrainerCard_Gfx` (graphics/trainer_card/tiles.png,
                  192 8x8 tiles = 0x1800 bytes) — what BG0 and BG2 are drawn
                  from (both use char base 0, src/trainer_card.c:191/210).
      badges.bin  `sKantoTrainerCardBadges_Gfx` (badges.png) — BG3's tiles,
                  whose char base is 192 (`sTrainerCardBgTemplates[3]`).
      front.bin   `sKantoTrainerCardFront_Tilemap` (front.bin) — the card
                  body's 30x20 tilemap, which `DrawCardFrontOrBack` copies
                  into BG0 (src/trainer_card.c:1540).
      bg.bin      `sKantoTrainerCardBg_Tilemap` (bg.bin) — the screen
                  background's 30x20 tilemap, copied into BG2 by
                  `DrawCardScreenBackground` (:1522).
      cards_pal.bin   the five star-count palettes `sKantoTrainerCardPals`
                  (green = 0 stars, bronze, silver, gold) + the female
                  variant, as the GBA hands them back: 3 palette banks each
                  (BG_PLTT_ID(0), 3 * PLTT_SIZE_4BPP, :1490).
    """
    dest = out_root / "trainer_card"
    dest.mkdir(parents=True, exist_ok=True)
    src = ref / "graphics" / "trainer_card"
    for out_name, png in (("tiles.bin", "tiles.png"), ("badges.bin", "badges.png"), ("stickers.bin", "stickers.png")):
        img = Image.open(src / png)
        if img.mode != "P":
            raise ValueError(f"{png}: expected indexed PNG")
        (dest / out_name).write_bytes(_png_4bpp_tiles(img))
    for out_name, tm in (("front.bin", "front.bin"), ("back.bin", "back.bin"), ("bg.bin", "bg.bin")):
        (dest / out_name).write_bytes((src / tm).read_bytes())
    pals = bytearray()
    # `sKantoTrainerCardPals[]` order: blue (0 stars), green, bronze,
    # silver, gold — then the female background variant.
    for name in ("blue", "green", "bronze", "silver", "gold", "female_bg"):
        # The five card palettes have 48 colours each (three banks);
        # female_bg is one 16-colour bank appended after those 240 colours.
        for r, g, b in read_jasc_pal_all(src / f"{name}.pal"):
            v5 = r >> 3
            pals += bytes(((v5 << 3) | (v5 >> 2), ((g >> 3) << 3) | ((g >> 3) >> 2),
                           ((b >> 3) << 3) | ((b >> 3) >> 2)))
    (dest / "cards_pal.bin").write_bytes(bytes(pals))
    # The badge face and the star are separate banks: `sKantoTrainerCardBadges_Pal`
    # at BG_PLTT_ID(3) and `sTrainerCardStar_Pal` at BG_PLTT_ID(4)
    # (src/trainer_card.c:1498/1507). badges.gbapal has no .pal source — the
    # Makefile builds it from badges.png's own colour map — while star.gbapal
    # comes from star.pal.
    for out_name, pal_name in (("badges_pal.bin", None), ("star_pal.bin", "star"), *((f"stickers{i}_pal.bin", f"stickers{i}") for i in range(1,5))):
        bank = bytearray()
        if pal_name is None:
            cols = Image.open(src / "badges.png").getpalette()[:48]
            cols = [(cols[i * 3], cols[i * 3 + 1], cols[i * 3 + 2]) for i in range(16)]
        else:
            cols = parse_jasc_pal(src / f"{pal_name}.pal")
        for r, g, b in cols:
            v5 = r >> 3
            bank += bytes(((v5 << 3) | (v5 >> 2), ((g >> 3) << 3) | ((g >> 3) >> 2),
                           ((b >> 3) << 3) | ((b >> 3) >> 2)))
        (dest / out_name).write_bytes(bytes(bank))
    print(
        f"trainer_card: tiles {len((dest / 'tiles.bin').read_bytes())}, "
        f"badges {len((dest / 'badges.bin').read_bytes())}, "
        f"front {len((dest / 'front.bin').read_bytes())}, "
        f"bg {len((dest / 'bg.bin').read_bytes())}, pal {len(pals)}"
    )


def write_trainer_card_gen(gen_dir: Path, out_root: Path) -> None:
    """trainer_card_gen.rs — the TRAINER CARD's tiles, tilemaps and palettes."""
    tdir = out_root / "trainer_card"
    rel = os.path.relpath(tdir, gen_dir).replace(os.sep, "/")
    pal_raw = (tdir / "cards_pal.bin").read_bytes()
    n = len(pal_raw) // 3
    pal_lines = [f"    [{pal_raw[i * 3]}, {pal_raw[i * 3 + 1]}, {pal_raw[i * 3 + 2]}],"
                 for i in range(n)]
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// `gKantoTrainerCard_Gfx`, the card's own tiles (192 8x8 4bpp tiles):",
        "/// BG0 (the card body) and BG2 (the screen background) both draw from",
        "/// them.",
        f'pub const CARD_TILES: &[u8] = include_bytes!("{rel}/tiles.bin");',
        "",
        "/// `sKantoTrainerCardBadges_Gfx` — BG3's tiles, whose char base is 192.",
        f'pub const CARD_BADGES: &[u8] = include_bytes!("{rel}/badges.bin");',
        "",
        "/// `sKantoTrainerCardFront_Tilemap` — the card body's 30x20 entries.",
        f'pub const CARD_FRONT: &[u8] = include_bytes!("{rel}/front.bin");',
        "",
        "/// Original back-page tilemap; same card tiles as the front.",
        f'pub const CARD_BACK: &[u8] = include_bytes!("{rel}/back.bin");',
        "/// Three 16x16 sticker motifs in original 8x8 tile order.",
        f'pub const CARD_STICKERS: &[u8] = include_bytes!("{rel}/stickers.bin");',
        "/// Four achievement-tier palettes, RGB8 after GBA 5-bit conversion.",
        'pub const CARD_STICKER_PALETTES: [&[u8]; 4] = [',
        *[f'    include_bytes!("{rel}/stickers{i}_pal.bin"),' for i in range(1,5)],
        '];',

        "",
        "/// `sKantoTrainerCardBg_Tilemap` — the screen background's 30x20 entries.",
        f'pub const CARD_BG: &[u8] = include_bytes!("{rel}/bg.bin");',
        "",
        "/// `sKantoTrainerCardPals` + the female background: five cards of",
        "/// three palette banks (blue = 0 stars, green, bronze, silver, gold,",
        "/// plus one 16-color female_bg bank).",
        "///",
        "/// The badge face and the star ride their own banks (BG_PLTT_ID(3) and",
        "/// (4)), so they are separate constants below.",
        "pub const CARD_PALETTES: [[u8; 3]; " + str(n) + "] = [",
        *pal_lines,
        "];",
        "",
        "/// `sKantoTrainerCardBadges_Pal` — the badges' own bank (BG_PLTT_ID(3)).",
        f'pub const CARD_BADGES_PAL: &[u8] = include_bytes!("{rel}/badges_pal.bin");',
        "",
        "/// `sTrainerCardStar_Pal` — the stars' bank (BG_PLTT_ID(4)).",
        f'pub const CARD_STAR_PAL: &[u8] = include_bytes!("{rel}/star_pal.bin");',
        "",
    ])
    (gen_dir / "trainer_card_gen.rs").write_text(src)


def write_pokedex_gen(gen_dir: Path, out_root: Path, ref: Path | None = None) -> None:
    """pokedex_gen.rs — the Pokédex screens' background tiles and palette,
    and the mode-select top menu's category icons."""
    pdir = out_root / "pokedex"
    red_arrow_pal_lines = [
        "    [0, 0, 0],",
    ] * 16
    page_turn_lines = ["    [0; 30],"] * 10
    if ref is not None:
        import re as _re2
        screen_src = (ref / "src" / "pokedex_screen.c").read_text()
        seg = screen_src.split("sDexScreenPageTurnColumns[][30] = {")[1].split("};")[0]
        rows = _re2.findall(r"\{([^}]*)\}", seg)
        assert len(rows) == 10, len(rows)
        page_turn_lines = []
        for row in rows:
            vals = [int(v) for v in row.replace(" ", "").split(",") if v]
            assert len(vals) == 30, len(vals)
            page_turn_lines.append("    [" + ", ".join(str(v) for v in vals) + "],")
        seen = []
        for line in (ref / "graphics" / "interface" / "red_arrow.pal").read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                seen.append(tuple(int(x) for x in parts))
        assert len(seen) == 16, len(seen)
        red_arrow_pal_lines = [
            "    [%d, %d, %d]," % (r, g, b) for (r, g, b) in seen
        ]
    rel = os.path.relpath(pdir, gen_dir).replace(os.sep, "/")
    pal_raw = (pdir / "dex_pal.bin").read_bytes()
    n = len(pal_raw) // 3
    pal_lines = [f"    [{pal_raw[i * 3]}, {pal_raw[i * 3 + 1]}, {pal_raw[i * 3 + 2]}],"
                 for i in range(n)]
    icon_pal_raw = (pdir / "icons_pal.bin").read_bytes()
    icon_pal_lines = [f"pub const ICON_PALETTES: [[[u8; 3]; 16]; {len(POKEDEX_ICONS)}] = ["]
    for f in range(len(POKEDEX_ICONS)):
        icon_pal_lines.append("    [")
        for i in range(16):
            o = (f * 16 + i) * 3
            icon_pal_lines.append(
                f"        [{icon_pal_raw[o]}, {icon_pal_raw[o + 1]}, {icon_pal_raw[o + 2]}],")
        icon_pal_lines.append("    ],")
    icon_pal_lines.append("];")
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// `sKantoDexTiles`, the 32 8x8 tiles every dex background is filled",
        "/// from (`kanto_dex_bgtiles.png`, stacked vertically).",
        f'pub const DEX_TILES: &[u8] = include_bytes!("{rel}/dex_tiles.bin");',
        "",
        "/// `sTilemap_AreaMap_Kanto` (`graphics/pokedex/map_kanto.png`): the",
        "/// habitat page's 96x72 map, copied straight into its window and",
        "/// drawn with the palette above's bank 0.",
        f'pub const AREA_MAP_KANTO: &[u8] = include_bytes!("{rel}/map_kanto.bin");',
        "",
        "/// `sMarkerTiles`: the habitat markers' seven shapes — 8x8, 16x8,",
        "/// 8x16, 32x16, 16x32, 32x16, 16x32 — concatenated in `sSubsprites`",
        "/// order (37 tiles, the ROM's own `spriteSheet.size`). Only the",
        "/// non-zero pixels matter: the markers are an object window and take",
        "/// their colour from BG1 (docs/regression-m669).",
        f'pub const AREA_MARKERS: &[u8] = include_bytes!("{rel}/area_markers.bin");',
        "",
        "/// `sCategoryPageIconWindowBg` (`page_icon_tilemap.bin`): the 8x8",
        "/// tilemap each category page slot draws its rounded plate from, its",
        "/// tiles taken from the sheet above and its palette bank `slot + 5`.",
        f'pub const PAGE_ICON_TILEMAP: &[u8] = include_bytes!("{rel}/page_icon_tilemap.bin");',
        "",
        "/// `sDexScreenPageTurnColumns` (src/pokedex_screen.c:811-822): the",
        "/// habitat page's flip animation, ten rows of thirty column mappings —",
        "/// 30 blanks the column, anything else copies that column of the",
        "/// page's buffered tilemap.",
        "pub const PAGE_TURN_COLUMNS: [[u8; 30]; 10] = [",
        *page_turn_lines,
        "];",
        "",
        "/// `sDexScreen_CaughtIcon` (`graphics/pokedex/caught_marker.png`, 12x12",
        "/// 4bpp indices into the Kanto dex palette): the ball the habitat pages'",
        "/// name plates blit their top-left 8x8 from.",
        f'pub const CAUGHT_MARKER: &[u8] = include_bytes!("{rel}/caught_marker.bin");',
        "",
        "/// `sSelectorOutlineGfx` (`graphics/interface/selector_outline.png`, 8",
        "/// used tiles: 0 = top-left, 1 = top-right, 2 = top, 3 = left, 4 = right,",
        "/// 5 = bottom, 6 = bottom-left, 7 = bottom-right): the red outline cursor",
        "/// the habitat pages draw around the selected slot, in `red_arrow.pal`.",
        f'pub const SELECTOR_OUTLINE: &[u8] = include_bytes!("{rel}/selector_outline.bin");',
        "",
        "/// `sRedArrowPal` (`graphics/interface/red_arrow.pal`), as the GBA hands",
        "/// it back — the outline's and the scroll arrows' own 16 colours.",
        "pub const RED_ARROW_PAL: [[u8; 3]; 16] = [",
        *red_arrow_pal_lines,
        "];",
        "",
        "/// `sCategoryMonInfoBgTiles` (`graphics/pokedex/mini_page.png`, 8x5",
        "/// tiles): the category page's name plate background.",
        f'pub const MINI_PAGE: &[u8] = include_bytes!("{rel}/mini_page.bin");',
        "",
        "/// `sDexScreen_CategoryCursorPals`: 12 colours, the plate palettes' two",
        "/// overwritten entries (2 = the fill, 8 = the second tone).",
        f'pub const CURSOR_PALS: &[u8] = include_bytes!("{rel}/cursor_pals.bin");',
        "",
        "/// `sBlitTiles_WideEllipse`: the 88x16 white ellipse the AREA UNKNOWN",
        "/// text sits in, already in the Kanto dex palette's own indices (its",
        "/// body is slot 5, its outline slot 3, its corners index 0).",
        f'pub const WIDE_ELLIPSE: &[u8] = include_bytes!("{rel}/wide_ellipse.bin");',
        "",
        "/// `sKantoDexPalette`: 16 palettes of 16 colours, as the GBA hands them",
        "/// back.",
        f"pub const DEX_PALETTE: [[u8; 3]; {n}] = [",
        *pal_lines,
        "];",
        "",
        "/// The short names of [`ICONS`]' entries, in order — the `cat_icon_<name>.png`",
        "/// stems `mode_icon` looks icons up by.",
        "pub const ICON_NAMES: [&str; 16] = [",
        *[f'    "{name}",' for name in POKEDEX_ICONS],
        "];",
        "",
        "/// The mode-select top menu's sixteen category icons as raw 4bpp",
        "/// (1536 bytes each, in [`ICON_NAMES`] order): `sTopMenuIconTiles_Grassland`",
        "/// … `sTopMenuIconTiles_Smallest` in `sTopMenuSelectionIconGfxPtrs` order",
        "/// (src/pokedex_screen.c:437) — the AtoZ row's pair is",
        "/// `gDexScreen_TopMenuIconTiles_AtoZ` / `..._Pals_AtoZ` (src/graphics.c:1211)",
        "/// — then the selection cursor's `sTopMenuSelectionIconTiles_Cancel` and",
        "/// the placeholder `sTopMenuIconTiles_QuestionMark`.",
        f"pub const ICONS: &[u8] = include_bytes!(\"{rel}/icons.bin\");",
        "",
        "/// The length of one icon in [`ICONS`]: 64x48 at 4bpp.",
        "pub const ICON_BYTES: usize = 1536;",
        "",
        "/// The icons' own palettes (`sTopMenuIconPals_*`, 16 colours each), in",
        "/// [`ICONS`] order, as the GBA hands them back.",
        *icon_pal_lines,
        "",
    ])
    (gen_dir / "pokedex_gen.rs").write_text(src)


def extract_pokedex_orders(ref: Path, out_root: Path) -> None:
    """The dex's own order tables -> assets/pokedex/orders.json.

    `src/data/pokemon/pokedex_orders.h`: the alphabetical, type, weight and
    height orders the table of contents' A TO Z / TYPE / LIGHTEST / SMALLEST
    rows list their species in (`DexScreen_InitListMenuForOrderedList`,
    src/pokedex_screen.c:1401-1460). Each is a list of `NATIONAL_DEX_*`
    constants, so they come out as national dex numbers.
    """
    import re as _re

    src = (ref / "src" / "data" / "pokemon" / "pokedex_orders.h").read_text()
    out = {}
    for name, key, prefix in (
        ("gPokedexOrder_Alphabetical", "alphabetical", "NATIONAL_DEX_"),
        ("gPokedexOrder_Type", "type", "SPECIES_"),
        ("gPokedexOrder_Weight", "weight", "NATIONAL_DEX_"),
        ("gPokedexOrder_Height", "height", "NATIONAL_DEX_"),
    ):
        seg = src.split(name + "[] =")[1].split("};")[0]
        out[key] = [
            m.group(1) for m in _re.finditer(prefix + r"([A-Z0-9_]+)", seg)
        ]
    (out_root / "pokedex" / "orders.json").write_text(json.dumps(out) + "\n")


def extract_map_sections(ref: Path, out_root: Path) -> None:
    """Each map's own `region_map_section` -> assets/maps/sections.json.

    The habitat page's markers walk the wild-encounter maps and read the
    *map's* section (`Overworld_GetMapHeaderByGroupAndId(...)->regionMapSec
    tionId`, src/wild_pokemon_area.c:296), so this is the authoritative
    name -> MAPSEC table.
    """
    sections = {}
    for path in sorted((ref / "data" / "maps").glob("*/map.json")):
        data = json.loads(path.read_text())
        if "region_map_section" in data:
            sections[path.parent.name] = data["region_map_section"]
    (out_root / "maps" / "sections.json").write_text(
        json.dumps(sections, indent=0, sort_keys=True) + "\n")


def write_pokedex_orders_gen(gen_dir: Path, out_root: Path) -> None:
    """pokedex_orders_gen.rs — the dex's four characteristic orders."""
    data = json.loads((out_root / "pokedex" / "orders.json").read_text())
    lines = [
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// `gPokedexOrder_*` (src/data/pokemon/pokedex_orders.h) as national dex",
        "/// *names*: the orders the table of contents' A TO Z / TYPE / LIGHTEST /",
        "/// SMALLEST rows list their species in.",
    ]
    for key, const in (
        ("alphabetical", "ORDER_ALPHABETICAL"),
        ("type", "ORDER_TYPE"),
        ("weight", "ORDER_WEIGHT"),
        ("height", "ORDER_HEIGHT"),
    ):
        names = data[key]
        lines.append("")
        lines.append(f"pub const {const}: [&str; {len(names)}] = [")
        lines += [f'    "{n}",' for n in names]
        lines.append("];")
    lines.append("")
    (gen_dir / "pokedex_orders_gen.rs").write_text("\n".join(lines))


def write_dex_area_gen(gen_dir: Path, out_root: Path) -> None:
    """dex_area_gen.rs — the habitat page's marker tables (M669)."""
    data = json.loads((out_root / "pokedex" / "dex_areas.json").read_text())
    areas = data["areas"]
    sections = json.loads((out_root / "maps" / "sections.json").read_text())
    names = [a["name"] for a in areas]
    index = {n: i for i, n in enumerate(names)}
    rel = os.path.relpath(out_root / "pokedex", gen_dir).replace(os.sep, "/")
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// `sAreaMarkers` (src/pokedex_area_markers.c:101): each `DEX_AREA`'s",
        "/// name, the shape of its marker (one of [`AREA_SHAPES`]' values) and",
        "/// the marker's own position inside the map window. Index 0 is",
        "/// `DEX_AREA_NONE`.",
        "pub const AREA_NAMES: [&str; " + str(len(names)) + "] = [",
        *[f'    "{n}",' for n in names],
        "];",
        "",
        "pub const AREA_SHAPES: [&str; " + str(len(names)) + "] = [",
        *[f'    "{a["shape"]}",' for a in areas],
        "];",
        "",
        "pub const AREA_X: [i8; " + str(len(names)) + "] = [",
        *[f'    {a["x"]},' for a in areas],
        "];",
        "",
        "pub const AREA_Y: [i8; " + str(len(names)) + "] = [",
        *[f'    {a["y"]},' for a in areas],
        "];",
        "",
        "/// `sDexAreas_Kanto` (src/wild_pokemon_area.c:26): the map section a",
        "/// wild-encounter map belongs to, and the `DEX_AREA` its markers use",
        "/// (a [`AREA_NAMES`] index).",
        "pub const KANTO_MAPSEC_AREAS: [(&str, usize); " + str(len(data["kanto"])) + "] = [",
        *[f'    ("{k["mapsec"]}", {index[k["area"]]}),' for k in data["kanto"]],
        "];",
        "",
        "/// Each map's own `region_map_section` (`data/maps/*/map.json`): the",
        "/// wild-encounter maps' section, which is what the marker walk reads.",
        "pub const MAP_SECTIONS: [(&str, &str); " + str(len(sections)) + "] = [",
        *[f'    ("{name}", "{sec}"),' for name, sec in sorted(sections.items())],
        "];",
        "",
    ])
    (gen_dir / "dex_area_gen.rs").write_text(src)


def _pal16_lines(raw: bytes) -> list:
    return [f"    [{raw[i * 3]}, {raw[i * 3 + 1]}, {raw[i * 3 + 2]}],"
            for i in range(16)]


def write_ss_anne_gen(gen_dir: Path, out_root: Path) -> None:
    """ss_anne_gen.rs — the departure cutscene's wake and smoke sprites."""
    fdir = out_root / "ss_anne"
    rel = os.path.relpath(fdir, gen_dir).replace(os.sep, "/")
    wake_pal = _pal16_lines((fdir / "wake.pal").read_bytes())
    smoke_pal = _pal16_lines((fdir / "smoke.pal").read_bytes())
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// `sWakeTiles` (graphics/ss_anne/wake.4bpp): two 16x32 frames, 0x100",
        "/// bytes each (`sWakeAnim` plays sprite images 0 and 8, 12 frames each).",
        f"pub const WAKE_TILES: &[u8] = include_bytes!(\"{rel}/wake.bin\");",
        "",
        "/// The wake's 16 colours (the PNG's own copy of the map tileset's OBJ",
        "/// palette 10, `oam.paletteNum = 10`).",
        "pub const WAKE_PALETTE: [[u8; 3]; 16] = [",
        *wake_pal,
        "];",
        "",
        "/// `sSmokeTiles` (smoke.4bpp): four 16x16 frames, 0x80 bytes each",
        "/// (`sSmokeAnim`: 10/20/20/30 frames then END).",
        f"pub const SMOKE_TILES: &[u8] = include_bytes!(\"{rel}/smoke.bin\");",
        "",
        "/// The smoke's 16 colours (OBJ palette 10's own copy too).",
        "pub const SMOKE_PALETTE: [[u8; 3]; 16] = [",
        *smoke_pal,
        "];",
        "",
    ])
    (gen_dir / "ss_anne_gen.rs").write_text(src)


def write_field_effects_gen(gen_dir: Path, out_root: Path) -> None:
    """field_effects_gen.rs — the Poké Center heal's art and palette, the
    Hall of Fame record's own monitor, and the strength push's dust."""
    fdir = out_root / "field_effects"
    rel = os.path.relpath(fdir, gen_dir).replace(os.sep, "/")
    pal_lines = _pal16_lines((fdir / "pokecenter.pal").read_bytes())
    hof_pal_lines = _pal16_lines((fdir / "hof_monitor.pal").read_bytes())
    dust_pal_lines = _pal16_lines((fdir / "dust.pal").read_bytes())
    grass_pal_lines = _pal16_lines((fdir / "tall_grass.pal").read_bytes())
    streaks_pal_lines = _pal16_lines((fdir / "field_move_streaks.pal").read_bytes())
    indoors_pal_lines = _pal16_lines((fdir / "field_move_streaks_indoors.pal").read_bytes())
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// The heal animation's art: one 8x8 poké ball (`sPokeballGlow_Gfx`)",
        "/// then the monitor's four 32x16 frames (`sPokecenterMonitor_Gfx`).",
        f"pub const POKECENTER_GFX: &[u8] = include_bytes!(\"{rel}/pokecenter.bin\");",
        "",
        "/// The balls' palette (`sPokeballGlow_Pal`, sprite palette tag 4103 —",
        "/// the monitor borrows it), as the GBA hands it back.",
        "pub const POKECENTER_PALETTE: [[u8; 3]; 16] = [",
        *pal_lines,
        "];",
        "",
        "/// The Hall of Fame record's screen: `sHofMonitor_Gfx`'s four 16x16",
        "/// frames (`sPicTable_HofMonitor`, src/field_effect.c:207-212), 0x80",
        "/// bytes each.",
        f"pub const HOF_MONITOR_GFX: &[u8] = include_bytes!(\"{rel}/hof_monitor.bin\");",
        "",
        "/// Its palette (`sHofMonitor_Pal`, the Hall of Fame effect's own sprite",
        "/// palette tag 4112 — a separate load from the balls' 4103).",
        "pub const HOF_MONITOR_PALETTE: [[u8; 3]; 16] = [",
        *hof_pal_lines,
        "];",
        "",
        "/// The ground-impact dust (`FldEff_Dust`,",
        "/// src/field_effect_helpers.c:1112-1128): `sPicTable_GroundImpactDust`'s",
        "/// three 16x8 pictures, 0x40 bytes each — the 24 frames a strength push's",
        "/// puff lives for (`sAnim_GroundImpactDust`: `ANIMCMD_FRAME(i, 8)`).",
        f"pub const DUST_GFX: &[u8] = include_bytes!(\"{rel}/dust.bin\");",
        "",
        "/// Its palette (`gFieldEffectObjectPalette0`,",
        "/// graphics/field_effects/palettes/general_0.pal).",
        "pub const DUST_PALETTE: [[u8; 3]; 16] = [",
        *dust_pal_lines,
        "];",
        "",
        "/// The tall grass rustle (`FldEff_TallGrass`,",
        "/// src/field_effect_helpers.c:262-289): `sPicTable_TallGrass`'s five",
        "/// 2x2-tile pictures (16x16 px, 0x80 bytes each), the animation",
        "/// `FRAME(1,10) FRAME(2,10) FRAME(3,10) FRAME(4,10) FRAME(0,10) END`.",
        f"pub const TALL_GRASS_GFX: &[u8] = include_bytes!(\"{rel}/tall_grass.bin\");",
        f"pub const JUMP_TALL_GRASS_GFX: &[u8] = include_bytes!(\"{rel}/jump_tall_grass.bin\");",
        f"pub const JUMP_BIG_SPLASH_GFX: &[u8] = include_bytes!(\"{rel}/jump_big_splash.bin\");",
        f"pub const JUMP_SMALL_SPLASH_GFX: &[u8] = include_bytes!(\"{rel}/jump_small_splash.bin\");",
        f"pub const JUMP_LONG_GRASS_GFX: &[u8] = include_bytes!(\"{rel}/jump_long_grass.bin\");",
        "",
        "/// Its palette (`gFieldEffectObjectPalette1`,",
        "/// graphics/field_effects/palettes/general_1.pal — the shared tag 4101).",
        "pub const TALL_GRASS_PALETTE: [[u8; 3]; 16] = [",
        *grass_pal_lines,
        "];",
        "",
        "/// The field move's \"show mon\" streaks (`sFieldMoveStreaksOutdoors_Gfx`,",
        "/// src/field_effect.c:73): a 32x32 pattern sheet, 16 4bpp tiles.",
        f"pub const STREAKS_GFX: &[u8] = include_bytes!(\"{rel}/field_move_streaks.bin\");",
        "",
        "/// …and the 10x32 tilemap the effect writes into BG0 (`LoadFieldMove",
        "/// StreaksTilemapToVram`, :2744-2749): 320 u16 entries, every one OR'd",
        "/// with 0xF000 (palette bank 15).",
        f"pub const STREAKS_MAP: &[u8] = include_bytes!(\"{rel}/field_move_streaks_map.bin\");",
        "",
        "/// Its palette (`sFieldMoveStreaksOutdoors_Pal`, loaded at",
        "/// `BG_PLTT_ID(15)`).",
        "pub const STREAKS_PALETTE: [[u8; 3]; 16] = [",
        *streaks_pal_lines,
        "];",
        "",
        "/// The indoor variant the banner slides in (`sFieldMoveStreaksIndoors_Gfx`,",
        "/// src/field_effect.c:71): an 8x32 sheet, four 4bpp tiles.",
        f"pub const STREAKS_INDOORS_GFX: &[u8] = include_bytes!(\"{rel}/field_move_streaks_indoors.bin\");",
        "",
        "/// …and its 10x32 tilemap (`sFieldMoveStreaksIndoors_Tilemap`, :72).",
        f"pub const STREAKS_INDOORS_MAP: &[u8] = include_bytes!(\"{rel}/field_move_streaks_indoors_map.bin\");",
        "",
        "/// Its palette (`sFieldMoveStreaksIndoors_Pal`).",
        "pub const STREAKS_INDOORS_PALETTE: [[u8; 3]; 16] = [",
        *indoors_pal_lines,
        "];",
        "",
    ])
    (gen_dir / "field_effects_gen.rs").write_text(src)



def write_script_menu_gen(gen_dir: Path, out_root: Path) -> None:
    """script_menu_gen.rs — the museum's fossil pictures and their palettes."""
    tdir = out_root / "script_menu"
    rel = os.path.relpath(tdir, gen_dir).replace(os.sep, "/")
    pal_raw = (tdir / "fossil_pal.bin").read_bytes()
    lines = [
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// `sMuseumAerodactylSprTiles`: `graphics/script_menu/aerodactyl_fossil.png`",
        "/// (64x64, 4bpp) — `OpenMuseumFossilPic`'s picture box art",
        "/// (src/script_menu.c:648-651).",
        f'pub const AERODACTYL_FOSSIL_TILES: &[u8] = include_bytes!("{rel}/aerodactyl_fossil.bin");',
        "",
        "/// `sMuseumKabutopsSprTiles`: the Kabutops twin (`:650-651`).",
        f'pub const KABUTOPS_FOSSIL_TILES: &[u8] = include_bytes!("{rel}/kabutops_fossil.bin");',
        "",
        "/// The two pictures' own palettes (`sMuseum*SprPalette`), 16 colours",
        "/// each — Aerodactyl first, Kabutops second, so the pair is indexed by",
        "/// the fossil the box shows.",
        "pub const FOSSIL_PALETTES: [[[u8; 3]; 16]; 2] = [",
    ]
    for f in range(2):
        lines.append("    [")
        for i in range(16):
            o = (f * 16 + i) * 3
            lines.append(f"        [{pal_raw[o]}, {pal_raw[o + 1]}, {pal_raw[o + 2]}],")
        lines.append("    ],")
    lines.append("];")
    (gen_dir / "script_menu_gen.rs").write_text("\n".join(lines) + "\n")

def write_text_window_gen(gen_dir: Path, out_root: Path) -> None:
    """text_window_gen.rs — the field dialogue box's frame tiles and the
    printer's down-arrow sheet (both raw 4bpp; the palette indices are
    `text_codes::WINDOW_PALETTE`'s)."""
    tdir = out_root / "text_window"
    rel = os.path.relpath(tdir, gen_dir).replace(os.sep, "/")
    pal_raw = (tdir / "user_frame_pal.bin").read_bytes()
    frame_pal_rust = [
        "pub const USER_FRAME_PALETTES: [[[u8; 3]; 16]; 10] = [",
    ]
    for f in range(10):
        frame_pal_rust.append("    [")
        for i in range(16):
            o = (f * 16 + i) * 3
            frame_pal_rust.append(
                f"        [{pal_raw[o]}, {pal_raw[o + 1]}, {pal_raw[o + 2]}],")
        frame_pal_rust.append("    ],")
    frame_pal_rust.append("];")
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "// Packed image rasters, high nibble first; these are not GBA tile bytes.",
        "// Native BG consumers use text_window_native; raster blitters use image coordinates.",
        "",
        "/// `gMenuMessageWindow_Gfx`: `graphics/text_window/menu_message.png`",
        "/// as 18 8x8 4bpp tiles — the field dialogue box's frame art.",
        f"pub const MENU_MESSAGE_TILES: &[u8] = include_bytes!(\"{rel}/frame.bin\");",
        "",
        "/// `gSignpostWindow_Gfx`: `graphics/text_window/signpost.png` as 20 8x8",
        "/// 4bpp tiles — the same box drawn as a signpost plaque",
        "/// (`IsMsgSignpost`, src/field_message_box.c:33).",
        f"pub const SIGNPOST_TILES: &[u8] = include_bytes!(\"{rel}/signpost.bin\");",
        "",
        "/// `sDownArrowTiles`: `graphics/fonts/down_arrows.png` as 8 16x16",
        "/// 4bpp cells. The waiting cursor's four phases take the 10x12 rect at",
        "/// source x = 0, 16, 32, 16 (`sDownArrowYCoords`).",
        f"pub const DOWN_ARROW_TILES: &[u8] = include_bytes!(\"{rel}/down_arrows.bin\");",
        "",
        "/// `sDoubleArrowTiles1`: `graphics/fonts/down_arrow_3.png` as one 16x16",
        "/// 4bpp cell — the text-**cursor sprite**'s own art (`CreateTextCursorSprite`",
        "/// → `LoadSpriteSheet(sSpriteSheets_TextCursor[sheetId & 1])`, src/text.c:52-57,",
        "/// :1313-1323). The sprite's box is its centre plus `centerToCornerVec`",
        "/// (-8, -8); `SpriteCB_TextCursor` (:1284-1311) bobs it through `y2`",
        "/// (0, 1, 2, 1 — one step every 9 callbacks). Colours are",
        "/// `gStandardMenuPalette` = `text_codes::WINDOW_PALETTE`.",
        f"pub const TEXT_CURSOR_TILES: &[u8] = include_bytes!(\"{rel}/down_arrow_3.bin\");",
        "",
        "/// `sDoubleArrowTiles2`: `graphics/fonts/down_arrow_4.png` — the same",
        "/// arrow in the alternate palette. **The reference never loads it**: all",
        "/// three `CreateTextCursorSprite` call sites pass sheetId 0, so the port",
        "/// has no drawing for it; the asset is kept so the pair stays together.",
        f"pub const TEXT_CURSOR_ALT_TILES: &[u8] = include_bytes!(\"{rel}/down_arrow_4.bin\");",
        "",
        "/// `gStdTextWindow_Gfx`: `graphics/text_window/std.png` as 9 8x8 4bpp",
        "/// tiles — the map-name popup's own frame (`LoadStdWindowTiles`).",
        "/// Indices are stdpal_3's: 0 transparent, 1 white, 11 the light ring",
        "/// (206,214,214), 13 the dark one (99,115,123).",
        f"pub const STD_TILES: &[u8] = include_bytes!(\"{rel}/std.bin\");",
        "",
        "/// `gUserFrames` (src/text_window_graphics.c:42): the player's ten frame",
        "/// designs, `graphics/text_window/type1.png` … `type10.png`, each a 24x24",
        "/// rounded box as 9 8x8 4bpp tiles in the order `DrawTextBorderOuter`",
        "/// (:107) places them — 0-2 across the top, 3/5 the sides, 6-8 the bottom,",
        "/// the middle 4 skipped. Ten designs, 288 bytes each.",
        f"pub const USER_FRAME_TILES: &[u8] = include_bytes!(\"{rel}/user_frames.bin\");",
        "",
        "/// The ten frames' own palettes (`type1.gbapal` … `type10.gbapal`), one",
        "/// 16-colour set each: 0 the key colour (never drawn), 1 white, 2/3 the",
        "/// text greys, 10-15 the frame's rings. Type 1's is the window palette's",
        "/// own frame half — 10 (74,74,107) and 15 (41,49,49) the outer shading,",
        "/// 13 (140,140,206) the highlight, 14 (115,107,132) the dark ring, 11",
        "/// (222,214,222) the light one, 12 (173,189,173) its corners — while the",
        "/// later designs recolour those entries (type 10 is the pink set). Values",
        "/// are what the GBA hands back for the PNG's 5-bit channels",
        "/// (docs/regression-m605).",
        *frame_pal_rust,
        "",
    ])
    (gen_dir / "text_window_gen.rs").write_text(src)


def extract_ss_anne(ref: Path, out_root: Path) -> None:
    """The S.S. ANNE's departure art -> assets/ss_anne/ (M792).

      wake.bin   `sWakeTiles` (graphics/ss_anne/wake.4bpp, 16x64 = two 16x32
                 frames as `sWakeAnim` plays them: sprite image 0 then 8)
      smoke.bin  `sSmokeTiles` (smoke.4bpp, 16x72 = four 16x16 frames at sprite
                 images 0, 4, 8 and 12 — `sSmokeAnim`'s 10/20/20/30 frames)
      *.pal      each PNG's own 16 colours, as the GBA hands them back. The ROM
                 loads them into *OBJ palette 10* of the map's tileset
                 (`oam.paletteNum = 10`, src/ss_anne.c:156/:190); the PNG's
                 palette is that bank's own copy.
    """
    dest = out_root / "ss_anne"
    dest.mkdir(parents=True, exist_ok=True)
    for name, out in (("wake", "wake"), ("smoke", "smoke")):
        img = Image.open(ref / "graphics" / "ss_anne" / f"{name}.png")
        (dest / f"{out}.bin").write_bytes(_png_4bpp(img))
        pal_img = img.getpalette()
        pal = bytearray()
        for i in range(16):
            for c in range(3):
                v5 = pal_img[i * 3 + c] >> 3
                pal.append((v5 << 3) | (v5 >> 2))
        (dest / f"{out}.pal").write_bytes(bytes(pal))
    print(f"ss_anne: wake {2 * 256} bytes, smoke {4 * 128} bytes, pals 16 each")


def extract_intro(ref: Path, out_root: Path) -> None:
    """The new-game intro's art -> assets/intro/ (all RGBA).

      oak_bg.bin    the Oak speech's backdrop: `oak_speech_bg.png`'s ten 8x8
                    tiles composed through `oak_speech_bg.bin`'s 640-entry
                    (32x20) tilemap in `bg_tiles.pal` — the palette all three
                    intro scenes share (`sOakSpeech_Background_Pals`,
                    src/oak_speech.c:119,757; the tilemap entries carry palette
                    bank 0). 240x160: `CopyToBgTilemapBuffer(1, …)` fills BG1's
                    buffer, which is the visible screen.
      oak_pic.bin   Oak's portrait (`graphics/oak_speech/oak/pic.png`, 64x96
                    8bpp) in its own palette — `LoadTrainerPic(OAK_PIC, 0)`
                    uploads the tiles and `sOakSpeech_Oak_Pal` to BG palette 6
                    (:1984-1986).
      platform.bin  the platform sprite (`platform.png` = three 32x32 frames,
                    4bpp) in `platform.pal` (:406, `PAL_TAG_PLATFORM`).
    """
    dest = out_root / "intro"
    dest.mkdir(parents=True, exist_ok=True)
    base = ref / "graphics" / "oak_speech"

    def gba8(v: int) -> int:
        """See `extract_intro_more`: the PNG palettes were written with a
        rounding the GBA's 5-bit channels don't share; re-expand them the way
        the emulator does, so the port's pixels are the ROM's."""
        v5 = (v * 31 + 127) // 255
        return (v5 << 3) | (v5 >> 2)

    # The checkout ships the art as PNGs; their embedded palettes are what
    # gbagfx builds the .gbapal from (`bg_tiles.gbapal` is the shared
    # `sOakSpeech_Background_Pals`, `oak/pal.gbapal` the portrait's).
    bg_img = Image.open(base / "oak_speech_bg.png")
    pal = [tuple(gba8(v) for v in bg_img.getpalette()[i * 3:i * 3 + 3]) for i in range(16)]
    tiles = png_tiles(base / "oak_speech_bg.png", 10)
    tilemap = (base / "oak_speech_bg.bin").read_bytes()
    out = bytearray(240 * 160 * 4)
    for ty in range(20):
        for tx in range(32):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2:(ty * 32 + tx) * 2 + 2], "little")
            idx, hf, vf = e & 0x3FF, e & 0x400, e & 0x800
            for y in range(8):
                for x in range(8):
                    gx = 7 - x if hf else x
                    gy = 7 - y if vf else y
                    pi = tiles[idx * 64 + gy * 8 + gx]
                    r, g, b = pal[pi]
                    px, py = tx * 8 + x, ty * 8 + y
                    if px >= 240 or py >= 160:
                        continue
                    o = (py * 240 + px) * 4
                    out[o:o + 4] = bytes((r, g, b, 255))
    (dest / "oak_bg.bin").write_bytes(bytes(out))
    for name, src in (
        ("oak_pic", "oak/pic.png"),
        # The player's own portrait, which the gender question shows in Oak's
        # place (src/oak_speech.c:1050 `LoadTrainerPic(OBJ_EVENT_GFX_RED/…,
        # OBJ_EVENT_GFX_LEAF, 0)`).
        ("red_pic", "red/pic.png"),
        ("leaf_pic", "leaf/pic.png"),
        ("rival_pic", "rival/pic.png"),
        ("platform", "platform.png"),
    ):
        img = Image.open(base / src)
        if img.mode != "P":
            raise ValueError(f"{src}: expected indexed PNG")
        raw = img.getpalette() or []
        # The portrait is 8bpp (256 colours), the platform 4bpp: take whatever
        # the PNG carries.
        cols = [tuple(gba8(v) for v in raw[i * 3:i * 3 + 3]) for i in range(len(raw) // 3)]
        px = img.load()
        buf = bytearray(img.width * img.height * 4)
        for y in range(img.height):
            for x in range(img.width):
                pi = px[x, y]
                if pi >= len(cols):
                    raise ValueError(f"{src}: palette index {pi} out of range")
                r, g, b = cols[pi]
                o = (y * img.width + x) * 4
                buf[o:o + 4] = bytes((r, g, b, 255 if pi else 0))
        (dest / f"{name}.bin").write_bytes(bytes(buf))
        print(f"intro: {name} {img.width}x{img.height}")
    print(f"intro: oak_bg {len(out)} bytes")


def extract_boot_screens(ref: Path, out_root: Path) -> None:
    """The boot chain's own screens -> assets/boot/ (RGBA).

      copyright.bin  the (c) notice (src/intro.c's `SetUpCopyrightScreen`):
                     `graphics/intro/copyright.png`'s 4bpp tiles composed
                     through `copyright.bin`'s 32x32 tilemap (all palette bank
                     0, `LoadCopyrightGraphics` puts `sCopyright_Pal` at
                     BG_PLT_ID(0)) and cropped to the 240x160 the screen shows.
    """
    dest = out_root / "boot"
    dest.mkdir(parents=True, exist_ok=True)
    img = Image.open(ref / "graphics" / "intro" / "copyright.png")
    raw = img.getpalette() or []
    pal = [tuple(raw[i * 3:i * 3 + 3]) for i in range(16)]
    tw = img.width // 8
    tilemap = (ref / "graphics" / "intro" / "copyright.bin").read_bytes()
    out = bytearray(240 * 160 * 4)
    for ty in range(20):
        for tx in range(30):
            i = (ty * 32 + tx) * 2
            entry = int.from_bytes(tilemap[i:i + 2], "little")
            idx = entry & 0x3FF
            if idx == 0:
                continue
            sx, sy = (idx % tw) * 8, (idx // tw) * 8
            for y in range(8):
                for x in range(8):
                    v = img.getpixel((sx + x, sy + y))
                    r, g, b = pal[v]
                    o = ((ty * 8 + y) * 240 + (tx * 8 + x)) * 4
                    out[o:o + 4] = bytes((r, g, b, 255))
    (dest / "copyright.bin").write_bytes(bytes(out))
    extract_gf_scene(ref, dest)


def extract_gf_scene(ref: Path, dest: Path) -> None:
    """The GAME FREAK logo scene's own art (src/intro.c's `IntroCB_Init` and
    friends) -> assets/boot/ (RGBA, frames stacked the way the ROM's sheets
    are):

      gf_bg.bin             the letterbox backdrop: `bg.png`'s three 8x8 tiles
                            composed through `bg.bin`'s 32x20 tilemap (palette
                            bank 0) and cropped to the visible 240x160.
      gf_text.bin           "GAME FREAK inc." (`game_freak.png`, 144x16, whose
                            pixel values are the 4bpp indices times 17) in the
                            logo scene's shared palette (`logo.png`'s own).
      gf_logo.bin           the bird logo (`logo.png`, 32x64) in that palette.
      gf_presents.bin       "PRESENTS" (`presents.png`, 64x8 = two 32x8
                            sprites side by side).
      gf_star.bin           the flying star (16x16).
      gf_sparkles_small.bin the four 8x8 frames of `sparkles_small.png`
                            (16x16 sheet, quadrants in order 0..3).
      gf_sparkles_big.bin   the four 32x32 frames of `sparkles_big.png`
                            (32x128, stacked).
    """
    base = ref / "graphics" / "intro" / "game_freak"

    def pal_of(name: str) -> list:
        img = Image.open(base / name)
        raw = img.getpalette() or []
        return [tuple(raw[i * 3:i * 3 + 3]) for i in range(len(raw) // 3)]

    def rgba_of(img: Image.Image, pal: list, box=None) -> bytes:
        src = img.crop(box) if box else img
        w, h = src.size
        out = bytearray(w * h * 4)
        for y in range(h):
            for x in range(w):
                v = src.getpixel((x, y))
                r, g, b = pal[v]
                o = (y * w + x) * 4
                out[o:o + 4] = bytes((r, g, b, 255 if v else 0))
        return bytes(out)

    # The logo scene's shared palette (BG_PLT_ID(13) holds `logo.gbapal`).
    logo_pal = pal_of("logo.png")
    # The backdrop: tiles through the 32x20 tilemap, top-left 240x160.
    bg_img = Image.open(base / "bg.png")
    bg_pal = pal_of("bg.png")
    tw = bg_img.width // 8
    tilemap = (base / "bg.bin").read_bytes()
    out = bytearray(240 * 160 * 4)
    for ty in range(20):
        for tx in range(30):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2:(ty * 32 + tx) * 2 + 2], "little")
            idx = e & 0x3FF
            if idx == 0:
                continue
            sx, sy = (idx % tw) * 8, (idx // tw) * 8
            for y in range(8):
                for x in range(8):
                    v = bg_img.getpixel((sx + x, sy + y))
                    r, g, b = bg_pal[v]
                    o = ((ty * 8 + y) * 240 + (tx * 8 + x)) * 4
                    out[o:o + 4] = bytes((r, g, b, 255 if v else 0))
    (dest / "gf_bg.bin").write_bytes(bytes(out))
    # The text: `game_freak.png` is a mode-L sheet whose *dark* pixels are the
    # letters — gbagfx turns it into 4bpp with the ramp inverted (luminance
    # 255 -> index 0, 0 -> index 15), which is why the glyph body is palette
    # entry 15 (white) and the sheet's background is entry 0 — the same dark
    # blue the window is filled with (`FillWindowPixelBuffer(…, PIXEL_FILL(0))`),
    # so the window melts into the backdrop.
    text = Image.open(base / "game_freak.png").convert("L")
    tw_, th_ = text.size
    tout = bytearray(tw_ * th_ * 4)
    for y in range(th_):
        for x in range(tw_):
            idx = 15 - text.getpixel((x, y)) // 17
            r, g, b = logo_pal[idx]
            o = (y * tw_ + x) * 4
            tout[o:o + 4] = bytes((r, g, b, 255 if idx else 0))
    (dest / "gf_text.bin").write_bytes(bytes(tout))
    (dest / "gf_logo.bin").write_bytes(rgba_of(Image.open(base / "logo.png"), logo_pal))
    (dest / "gf_presents.bin").write_bytes(
        rgba_of(Image.open(base / "presents.png"), logo_pal)
    )
    (dest / "gf_star.bin").write_bytes(
        rgba_of(Image.open(base / "star.png"), pal_of("star.png"))
    )
    sparkles_pal = pal_of("sparkles_small.png")
    (dest / "gf_sparkles_small.bin").write_bytes(
        rgba_of(Image.open(base / "sparkles_small.png"), sparkles_pal)
    )
    (dest / "gf_sparkles_big.bin").write_bytes(
        rgba_of(Image.open(base / "sparkles_big.png"), pal_of("sparkles_big.png"))
    )
    extract_scene1(ref, dest)
    extract_scene2(ref, dest)
    extract_scene3(ref, dest)


def _jasc_palette(path: Path) -> list:
    """A JASC-PAL file -> 16-colour-or-longer list of *shown* colours: the build
    truncates each channel to five bits (`gbagfx`) and the LCD expands it back."""
    lines = [l.strip() for l in path.read_text().splitlines() if l.strip()]
    n = int(lines[2])
    out = []
    for line in lines[3:3 + n]:
        r, g, b = (int(v) for v in line.split())
        out.append(tuple(((v >> 3) << 3) | ((v >> 3) >> 2) for v in (r, g, b)))
    return out


def _png_palette(path: Path) -> list:
    """A sheet's own palette, through the same 8 -> 5 -> 8 bit round trip."""
    img = Image.open(path)
    raw = img.getpalette() or []
    return [tuple(((v >> 3) << 3) | ((v >> 3) >> 2) for v in raw[i * 3:i * 3 + 3])
            for i in range(len(raw) // 3)]


def _paletted_strip(img: Image.Image, tilemap: bytes, width: int, height: int,
                    banks: dict, tw: int) -> bytes:
    """A tilemap's rows 0..height-1 as a `width`-wide RGBA strip. Each entry's
    palette bank picks its 16-colour palette out of `banks`; index 0 stays
    transparent (the layer behind shows through)."""
    out = bytearray(width * height * 4)
    for ty in range(height // 8):
        for tx in range(width // 8):
            i = (ty * 32 + tx) * 2
            if i + 2 > len(tilemap):
                continue
            e = int.from_bytes(tilemap[i:i + 2], "little")
            idx = e & 0x3FF
            hf, vf = e & 0x400, e & 0x800
            pal = banks.get((e >> 12) & 0xF)
            if pal is None:
                continue
            sx, sy = (idx % tw) * 8, (idx // tw) * 8
            if sy + 8 > img.height or sx + 8 > img.width:
                continue
            for y in range(8):
                yy = ty * 8 + y
                for x in range(8):
                    v = img.getpixel((sx + (7 - x if hf else x), sy + (7 - y if vf else y)))
                    o = (yy * width + tx * 8 + x) * 4
                    if v == 0:
                        continue
                    r, g, b = pal[v]
                    out[o:o + 4] = bytes((r, g, b, 255))
    return bytes(out)


def _sprite_sheet(path: Path, pal: list, fw: int, fh: int, frames: int) -> bytes:
    """A sprite sheet's `frames` animation frames (stacked vertically) -> one
    RGBA sheet of the same shape, index 0 transparent."""
    img = Image.open(path)
    out = bytearray(img.width * img.height * 4)
    for y in range(img.height):
        for x in range(img.width):
            v = img.getpixel((x, y))
            o = (y * img.width + x) * 4
            if v == 0:
                continue
            r, g, b = pal[v]
            out[o:o + 4] = bytes((r, g, b, 255))
    assert (fw, fh * frames) == (img.width, img.height), (path, img.size)
    return bytes(out)


def extract_scene2(ref: Path, dest: Path) -> None:
    """The opening movie's second shot (src/intro.c's `IntroCB_Scene2`) ->
    assets/boot/ (RGBA, index 0 transparent — the layers' own gaps show the
    backdrop the logo scene left in BG palette 0).

      gf_s2_bg.bin              the forest (`scene_2/bg.png` through `bg.bin`'s
                                32x64 tilemap): the wide shot is its upper half
                                and the close-up's backdrop the lower one
                                (`ChangeBgY(BG_SCENE2_BACKGROUND, 0x10000, SET)`),
                                panned by `Scene2_Task_PanForest`'s 0xE0/frame.
      gf_s2_plants.bin          the foreground plants (`plants.bin`, 32x20), the
                                wide shot's other half of that pan (+0x110).
      gf_s2_gengar_close.bin    Gengar's close-up (`gengar_close.bin`, 256 tall;
                                `ChangeBgY(…, 0x1CE00, SET)` + 0x20/frame up).
      gf_s2_nidorino_close.bin  Nidorino's close-up (`nidorino_close.bin`;
                                0x2800 + 0x24/frame down).
      gf_s2_gengar.bin          the wide shot's two sprites (`gengar.png` /
      gf_s2_nidorino.bin        `nidorino.png`, 64x64, their own palettes).

    A tilemap entry's palette bank picks the BG slot, and the shot's slots are
    what the *earlier* screens left loaded: 0 the GF backdrop, 1 scene 2's own
    (`LoadPalette(sScene2_Bg_Pal, BG_PLTT_ID(1))`), 2 scene 1's (never
    replaced), 3 still black (`SetUpCopyrightScreen`'s `DmaFill16` zeroes every
    slot but the first), 5 gengar.pal, 6 nidorino_close.pal.
    """
    base = ref / "graphics" / "intro" / "scene_2"
    intro = ref / "graphics" / "intro"

    def gba8(c: tuple) -> tuple:
        """The build's 8-bit → 5-bit → shown-as-8-bit round trip (`gbagfx`
        truncates each channel to five bits and the LCD expands it back)."""
        return tuple(((v >> 3) << 3) | ((v >> 3) >> 2) for v in c)

    def jasc(path: Path) -> list:
        return _jasc_palette(path)

    gf_bg_pal = jasc(intro / "game_freak" / "bg.pal")
    # `scene_2/bg.pal` is *three* palettes: `LoadPalette(sScene2_Bg_Pal,
    # BG_PLTT_ID(1), sizeof(sScene2_Bg_Pal))` fills the BG slots 1, 2 and 3, and
    # the shot's tilemaps name all three of them.
    s2 = jasc(base / "bg.pal")
    s2_bg_pal, s2_bg_pal2, s2_bg_pal3 = s2[0:16], s2[16:32], s2[32:48]
    banks = {
        "bg": {0: gf_bg_pal, 1: s2_bg_pal, 2: s2_bg_pal2, 3: s2_bg_pal3},
        "plants": {0: gf_bg_pal, 1: s2_bg_pal},
        "gengar_close": {5: jasc(intro / "gengar.pal")},
        "nidorino_close": {6: jasc(base / "nidorino_close.pal")},
    }

    def strip(name: str, rows: int, width: int = 256) -> bytes:
        img = Image.open(base / f"{name}.png")
        return _paletted_strip(img, (base / f"{name}.bin").read_bytes(), width, rows,
                               banks[name], img.width // 8)

    (dest / "gf_s2_bg.bin").write_bytes(strip("bg", 512))
    (dest / "gf_s2_plants.bin").write_bytes(strip("plants", 256))
    (dest / "gf_s2_gengar_close.bin").write_bytes(strip("gengar_close", 256))
    (dest / "gf_s2_nidorino_close.bin").write_bytes(strip("nidorino_close", 256))

    # The wide shot's sprites: 64x64, one OAM tile, their own palettes.
    for name, pal_name in (("gengar", "gengar.pal"), ("nidorino", "nidorino.pal")):
        img = Image.open(base / f"{name}.png")
        pal = jasc(intro / pal_name)
        w, h = img.size
        out = bytearray(w * h * 4)
        for y in range(h):
            for x in range(w):
                v = img.getpixel((x, y))
                o = (y * w + x) * 4
                if v == 0:
                    continue
                r, g, b = pal[v]
                out[o:o + 4] = bytes((r, g, b, 255))
        (dest / f"gf_s2_{name}.bin").write_bytes(bytes(out))


def extract_scene1(ref: Path, dest: Path) -> None:
    """The opening movie's first shot (src/intro.c's `IntroCB_Scene1`) ->
    assets/boot/ (RGBA strips, index 0 transparent).

      gf_s1_grass.bin  `scene_1/grass.png` through `grass.bin`, the tilemap's
                       rows 0..415 as a 240-wide strip: three animation frames
                       128 px apart (`Scene1_Task_AnimateGrass` sets the BG's Y
                       to `tFrame << 15` in 8.8), so the 160-tall screen
                       reaches into the next one.
      gf_s1_bg.bin     the same for `scene_1/bg.png`: the zoom frames
                       (`Scene1_Task_BgZoom`, 128 px apart), the white light
                       behind the grass.
    """
    base = ref / "graphics" / "intro" / "scene_1"

    # The tilemap entries carry the flip bits and a palette bank. The grass
    # layer's own tiles are bank 1 (`PALSLOT_SCENE1_GRASS`), but 608 of them
    # are bank 0 — the *backdrop* palette the logo scene left loaded
    # (`game_freak/bg.pal`), which is where the shot's dark blue comes from.
    back_raw = Image.open(ref / "graphics" / "intro" / "game_freak" / "bg.png").getpalette() or []
    back_pal = [tuple(back_raw[i * 3:i * 3 + 3]) for i in range(16)]

    def strip(name: str, rows: int) -> bytes:
        img = Image.open(base / f"{name}.png")
        raw = img.getpalette() or []
        pal = [tuple(raw[i * 3:i * 3 + 3]) for i in range(len(raw) // 3)]
        tw = img.width // 8
        tilemap = (base / f"{name}.bin").read_bytes()
        out = bytearray(240 * rows * 4)
        for ty in range(rows // 8 + 1):
            for tx in range(30):
                i = (ty * 32 + tx) * 2
                if i + 2 > len(tilemap):
                    continue
                e = int.from_bytes(tilemap[i:i + 2], "little")
                idx = e & 0x3FF
                hf, vf = e & 0x400, e & 0x800
                bank = (e >> 12) & 0xF
                use = back_pal if bank == 0 else pal
                sx, sy = (idx % tw) * 8, (idx // tw) * 8
                if sy + 8 > img.height or sx + 8 > img.width:
                    continue
                for y in range(8):
                    yy = ty * 8 + y
                    if yy >= rows:
                        continue
                    for x in range(8):
                        v = img.getpixel(
                            (sx + (7 - x if hf else x), sy + (7 - y if vf else y))
                        )
                        o = (yy * 240 + tx * 8 + x) * 4
                        if v == 0:
                            # Index 0 is the sheet's cut-out: the layer behind
                            # shows through — the grass' gaps read the light's
                            # own field, whose dark blue is the backdrop
                            # palette's entry 14.
                            out[o:o + 4] = bytes((0, 0, 0, 0))
                            continue
                        r, g, b = use[v]
                        out[o:o + 4] = bytes((r, g, b, 255))
        return bytes(out)

    (dest / "gf_s1_grass.bin").write_bytes(strip("grass", 416))
    (dest / "gf_s1_bg.bin").write_bytes(strip("bg", 416))


def extract_intro_more(ref: Path, out_root: Path) -> None:
    """The controls guide's and the Pikachu pages' art -> assets/intro/ (RGBA).

      pika_bg.bin   the Pikachu pages' background: `bg_tiles.png` (16x10 8x8
                    tiles, shared by the guide and these pages,
                    `sControlsGuide_PikachuIntro_Background_Tiles`) composed
                    through `pikachu_intro/tilemap.bin` (30x18) at BG1 (0,2) —
                    `CopyToBgTilemapBufferRect(1, …, 0, 2, 30, 19)`,
                    src/oak_speech.c:956 — in the shared background palette.
      pikachu_body.bin / _ears.bin / _eyes.bin
                    the three Pikachu sprite pieces (`pikachu_intro/*.png`,
                    32x64 / 32x32 / 32x8) in `pikachu.pal` — the animated
                    face the pages show behind the text window.
    """
    dest = out_root / "intro"
    dest.mkdir(parents=True, exist_ok=True)
    base = ref / "graphics" / "oak_speech"

    def gba8(v: int) -> int:
        """The GBA stores 5-bit channels and the emulator expands them as
        (v5 << 3) | (v5 >> 2); these PNGs' palettes were written with a
        different rounding (v * 255 / 31), one step low on values like the
        Pikachu's 205 grey. Re-expanding keeps the port's frames pixel-identical
        to the ROM's (M604, measured off the settled Pikachu page)."""
        v5 = (v * 31 + 127) // 255
        return (v5 << 3) | (v5 >> 2)

    tiles_img = Image.open(base / "bg_tiles.png")
    raw = tiles_img.getpalette() or []
    pal = [tuple(gba8(v) for v in raw[i * 3:i * 3 + 3]) for i in range(len(raw) // 3)]
    tiles = png_tiles(base / "bg_tiles.png", (tiles_img.width // 8) * (tiles_img.height // 8))
    tilemap = (base / "pikachu_intro" / "tilemap.bin").read_bytes()
    out = bytearray(240 * 160 * 4)
    for ty in range(18):
        for tx in range(30):
            e = int.from_bytes(tilemap[(ty * 30 + tx) * 2:(ty * 30 + tx) * 2 + 2], "little")
            idx, hf, vf = e & 0x3FF, e & 0x400, e & 0x800
            if idx * 64 + 64 > len(tiles):
                raise ValueError(f"pikachu_intro/tilemap.bin: tile {idx} out of range")
            for y in range(8):
                for x in range(8):
                    gx = 7 - x if hf else x
                    gy = 7 - y if vf else y
                    pi = tiles[idx * 64 + gy * 8 + gx]
                    r, g, b = pal[pi]
                    px, py = tx * 8 + x, (2 + ty) * 8 + y
                    if px >= 240 or py >= 160:
                        continue
                    o = (py * 240 + px) * 4
                    out[o:o + 4] = bytes((r, g, b, 255))
    (dest / "pika_bg.bin").write_bytes(bytes(out))
    for name, src in (("pikachu_body", "pikachu_intro/body.png"),
                      ("pikachu_ears", "pikachu_intro/ears.png"),
                      ("pikachu_eyes", "pikachu_intro/eyes.png")):
        img = Image.open(base / src)
        if img.mode != "P":
            raise ValueError(f"{src}: expected indexed PNG")
        praw = img.getpalette() or []
        cols = [tuple(gba8(v) for v in praw[i * 3:i * 3 + 3]) for i in range(len(praw) // 3)]
        px = img.load()
        buf = bytearray(img.width * img.height * 4)
        for y in range(img.height):
            for x in range(img.width):
                pi = px[x, y]
                r, g, b = cols[pi]
                o = (y * img.width + x) * 4
                buf[o:o + 4] = bytes((r, g, b, 255 if pi else 0))
        (dest / f"{name}.bin").write_bytes(bytes(buf))
        print(f"intro: {name} {img.width}x{img.height}")
    print(f"intro: pika_bg {len(out)} bytes")


def extract_controls_guide(ref: Path, out_root: Path) -> None:
    """The controls guide's three pages -> assets/intro/controls_guide_{1,2,3}.bin.

    The guide's BG1 is the shared `bg_tiles` art laid through
    `controls_guide_page_2/3.bin` (5x16 tiles at (1,3), src/oak_speech.c:830-833)
    over a flat stdpal_2 index-15 fill — measured (0,123,198) off the ROM's own
    pages, the same blue as the top bar. Page 1 has no art of its own: its only
    BG1 change is `FillBgTilemapBufferRect_Palette0(1, 0x3000, 1, 3, 5, 16)`, a
    solid palette-3 rect that reads as the same flat blue (:805).
    """
    dest = out_root / "intro"
    dest.mkdir(parents=True, exist_ok=True)
    base = ref / "graphics" / "oak_speech"
    fill = (0, 123, 198)

    def gba8(v: int) -> int:
        v5 = (v * 31 + 127) // 255
        return (v5 << 3) | (v5 >> 2)

    tiles_img = Image.open(base / "bg_tiles.png")
    raw = tiles_img.getpalette() or []
    pal = [tuple(gba8(v) for v in raw[i * 3:i * 3 + 3]) for i in range(len(raw) // 3)]
    tiles = png_tiles(base / "bg_tiles.png", (tiles_img.width // 8) * (tiles_img.height // 8))
    for page, src in ((1, None), (2, "controls_guide_page_2.bin"), (3, "controls_guide_page_3.bin")):
        out = bytearray(240 * 160 * 4)
        for py in range(160):
            for px_ in range(240):
                o = (py * 240 + px_) * 4
                out[o:o + 3] = bytes(fill)
                out[o + 3] = 255
        if src is not None:
            tilemap = (base / src).read_bytes()
            for ty in range(16):
                for tx in range(5):
                    e = int.from_bytes(tilemap[(ty * 5 + tx) * 2:(ty * 5 + tx) * 2 + 2], "little")
                    idx, hf, vf = e & 0x3FF, e & 0x400, e & 0x800
                    # The entry's palette number picks one of the shared
                    # palette's four 16-colour banks: the icons are palette 3
                    # (tile data 0..15 reads as palette entries 48..63).
                    bank = ((e >> 12) & 0xF) * 16
                    if idx * 64 + 64 > len(tiles):
                        raise ValueError(f"{src}: tile {idx} out of range")
                    for y in range(8):
                        for x in range(8):
                            gx = 7 - x if hf else x
                            gy = 7 - y if vf else y
                            t = tiles[idx * 64 + gy * 8 + gx]
                            if t == 0:
                                continue  # BG palette index 0 is transparent
                            ci = bank + t
                            if ci >= len(pal):
                                ci = t  # a 16-colour sheet: banks beyond it
                            r, g, b = pal[ci]
                            sx, sy = (1 + tx) * 8 + x, (3 + ty) * 8 + y
                            if sx >= 240 or sy >= 160:
                                continue
                            o = (sy * 240 + sx) * 4
                            out[o:o + 3] = bytes((r, g, b))
        # BG1's tile row 2 holds `FillBgTilemapBufferRect_Palette0(1, 0xD002,
        # 0, 2, 30, 1)` — the bar's own shadow tile in palette 13 (stdpal_2) —
        # and the guide's art rect starts at row 3, so the ROM shows it as a
        # two-ish pixel dark band under the bar.
        spal_raw = Image.open(ref / "graphics" / "text_window" / "stdpal_2.png").getpalette() \
            if (ref / "graphics" / "text_window" / "stdpal_2.png").exists() else None
        if spal_raw is None:
            pal_lines = (ref / "graphics" / "text_window" / "stdpal_2.pal").read_text().splitlines()
            spal = [tuple(int(v) for v in pal_lines[3 + i].split()[:3]) for i in range(16)]
        else:
            spal = [tuple(spal_raw[i * 3:i * 3 + 3]) for i in range(16)]
        spal = [tuple(gba8(v) for v in c) for c in spal]
        # …and tile row 19 is the matching bottom edge
        # (`FillBgTilemapBufferRect_Palette0(1, 0xD00E, 0, 19, 30, 1)`).
        for band_row, src_tile in ((2, 2), (19, 14)):
            for tx in range(30):
                for y in range(8):
                    for x in range(8):
                        t = tiles[src_tile * 64 + y * 8 + x]
                        if t == 0:
                            continue
                        sx, sy = tx * 8 + x, band_row * 8 + y
                        if sx >= 240 or sy >= 160:
                            continue
                        o = (sy * 240 + sx) * 4
                        out[o:o + 3] = bytes(spal[t % 16])  # the GBA sees 4-bit data
        (dest / f"controls_guide_{page}.bin").write_bytes(bytes(out))
        print(f"intro: controls_guide_{page} 240x160")


def extract_naming_screen(ref: Path, out_root: Path) -> None:
    """The naming screen's backdrops -> assets/naming/{background,keyboard_1,keyboard_2}.bin.

    `MainState_FadeIn` (src/naming_screen.c:636-642) puts `background.bin` on
    BG3 and `keyboard_upper/lower.bin` on BG1/BG2; all three draw from the shared
    tile sheet `menu.png` (`LoadBgTiles(1/2/3, gNamingScreenMenu_Gfx…, 0)`, :1869)
    with `gNamingScreenMenu_Pal`'s six 16-colour banks loaded at BG 0..5 (:1884) —
    menu, page_swap_upper, page_swap_lower, page_swap_others, buttons, cursor —
    plus the keyboard's own at BG 10 (:1885). Each is a 32x20 tilemap; a tilemap
    entry's palette bits pick the bank, and BG palette index 0 is transparent.

    The keyboard's *letters* are not art: `PrintKeyboardKeys` (:1945) prints them
    into the 19x8 windows with FONT_NORMAL_COPY_1, so the port draws them as text.
    """
    dest = out_root / "naming"
    dest.mkdir(parents=True, exist_ok=True)
    base = ref / "graphics" / "naming_screen"

    def gba8(v: int) -> int:
        v5 = (v * 31 + 127) // 255
        return (v5 << 3) | (v5 >> 2)

    def read_jasc(name: str) -> list[tuple[int, int, int]]:
        lines = (base / name).read_text().splitlines()
        n = int(lines[2])
        return [tuple(gba8(int(v)) for v in lines[3 + i].split()[:3]) for i in range(n)]

    banks = [read_jasc(n) for n in ("menu.pal", "page_swap_upper.pal", "page_swap_lower.pal",
                                    "page_swap_others.pal", "buttons.pal", "cursor.pal")]
    keyboard = read_jasc("keyboard.pal")
    # Bank 15 is the text window's own (the `0xF00F` fill the background tilemap
    # is made of): `InitTextBoxGfxAndPrinters` puts the standard palette there.
    std_lines = (ref / "graphics" / "text_window" / "stdpal_0.pal").read_text().splitlines()
    stdpal = [tuple(gba8(int(v)) for v in std_lines[3 + i].split()[:3]) for i in range(16)]

    tiles_img = Image.open(base / "menu.png")
    tiles = png_tiles(base / "menu.png", (tiles_img.width // 8) * (tiles_img.height // 8))
    # The cursor sprite's sheets — `SpriteCB_Cursor`'s flashing box around the
    # current key. Each is 16x24 (three 16x8 strips in the cursor palette) and
    # the ROM's three cursor sheets are loaded back to back, so the sprite's
    # animations index across them: `sAnim_Loop` shows cursor.png's first 16x16
    # (the outline box) and `sAnim_CursorSquish` (:2347) shows
    # cursor_squished.png's then cursor_filled.png's (`ANIMCMD_FRAME(4, 8)`,
    # `ANIMCMD_FRAME(8, 8)` — tile offsets 4 and 8 = the next sheet's start).
    cpal = [tuple(gba8(v) for v in c) for c in read_jasc("cursor.pal")]
    for out_name, png in (("cursor", "cursor.png"),
                          ("cursor_squished", "cursor_squished.png"),
                          ("cursor_filled", "cursor_filled.png")):
        cur = Image.open(base / png)
        if cur.mode != "P":
            raise ValueError(f"{png}: expected indexed PNG")
        cpx = cur.load()
        cbuf = bytearray(cur.width * cur.height * 4)
        for y in range(cur.height):
            for x in range(cur.width):
                pi = cpx[x, y]
                o = (y * cur.width + x) * 4
                r, g, b = cpal[pi]
                cbuf[o:o + 4] = bytes((r, g, b, 255 if pi else 0))
        (dest / f"{out_name}.bin").write_bytes(bytes(cbuf))
        print(f"naming: {out_name} {cur.width}x{cur.height}")

    # The right-hand buttons' sprite sheets (each in its own palette from
    # gNamingScreenMenu_Pal): the page-swap frame and its button, the BACK and
    # OK buttons — `sSpriteSheets`/`sSubspriteTable_Button`.
    for out_name, png, palname, flash_ring in (
        # The box's own icons: the player's face (`pc_icon_on.png`, the
        # gender-matched head) and the `input_arrow` marker.
        ("pc_icon", "pc_icon_on.png", "menu.pal", False),
        # Rival uses a dedicated sheet/palette, not the field BLUE sprite.
        ("rival", "rival.png", "rival.pal", False),
        # The entry line's marker and its empty slots. Both templates use
        # PALTAG_PAGE_SWAP_OTHERS (`sSpriteTemplate_InputArrow`/`_Underscore`,
        # src/naming_screen.c:2432/2442) = page_swap_others.pal.
        ("input_arrow", "input_arrow.png", "page_swap_others.pal", False),
        ("underscore", "underscore.png", "page_swap_others.pal", False),
        # The page-swap frame, its button and the page's label. Verified pixel
        # by pixel against the ROM's own frame: all three are drawn in the
        # *buttons* palette (`PALTAG_BUTTONS`), not the page_swap_* ones —
        # `page_swap_frame.png` matches 725/725 and `page_swap_lower.png`
        # 192/192 with it, and nothing else.
        ("swap_frame", "page_swap_frame.png", "buttons.pal", True),
        # The page-swap button's own label ("lower"/"upper"/"symbols"), 40x8 in
        # the same palette the button uses for that page — the label sprite's
        # gfx is switched to the *next* page's sheet (`SetPageSwapButtonGfx`
        # → `sPageSwapGfxTags`), so all three are needed.
        ("swap_text", "page_swap_lower.png", "buttons.pal", False),
        ("swap_text_others", "page_swap_others.png", "buttons.pal", False),
        ("swap_text_upper", "page_swap_upper.png", "buttons.pal", False),
        # The page-swap button's colours follow the page it will swap *to*
        # (`sPageToNextPalId`): on the upper-case page that is the lower-case
        # palette — its tan (214,156,115) is page_swap_lower.pal's entry 13.
        ("swap_button", "page_swap_button.png", "buttons.pal", False),
        ("back_button", "back_button.png", "buttons.pal", True),
        ("ok_button", "ok_button.png", "buttons.pal", True),
    ):
        img = Image.open(base / png)
        if img.mode != "P":
            raise ValueError(f"{png}: expected indexed PNG")
        pcols = [tuple(gba8(v) for v in c) for c in read_jasc(palname)]
        ipx = img.load()
        buf = bytearray(img.width * img.height * 4)
        # `TryStartButtonFlash` blends palette entry **14** of the button's own
        # palette towards white (`GetButtonPalOffset`, src/naming_screen.c:989:
        # `... + 14`). The art uses entry 15 for its other dark pixels — the
        # very same (57,57,57) — so the ring is kept as its own sheet, the
        # only pixels the flash may repaint.
        ring = bytearray(img.width * img.height * 4)
        for y in range(img.height):
            for x in range(img.width):
                pi = ipx[x, y]
                o = (y * img.width + x) * 4
                r, g, b = pcols[pi]
                buf[o:o + 4] = bytes((r, g, b, 255 if pi else 0))
                if flash_ring and pi == 14:
                    ring[o:o + 4] = bytes((r, g, b, 255))
        (dest / f"{out_name}.bin").write_bytes(bytes(buf))
        print(f"naming: {out_name} {img.width}x{img.height}")
        if flash_ring:
            (dest / f"{out_name}_ring.bin").write_bytes(bytes(ring))
            print(f"naming: {out_name}_ring {img.width}x{img.height}")

    for out_name, src in (("background", "background.bin"),
                          ("keyboard_1", "keyboard_upper.bin"),
                          ("keyboard_2", "keyboard_lower.bin"),
                          ("keyboard_3", "keyboard_symbols.bin")):
        tilemap = (base / src).read_bytes()
        out = bytearray(240 * 160 * 4)
        for ty in range(20):
            for tx in range(32):
                e = int.from_bytes(tilemap[(ty * 32 + tx) * 2:(ty * 32 + tx) * 2 + 2], "little")
                idx, hf, vf = e & 0x3FF, e & 0x400, e & 0x800
                banknum = (e >> 12) & 0xF
                if banknum == 10:
                    pal = keyboard
                elif banknum == 15:
                    pal = stdpal
                else:
                    pal = banks[banknum]
                if idx * 64 + 64 > len(tiles):
                    raise ValueError(f"{src}: tile {idx} out of range")
                for y in range(8):
                    for x in range(8):
                        gx = 7 - x if hf else x
                        gy = 7 - y if vf else y
                        t = tiles[idx * 64 + gy * 8 + gx]
                        if t == 0:
                            continue
                        r, g, b = pal[t % 16]
                        px, py = tx * 8 + x, ty * 8 + y
                        if px >= 240 or py >= 160:
                            continue
                        o = (py * 240 + px) * 4
                        out[o:o + 4] = bytes((r, g, b, 255))
        (dest / f"{out_name}.bin").write_bytes(bytes(out))
        print(f"naming: {out_name} 240x160")


def write_naming_gen(gen_dir: Path, out_root: Path) -> None:
    """naming_gen.rs — the naming screen's backdrops (RGBA screens)."""
    ndir = out_root / "naming"
    rel = os.path.relpath(ndir, gen_dir).replace(os.sep, "/")
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// The naming screen's backdrop (BG3, `background.bin`), 240x160 RGBA.",
        f"pub const BACKGROUND: &[u8] = include_bytes!(\"{rel}/background.bin\");",
        "",
        "/// The two keyboard pages (BG1 `keyboard_upper.bin`, BG2",
        "/// `keyboard_lower.bin`) — drawn at the ROM's own 8/16 blend over the",
        "/// backdrop (`BLDCNT`'s `TGT2_BG1|BG2` with `BLDALPHA(12, 8)`).",
        f"pub const KEYBOARD_1: &[u8] = include_bytes!(\"{rel}/keyboard_1.bin\");",
        f"pub const KEYBOARD_2: &[u8] = include_bytes!(\"{rel}/keyboard_2.bin\");",
        f"pub const KEYBOARD_3: &[u8] = include_bytes!(\"{rel}/keyboard_3.bin\");",
        "",
        "/// The right-hand buttons: the page-swap frame (40x32), the page-swap",
        "/// button (32x16) and the BACK/OK buttons (40x24 each), each in its own",
        "/// palette from `gNamingScreenMenu_Pal`.",
        f"pub const SWAP_FRAME: &[u8] = include_bytes!(\"{rel}/swap_frame.bin\");",
        f"pub const SWAP_BUTTON: &[u8] = include_bytes!(\"{rel}/swap_button.bin\");",
        f"pub const SWAP_TEXT: &[u8] = include_bytes!(\"{rel}/swap_text.bin\");",
        f"pub const SWAP_TEXT_OTHERS: &[u8] = include_bytes!(\"{rel}/swap_text_others.bin\");",
        f"pub const SWAP_TEXT_UPPER: &[u8] = include_bytes!(\"{rel}/swap_text_upper.bin\");",
        f"pub const BACK_BUTTON: &[u8] = include_bytes!(\"{rel}/back_button.bin\");",
        f"pub const OK_BUTTON: &[u8] = include_bytes!(\"{rel}/ok_button.bin\");",
        "",
        "/// The buttons' flashing rings: the pixels `TryStartButtonFlash` repaints",
        "/// (`GetButtonPalOffset`'s entry 14, src/naming_screen.c:989) — the same",
        "/// (57,57,57) the sheets' other dark pixels use, which the flash never",
        "/// touches.",
        f"pub const SWAP_FRAME_RING: &[u8] = include_bytes!(\"{rel}/swap_frame_ring.bin\");",
        f"pub const BACK_BUTTON_RING: &[u8] = include_bytes!(\"{rel}/back_button_ring.bin\");",
        f"pub const OK_BUTTON_RING: &[u8] = include_bytes!(\"{rel}/ok_button_ring.bin\");",
        "",
        "/// The entry line's marker and its empty-slot underscore (`input_arrow`,",
        "/// `underscore`, both 8x8 in `page_swap_others.pal`).",
        f"pub const INPUT_ARROW: &[u8] = include_bytes!(\"{rel}/input_arrow.bin\");",
        f"pub const UNDERSCORE: &[u8] = include_bytes!(\"{rel}/underscore.bin\");",
        "",
        "/// The key cursor (`cursor.png`, 16x24 = three 16x8 frames in the cursor",
        "/// palette) — `SpriteCB_Cursor`'s flashing box around the current key —",
        "/// plus the two frames `sAnim_CursorSquish` plays on every character",
        "/// press (16x24 each, their art in the first 16x16).",
        f"pub const CURSOR: &[u8] = include_bytes!(\"{rel}/cursor.bin\");",
        f"pub const CURSOR_SQUISHED: &[u8] = include_bytes!(\"{rel}/cursor_squished.bin\");",
        f"pub const CURSOR_FILLED: &[u8] = include_bytes!(\"{rel}/cursor_filled.bin\");",
        f"pub const RIVAL: &[u8] = include_bytes!(\"{rel}/rival.bin\");",
        "",
    ])
    (gen_dir / "naming_gen.rs").write_text(src)
    print("naming_gen.rs written")


def write_intro_gen(gen_dir: Path, out_root: Path) -> None:
    """intro_gen.rs — the new-game intro's art (RGBA screens/sprites)."""
    idir = out_root / "intro"
    rel = os.path.relpath(idir, gen_dir).replace(os.sep, "/")
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// The Oak speech's backdrop (BG1): `oak_speech_bg.png` composed through",
        "/// its 640-entry tilemap in the shared intro palette. 240x160 RGBA.",
        f"pub const OAK_BG: &[u8] = include_bytes!(\"{rel}/oak_bg.bin\");",
        "",
        "/// Oak's portrait (`graphics/oak_speech/oak/pic.png`, 64x96 RGBA) — the",
        "/// intro loads it as BG tiles in BG palette 6 (`LoadTrainerPic`).",
        f"pub const OAK_PIC: &[u8] = include_bytes!(\"{rel}/oak_pic.bin\");",
        "",
        "/// The player's portraits (64x96 8bpp RGBA), shown in Oak's place for the",
        "/// gender question: `red/pic.png` and `leaf/pic.png`.",
        f"pub const RED_PIC: &[u8] = include_bytes!(\"{rel}/red_pic.bin\");",
        f"pub const LEAF_PIC: &[u8] = include_bytes!(\"{rel}/leaf_pic.bin\");",
        f"pub const RIVAL_PIC: &[u8] = include_bytes!(\"{rel}/rival_pic.bin\");",
        "",
        "/// The platform under Oak (`platform.png` = three 32x32 pieces stacked",
        "/// in the sheet, drawn side by side, OBJ-blend).",
        f"pub const PLATFORM: &[u8] = include_bytes!(\"{rel}/platform.bin\");",
        "",
        "/// The controls guide's three pages (240x160 RGBA): the shared",
        "/// `bg_tiles` art through `controls_guide_page_2/3.bin` at (1,3) over",
        "/// the guide's flat (0,123,198) background; page 1 is the flat screen",
        "/// alone (`FillBgTilemapBufferRect_Palette0(1, 0x3000, 1, 3, 5, 16)`).",
        f"pub const CONTROLS_GUIDE_1: &[u8] = include_bytes!(\"{rel}/controls_guide_1.bin\");",
        f"pub const CONTROLS_GUIDE_2: &[u8] = include_bytes!(\"{rel}/controls_guide_2.bin\");",
        f"pub const CONTROLS_GUIDE_3: &[u8] = include_bytes!(\"{rel}/controls_guide_3.bin\");",
        "",
        "/// The Pikachu pages' background: `bg_tiles.png` through",
        "/// `pikachu_intro/tilemap.bin` at BG1 (0,2), 240x160 RGBA.",
        f"pub const PIKA_BG: &[u8] = include_bytes!(\"{rel}/pika_bg.bin\");",
        "",
        "/// The three Pikachu sprite pieces (32x64 / 32x32 / 32x8 RGBA).",
        f"pub const PIKACHU_BODY: &[u8] = include_bytes!(\"{rel}/pikachu_body.bin\");",
        f"pub const PIKACHU_EARS: &[u8] = include_bytes!(\"{rel}/pikachu_ears.bin\");",
        f"pub const PIKACHU_EYES: &[u8] = include_bytes!(\"{rel}/pikachu_eyes.bin\");",
        "",
    ])
    (gen_dir / "intro_gen.rs").write_text(src)


def extract_berry_pouch(ref: Path, out_root: Path) -> None:
    """The BERRY POUCH screen (src/berry_pouch.c) -> assets/berry_pouch/.

      bg.bin      its 240x160 background: `background.png`'s tiles (64x56)
                  composed through `background.bin`'s 32x32 tilemap with
                  `background_female.pal` (the checkout has no male `.pal`;
                  the bag screen takes the same fallback)
      pouch.bin   the pouch sprite itself (`berry_pouch.png`, 64x64)

    Both as RGBA, index 0 transparent for the sprite.
    """
    import re as _re

    def jasc(path):
        out = []
        for line in path.read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                out.append(tuple(int(x) for x in parts))
        return out

    dest = out_root / "berry_pouch"
    dest.mkdir(parents=True, exist_ok=True)
    pal = jasc(ref / "graphics" / "berry_pouch" / "background_female.pal")
    img = Image.open(ref / "graphics" / "berry_pouch" / "background.png")
    if img.mode != "P":
        raise ValueError("berry_pouch/background.png: expected indexed PNG")
    px = img.load()
    tiles_w = img.width // TILE
    tilemap = (ref / "graphics" / "berry_pouch" / "background.bin").read_bytes()
    out = bytearray(240 * 160 * 4)
    for ty in range(20):
        for tx in range(30):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little")
            idx, hf, vf = e & 0x3FF, e & 0x400, e & 0x800
            src_ty, src_tx = idx // tiles_w, idx % tiles_w
            for y in range(TILE):
                for x in range(TILE):
                    gx = TILE - 1 - x if hf else x
                    gy = TILE - 1 - y if vf else y
                    pi = px[src_tx * TILE + gx, src_ty * TILE + gy] & 15
                    o = ((ty * TILE + y) * 240 + tx * TILE + x) * 4
                    r, g, b = pal[pi]
                    out[o : o + 4] = bytes((r, g, b, 255))
    (dest / "bg.bin").write_bytes(bytes(out))

    sprite = Image.open(ref / "graphics" / "berry_pouch" / "berry_pouch.png")
    if sprite.mode != "P":
        raise ValueError("berry_pouch.png: expected indexed PNG")
    spx = sprite.load()
    spal = sprite.getpalette() or []
    buf = bytearray(64 * 64 * 4)
    for y in range(64):
        for x in range(64):
            pi = spx[x, y] & 15
            if pi == 0:
                continue
            r, g, b = spal[pi * 3 : pi * 3 + 3]
            o = (y * 64 + x) * 4
            buf[o : o + 4] = bytes((r, g, b, 255))
    (dest / "pouch.bin").write_bytes(bytes(buf))
    print(f"berry_pouch: bg {len(out)} bytes, pouch {len(buf)} bytes")


def extract_menu_info(ref: Path, out_root: Path) -> None:
    """The list menus' info chips -> assets/menu_info/.

      tiles.bin      graphics/interface/menu_info.png as row-major nibbles
                     (128x128 = 256 8x8 tiles; `gMenuInfoElements_Gfx`)
      pal1.bin       dex_caught_pokeball.pal as RGBA (`gMenuInfoElements1_Pal`)
      pal2.bin       pokemon_types.pal as RGBA (`gMenuInfoElements2_Pal`)

    `sMenuInfoIcons` (src/list_menu.c:52) gives each chip's offset in TILE_SIZE_
    4BPP units and its pixel size: the type chips are 32x12, the TYPE / POWER /
    ACCURACY / PP / EFFECT labels 40x12, the caught ball 12x12.
    """
    src = ref / "graphics" / "interface"
    dest = out_root / "menu_info"
    dest.mkdir(parents=True, exist_ok=True)

    img = Image.open(src / "menu_info.png")
    if img.mode != "P":
        raise ValueError("menu_info.png: expected indexed PNG")
    pixels = img.load()
    tiles = bytearray()
    for ty in range(img.height // TILE):
        for tx in range(img.width // TILE):
            for y in range(TILE):
                for x in range(TILE):
                    tiles.append(pixels[tx * TILE + x, ty * TILE + y] & 0xF)
    (dest / "tiles.bin").write_bytes(bytes(tiles))
    for name, out in (("dex_caught_pokeball.pal", "pal1.bin"), ("pokemon_types.pal", "pal2.bin")):
        (dest / out).write_bytes(
            bytes(c for r, g, b in jasc_pal_all(src / name) for c in (r, g, b, 255))
        )


def extract_party_menu(ref: Path, out_root: Path) -> None:
    """The party screen (graphics/party_menu) -> assets/party_menu/.

      bg_tiles.bin   64 8x8 4bpp tile nibbles (bg.png, row-major)
      bg_pal.bin     the sheet's palette as 176 RGBA colours (11 banks:
                     a tile's visible colour is pal[bank * 16 + nibble],
                     the bank coming from the layer's tilemap entry)
      bg_map.bin     the party background's 32x32 u16 tilemap (bg.bin)
      slot_*.bin     the slot tilemaps (u8 tile indices, row-major):
                     slot_main 10x7, slot_main_no_hp 10x7, slot_wide 18x3,
                     slot_wide_no_hp 18x3, slot_wide_empty 18x3
    """
    src = ref / "graphics" / "party_menu"
    dest = out_root / "party_menu"
    dest.mkdir(parents=True, exist_ok=True)

    img = Image.open(src / "bg.png")
    if img.mode != "P":
        raise ValueError("bg.png: expected indexed PNG")
    pal = img.getpalette() or []
    (dest / "bg_pal.bin").write_bytes(
        bytes(c for i in range(len(pal) // 3) for c in (*pal[i * 3 : i * 3 + 3], 255))
    )
    # The sheet's pixels are global palette indices (bank * 16 + colour); a
    # 4bpp tile keeps only the in-bank nibble.
    pixels = img.load()
    tiles = bytearray()
    for ty in range(img.height // TILE):
        for tx in range(img.width // TILE):
            for y in range(TILE):
                for x in range(TILE):
                    tiles.append(pixels[tx * TILE + x, ty * TILE + y] & 0xF)
    (dest / "bg_tiles.bin").write_bytes(bytes(tiles))
    shutil.copyfile(src / "bg.bin", dest / "bg_map.bin")
    for name in (
        "slot_main",
        "slot_main_no_hp",
        "slot_wide",
        "slot_wide_no_hp",
        "slot_wide_empty",
        "cancel_button",
        "confirm_button",
    ):
        shutil.copyfile(src / f"{name}.bin", dest / f"{name}.bin")

    # Sprites as frame sheets of RGBA (index 0 transparent): the ball mark
    # (2 frames of 32x32 — closed, open), the held-item mark (2 of 8x8) and
    # the ailment icons (8 frames of 32x8, the battle interface's sheet).
    def sheet_rgba(path: Path, frame_w: int, frame_h: int) -> bytes:
        img = Image.open(path)
        if img.mode != "P":
            raise ValueError(f"{path.name}: expected indexed PNG")
        pal = img.getpalette() or []
        out = bytearray()
        for fy in range(img.height // frame_h):
            for fx in range(img.width // frame_w):
                for y in range(frame_h):
                    for x in range(frame_w):
                        pi = img.getpixel((fx * frame_w + x, fy * frame_h + y))
                        o = pi * 3
                        out += bytes((pal[o], pal[o + 1], pal[o + 2], 255 if pi else 0))
        return bytes(out)

    (dest / "pokeball.bin").write_bytes(sheet_rgba(src / "pokeball.png", 32, 32))
    (dest / "pokeball_small.bin").write_bytes(sheet_rgba(src / "pokeball_small.png", 16, 16))
    (dest / "hold_icons.bin").write_bytes(sheet_rgba(src / "hold_icons.png", 8, 8))
    (dest / "status_icons.bin").write_bytes(
        sheet_rgba(ref / "graphics" / "interface" / "status_icons.png", 32, 8)
    )


def extract_hatch(ref: Path, out_root: Path) -> None:
    """The egg-hatch cutscene (src/daycare.c CB2_EggHatch_0/1) -> assets/hatch/.

      egg.bin           egg_hatch.png's four 32x32 frames (64 8x8 tiles,
                        row-major, one palette index per pixel): the cracking
                        egg, one 1024-byte frame per the sprite's tile offsets
                        0/16/32/48
      egg_pal.bin       graphics/pokemon/egg/normal.pal as 16 RGBA colours
                        (the egg sheet's own palette)
      shard.bin         egg_shard.png's four 8x8 shell tiles (256 bytes)
      trade_tiles.bin   gba.png's 160 8x8 tiles — the shrouded trade cable the
                        scene borrows (LoadBgTiles(1, gTradeGba_Gfx, 0x1420, 0)
                        loads the sheet's first 160 tiles)
      trade_pal.bin     graphics/trade/gba_pal2.pal as 48 RGBA colours (BG
                        palette banks 1..3)
      trade_map.bin     graphics/trade/shadow_map.bin verbatim: the 64x32-tile
                        map (512x256, two 32x32 screen blocks back to back)
                        copied into the tilemap buffer
                        (CopyToTilemapBuffer(1, gTradeOrHatchMonShadowTilemap,
                        0x1000, 0))
    """
    src = ref / "graphics"
    dest = out_root / "hatch"
    dest.mkdir(parents=True, exist_ok=True)

    (dest / "egg.bin").write_bytes(png_tiles(src / "misc" / "egg_hatch.png", 64))
    (dest / "egg_pal.bin").write_bytes(
        bytes(
            c
            for r, g, b in jasc_pal_all(src / "pokemon" / "egg" / "normal.pal")
            for c in (r, g, b, 255)
        )
    )
    (dest / "shard.bin").write_bytes(png_tiles(src / "misc" / "egg_shard.png", 4))
    (dest / "trade_tiles.bin").write_bytes(png_tiles(src / "trade" / "gba.png", 160))
    (dest / "trade_pal.bin").write_bytes(
        bytes(
            c
            for r, g, b in jasc_pal_all(src / "trade" / "gba_pal2.pal")
            for c in (r, g, b, 255)
        )
    )
    shutil.copyfile(src / "trade" / "shadow_map.bin", dest / "trade_map.bin")


def extract_mail(ref: Path, out_root: Path) -> None:
    """The twelve MAIL stationeries (src/mail.c) -> assets/mail/.

      <name>.bin    one 240x160 RGBA layer per stationery (`sGfxHeaders`'
                    tiles + map through the stationery's own `palette.pal`).
                    Tile index 0 — the ROM's border band — comes out
                    transparent: BG tiles with palette index 0 show what is
                    behind them, which is why the ROM's mail screen shows the
                    backdrop pattern around the letter (verified against the
                    ROM's own frame, docs/regression-m506).
      pattern.bin   that backdrop, 8x8 palette indices: `sBgTemplates` fills
                    BG2 with the art sheet's tile 1 (`FillBgTilemapBufferRect_
                    Palette0(2, 0x001, …)`) and the palette's 10/11 are the
                    *gender* colours (`sGenderPals`), so the caller tints it.

    The sheet is 8x8 cells, row-major (anything wider is wrapped); the map is
    32x20 two-byte BG entries covering the screen.
    """
    def jasc(path):
        out = []
        for line in path.read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                out.append(tuple(int(x) for x in parts))
        return out

    names = ["orange", "harbor", "glitter", "mech", "wood", "wave",
             "bead", "shadow", "tropic", "dream", "fab", "retro"]
    dest = out_root / "mail"
    dest.mkdir(parents=True, exist_ok=True)
    pattern = None
    for name in names:
        src = ref / "graphics" / "mail" / name
        pal = jasc(src / "palette.pal")
        img = Image.open(src / "tiles.png")
        if img.mode != "P":
            raise ValueError(f"mail/{name}/tiles.png: expected indexed PNG")
        px = img.load()
        tiles_w = img.width // TILE
        tilemap = (src / "map.bin").read_bytes()
        out = bytearray(240 * 160 * 4)
        for ty in range(20):
            for tx in range(30):
                e = int.from_bytes(tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little")
                idx, hf, vf = e & 0x3FF, e & 0x400, e & 0x800
                src_ty, src_tx = idx // tiles_w, idx % tiles_w
                for y in range(TILE):
                    for x in range(TILE):
                        gx = TILE - 1 - x if hf else x
                        gy = TILE - 1 - y if vf else y
                        pi = px[src_tx * TILE + gx, src_ty * TILE + gy] & 15
                        if pi == 0:
                            continue  # the border band: the backdrop shows
                        o = ((ty * TILE + y) * 240 + tx * TILE + x) * 4
                        r, g, b = pal[pi]
                        out[o : o + 4] = bytes((r, g, b, 255))
        (dest / f"{name}.bin").write_bytes(bytes(out))
        if pattern is None:
            # Tile 1 of the sheet (8x8 at (8, 0)): the two-tone stripe field.
            pattern = bytes(px[8 + x, y] & 15 for y in range(TILE) for x in range(TILE))
        print(f"mail/{name}: {len(out)} bytes")
    (dest / "pattern.bin").write_bytes(pattern)
    print(f"mail: pattern {len(pattern)} bytes")


def extract_easy_chat(ref: Path, out_root: Path) -> None:
    """The EASY CHAT screen's art and word tables (src/easy_chat_3.c,
    src/easy_chat.c) -> assets/easy_chat/.

      window.bin      the screen chrome (BG3): window.png's tiles (8x88, one
                      tile column) through window.bin's 32x20 tilemap, in the
                      PNG's own palette (`gEasyChatWindow_Gfx` /
                      `_Tilemap` / `_Pal`)
      frame.bin       the phrase frame (BG1, `sTextInputFrame_Gfx`): 32x24
                      RGBA in `text_input_frame_orange.pal`, index 0
                      transparent — the frame is drawn as a ring around the
                      field window, its middle tiles are palette index 0
      cursor_triangle.bin / cursor_rectangle.bin / scroll.bin / buttons.bin
                      the cursor and button sprites (triangle_cursor.png,
                      rectangle_cursor.png 64x128, scroll_indicator.png 16x32,
                      start_select_buttons.png 32x16), index 0 transparent
      words.json      the selectable word groups: for each group of the
                      `sEasyChatGroups` table (src/data/easy_chat/
                      easy_chat_groups.h) its name and its *enabled* words in
                      the ROM's own order. Literal-word groups carry their
                      text; the POKéMON / MOVE groups carry the symbol list
                      (sEasyChatGroup_Pokemon's `SPECIES_*`, Move1/Move2's
                      `MOVE_*`) plus the two name tables (species_names.h,
                      move_names.h) to resolve them with.
    """
    import re as _re

    def png_rgba(path, want=None, pal_override=None):
        img = Image.open(path)
        if img.mode != "P":
            raise ValueError(f"{path.name}: expected indexed PNG")
        px = img.load()
        pal = pal_override if pal_override else (img.getpalette() or [])
        w = want[0] if want else img.width
        h = want[1] if want else img.height
        out = bytearray(w * h * 4)
        for y in range(h):
            for x in range(w):
                pi = px[x, y] & 15
                if pi == 0:
                    continue
                r, g, b = pal[pi * 3 : pi * 3 + 3]
                o = (y * w + x) * 4
                out[o : o + 4] = bytes((r, g, b, 255))
        return bytes(out)

    def jasc(path):
        out = []
        for line in path.read_text().split("\n"):
            parts = line.split()
            if len(parts) == 3 and all(x.isdigit() for x in parts):
                out.append(tuple(int(x) for x in parts))
        return out

    src = ref / "graphics" / "easy_chat"
    dest = out_root / "easy_chat"
    dest.mkdir(parents=True, exist_ok=True)

    # BG3 chrome: the whole screen, no transparency (index 0 is used).
    img = Image.open(src / "window.png")
    px = img.load()
    pal = img.getpalette() or []
    tilemap = (src / "window.bin").read_bytes()
    out = bytearray(240 * 160 * 4)
    for ty in range(20):
        for tx in range(30):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little")
            idx, hf, vf = e & 0x3FF, e & 0x400, e & 0x800
            for y in range(TILE):
                for x in range(TILE):
                    gx = TILE - 1 - x if hf else x
                    gy = TILE - 1 - y if vf else y
                    pi = px[gx, idx * TILE + gy] & 15
                    o = ((ty * TILE + y) * 240 + tx * TILE + x) * 4
                    r, g, b = pal[pi * 3 : pi * 3 + 3]
                    out[o : o + 4] = bytes((r, g, b, 255))
    (dest / "window.bin").write_bytes(bytes(out))

    frame_pal = [c for c in jasc(src / "text_input_frame_orange.pal")]
    flat = [v for c in frame_pal for v in c]
    (dest / "frame.bin").write_bytes(png_rgba(src / "text_input_frame.png", pal_override=flat))
    (dest / "cursor_triangle.bin").write_bytes(png_rgba(src / "triangle_cursor.png"))
    (dest / "cursor_rectangle.bin").write_bytes(png_rgba(src / "rectangle_cursor.png"))
    (dest / "scroll.bin").write_bytes(png_rgba(src / "scroll_indicator.png"))
    (dest / "buttons.bin").write_bytes(png_rgba(src / "start_select_buttons.png"))
    print(f"easy_chat: art {len(out)} px chrome, frame/sprite sheets")
    _extract_easy_chat_words(ref, dest)


def _extract_easy_chat_words(ref: Path, dest: Path) -> None:
    """The `sEasyChatGroups` word tables (src/data/easy_chat/) as words.json.

    Each group's entry is either `{ .text = sEasyChatWord_X, .enabled = ... }`
    (literal words, the string table is at the top of the same header) or a
    `const u8 *const` list of the same; the species/move groups hold
    `SPECIES_*` / `MOVE_*` values instead, which the port resolves through the
    name tables shipped alongside."""
    import re as _re

    order = ["pokemon", "trainer", "status", "battle", "greetings", "people",
             "voices", "speech", "endings", "feelings", "conditions", "actions",
             "lifestyle", "hobbies", "time", "misc", "adjectives", "events",
             "move_1", "move_2", "trendy_saying", "pokemon2"]
    counts = {}
    head = (ref / "src" / "data" / "easy_chat" / "easy_chat_groups.h").read_text()
    for m in _re.finditer(r"\.numWords = (\d+),\s*\n\s*\.numEnabledWords = (\d+)", head):
        counts[len(counts)] = (int(m.group(1)), int(m.group(2)))
    names = dict(_re.findall(r"\[EC_GROUP_([A-Z_0-9]+)\] = (gEasyChatGroupName_\w+)",
                             (ref / "src" / "easy_chat.c").read_text()))
    group_names = {}
    for m in _re.finditer(r'gEasyChatGroupName_(\w+)\[\] = _\("([^"]+)"\)',
                          (ref / "src" / "strings.c").read_text()):
        group_names["gEasyChatGroupName_" + m.group(1)] = m.group(2)

    def name_tables():
        out = {}
        for key, rel in (("species", "species_names.h"), ("moves", "move_names.h")):
            table = {}
            for m in _re.finditer(r'\[(\w+)\]\s*= _\("([^"]+)"\)',
                                  (ref / "src" / "data" / "text" / rel).read_text()):
                table[m.group(1)] = m.group(2)
            out[key] = table
        return out

    tables = name_tables()
    groups = []
    for i, gid in enumerate(order):
        path = ref / "src" / "data" / "easy_chat" / f"easy_chat_group_{gid}.h"
        text = path.read_text()
        strings = {}
        for m in _re.finditer(r'static const u8 (sEasyChatWord_\w+)\[\] = _\("([^"]+)"\)', text):
            strings[m.group(1)] = m.group(2)
        num, enabled = counts.get(i, (0, 0))
        # Literal-word groups: struct entries carrying .enabled and the
        # .alphabeticalOrder the *displayed* list is keyed by — the ROM walks
        # the array but hands out `EC_WORD(group, alphabeticalOrder)`
        # (`GetUnlockedWordsInECGroup`, src/easy_chat.c), so the list the
        # player sees is the alphabetical one. Pointer lists have neither.
        entries = _re.findall(
            r"\.text = (sEasyChatWord_\w+),\s*\n\s*\.alphabeticalOrder = (\d+),"
            r"\s*\n\s*\.enabled = (TRUE|FALSE)", text)
        if entries:
            # `GetUnlockedWordsInECGroup` walks the array and hands out
            # `EC_WORD(group, wordInfo[i].alphabeticalOrder)`, and an EC index
            # resolves back to the array entry of that number — so the list the
            # player sees is the array *permuted* by the alphabeticalOrder
            # field (the alphabetical ranking of each word).
            table = [strings[w] for w, _o, _e in entries]
            words = [table[int(o)] for _w, o, en in entries if en == "TRUE"]
        else:
            listed = _re.findall(r"^\s+(sEasyChatWord_\w+),\s*$", text, _re.M)
            words = [strings[s] for s in listed]
        if not words and gid != "trendy_saying":
            # species / move groups: values, resolved through the name tables
            syms = _re.findall(r"^\s+(SPECIES_\w+|MOVE_\w+),\s*$", text, _re.M)
            table = tables["species"] if syms and syms[0].startswith("SPECIES_") else tables["moves"]
            words = [table.get(s, s) for s in syms]
        if enabled and len(words) > enabled:
            words = words[:enabled]
        group_names_entry = names.get(gid.upper())
        title = group_names.get(group_names_entry, gid.upper()) if group_names_entry else gid.upper()
        groups.append({"id": gid.upper(), "name": title, "num_words": num,
                       "enabled_words": enabled, "words": words})
    (dest / "words.json").write_text(json.dumps(groups, indent=1) + "\n")
    print(f"easy_chat: {len(groups)} groups, "
          f"{sum(len(g['words']) for g in groups)} words")


def extract_battle_interface(ref: Path, out_root: Path) -> None:
    """Battle screen chrome -> assets/battle_interface/.

      textbox_frame.bin   the BG0 message-box frame, 240x160 RGBA (index 0
                          transparent) — composed from textbox.bin + textbox.png
                          exactly like a battle background
      elements.json/.bin  the healthbox element strips (HP bars in their nine
                          fill levels, EXP bar, status badges, party-summary
                          and caught balls) as 8x8 RGBA tiles
      shadow.bin          the enemy mon's ground shadow (32x8 RGBA)
      palette.bin         healthbox.pal as 16 RGBA colours (panel fill/border)
      party_summary_bar.bin  the 128x8 party-summary tray (party_summary_bar.png)
    """
    src = ref / "graphics" / "battle_interface"
    dest = out_root / "battle_interface"
    dest.mkdir(parents=True, exist_ok=True)

    # ── message-box frame (BG0) ──
    img = Image.open(src / "textbox.png")
    if img.mode != "P":
        raise ValueError("textbox.png: expected indexed PNG")
    tiles_w = img.width // TILE
    tiles = png_tiles(src / "textbox.png", tiles_w * (img.height // TILE))
    pal = jasc_pal_all(src / "textbox1.pal") + jasc_pal_all(src / "textbox2.pal")
    tilemap = (src / "textbox.bin").read_bytes()
    out = bytearray(BATTLE_SCREEN_W * BATTLE_SCREEN_H * 4)
    for ty in range(BATTLE_SCREEN_H // TILE):
        for tx in range(BATTLE_SCREEN_W // TILE):
            e = int.from_bytes(tilemap[(ty * 32 + tx) * 2 : (ty * 32 + tx) * 2 + 2], "little")
            idx, hf, vf, bank = e & 0x3FF, e & 0x400, e & 0x800, (e >> 12) & 0xF
            for y in range(TILE):
                for x in range(TILE):
                    gx = TILE - 1 - x if hf else x
                    gy = TILE - 1 - y if vf else y
                    pi = tiles[idx * 64 + gy * TILE + gx]
                    # BG palette index 0 is the transparent backdrop.
                    o = ((ty * TILE + y) * BATTLE_SCREEN_W + tx * TILE + x) * 4
                    if pi:
                        r, g, b = pal[bank * 16 + pi]
                        out[o : o + 4] = bytes((r, g, b, 255))
    (dest / "textbox_frame.bin").write_bytes(bytes(out))
    (dest / "textbox_pal.bin").write_bytes(
        bytes(c for r, g, b in pal for c in (r, g, b, 255))
    )

    # ── healthbox elements ──
    # The sheet is drawn with several sprite palettes (the HP bars read
    # healthbar.pal, the status badges their own), so the source PNG's own
    # palette — one 16-colour bank per consumer — carries the intended colour
    # of every pixel; the .4bpp conversion keeps only the low nibble.
    elems = Image.open(src / "healthbox_elements.png")
    if elems.mode != "P":
        raise ValueError("healthbox_elements.png: expected indexed PNG")
    epal = elems.getpalette() or []
    etiles_w = elems.width // TILE
    etiles = png_tiles(src / "healthbox_elements.png", etiles_w * (elems.height // TILE))

    def tile_rgba(k: int) -> bytes:
        out = bytearray()
        for i in range(64):
            pi = etiles[k * 64 + i]
            o = pi * 3
            out += bytes((epal[o], epal[o + 1], epal[o + 2], 255 if pi else 0))
        return bytes(out)

    index, blob = {}, bytearray()
    for name, first, count in BATTLE_IFACE_ELEMENTS:
        index[name] = {
            "tiles": count,
            "width": count * TILE,
            "height": TILE,
            "offset": len(blob),
        }
        for k in range(first, first + count):
            blob += tile_rgba(k)
    (dest / "elements.json").write_text(json.dumps({"elements": index}, indent=1) + "\n")
    (dest / "elements.bin").write_bytes(bytes(blob))

    # ── healthbox art ──
    # healthbox.pal is the sprite palette both boxes are drawn with; index 0
    # is transparent (the boxes are OAM sprites).
    #
    # The sheets are TILE-ordered: each box is two OAM sprites (src/
    # battle_interface.c:552-566) and each sprite renders its own contiguous
    # run of tiles 8 tiles per row, so the sheet's 16-tiles-per-row layout has
    # to be re-wrapped to the two 8-tile-wide halves the sprites show.
    hpal = jasc_pal_all(src / "healthbox.pal")

    def compose_healthbox(
        png: str, sprite_w: int, sprite_h: int, sprites: int, scratch: tuple = ()
    ) -> bytes:
        img = Image.open(src / png)
        if img.mode != "P":
            raise ValueError(f"{png}: expected indexed PNG")
        sheet_w = img.width // TILE
        tiles = png_tiles(src / png, sheet_w * (img.height // TILE))
        w, h = sprite_w * sprites * TILE, sprite_h * TILE
        out = bytearray(w * h * 4)
        for sp in range(sprites):
            for ly in range(sprite_h):
                for lx in range(sprite_w):
                    k = sp * sprite_w * sprite_h + ly * sprite_w + lx
                    for y in range(TILE):
                        for x in range(TILE):
                            pi = tiles[k * 64 + y * TILE + x]
                            r, g, b = hpal[pi] if pi else (0, 0, 0)
                            dx = sp * sprite_w * TILE + lx * TILE + x
                            dy = ly * TILE + y
                            o = (dy * w + dx) * 4
                            out[o : o + 4] = bytes((r, g, b, 255 if pi else 0))
        # Tiles the game pastes rendered text over at runtime hold scratch art
        # in the sheet and are never visible as graphics. TextIntoHealthboxObject
        # writes the window's second row into the `width` tiles at `start + 8`
        # (windowWidth tiles, 32 B each) and only the bottom three rows
        # (bytes 20..31) of the `width` tiles at `start`; the fill comes from
        # FillWindowPixelBuffer(winId, PIXEL_FILL(2)), so blank them to palette
        # 2 — otherwise the sheet's leftover "Lv" shows through.
        fill = hpal[2]
        for start, width in scratch:
            for j in range(width):
                for tile, y0 in ((start + j, 5), (start + 8 + j, 0)):
                    r = tile % (sprite_w * sprite_h)
                    sp, lx, ly = tile // (sprite_w * sprite_h), r % sprite_w, r // sprite_w
                    ox = sp * sprite_w * TILE + lx * TILE
                    oy = ly * TILE
                    for y in range(y0, TILE):
                        for x in range(TILE):
                            o = ((oy + y) * w + ox + x) * 4
                            out[o : o + 4] = bytes((*fill, 255))
        return bytes(out)

    # Opponent: 64 tiles = two 8x4-tile (64x32) sprites. The nickname window
    # starts at tile 1 (OBJ_VRAM0 + 0x20) and the level at tile 32
    # (+ 0x400), 7 and 3 tiles wide (UpdateNickInHealthbox,
    # UpdateLvlInHealthbox).
    (dest / "healthbox_opponent.bin").write_bytes(
        compose_healthbox("healthbox_singles_opponent.png", 8, 4, 2, ((1, 7), (32, 3)))
    )
    # Player: 128 tiles = two 8x8-tile (64x64) sprites; nickname at tile 2
    # (0x40), current HP at 23 (0x2E0) and 80 (0xA00), max HP at 82 (0xA40),
    # level at 65 (0x820) and the single spare tile at 64 (0x800).
    (dest / "healthbox_player.bin").write_bytes(
        compose_healthbox(
            "healthbox_singles_player.png",
            8,
            8,
            2,
            ((2, 6), (23, 1), (64, 1), (65, 3), (80, 2), (82, 2)),
        )
    )
    # Safari: the player's box in a Safari Zone battle. Same two 64x64 sprites
    # (CreateSafariPlayerHealthboxSprites), the second one at tile +64. The
    # sheet keeps artwork where the ROM's two runtime texts are painted
    # (UpdateSafariBallsTextOnHealthbox writes 2 tiles at 0x40 and 6 at 0x800,
    # UpdateLeftNoOfBallsTextOnHealthbox 2 at 0x2C0 and 4 at 0xA00), so those
    # sheet tiles are blanked to the panel fill like the other boxes' text
    # slots — the port draws the text itself.
    safari = bytearray(compose_healthbox("healthbox_safari.png", 8, 8, 2))
    fill = hpal[2]
    for k in (2, 3, 64, 65, 66, 67, 68, 69, 22, 23, 80, 81, 82, 83):
        sprite, r = k // 64, k % 64
        lx, ly = r % 8, r // 8
        ox, oy = sprite * 64 + lx * TILE, ly * TILE
        for y in range(TILE):
            for x in range(TILE):
                o = ((oy + y) * 128 + ox + x) * 4
                safari[o : o + 4] = bytes((*fill, 255))
    (dest / "healthbox_safari.bin").write_bytes(bytes(safari))

    # Doubles: both boxes are the opponent's 64x32 two-sprite layout
    # (healthbox_doubles_{player,opponent}.png are 128x32 sheets). The windows
    # the ROM paints over them — the nickname and the level
    # (UpdateNickInHealthbox/UpdateLvlInHealthbox) — hold scratch art in the
    # sheets and are blanked to the panel fill like the singles boxes. The two
    # sides' windows sit at different tiles: the player's nickname starts at
    # the main sprite's tile 2 with the level at 33 (battle_interface.c:1536,
    # :779 — the same slots the singles player box uses), the opponent's at
    # tile 1 and 32 (:1546, :784). Blanking the *player* sheet's tile 1 ate the
    # left frame's edge (M538: 4 px of border the ROM shows) — so the doubles
    # player, like the singles one, keeps tile 1.
    (dest / "healthbox_doubles_player.bin").write_bytes(
        compose_healthbox("healthbox_doubles_player.png", 8, 4, 2, ((2, 6), (32, 4)))
    )
    (dest / "healthbox_doubles_opponent.bin").write_bytes(
        compose_healthbox("healthbox_doubles_opponent.png", 8, 4, 2, ((1, 7), (32, 3)))
    )

    # ── enemy shadow + palette ──
    shadow = Image.open(src / "enemy_mon_shadow.png")
    if shadow.mode != "P":
        raise ValueError("enemy_mon_shadow.png: expected indexed PNG")
    spal = shadow.getpalette() or []
    sbytes = bytearray()
    for pi in shadow.tobytes():
        if pi:
            sbytes += bytes((spal[pi * 3], spal[pi * 3 + 1], spal[pi * 3 + 2], 255))
        else:
            sbytes += bytes((0, 0, 0, 0))
    (dest / "shadow.bin").write_bytes(bytes(sbytes))
    (dest / "palette.bin").write_bytes(
        bytes(c for r, g, b in jasc_pal_all(src / "healthbox.pal") for c in (r, g, b, 255))
    )

    # ── party-summary bar ──
    # 128x8 drawn with healthbox.pal (the PNG's own palette is that palette).
    bar = Image.open(src / "party_summary_bar.png")
    if bar.mode != "P":
        raise ValueError("party_summary_bar.png: expected indexed PNG")
    bbytes = bytearray()
    for pi in bar.tobytes():
        r, g, b = hpal[pi] if pi else (0, 0, 0)
        bbytes += bytes((r, g, b, 255 if pi else 0))
    (dest / "party_summary_bar.bin").write_bytes(bytes(bbytes))
    # Native OBJ VRAM uses tile order and the left pixel in the LOW nibble.
    # The older UI helper returns the opposite nibble order for its decoder.
    tiled = _png_4bpp_tiles(bar)
    (dest / "party_summary_bar.4bpp").write_bytes(
        bytes(((value & 15) << 4) | (value >> 4) for value in tiled)
    )


# The twelve battle balls (ItemIdToBallId, src/battle_anim_special.c) and the
# decomp graphics each draws from: graphics/interface/ball/<kind>.png, a
# 16x48 sheet of three frames, plus the standalone lid-off shell.
BATTLE_BALLS = (
    "poke", "great", "ultra", "master", "safari", "net",
    "dive", "nest", "repeat", "timer", "luxury", "premier",
)


def extract_battle_balls(ref: Path, out_root: Path) -> None:
    """The battle Poké Balls -> assets/battle_balls/<kind>.bin.

    `gBallSpriteSheets` (src/pokeball.c) holds the twelve 16x16 ball sheets as
    three frames each: the closed ball, the ball's own opening frame, and the
    lid-off shell. `LoadBallGfx` preserves the third frame for Dive, Luxury
    and Premier; for the other nine kinds it decompresses indices from
    `gOpenPokeballGfx` (graphics/interface/ball_open.png) over that frame,
    retaining the ball kind's own palette. Each
    <kind>.bin keeps those three frames in that order as 16x16 RGBA, index 0
    transparent — the frames the send-out plays (closed -> open -> shell,
    SpriteCB_ReleaseMonFromBall's sBallAnimSeq1).

    The decomp palettes hold 8-bit colours; the GBA stores 5-bit ones, and the
    emulator expands them as (v5 << 3) | (v5 >> 2) — the Poké Ball PNG's red
    213 becomes RGB5 26, then 214. Re-expanding here keeps the port's frames
    pixel-identical to the ROM's (docs/regression-m449).
    """
    src = ref / "graphics" / "interface"
    dest = out_root / "battle_balls"
    dest.mkdir(parents=True, exist_ok=True)

    def gba8(v: int) -> int:
        v5 = (v * 31 + 127) // 255
        return (v5 << 3) | (v5 >> 2)

    def frames_rgba(imgs, pal) -> bytes:
        out = bytearray()
        for img in imgs:
            for y in range(16):
                for x in range(16):
                    pi = img.getpixel((x, y))
                    if pi:
                        o = pi * 3
                        out += bytes(
                            (gba8(pal[o]), gba8(pal[o + 1]), gba8(pal[o + 2]), 255)
                        )
                    else:
                        out += bytes(4)
        return bytes(out)

    shell = Image.open(src / "ball_open.png")
    if shell.mode != "P":
        raise ValueError("ball_open.png: expected indexed PNG")

    for kind in BATTLE_BALLS:
        img = Image.open(src / "ball" / f"{kind}.png")
        if img.mode != "P":
            raise ValueError(f"ball/{kind}.png: expected indexed PNG")
        pal = img.getpalette() or []
        frames = [
            img.crop((0, fy * 16, 16, fy * 16 + 16)) for fy in range(3)
        ]
        # Literal LoadBallGfx exclusions, not a test for a blank third frame:
        # Timer has nonblank source art but still receives the shared indices.
        if kind not in ("dive", "luxury", "premier"):
            frames[2] = shell
        (dest / f"{kind}.bin").write_bytes(
            frames_rgba(frames, pal)
        )

    # The ball-open burst's own sprite (`gBattleAnimSpriteGfx_Particles` +
    # `gBattleAnimSpritePal_CircleImpact`, loaded by `LoadBallParticleGfx`):
    # graphics/battle_anims/sprites/particles.png, eight 8x8 frames the ball
    # kinds' animations pick from (sBallParticleAnimNums).
    parts = Image.open(ref / "graphics" / "battle_anims" / "sprites" / "particles.png")
    if parts.mode != "P":
        raise ValueError("particles.png: expected indexed PNG")
    ppal = parts.getpalette() or []
    out = bytearray()
    for fy in range(8):
        for y in range(8):
            for x in range(8):
                pi = parts.getpixel((x, fy * 8 + y))
                if pi:
                    o = pi * 3
                    out += bytes(
                        (gba8(ppal[o]), gba8(ppal[o + 1]), gba8(ppal[o + 2]), 255)
                    )
                else:
                    out += bytes(4)
    (dest / "particles.bin").write_bytes(bytes(out))


# `sMenuInfoIcons`' type rows (src/list_menu.c:52) in TYPE_* order
# (NORMAL = 0): each chip is a 32x12 icon at this tile offset in the sheet.
TYPE_ICON_OFFSETS = [
    0x20,  # NORMAL
    0x64,  # FIGHTING
    0x60,  # FLYING
    0x80,  # POISON
    0x48,  # GROUND
    0x44,  # ROCK
    0x6C,  # BUG
    0x68,  # GHOST
    0x88,  # STEEL
    0xA4,  # MYSTERY (unused type)
    0x24,  # FIRE
    0x28,  # WATER
    0x2C,  # GRASS
    0x40,  # ELECTRIC
    0x84,  # PSYCHIC
    0x4C,  # ICE
    0xA0,  # DRAGON
    0x8C,  # DARK
]


# `sKeypadIcons`' tile offsets (src/text.c:81) for the buttons the summary's
# controls string uses, in the order KEYPAD_ICONS lists them.
KEYPAD_ICON_OFFSETS = [0x0, 0x1, 0xE, 0xF, 0x20, 0x21]  # A, B, LEFT, RIGHT, UPDOWN, LEFTRIGHT


def extract_summary_indicators(ref: Path, out_root: Path) -> None:
    """The Summary's own status, marking-combo and cured-Pokerus OBJ sheets."""
    dest = out_root / "summary"
    dest.mkdir(parents=True, exist_ok=True)

    def indexed_obj(png: Path, width: int, height: int, palette=None) -> bytes:
        image = Image.open(png)
        if image.mode != "P" or image.size != (width, height):
            raise ValueError(f"{png}: unexpected indicator sheet")
        if palette is None:
            embedded = image.getpalette() or []
            palette = [tuple(embedded[i:i + 3]) for i in range(0, 48, 3)]
        # Original gbagfx WriteGbaPalette/ReadGbaPalette use x/8 and
        # integer x*255/31. Index0 is OBJ-transparent regardless of its RGB.
        colors = [tuple(channel // 8 * 255 // 31 for channel in color)
                  for color in palette]
        pixels = image.load()
        result = bytearray()
        for y in range(height):
            for x in range(width):
                index = pixels[x, y] & 15
                result += bytes((*colors[index], 255)) if index else bytes(4)
        return bytes(result)

    (dest / "status_icons.bin").write_bytes(indexed_obj(
        ref / "graphics/summary_screen/status_ailment_icons.png", 32, 64))
    # Shared glyphs, Summary palette: storage's gray marking RGBA is different.
    (dest / "markings.bin").write_bytes(indexed_obj(
        ref / "graphics/misc/mon_markings.png", 32, 128,
        read_jasc_pal_all(ref / "graphics/summary_screen/marking.pal")))
    (dest / "pokerus_cured.bin").write_bytes(indexed_obj(
        ref / "graphics/summary_screen/pokerus_cured.png", 8, 8))


def extract_summary(ref: Path, out_root: Path) -> None:
    """The summary screen -> assets/summary/.

      bg_tiles.bin        the 16x32-tile 4bpp sheet (bg.png, row-major nibbles)
      bg_pal.bin          its palette as RGBA (bank 0 of bg.gbapal)
      page_info_map.bin   the INFO page's 32x20 u16 tilemap (page_info.bin)
      hp_bar.bin          96x8 RGBA fill strip (hp_bar.png, index 0 transparent)
      exp_bar.bin         96x8 RGBA fill strip (exp_bar.png, same palette)
      bar_pal.bin         exp_bar.gbapal as RGBA (both bars draw with it)

    The screen is a BG tilemap screen like the party page: the page's own
    tilemap carries the panels and their labels, and the code prints the
    values into them (src/pokemon_summary_screen.c).
    """
    src = ref / "graphics" / "summary_screen"
    dest = out_root / "summary"
    dest.mkdir(parents=True, exist_ok=True)

    def gba8(v: int) -> int:
        v5 = (v * 31 + 127) // 255
        return (v5 << 3) | (v5 >> 2)

    img = Image.open(src / "bg.png")
    if img.mode != "P":
        raise ValueError("bg.png: expected indexed PNG")
    pal = img.getpalette() or []
    px = img.load()
    tiles = bytearray()
    for ty in range(img.height // TILE):
        for tx in range(img.width // TILE):
            for y in range(TILE):
                for x in range(TILE):
                    tiles.append(px[tx * TILE + x, ty * TILE + y] & 0xF)
    (dest / "bg_tiles.bin").write_bytes(bytes(tiles))
    # The page's tilemap names its banks (bits 12..15), so the whole sheet
    # palette ships: 16 banks of 16 colours, padded past the PNG's own.
    banks = 7
    out = bytearray()
    for i in range(banks * 16):
        if i * 3 + 2 < len(pal):
            out += bytes((pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], 255))
        else:
            out += bytes((0, 0, 0, 255))
    (dest / "bg_pal.bin").write_bytes(bytes(out))
    shutil.copyfile(src / "page_info.bin", dest / "page_info_map.bin")
    shutil.copyfile(src / "page_egg.bin", dest / "page_egg_map.bin")
    shutil.copyfile(src / "page_skills.bin", dest / "page_skills_map.bin")
    shutil.copyfile(src / "page_moves.bin", dest / "page_moves_map.bin")
    shutil.copyfile(src / "page_moves_info.bin", dest / "page_moves_info_map.bin")
    # BG3's fixed left pane/strip. The original symbols are named for the
    # outgoing page: MovesInfoPage is the large portrait pane, MovesPage the
    # short pane used while viewing move details.
    shutil.copyfile(src / "moves_info_page.bin", dest / "moves_base_map.bin")
    shutil.copyfile(src / "moves_page.bin", dest / "moves_details_base_map.bin")

    # The move-selection cursor (`sMoveSelectionCursorTiles_Left/Right`): each
    # sheet is 64x64 = two 64x32 frames (red, then blue — `ANIMCMD_FRAME(0)` /
    # `(0x20)`); the sprites centre frame 0 at (152, pos*28+34) and (216, ...),
    # i.e. the art covers (120, pos*28+18).. (239, ...). Index 0 transparent.
    for side, name in (("left", "move_selection_cursor_left.png"),
                       ("right", "move_selection_cursor_right.png")):
        cur = Image.open(src / name)
        if cur.mode != "P":
            raise ValueError(f"{name}: expected indexed PNG")
        cpal = cur.getpalette() or []
        cpx = cur.load()
        out = bytearray()
        for y in range(64):
            for x in range(64):
                pi = cpx[x, y]
                if pi:
                    o = pi * 3
                    out += bytes((cpal[o], cpal[o + 1], cpal[o + 2], 255))
                else:
                    out += bytes(4)
        (dest / f"move_cursor_{side}.bin").write_bytes(bytes(out))

    # The move descriptions (`gMoveDescriptionPointers`, src/move_descriptions.c):
    # keyed by the MOVE_* name `pokedex.json`/`moves.json` use.
    md = (ref / "src" / "move_descriptions.c").read_text()
    mdescr = dict(re.findall(r'const u8 (gMoveDescription_\w+)\[\] = _\("((?:[^"\\]|\\.)*)"\);', md))
    mtable = dict(re.findall(r"\[MOVE_(\w+)\s*-\s*1\]\s*=\s*(gMoveDescription_\w+)", md))
    # The C sources spell their line breaks as `\n` escapes; the text is
    # stored with real newlines so the renderer can split on them.
    (dest / "move_text.json").write_text(
        json.dumps({k: mdescr[v].replace("\\n", "\n") for k, v in mtable.items() if v in mdescr},
                   indent=1, ensure_ascii=False) + "\n")
    # The ability texts come straight from src/data/text/abilities.h.
    ab_src = (ref / "src" / "data" / "text" / "abilities.h").read_text()
    ab_descr = dict(re.findall(r'static const u8 (s\w+Description)\[\] = _\("((?:[^"\\]|\\.)*)"\);', ab_src))
    ab_table = re.findall(r"\[ABILITY_(\w+)\]\s*=\s*(s\w+Description)", ab_src)
    ab_out = {k: ab_descr[v].replace("\\n", "\n") for k, v in ab_table if v in ab_descr}
    ab_path = dest / "ability_text.json"
    if ab_path.is_file():
        for k, v in json.loads(ab_path.read_text()).items():
            ab_out.setdefault(k, v.replace("\\n", "\n"))
    ab_path.write_text(
        json.dumps(ab_out, indent=1, ensure_ascii=False) + "\n")

    # The page-progress bar (`PokeSum_DrawPageProgressTiles`): BG3 tiles
    # `PAGE_PROGRESS_BASE_TILE_NUM + 16 + c` (row 0) / `+ 32 + c` (row 1) laid
    # into the six tile columns 13..18 — the khaki plate's right end with the
    # white page marker, the cyan track and its dark pills. Each page names its
    # own six tiles (the sheet is 16 tiles per row, so the block's own rows sit
    # 16 apart and the columns are not in order). Palette 0 (the sheet's own
    # bank 0), index 0 transparent.
    def progress(top: list, bottom: list) -> bytes:
        out = bytearray()
        for cols in (top, bottom):
            for y in range(TILE):
                for c in cols:
                    ox, oy = ((345 + c) % 16) * TILE, ((345 + c) // 16) * TILE
                    for x in range(TILE):
                        pi = px[ox + x, oy + y]
                        if pi:
                            o = pi * 3
                            out += bytes((pal[o], pal[o + 1], pal[o + 2], 255))
                        else:
                            out += bytes(4)
        return bytes(out)

    (dest / "page_progress.bin").write_bytes(
        progress([17, 16, 18, 20, 18, 21], [33, 32, 34, 36, 34, 37]))
    (dest / "page_progress_egg.bin").write_bytes(
        progress([17, 48, 2, 2, 2, 2], [33, 64, 2, 2, 2, 2]))
    (dest / "page_progress_skills.bin").write_bytes(
        progress([49, 1, 17, 16, 18, 21], [65, 19, 33, 32, 34, 37]))
    (dest / "page_progress_moves.bin").write_bytes(
        progress([49, 1, 49, 1, 17, 48], [65, 19, 65, 19, 33, 64]))
    # The same page with a move picked (`PSS_PAGE_MOVES_INFO`, not in select
    # mode): only the last two columns' tiles differ.
    (dest / "page_progress_moves_info.bin").write_bytes(
        progress([49, 1, 49, 1, 50, 48], [65, 19, 65, 19, 66, 64]))
    (dest / "page_progress_select_move.bin").write_bytes(
        progress([1, 1, 1, 1, 50, 48], [19, 19, 19, 19, 66, 64]))

    # The two bar strips ship their *pixel indices* as an 8x8-tile sheet (the
    # HP bar is drawn in one of three palettes, so no colour can be baked in).
    def strip_indices(name: str) -> bytes:
        im = Image.open(src / name)
        if im.mode != "P":
            raise ValueError(f"{name}: expected indexed PNG")
        px = im.load()
        out = bytearray()
        for ty in range(im.height // TILE):
            for tx in range(im.width // TILE):
                for y in range(TILE):
                    for x in range(TILE):
                        out.append(px[tx * TILE + x, ty * TILE + y])
        return bytes(out)

    hp_bar_indices = strip_indices("hp_bar.png")
    exp_bar_indices = strip_indices("exp_bar.png")
    (dest / "hp_bar.bin").write_bytes(hp_bar_indices)
    (dest / "exp_bar.bin").write_bytes(exp_bar_indices)

    # The type chips (`BlitMenuInfoIcon` over `gMenuInfoElements_Gfx` with
    # `gMenuInfoElements2_Pal`): a 32x12 icon per type, cut out of
    # graphics/interface/menu_info.png by the tile offsets sMenuInfoIcons
    # names, their pixel indices read through pokemon_types.pal rather than
    # the sheet's own embedded palette (the ROM loads that .pal over it).
    menu = Image.open(ref / "graphics" / "interface" / "menu_info.png")
    if menu.mode != "P":
        raise ValueError("menu_info.png: expected indexed PNG")
    type_pal = []
    for line in (ref / "graphics" / "interface" / "pokemon_types.pal").read_text().splitlines()[3:]:
        r, g, b = (int(v) for v in line.split()[:3])
        type_pal.append((gba8(r), gba8(g), gba8(b)))
    mpx = menu.load()
    icons = bytearray()
    for off in TYPE_ICON_OFFSETS:
        ox, oy = (off % 16) * 8, (off // 16) * 8
        for y in range(12):
            for x in range(32):
                pi = mpx[(ox + x) % menu.width, oy + y]
                if pi:
                    r, g, b = type_pal[pi % len(type_pal)]
                    icons += bytes((r, g, b, 255))
                else:
                    icons += bytes(4)
    (dest / "type_icons.bin").write_bytes(bytes(icons))

    # The caught marker the dex list prints on a registered species
    # (`sMenuInfoIcons[MENU_INFO_ICON_CAUGHT] = {12, 12, 0x00}`, list_menu.c:54):
    # the same sheet's top-left 12x12, but through its *own* palette —
    # `gMenuInfoElements1_Pal` = graphics/interface/dex_caught_pokeball.gbapal,
    # where the type chips use `gMenuInfoElements2_Pal` = pokemon_types.gbapal
    # (src/graphics.c:1140-1142).
    ball_pal = []
    for line in (ref / "graphics" / "interface" / "dex_caught_pokeball.pal").read_text().splitlines()[3:]:
        r, g, b = (int(v) for v in line.split()[:3])
        ball_pal.append((gba8(r), gba8(g), gba8(b)))
    caught = bytearray()
    for y in range(12):
        for x in range(12):
            pi = mpx[x % menu.width, y]
            if pi:
                r, g, b = ball_pal[pi % len(ball_pal)]
                caught += bytes((r, g, b, 255))
            else:
                caught += bytes(4)
    (dest / "caught_icon.bin").write_bytes(bytes(caught))

    # The keypad icons the controls strip prints (`gKeypadIconTiles`,
    # graphics/fonts/keypad_icons.png): 8x12 per button, cut by the tile
    # offsets `sKeypadIcons` names (src/text.c:81).
    pad = Image.open(ref / "graphics" / "fonts" / "keypad_icons.png")
    if pad.mode != "P":
        raise ValueError("keypad_icons.png: expected indexed PNG")
    ppal = pad.getpalette() or []
    ppx = pad.load()
    icons = bytearray()
    for off in KEYPAD_ICON_OFFSETS:
        ox, oy = (off % 16) * 8, (off // 16) * 8
        for y in range(12):
            for x in range(8):
                pi = ppx[ox + x, oy + y]
                if pi:
                    o = pi * 3
                    icons += bytes((gba8(ppal[o]), gba8(ppal[o + 1]), gba8(ppal[o + 2]), 255))
                else:
                    icons += bytes(4)
    (dest / "keypad_icons.bin").write_bytes(bytes(icons))

    bar_pal = Image.open(src / "exp_bar.png").getpalette() or []
    (dest / "bar_pal.bin").write_bytes(bytes(
        c for i in range(16)
        for c in (gba8(bar_pal[i * 3]), gba8(bar_pal[i * 3 + 1]), gba8(bar_pal[i * 3 + 2]), 255)
    ))
    # The SKILLS page draws the HP bar in one of three palette shades
    # (`sHpBarPals` = exp_bar.gbapal plus sPokeSummary_HpBarPalYellow/Red,
    # hp_bar_yellow.gbapal / hp_bar_red.gbapal): one file as
    # [normal, yellow, red] x 16 colours.
    shades = bytearray()
    for i in range(16):
        shades += bytes((bar_pal[i * 3], bar_pal[i * 3 + 1], bar_pal[i * 3 + 2], 255))
    for name in ("hp_bar_yellow.pal", "hp_bar_red.pal"):
        lines = (src / name).read_text().splitlines()[3:]
        for line in lines[:16]:
            r, g, b = (int(v) for v in line.split()[:3])
            shades += bytes((gba8(r), gba8(g), gba8(b), 255))
    (dest / "bar_shades.bin").write_bytes(bytes(shades))

    # The ability line's text: `gAbilityNames` / `gAbilityDescriptionPointers`
    # (src/data/text/abilities.h) — the description each ability id points at,
    # keyed by the same run-together upper-case name `pokedex.json` stores
    # (`[ABILITY_BLAZE] = sBlazeDescription` -> "BLAZE" -> its sentence).
    ab = (ref / "src" / "data" / "text" / "abilities.h").read_text()
    descr = dict(re.findall(r'static const u8 (\w+)\[\] = _\("([^"]*)"\);', ab))
    table = dict(re.findall(r"\[ABILITY_(\w+)\] = (\w+),", ab))
    (dest / "ability_text.json").write_text(
        json.dumps({k: descr[v] for k, v in table.items() if v in descr},
                   indent=1, ensure_ascii=False) + "\n")
    extract_summary_indicators(ref, out_root)


def extract_mon_coords(ref: Path, out_root: Path) -> None:
    """Battle sprite sizes / y-offsets / elevations -> assets/mon_coords.json.

    `gMon{Front,Back}PicCoords` (src/data/pokemon_graphics/*_pic_coordinates.h)
    give each species' drawn size in tiles and the y-offset that drops it onto
    the battler's ground line; `gEnemyMonElevation` lifts flyers/floaters.
    `GetBattlerSpriteFinal_Y` combines them with the per-position battler
    coordinates, so this is what places the sprites on screen.
    """
    import re as _re

    out = {"species": {}, "forms": {}, "elevation": {}}
    for key, name in (("front", "front_pic_coordinates.h"), ("back", "back_pic_coordinates.h")):
        text = (ref / "src" / "data" / "pokemon_graphics" / name).read_text()
        for m in _re.finditer(
            r"\[SPECIES_(\w+)\]\s*=\s*\{\s*\.size\s*=\s*MON_COORDS_SIZE\((\d+),\s*(\d+)\),\s*"
            r"\.y_offset\s*=\s*(\d+),",
            text,
        ):
            entry = out["species"].setdefault(m.group(1), {})
            entry[f"{key}_w"] = int(m.group(2))
            entry[f"{key}_h"] = int(m.group(3))
            entry[f"{key}_y"] = int(m.group(4))
    elev = (ref / "src" / "data" / "pokemon_graphics" / "enemy_mon_elevation.h").read_text()
    for m in _re.finditer(r"\[SPECIES_(\w+)\]\s*=\s*(\d+)", elev):
        out["elevation"][m.group(1)] = int(m.group(2))
    (out_root / "mon_coords.json").write_text(json.dumps(out, indent=1) + "\n")


def extract_shiny_palettes(ref: Path, out_root: Path) -> None:
    """Shiny sprite recolouring -> assets/shiny_map.json.

    Every species directory carries `normal.pal` + `shiny.pal`; the battle
    sprites in this repo are baked from the PNG's own palette, so the remap is
    built from that same palette (index i: normal colour -> shiny colour),
    dropping pairs that would be ambiguous (same normal colour, different
    shiny colour) and entries that do not change.
    """
    poke = ref / "graphics" / "pokemon"
    out = {}
    for d in sorted(p for p in poke.iterdir() if p.is_dir()):
        front, pal, shiny = d / "front.png", d / "normal.pal", d / "shiny.pal"
        # Unown's 28 forms share these palettes; its fronts live under a/..z/.
        if d.name == "unown" and not front.exists():
            front = d / "a" / "front.png"
        if not (front.exists() and shiny.exists()):
            continue
        img = Image.open(front)
        if img.mode != "P":
            continue
        png_pal = img.getpalette() or []
        npal = jasc_pal_all(pal) if pal.exists() else None
        spal = jasc_pal_all(shiny)
        pairs = []
        for i in range(16):
            src = tuple(png_pal[i * 3 : i * 3 + 3])
            dst = tuple(spal[i])
            if src == dst or src == (0, 0, 0):
                continue
            pairs.append((src, dst))
        # Drop ambiguous sources (same normal colour mapping to two shinies).
        counts = {}
        for src, _ in pairs:
            counts[src] = counts.get(src, 0) + 1
        table = []
        for src, dst in pairs:
            if counts[src] == 1:
                table.append({"from": list(src), "to": list(dst)})
        out[d.name] = {"source": "png" if npal != jasc_pal_all(pal) or not pal.exists() else "pal",
                       "map": table}
    (out_root / "shiny_map.json").write_text(json.dumps(out, indent=1) + "\n")


def midi_length_frames(path: Path) -> int:
    """A sequence's own length in GBA frames (16777216 / 280896 Hz).

    mid2agb keeps the MIDI's tempo verbatim (`TEMPO , BPM*tbs/2`,
    tools/mid2agb/agb.cpp:507) and maps `24 * clocksPerBeat` clock ticks to a
    quarter note (midi.cpp:635), so the sequence's real time is plain MIDI
    math: ticks / timeDiv * (µs per quarter). Every midi.cfg entry passes
    `-E`, which turns off mid2agb's short-duration LUT (`g_exactGateTime`), so
    the lengths are unquantised. This is how long `PlaySE`'s player stays busy.
    """
    d = path.read_bytes()
    if d[:4] != b"MThd":
        raise ValueError(f"{path.name}: not a MIDI file")
    ntrk = int.from_bytes(d[10:12], "big")
    div = int.from_bytes(d[12:14], "big")
    i, tracks = 14, []
    for _ in range(ntrk):
        if d[i : i + 4] != b"MTrk":
            raise ValueError(f"{path.name}: no MTrk at {i}")
        ln = int.from_bytes(d[i + 4 : i + 8], "big")
        tracks.append(d[i + 8 : i + 8 + ln])
        i += 8 + ln
    tempos, end = [], 0
    for t in tracks:
        p, tick, running = 0, 0, 0
        while p < len(t):
            delta = 0
            while True:
                b = t[p]
                p += 1
                delta = (delta << 7) | (b & 0x7F)
                if not b & 0x80:
                    break
            tick += delta
            end = max(end, tick)
            status = t[p]
            if status == 0xFF:
                meta, ln = t[p + 1], t[p + 2]
                body = t[p + 3 : p + 3 + ln]
                p += 3 + ln
                if meta == 0x51:
                    tempos.append((tick, int.from_bytes(body, "big")))
                continue
            if status & 0x80:
                p += 1
                running = status
            else:
                status = running
            p += 1 if (status & 0xF0) in (0xC0, 0xD0) else 2
    secs, cur, upq = 0.0, 0, 500000
    for tick, value in sorted(set(tempos)):
        if tick >= end:
            break
        secs += (tick - cur) / div * upq / 1e6
        cur, upq = tick, value
    secs += (end - cur) / div * upq / 1e6
    return round(secs * 16777216 / 280896)


def extract_song_names(ref: Path, out_root: Path) -> None:
    """The SE / BGM id table -> assets/sfx/songs.json.

      include/constants/songs.h    every id -> its FRLG constant (`SE_SELECT`)
                                   plus, in the trailing comment, the
                                   Ruby/Sapphire-era label the sound was
                                   authored under (`SE_KAIFUKU`); ids 0..=255
                                   are the SE bank, 256+ the music bank
      sound/song_table.inc         the same ids as `gSongTable` entries —
                                   `song <label>, <music_player>, <unknown>` —
                                   the label being the FRLG constant
                                   lowercased and the player index picking the
                                   m4a player (`gMPlayTable`: 0 BGM, 1 SE1,
                                   2 SE2, 3 SE3)
      sound/songs/midi/midi.cfg    mid2agb's per-file flags: `-P` priority,
                                   `-V` master volume (0..127), `-R` reverb,
                                   `-G` voicegroup. `PlaySE`'s busy gate is
                                   priority-based (`MPlayStart`, src/m4a.c:
                                   611-666) and the volume is the song's `VOL`
                                   scale factor.
      sound/songs/midi/*.mid       the sequences themselves; their length in
                                   GBA frames is how long the player stays
                                   busy
      sound/music_player_table.inc `gMPlayTable`: per player the track count
                                   and the `unk_A` byte that decides whether
                                   `MPlayStart` gates on priority at all
                                   (`unk_B`: 1 for SE1/SE2, 0 for BGM/SE3)
      src/sound.c + include/constants/sound.h
                                   `sFanfares`: fanfare number -> song + the
                                   frames it holds the player, and the
                                   `FANFARE_*` names

    The two id sources are cross-checked: the header must have exactly one
    entry per `gSongTable` index and the labels must agree (they do, verbatim).
    """
    import re as _re

    header = (ref / "include" / "constants" / "songs.h").read_text()
    entries = _re.findall(r"#define\s+(\w+)\s+(\d+)\s*//\s*(\w+)", header)
    table = _re.findall(r"^\tsong\s+(\w+),\s*(\d+),\s*(\d+)", (ref / "sound" / "song_table.inc").read_text(), _re.M)
    if len(entries) != len(table):
        raise ValueError(
            f"songs.h has {len(entries)} ids but gSongTable has {len(table)} entries"
        )
    # midi.cfg: `<label>.mid:  -E -R50 -G127 -V080 -P5` — only -E is always
    # there; mid2agb's own defaults are priority 0, volume 127, reverb -1,
    # group 0 (tools/mid2agb/main.cpp:37-41).
    flags = {}
    for line in (ref / "sound" / "songs" / "midi" / "midi.cfg").read_text().split("\n"):
        m = _re.match(r"\s*(\w+)\.mid:\s*(.*)$", line)
        if not m:
            continue
        opts = {k: int(v) for k, v in _re.findall(r"-([A-Z])(\d+)", m.group(2))}
        flags[m.group(1)] = {
            "priority": opts.get("P", 0),
            "volume": opts.get("V", 127),
            "reverb": opts.get("R", -1),
            "voicegroup": opts.get("G", 0),
        }
    midi_dir = ref / "sound" / "songs" / "midi"
    out = []
    for i, (name, sid, rs_name) in enumerate(entries):
        if int(sid) != i:
            raise ValueError(f"songs.h id {sid} ({name}) is out of order (expected {i})")
        label, player, unknown = table[i]
        if label != name.lower():
            raise ValueError(f"gSongTable[{i}] is {label}, songs.h says {name}")
        if player != unknown:
            raise ValueError(f"gSongTable[{i}] ({label}) players disagree: {player} vs {unknown}")
        if label not in flags:
            raise ValueError(f"midi.cfg has no entry for {label}.mid")
        midi = midi_dir / f"{label}.mid"
        if not midi.exists():
            raise ValueError(f"missing {midi}")
        out.append(
            {
                "id": i,
                "name": name,
                "label": label,
                "rs_name": rs_name,
                "player": int(player),
                **flags[label],
                "frames": midi_length_frames(midi),
            }
        )
    # gMPlayTable (sound/music_player_table.inc): `music_player info, track,
    # NUM_TRACKS_x, unk_A` — unk_A becomes mplayInfo->unk_B in MPlayStart.
    player_src = (ref / "sound" / "music_player_table.inc").read_text()
    track_counts = dict(_re.findall(r"\.equiv\s+NUM_TRACKS_(\w+),\s*(\d+)", player_src))
    players = []
    for m in _re.finditer(r"music_player\s+\w+,\s*\w+,\s*NUM_TRACKS_(\w+),\s*(\d+)", player_src):
        players.append({"tracks": int(track_counts[m.group(1)]), "gate": int(m.group(2))})
    if [p["gate"] for p in players] != [0, 1, 1, 0]:
        raise ValueError(f"gMPlayTable gates changed: {players}")
    # sFanfares (src/sound.c): `[FANFARE_X] = { MUS_Y, frames }`.
    sound_c = (ref / "src" / "sound.c").read_text()
    fanfare_nums = dict(
        _re.findall(
            r"#define\s+(FANFARE_\w+)\s+(\d+)",
            (ref / "include" / "constants" / "sound.h").read_text(),
        )
    )
    ids = {s["label"]: s["id"] for s in out}
    fanfares = []
    for m in _re.finditer(r"\[(FANFARE_\w+)\]\s*=\s*\{\s*(\w+),\s*(\d+)\s*\}", sound_c):
        song = m.group(2).lower()
        if song not in ids:
            raise ValueError(f"sFanfares: {m.group(2)} is not a song label")
        num = int(fanfare_nums[m.group(1)])
        fanfares.append(
            {"num": num, "name": m.group(1), "song": song, "song_id": ids[song], "frames": int(m.group(3))}
        )
    fanfares.sort(key=lambda f: f["num"])
    if [f["num"] for f in fanfares] != list(range(14)):
        raise ValueError(f"sFanfares is not 0..13: {[f['num'] for f in fanfares]}")
    dest = out_root / "sfx"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "songs.json").write_text(
        json.dumps(
            {
                "se_count": 256,
                "source": "include/constants/songs.h + sound/song_table.inc + "
                "sound/songs/midi/midi.cfg + sound/music_player_table.inc + "
                "src/sound.c (sFanfares)",
                "players": players,
                "fanfares": fanfares,
                "entries": out,
            },
            indent=1,
        )
        + "\n"
    )
    print(
        f"sfx: {len(out)} song ids (256 SE + {len(out) - 256} music), "
        f"{len(players)} players, {len(fanfares)} fanfares"
    )


def write_battle_gen(gen_dir: Path, out_root: Path) -> None:
    """battle_gen.rs — the battle background screens, trainer portraits and
    healthbox/message-box art embedded (RGBA, one entry per terrain /
    TRAINER_PIC_* constant / named element)."""
    rel = os.path.relpath(out_root, gen_dir).replace(os.sep, "/")
    terrains = json.loads((out_root / "battle_terrain" / "index.json").read_text())["terrains"]
    pics = json.loads((out_root / "trainer_pics" / "index.json").read_text())["pics"]
    iface = json.loads((out_root / "battle_interface" / "elements.json").read_text())["elements"]
    terrain_entries = []
    for name, meta in terrains.items():
        terrain_entries += [
            "    BattleTerrainImage {",
            f"        name: \"{name}\",",
            f"        width: {meta['width']},",
            f"        height: {meta['height']},",
            f"        pixels: include_bytes!(\"{rel}/battle_terrain/{meta['file']}\"),",
            "    },",
        ]
    pic_entries = []
    for name, meta in pics.items():
        pic_entries += [
            "    TrainerPicImage {",
            f"        name: \"{name}\",",
            f"        width: {meta['width']},",
            f"        height: {meta['height']},",
            f"        pixels: include_bytes!(\"{rel}/trainer_pics/{meta['file']}\"),",
            "    },",
        ]
    iface_entries = []
    for name, meta in iface.items():
        iface_entries += [
            "    BattleIfaceElement {",
            f"        name: \"{name}\",",
            f"        tiles: {meta['tiles']},",
            f"        offset: {meta['offset']},",
            "    },",
        ]
    src = "\n".join([
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "pub struct BattleTerrainImage {",
        "    pub name: &'static str,",
        "    pub width: usize,",
        "    pub height: usize,",
        "    pub pixels: &'static [u8],",
        "}",
        "",
        "pub static BATTLE_TERRAIN_IMAGES: &[BattleTerrainImage] = &[",
        *terrain_entries,
        "];",
        "",
        "pub struct TrainerPicImage {",
        "    pub name: &'static str,",
        "    pub width: usize,",
        "    pub height: usize,",
        "    pub pixels: &'static [u8],",
        "}",
        "",
        "pub static TRAINER_PIC_IMAGES: &[TrainerPicImage] = &[",
        *pic_entries,
        "];",
        "",
        "/// One healthbox element strip: `tiles` 8x8 RGBA tiles starting at",
        "/// `offset` bytes into BATTLE_IFACE_ELEMENTS_BIN.",
        "pub struct BattleIfaceElement {",
        "    pub name: &'static str,",
        "    pub tiles: usize,",
        "    pub offset: usize,",
        "}",
        "",
        f"pub const BATTLE_IFACE_ELEMENTS_BIN: &[u8] = include_bytes!(\"{rel}/battle_interface/elements.bin\");",
        f"pub const TEXTBOX_FRAME: &[u8] = include_bytes!(\"{rel}/battle_interface/textbox_frame.bin\");",
        f"pub const BAG_BG: &[u8] = include_bytes!(\"{rel}/bag/bg.bin\");",
        f"pub const ITEM_PC_BG: &[u8] = include_bytes!(\"{rel}/item_pc/bg.bin\");",
        f"pub const POKEMON_STORAGE_SCREEN: &[u8] = include_bytes!(\"{rel}/pokemon_storage/screen.bin\");",
        f"pub const POKEMON_STORAGE_SCROLL_PATTERN: &[u8] = include_bytes!(\"{rel}/pokemon_storage/scroll_pattern.bin\");",
        f"pub const POKEMON_STORAGE_DISPLAY_PANEL: &[u8] = include_bytes!(\"{rel}/pokemon_storage/pkmn_data_display.bin\");",
        f"pub const POKEMON_STORAGE_WAVEFORM: &[u8] = include_bytes!(\"{rel}/pokemon_storage/waveform.bin\");",
        f"pub const MON_MARKINGS: &[u8] = include_bytes!(\"{rel}/pokemon_storage/markings.bin\");",
        f"pub const POKEMON_STORAGE_CURSOR: &[u8] = include_bytes!(\"{rel}/pokemon_storage/cursor.bin\");",
        f"pub const POKEMON_STORAGE_CURSOR_SHADOW: &[u8] = include_bytes!(\"{rel}/pokemon_storage/cursor_shadow.bin\");",
        f"pub const BAG_MALE: &[u8] = include_bytes!(\"{rel}/bag/bag_male.bin\");",
        f"pub const SCROLL_ARROWS: &[u8] = include_bytes!(\"{rel}/interface/scroll_arrows.bin\");",
        f"pub const BAG_SWAP: &[u8] = include_bytes!(\"{rel}/interface/bag_swap.bin\");",
        f"pub const RED_ARROW: &[u8] = include_bytes!(\"{rel}/interface/red_arrow.bin\");",
        f"pub const TRAINER_BACK_PIC_RED: &[u8] = include_bytes!(\"{rel}/trainer_back_pics/red_back_pic.bin\");",
        f"pub const TRAINER_BACK_PIC_LEAF: &[u8] = include_bytes!(\"{rel}/trainer_back_pics/leaf_back_pic.bin\");",
        f"pub const TEXTBOX_PALETTE: &[u8] = include_bytes!(\"{rel}/battle_interface/textbox_pal.bin\");",
        f"pub const ENEMY_MON_SHADOW: &[u8] = include_bytes!(\"{rel}/battle_interface/shadow.bin\");",
        f"pub const HEALTHBOX_PALETTE: &[u8] = include_bytes!(\"{rel}/battle_interface/palette.bin\");",
        f"pub const HEALTHBOX_OPPONENT: &[u8] = include_bytes!(\"{rel}/battle_interface/healthbox_opponent.bin\");",
        f"pub const HEALTHBOX_PLAYER: &[u8] = include_bytes!(\"{rel}/battle_interface/healthbox_player.bin\");",
        f"pub const HEALTHBOX_SAFARI: &[u8] = include_bytes!(\"{rel}/battle_interface/healthbox_safari.bin\");",
        # The doubles boxes (M535) were hand-added to the generated file until
        # M881; the generator emits them now so a re-run keeps them.
        f"pub const HEALTHBOX_DOUBLES_PLAYER: &[u8] = include_bytes!(\"{rel}/battle_interface/healthbox_doubles_player.bin\");",
        f"pub const HEALTHBOX_DOUBLES_OPPONENT: &[u8] = include_bytes!(\"{rel}/battle_interface/healthbox_doubles_opponent.bin\");",
        f"pub const PARTY_SUMMARY_BAR: &[u8] = include_bytes!(\"{rel}/battle_interface/party_summary_bar.bin\");",
        "",
        "pub static BATTLE_IFACE_ELEMENTS: &[BattleIfaceElement] = &[",
        *iface_entries,
        "];",
        "",
    ])
    (gen_dir / "battle_gen.rs").write_text(src)


def write_index(out_root: Path, metas: list[dict]) -> None:

    index = {
        "maps": [
            {
                "name": m["map_name"],
                "map_id": m["map_id"],
                "layout_id": m["layout_id"],
                "width": m["map_width"],
                "height": m["map_height"],
                "music": m["music"],
                "map_type": m["map_type"],
                "weather": m["weather"],
                "battle_scene": m["battle_scene"],
                "show_map_name": m["show_map_name"],
                "floor_number": m["floor_number"],
                # Header permissions used by running, cycling and escape (M819:
                # `IsRunningDisallowed` / `Overworld_IsBikingAllowed`).
                "allow_running": m["allow_running"],
                "allow_cycling": m["allow_cycling"],
                "allow_escaping": m["allow_escaping"],
            }
            for m in metas
        ]
    }
    (out_root / "maps" / "index.json").write_text(json.dumps(index, indent=1) + "\n")


def write_gen_src(gen_src: Path, out_root: Path, metas: list[dict]) -> None:
    """Generated Rust table embedding all converted maps (keep the crate I/O-free).

    Identical binary blobs across maps (shared primary/secondary tilesets, palettes,
    metatile attributes, borders, and twin colosseum layouts) are content-addressed
    into shared `const MAP_BLOB_XXXX: &[u8]` slices so `rustc` reads each unique `.bin`
    once while preserving LLVM `unnamed_addr` constant merging.
    """
    # include_bytes! paths are resolved relative to the generated file's directory.
    prefix = os.path.relpath(out_root, gen_src.parent).replace(os.sep, "/")
    bin_fields = (
        "tiles",
        "palettes",
        "metatiles_primary",
        "metatiles_secondary",
        "attributes_primary",
        "attributes_secondary",
        "map",
        "border",
    )
    blob_by_hash: dict[bytes, str] = {}
    blob_defs: list[str] = []
    map_blob_refs: list[dict[str, str]] = []
    for m in metas:
        refs: dict[str, str] = {}
        map_dir = out_root / "maps" / m["map_name"]
        rel = f"{prefix}/maps/{m['map_name']}"
        for field in bin_fields:
            raw = (map_dir / f"{field}.bin").read_bytes()
            digest = hashlib.sha256(raw).digest()
            ident = blob_by_hash.get(digest)
            if ident is None:
                ident = f"MAP_BLOB_{len(blob_defs):04d}"
                blob_by_hash[digest] = ident
                blob_defs.append(
                    f'const {ident}: &[u8] = include_bytes!("{rel}/{field}.bin");'
                )
            refs[field] = ident
        map_blob_refs.append(refs)

    lines = [
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "pub struct MapFiles {",
        "    pub name: &'static str,",
        "    pub width: usize,",
        "    pub height: usize,",
        "    pub border_width: usize,",
        "    pub border_height: usize,",
        "    pub tiles: &'static [u8],",
        "    pub palettes: &'static [u8],",
        "    pub metatiles_primary: &'static [u8],",
        "    pub metatiles_secondary: &'static [u8],",
        "    pub attributes_primary: &'static [u8],",
        "    pub attributes_secondary: &'static [u8],",
        "    pub map: &'static [u8],",
        "    pub border: &'static [u8],",
        "    pub events: &'static str,",
        "    pub show_map_name: bool,",
        "    pub primary_tileset: &'static str,",
        "    pub secondary_tileset: &'static str,",
        "}",
        "",
        *blob_defs,
        "",
        "pub static MAP_ASSETS: &[MapFiles] = &[",
    ]
    for m, refs in zip(metas, map_blob_refs):
        rel = f"{prefix}/maps/{m['map_name']}"
        lines += [
            "    MapFiles {",
            f"        name: \"{m['map_name']}\",",
            f"        width: {m['map_width']},",
            f"        height: {m['map_height']},",
            f"        border_width: {m['border_width']},",
            f"        border_height: {m['border_height']},",
            f"        tiles: {refs['tiles']},",
            f"        palettes: {refs['palettes']},",
            f"        metatiles_primary: {refs['metatiles_primary']},",
            f"        metatiles_secondary: {refs['metatiles_secondary']},",
            f"        attributes_primary: {refs['attributes_primary']},",
            f"        attributes_secondary: {refs['attributes_secondary']},",
            f"        map: {refs['map']},",
            f"        border: {refs['border']},",
            f"        events: include_str!(\"{rel}/events.json\"),",
            f"        show_map_name: {str(m['show_map_name']).lower()},",
            f"        primary_tileset: \"{m['primary_tileset']}\",",
            f"        secondary_tileset: \"{m['secondary_tileset']}\",",
            "    },",
        ]
    lines += ["];", ""]
    gen_src.write_text("\n".join(lines))


def write_door_gen(gen_dir: Path, out_root: Path) -> None:
    """doors_gen.rs — the sDoorGraphics table embedded as Rust (metatile id
    -> anim sheet bytes + per-tile palette banks)."""
    ddir = out_root / "door_anims"
    rel = os.path.relpath(ddir, gen_dir).replace(os.sep, "/")
    index = json.loads((ddir / "index.json").read_text())["doors"]
    lines = [
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "pub struct DoorAnim {",
        "    pub metatile_id: u16,",
        "    pub sliding: bool,",
        "    /// 1x2 (two-metatile) door: the sheet covers the tile and the one above.",
        "    pub double: bool,",
        "    pub frame_h: usize,",
        "    /// Secondary-palette bank per 8x8 tile quarter (field_door.c",
        "    /// sDoorAnimPalettes_*: tiles 0..3 = this metatile's bottom layer).",
        "    pub palettes: [u8; 8],",
        "    pub pixels: &'static [u8],",
        "}",
        "",
        "pub static DOOR_ANIMS: &[DoorAnim] = &[",
    ]
    for d in index:
        lines += [
            "    DoorAnim {",
            f"        metatile_id: {d['metatile_id']},",
            f"        sliding: {str(d['sliding']).lower()},",
            f"        double: {str(d['double']).lower()},",
            f"        frame_h: {d['frame_h']},",
            f"        palettes: {d['palettes']},",
            f"        pixels: include_bytes!(\"{rel}/{d['file']}\"),",
            "    },",
        ]
    lines += ["];", ""]
    (gen_dir / "doors_gen.rs").write_text("\n".join(lines))


# ── offline SE rendering (M511, more voices in M512) ───────────────────
#
# The port renders SEs to a plain
# 16-bit PCM WAV *here*, offline, straight from the decomp's own data:
# the MIDI sequence (`sound/songs/midi/<label>.mid`), the voicegroup that
# sequence plays (`midi.cfg`'s `-G`, `sound/voice_groups.inc`) and, for
# sample-based voices, the decomp's own 8-bit PCM
# (`sound/direct_sound_samples/*.wav`, already at the GBA's 13379 Hz mixing
# rate — `SOUND_MODE_FREQ_13379`, src/m4a.c:79).
#
# What is faithful and what is not (see docs/regression-m511/notes.md):
#
#   faithful  the note sequence and its timing (tempo map, `-E` means the
#             gate times are unquantised), the voice each note selects, the
#             note→pitch mapping (equal temperament, m4a's own
#             `gScaleTable`/`gFreqTable` conversion is the same curve), the
#             decomp samples themselves, the song's own `VOL` scale (`-V`).
#   modelled  square (duty 0-3) with ch1's sweep register, noise (15/7-bit
#             LFSR clocked off the note) and direct-sound samples; the
#             envelope is the GB hardware's 15-step one clocked at 1/64 s per
#             period unit, applied linearly (attack ramp, decay to the
#             sustain level, release at the note's end).
#   simplified for direct-sound voices the envelope is "the level approaches
#             its target by `param/256` a sample" (255 instant, 0 hold) and
#             the release is a fade at the note's end; m4a's per-channel
#             mixing, its 8-bit output stage, the reverb setting (`-R`), pan
#             and the `sFanfares`/BGM ducking are not modelled.
#   unsupported  programmable-wave and keysplit voices (the renderer raises
#             instead of pretending they are silent).

SE_WAV_RATE = 13379


def midi_notes(path: Path) -> tuple[int, list[tuple[int, int, int, int, int]], list[tuple[int, int]], int]:
    """`(ticks_per_quarter, notes, tempo map, length_ticks)` for a sequence.

    `notes` is `[(start_tick, length_ticks, key, velocity, program)]` with
    `program` the channel's current one; the tempo map is a sorted list of
    `(tick, µs per quarter)`; `length_ticks` is the *sequence's* own length —
    the tick of its last event, i.e. what `mid2agb` compiles into `W` ticks up
    to the track's `FINE` (the note ends alone stop short of it: every SE's
    sequence carries a trailing wait, `se_m_comet_punch`'s notes end at tick 6
    but its track runs to 24).
    """
    d = path.read_bytes()
    if d[:4] != b"MThd":
        raise ValueError(f"{path.name}: not a MIDI file")
    div = int.from_bytes(d[12:14], "big")
    ntrk = int.from_bytes(d[10:12], "big")
    i, tracks = 14, []
    for _ in range(ntrk):
        ln = int.from_bytes(d[i + 4 : i + 8], "big")
        tracks.append(d[i + 8 : i + 8 + ln])
        i += 8 + ln
    notes, tempos, length = [], [], 0
    for t in tracks:
        p, tick, running, program = 0, 0, 0, 0
        pending: dict[int, tuple[int, int, int]] = {}
        while p < len(t):
            delta = 0
            while True:
                b = t[p]
                p += 1
                delta = (delta << 7) | (b & 0x7F)
                if not b & 0x80:
                    break
            tick += delta
            status = t[p]
            if status == 0xFF:
                meta, ln = t[p + 1], t[p + 2]
                if meta == 0x51:
                    tempos.append((tick, int.from_bytes(t[p + 3 : p + 6], "big")))
                p += 3 + ln
                continue
            if status & 0x80:
                p += 1
                running = status
            else:
                status = running
            hi = status & 0xF0
            if hi == 0xC0:
                program = t[p]
                p += 1
            elif hi == 0x90 and t[p + 1] > 0:
                pending[t[p]] = (tick, program, t[p + 1])
                p += 2
            elif hi in (0x80, 0x90):
                # note off / note on with velocity 0
                if t[p] in pending:
                    start, prog, vel = pending.pop(t[p])
                    notes.append((start, max(tick - start, 1), t[p], vel, prog))
                p += 2
            elif hi in (0xB0, 0xE0, 0xA0):
                p += 2
            elif hi == 0xD0:
                p += 1
        for key, (start, prog, vel) in pending.items():
            notes.append((start, 1, key, vel, prog))
        length = max(length, tick)
    return div, notes, sorted(set(tempos)), length


def tempo_units(ticks: int, tempos: list[tuple[int, int]]) -> int:
    """Microseconds times MIDI division, retaining exact tempo boundaries."""
    total, cur, upq = 0, 0, 500000
    for tick, value in tempos:
        if tick >= ticks:
            break
        total += (tick - cur) * upq
        cur, upq = tick, value
    return total + (ticks - cur) * upq


def tick_to_seconds(div: int, tempos: list[tuple[int, int]]):
    """A `ticks -> seconds` function off the sequence's tempo map (500000 µs
    per quarter until the first tempo event, like the MIDI default)."""

    def secs(ticks: int) -> float:
        return tempo_units(ticks, tempos) / (div * 1_000_000)

    return secs


def voicegroup_programs(ref: Path, group: int) -> list[str]:
    """The `voicegroup<NNN>` program table, one source line per program."""
    txt = (ref / "sound" / "voice_groups.inc").read_text()
    m = re.search(rf"^voicegroup{group:03d}::\s*$", txt, re.M)
    if not m:
        raise ValueError(f"voicegroup{group:03d} is not in voice_groups.inc")
    body = txt[m.end() :].split("\n")[1:]
    out = []
    for line in body:
        s = line.strip()
        if not s:
            continue
        if s.startswith("voicegroup"):
            break
        out.append(s)
    return out


def _adsr(attack: int, decay: int, sustain: int, release: int, length: int, rate: int):
    """One note's per-sample amplitude: the GB hardware's 15-step envelope
    clocked at 1/64 s per period unit, applied linearly.

    `release` is the renderer's own short fade at the note's end (the ROM's
    CGB voices have no hardware release; the decomp's byte is applied here as
    a fade of at most 1/16 s, so the tail stays short).
    """
    peak = 1.0
    sus = sustain / 15.0
    a = 0 if attack == 0 else max(int(attack * 15 / 64.0 * rate), 1)
    d = 0 if decay == 0 else max(int(decay * 15 / 64.0 * rate), 1)
    r = max(1, min(int(max(release, 1) * 15 / 64.0 * rate), rate // 16))
    n = length + r
    ramp = []
    for i in range(n):
        if i < a:
            v = peak * i / a
        elif i < a + d:
            k = (i - a) / d
            v = peak + (sus - peak) * k
        elif i < length:
            v = sus * peak
        else:
            v = sus * peak * max(0.0, 1.0 - (i - length) / r)
        ramp.append(v)
    return ramp


def render_se(ref: Path, label: str, volume: int, group: int,
              pad_seconds: float | None = None) -> tuple[bytes, int, int]:
    """One SE as 16-bit little-endian mono PCM at [`SE_WAV_RATE`], plus the
    **sequence's own length** for the port's `IsSEPlaying` (M1026).

    The second element is the pattern's length in MIDI ticks — the tick of the
    sequence's last event, i.e. what `mid2agb` compiles into `W` ticks up to
    the `FINE` (`midi_notes`'s `length_ticks`, the same walk the render uses);
    the third is that pattern in the 60 fps frames the player spends on it:
    `ceil(secs(length + 1) * 60)`.  The `+ 1` is the tick the player reads
    `FINE` on, which it spends like any other (m4a decrements a wait, then
    reads the next opcode *one tick later*; `ply_*` in src/m4a_1.s).  M1026's
    ROM readings pin both terms: a 24-tick 150 BPM SE (`se_m_comet_punch`,
    `se_m_double_slap`, `se_m_toxic`, `se_m_tail_whip`) holds the player's
    track bit for 25 frames and `Cmd_end` releases on the 26th, while
    `se_m_vital_throw2`'s 24 ticks at 220 BPM take 17 frames and release on
    the 19th.

    `pad_seconds` pads the tail with silence: a *looping* SE's file has to be
    exactly one loop for the mixer to rewind it cleanly (the trimmed render
    stops at the last audible sample, which is usually before the sequence's
    own loop end — `se_low_health` rings for 0.45 s inside a 0.6 s loop).
    """
    midi = ref / "sound" / "songs" / "midi" / f"{label}.mid"
    div, notes, tempos, pattern_ticks = midi_notes(midi)
    # MPlayStart sets tempoD/tempoI to 150 until the first TEMPO command.
    # A MIDI with no tempo event compiles without that command (e.g. Baton Pass).
    tempo_map = [(0, 400000), *tempos]
    secs = tick_to_seconds(div, tempo_map)
    programs = voicegroup_programs(ref, group)

    def ticks_to_samples(ticks: int) -> int:
        return int(round(secs(ticks) * SE_WAV_RATE))

    total = max(ticks_to_samples(n[0] + n[1]) for n in notes) + SE_WAV_RATE // 20
    mix = [0.0] * total
    master = volume / 127.0
    for start, length, key, vel, program in notes:
        vel = (vel or 100) / 127.0
        line = programs[program & 0x7F] if program < len(programs) else None
        if line is None:
            continue
        parts = line.split()
        kind = parts[0]
        args = [a.strip() for a in " ".join(parts[1:]).split(",")]
        if not kind.startswith("voice_") and kind not in ("voice_keysplit", "voice_keysplit_all"):
            continue
        if kind in ("voice_keysplit", "voice_keysplit_all"):
            # The key decides the sub-program (the music renderer's own
            # `resolve_voice`, sound/keysplit_tables.inc).
            resolved = resolve_voice(ref, group, program, key)
            if resolved is None:
                continue
            kind, args, _ = resolved
        off = ticks_to_samples(start)
        dur = max(ticks_to_samples(start + length) - off, 1)
        amp = 0.30 * master * vel
        if kind.startswith("voice_square"):
            # `voice_square_1[_alt] key, pan, sweep, duty, a, d, s, r` — the
            # 4th byte is `pan_sweep`, which ToneData's own comment calls
            # "pan or sweep (compatible sound ch. 1)": ch1's sweep register.
            # `voice_square_2[_alt] key, pan, duty, a, d, s, r` has no sweep.
            square1 = kind.startswith("voice_square_1")
            duty = int(args[3]) if square1 else int(args[2])
            sweep = int(args[2]) & 0x7F if square1 else 0
            at, de, su, re_ = (
                (int(args[4]), int(args[5]), int(args[6]), int(args[7]))
                if square1
                else (int(args[3]), int(args[4]), int(args[5]), int(args[6]))
            )
            freq = 440.0 * 2 ** ((key - 69) / 12)
            env = _adsr(at, de, su, re_, dur, SE_WAV_RATE)
            # The GB sweep register: every `time/128` s the frequency moves by
            # `freq >> shift`, up unless bit 3 is set (time 0 = off).
            sw_time, sw_shift = (sweep >> 4) & 7, sweep & 7
            sw_period = int(sw_time / 128.0 * SE_WAV_RATE)
            phase = 0.0
            for n, e in enumerate(env):
                if off + n >= total:
                    break
                if sw_time and sw_shift and sw_period and n and n % sw_period == 0:
                    delta = freq / (1 << sw_shift)
                    freq = max(freq - delta if sweep & 0x08 else freq + delta, 20.0)
                phase = (phase + freq / SE_WAV_RATE) % 1.0
                mix[off + n] += (1.0 if phase < (0.125, 0.25, 0.5, 0.75)[duty & 3] else -1.0) * amp * e
        elif kind.startswith("voice_noise"):
            # `voice_noise[_alt] key, pan, period, a, d, s, r` — the period
            # byte keeps only its low bit (7-bit vs 15-bit LFSR). The LFSR is
            # clocked at the note's own frequency (m4a drives the noise
            # channel off the same key table the squares use).
            short = int(args[2]) & 1
            at, de, su, re_ = (int(args[3]), int(args[4]), int(args[5]), int(args[6]))
            env = _adsr(at, de, su, re_, dur, SE_WAV_RATE)
            taps, mask = (6, 0x7F) if short else (14, 0x7FFF)
            freq = 440.0 * 2 ** ((key - 69) / 12)
            lfsr = mask
            acc = 0.0
            val = 1.0
            for n, e in enumerate(env):
                if off + n >= total:
                    break
                acc += freq / SE_WAV_RATE
                while acc >= 1.0:
                    acc -= 1.0
                    bit = (lfsr ^ (lfsr >> 1)) & 1
                    lfsr = (lfsr >> 1) | (bit << taps)
                    val = 1.0 if lfsr & 1 else -1.0
                mix[off + n] += val * amp * e
        elif kind.startswith("voice_directsound"):
            base_key = int(args[0])
            sample = args[2].replace("DirectSoundWaveData_", "")
            path = ref / "sound" / "direct_sound_samples" / f"{sample}.wav"
            if not path.exists():
                raise ValueError(f"{label}: {path.name} is not in the checkout")
            with wave.open(str(path), "rb") as w:
                ch, width = w.getnchannels(), w.getsampwidth()
                frames = w.readframes(w.getnframes())
            if ch != 1 or width != 1:
                raise ValueError(f"{path.name}: expected 8-bit mono, got {ch}ch/{width * 8}bit")
            data = [(b - 128) / 128.0 for b in frames]
            ratio = 2 ** ((key - base_key) / 12.0)
            # Direct-sound voices envelope per sample: the level approaches its
            # target by `param/256` a sample, so 255 is instant and 0 holds
            # (`voice_directsound 60, 0, sc88pro_wind, 255, 0, 255, 127` = full
            # level straight away, held, then a 127/256 fade at the end).
            at, de, su, re_ = (int(args[3]), int(args[4]), int(args[5]), int(args[6]))
            level, pos = 0.0, 0.0
            for n in range(dur + max(SE_WAV_RATE // 64, 1)):
                if off + n >= total or pos >= len(data):
                    break
                if n < dur:
                    # attack toward the peak, then decay toward the sustain
                    if level < 1.0 and at:
                        level += (1.0 - level) * at / 256.0
                    if n > 0 and de and level > su / 255.0:
                        level += (su / 255.0 - level) * de / 256.0
                else:
                    level -= level * max(re_, 1) / 256.0
                mix[off + n] += data[int(pos)] * amp * 2.0 * level
                pos += ratio
        else:
            raise ValueError(f"{label}: voice '{kind}' is not supported by the renderer")
    # Trim the tail so the file is as long as the sound, not as long as the
    # buffer (the last note's release fade decides where it ends).
    last = 0
    for i, v in enumerate(mix):
        if abs(v) > 1e-4:
            last = i
    end = last + 1
    if pad_seconds is not None:
        # The mix buffer is as long as the notes, which can be shorter than
        # the sequence's own loop (a note's release ends before the loop).
        need = int(round(pad_seconds * SE_WAV_RATE))
        if need > len(mix):
            mix.extend([0.0] * (need - len(mix)))
        end = max(end, need)
    out = bytearray()
    for v in mix[:end]:
        s = int(max(-1.0, min(1.0, v)) * 32767)
        out += int(s).to_bytes(2, "little", signed=True)
    # The sequence's length in the player's own frames: `pattern_ticks` ticks
    # plus the tick the `FINE` is read on, at the tempo map's rate, rounded up
    # (the player walks whole frames — see the docstring).
    # A float ceiling can charge a full extra frame on exact boundaries,
    # e.g. Supersonic's 43 ticks at 150 BPM become 43.00000000000001.
    units = tempo_units(pattern_ticks + 1, tempo_map) * 60
    denominator = div * 1_000_000
    track_frames = (units + denominator - 1) // denominator
    return bytes(out), pattern_ticks, track_frames


# The SEs the port actually asks for (M555). Two groups, in this order:
#
#   * every `SE_*` the app crates name at a call site — the menus, the bag and
#     PC, the shop, the balls, the field cues and the battle effect sounds the
#     port already requests (before M555 only 7 of them had a sample, so the
#     rest were silent);
#   * the move-animation sounds, by how often the 356 move scripts play them
#     (the `playse`/`panse` ids in assets/move_anims.json) — the battle's own
#     hit/status cues.
#
# A rendered SE is what `AudioOut::play_id` finds by label: id → `lookup(id)`
# → `wav(label)`, so adding the label here is the whole wiring.
SFX_LABELS = [
    # ── M511's own four-plus-three (the menu blip, the bump, the ball and
    #    the bag/door/exp/faint cues the first milestone rendered) ──
    "se_select", "se_wall_hit", "se_ball_throw", "se_bag_cursor",
    "se_door", "se_exp", "se_faint",
    # ── what the app requests today (M510/M511 call sites) ──
    "se_use_item", "se_pc_login", "se_pc_off", "se_exit", "se_sliding_door",
    "se_bike_bell", "se_effective", "se_not_effective", "se_super_effective",
    "se_boo", "se_pin", "se_rain",
    "se_ball_open", "se_ball", "se_ball_bounce_1", "se_ball_bounce_2",
    "se_ball_bounce_3", "se_ball_bounce_4", "se_ball_trade", "se_save",
    "se_fall", "se_flee", "se_failure", "se_contest_place", "se_escalator",
    "se_rs_shop", "se_vend", "se_bag_pocket", "se_shop", "se_field_poison",
    # ── the move animations' own sounds, by script frequency ──
    "se_m_bubble2", "se_m_tail_whip", "se_m_horn_attack", "se_m_poison_powder",
    "se_m_double_team", "se_m_minimize", "se_m_razor_wind2", "se_m_harden",
    "se_m_comet_punch", "se_m_take_down", "se_m_swagger", "se_m_reflect",
    "se_m_dizzy_punch", "se_m_supersonic", "se_m_strength", "se_m_barrier",
    "se_m_ember", "se_m_hail", "se_m_gust", "se_m_mist", "se_m_psybeam2",
    "se_m_thunderbolt2", "se_m_jump_kick", "se_m_psybeam", "se_bang",
    "se_m_icy_wind", "se_m_mega_kick2", "se_m_scratch", "se_m_explosion",
    "se_m_headbutt", "se_m_hydro_pump", "se_m_confuse_ray", "se_m_whirlpool",
    "se_m_double_slap", "se_m_toxic", "se_m_string_shot", "se_m_wing_attack",
    "se_m_surf", "se_m_bite",
    # ── M556b: every SE the ROM's *scripts* play (`playse SE_*` in
    #    data/**/*.inc — the map scripts name their own cues, which is how the
    #    PC's switch-on and the slot machine's jackpot reach the players).
    "se_contest_curtain_fall", "se_m_absorb", "se_m_absorb_2", "se_m_acid_armor",
    "se_m_attract", "se_m_baton_pass", "se_m_belly_drum", "se_m_bonemerang",
    "se_m_brick_break", "se_m_bubble", "se_m_bubble3", "se_m_cosmic_power",
    "se_m_earthquake", "se_m_faint_attack", "se_m_fire_punch", "se_m_flatter",
    "se_m_giga_drain", "se_m_gust2", "se_m_haze", "se_m_hyper_beam",
    "se_m_lick", "se_m_moonlight", "se_m_nightmare", "se_m_pay_day",
    "se_m_rain_dance", "se_m_razor_wind", "se_m_sacred_fire2", "se_m_sandstorm",
    "se_m_sand_tomb", "se_m_self_destruct", "se_m_sky_uppercut", "se_m_snore",
    "se_m_string_shot2", "se_m_swords_dance", "se_m_teeter_dance", "se_m_thunder_wave",
    "se_m_tri_attack2", "se_m_twister", "se_m_uproar", "se_m_vicegrip",
    "se_m_vital_throw2", "se_m_waterfall", "se_m_yawn", "se_pc_on",
    "se_rs_door", "se_truck_move", "se_unlock",
    # ── M556: every other SE the ROM's own code plays (`PlaySE*`/`m4aSongNumStart`
    #    at a call site in src/*.c), then the move scripts' remaining ids —
    #    the whole 70-id move set and the field/battle/menu families the port
    #    has not reached yet. `se_low_health` (83) is the one the battle's
    #    low-HP beep loops on (`HandleLowHpMusicChange`,
    #    src/battle_gfx_sfx_util.c:811-832, stopped by `m4aSongNumStop`).
    "se_applause", "se_balloon_red", "se_ball_click", "se_ball_tray_ball",
    "se_ball_tray_enter", "se_ball_tray_exit", "se_bike_hop", "se_breakable_door",
    "se_card_flip", "se_card_flipping", "se_card_open", "se_click",
    "se_contest_mons_turn", "se_deoxys_move", "se_dex_page", "se_dex_scroll",
    "se_ding_dong", "se_downpour_stop", "se_egg_hatch", "se_elevator",
    "se_exp_max", "se_glass_flute", "se_help_close", "se_help_error",
    "se_help_open", "se_ice_break", "se_ice_crack", "se_itemfinder",
    "se_lavaridge_fall_warp", "se_ledge", "se_low_health", "se_mud_ball",
    "se_mugshot", "se_m_blizzard2", "se_m_bubble_beam2", "se_m_charm",
    "se_m_cut", "se_m_dig", "se_m_dive", "se_m_encore",
    "se_m_flame_wheel", "se_m_fly", "se_m_heal_bell", "se_m_hyper_beam2",
    "se_m_leer", "se_m_lock_on", "se_m_mega_kick", "se_m_metronome",
    "se_m_milk_drink", "se_m_morning_sun", "se_m_petal_dance", "se_m_reversal",
    "se_m_rock_throw", "se_m_sand_attack", "se_m_sketch", "se_m_spit_up",
    "se_m_stat_decrease", "se_m_stat_increase", "se_m_swagger2", "se_m_sweet_scent",
    "se_m_swift", "se_m_teleport", "se_m_thunderbolt", "se_m_vital_throw",
    "se_note_c", "se_pokenav_on", "se_poke_jump_failure", "se_puddle",
    "se_rain_stop", "se_repel", "se_rotating_gate", "se_shiny",
    "se_ship", "se_ss_anne_horn", "se_success", "se_switch",
    "se_thunder", "se_thunder2", "se_thunderstorm_stop", "se_warp_in",
    "se_warp_out", "se_win_open", "se_m_crabhammer", "se_m_flame_wheel2",
    "se_m_flamethrower", "se_m_sacred_fire", "se_m_blizzard", "se_m_bind",
    "se_m_dragon_rage", "se_m_sing", "se_m_perish_song", "se_m_screech",
    "se_m_bubble_beam", "se_m_solar_beam", "se_m_detect", "se_m_charge",
    "se_m_tri_attack", "se_m_attract2", "se_m_grasswhistle", "se_m_heat_wave",
    # ── M573: the last 32 ids in the SE bank. Every one has a MIDI in the
    #    checkout, so the bank renders complete (255/255): the leftovers the
    #    ROM's own code never plays (RS-era contest/truck/balloon cues), the
    #    Poké Flute's seven notes, the weather beds, and the few the port has
    #    no system for yet. ~0.4 MB, and no request can land on a missing
    #    sample any more.
    "se_fu_zaku", "se_contest_condition_lose", "se_ice_stairs", "se_truck_stop",
    "se_truck_unload", "se_truck_door", "se_berry_blender", "se_note_d",
    "se_note_e", "se_note_f", "se_note_g", "se_note_a",
    "se_note_b", "se_note_c_high", "se_bridge_walk", "se_balloon_blue",
    "se_balloon_yellow", "se_thunderstorm", "se_downpour", "se_roulette_ball",
    "se_roulette_ball2", "se_taillow_wing_flap", "se_contest_heart", "se_contest_curtain_rise",
    "se_contest_icon_change", "se_contest_icon_clear", "se_intro_blast", "se_orb",
    "se_pokenav_off", "se_dex_search", "se_m_encore2", "se_poke_jump_success",
]


# SEs that *loop* until the game stops them (M556). m4a plays an SE once
# unless something stops it, so the set is exactly the cue the ROM both starts
# and stops by hand: the battle's low-HP beep (`PlaySE(SE_LOW_HEALTH)` in
# `HandleLowHpMusicChange`, src/battle_gfx_sfx_util.c:811-832, and
# `m4aSongNumStop(SE_LOW_HEALTH)` in src/battle_controller_player.c:803-840).
# Their WAV is padded to the MIDI's own loop length so rewinding it is exact.
LOOPING_SE = ["se_low_health"]


def extract_sfx_wavs(ref: Path, out_root: Path, labels: list[str] | None = None) -> None:
    """Render the port's SEs to assets/sfx/<label>.wav (+ index.json; see the
    section comment above for what is faithful and what is not).

    [`SFX_LABELS`] is the set: the app's own call sites first, then the move
    animations' sounds by how often the scripts play them. Each file is 16-bit
    mono at the GBA's mixing rate, as long as the sequence itself.
    """
    dest = out_root / "sfx"
    dest.mkdir(parents=True, exist_ok=True)
    songs = json.loads((dest / "songs.json").read_text())["entries"]
    by_label = {s["label"]: s for s in songs}
    index = []
    for label in labels or SFX_LABELS:
        e = by_label.get(label)
        if e is None:
            raise ValueError(f"{label} is not a song label")
        loops = label in LOOPING_SE
        loop_seconds = 0.0
        loop_ticks = 0
        if loops:
            song = midi_parse(ref / "sound" / "songs" / "midi" / f"{label}.mid")
            secs = tick_to_seconds(song["div"], [(0, 400000), *song["tempo"]])
            loop_seconds = secs(song["loop"][1]) - secs(song["loop"][0])
            loop_ticks = song["loop"][1] - song["loop"][0]
        pcm, track_ticks, track_frames = render_se(
            ref, label, e["volume"], e["voicegroup"],
            pad_seconds=loop_seconds if loops else None,
        )
        path = dest / f"{label}.wav"
        with wave.open(str(path), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(SE_WAV_RATE)
            w.writeframes(pcm)
        samples = len(pcm) // 2
        # The rendered peak: 0 means the voicegroup's voices were all
        # unsupported and the file is silence — the caller must not ship it.
        peak = 0
        for i in range(0, len(pcm), 2):
            v = int.from_bytes(pcm[i : i + 2], "little", signed=True)
            peak = max(peak, abs(v))
        if peak == 0:
            raise ValueError(f"{label}: the render came out silent")
        index.append(
            {
                "label": label,
                "name": e["name"],
                "id": e["id"],
                "player": e["player"],
                "volume": e["volume"],
                "voicegroup": e["voicegroup"],
                "rate": SE_WAV_RATE,
                "bytes": path.stat().st_size,
                "samples": samples,
                "seconds": round(samples / SE_WAV_RATE, 3),
                "peak": peak,
                "loops": loops,
                "loop_seconds": round(loop_seconds, 3),
                # M1026 — the *sequence's* own length, which the port's
                # `IsSEPlaying` gate needs and `seconds` above cannot give: the
                # WAV stops at the last audible sample (and adds a 1/20 s
                # tail), the m4a player walks the whole pattern (see
                # `render_se`). `loop_ticks` is the `[`/`]` span for the one
                # looping SE, 0 for the rest.
                "track_ticks": track_ticks,
                "track_frames": track_frames,
                "loop_ticks": loop_ticks,
            }
        )
        print(
            f"sfx: {path.name} {samples} samples "
            f"({samples / SE_WAV_RATE:.2f} s, peak {peak}"
            + (f", loops every {loop_seconds:.2f} s" if loops else "")
            + f") from {label}.mid "
            f"(voicegroup{e['voicegroup']:03d}, -V{e['volume']}, "
            f"pattern {track_ticks} ticks / {track_frames} frames)"
        )
    (dest / "index.json").write_text(
        json.dumps(
            {"count": len(index), "se_count": len(songs), "ses": index}, indent=1
        )
        + "\n"
    )
    print(f"sfx: {len(index)} of {len(songs)} SEs rendered")


def write_sfx_gen(gen_dir: Path, out_root: Path) -> None:
    """sfx_gen.rs — the rendered SEs embedded as Rust (one 16-bit mono WAV per
    cue; the id/player/volume and the length live in assets/sfx/index.json,
    which `firered_data::sfx` reads)."""
    rel = os.path.relpath(out_root / "sfx", gen_dir).replace(os.sep, "/")
    ses = json.loads((out_root / "sfx" / "index.json").read_text())["ses"]
    lines = [
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// One rendered SE: the `gSongTable` label and its WAV bytes (16-bit",
        "/// mono at `firered_data::sfx::WAV_RATE`).",
        "pub struct SeFile {",
        "    pub label: &'static str,",
        "    pub wav: &'static [u8],",
        "}",
        "",
        "pub static SE_FILES: &[SeFile] = &[",
    ]
    for e in ses:
        lines += [
            "    SeFile {",
            f"        label: \"{e['label']}\",",
            f"        wav: include_bytes!(\"{rel}/{e['label']}.wav\"),",
            "    },",
        ]
    lines += ["];", ""]
    (gen_dir / "sfx_gen.rs").write_text("\n".join(lines))


# ── multi-track music rendering (M528) ─────────────────────────────────
#
# The SE renderer above plays one channel; a BGM is the same machinery with
# the tracks mixed together, per-track volume/pan from the MIDI's own
# controllers, and one loop taken out of the sequence:
#
#   * tracks         every MTrk is a track; each note keeps the channel's
#                    current program (m4a: `VOICE n`, one voicegroup per
#                    song, chosen by midi.cfg's `-G`)
#   * volume         CC7 → m4a `VOL` (`VOL , n*<label>_mvl/mxv`,
#                    tools/mid2agb/agb.cpp:358); the mixer scales with
#                    `TrkVolPitSet`'s `x = (vol * volX) >> 5` (src/m4a.c:772)
#   * pan            CC10 → m4a `PAN c_v(cc-64)` (agb.cpp:361); the channel
#                    gains are `volML = (127 - y) * x >> 8` /
#                    `volMR = (y + 128) * x >> 8` with `y = 2 * pan`
#                    (src/m4a.c:780-783)
#   * loop           track 0's Marker meta events (`[` … `]`, the .mid files
#                    carry them, git 69e963f) — one loop is rendered, and any
#                    note reaching past `]` is cut with a 3 ms fade so the
#                    file loops without a click
#   * drums          the drum programs in the voicegroups (noise, samples) —
#                    with `voice_keysplit`/`voice_keysplit_all` resolved
#                    through sound/keysplit_tables.inc, and
#                    `voice_programmable_wave` read from
#                    sound/programmable_wave_samples/*.pcm
#
# What is not modelled: modulation (CC1), pitch bend, the m4a ADSR beyond the
# per-voice approximations the SE renderer already documents, reverb (`-R`)
# and m4a's 8-bit output stage. The mix is normalised only if it would clip.

BGM_WAV_RATE = 8000


def midi_parse(path: Path) -> dict:
    """The whole sequence: notes, per-track CC7/CC10, tempo and the loop.

    `loop` is `(start_tick, end_tick)` from the `[`/`]` Marker meta events
    (or `(0, end)` when the file has none), and every note is
    `(start, length, key, velocity, program)`.
    """
    d = path.read_bytes()
    if d[:4] != b"MThd":
        raise ValueError(f"{path.name}: not a MIDI file")
    div = int.from_bytes(d[12:14], "big")
    ntrk = int.from_bytes(d[10:12], "big")
    i, tracks = 14, []
    for _ in range(ntrk):
        ln = int.from_bytes(d[i + 4 : i + 8], "big")
        tracks.append(d[i + 8 : i + 8 + ln])
        i += 8 + ln
    tempos, markers, parsed = [], [], []
    for t in tracks:
        p, tick, running, program = 0, 0, 0, 0
        notes: list[tuple[int, int, int, int, int]] = []
        vol: list[tuple[int, int]] = []
        pan: list[tuple[int, int]] = []
        pending: dict[int, tuple[int, int, int]] = {}
        while p < len(t):
            delta = 0
            while True:
                b = t[p]
                p += 1
                delta = (delta << 7) | (b & 0x7F)
                if not b & 0x80:
                    break
            tick += delta
            status = t[p]
            if status == 0xFF:
                meta, ln = t[p + 1], t[p + 2]
                body = t[p + 3 : p + 3 + ln]
                p += 3 + ln
                if meta == 0x51:
                    tempos.append((tick, int.from_bytes(body, "big")))
                elif meta == 0x06 and body[:1] in (b"[", b"]"):
                    markers.append((tick, body[:1].decode()))
                continue
            if status & 0x80:
                p += 1
                running = status
            else:
                status = running
            hi = status & 0xF0
            if hi == 0xC0:
                program = t[p]
                p += 1
            elif hi == 0xB0:
                cc, val = t[p], t[p + 1]
                p += 2
                if cc == 7:
                    vol.append((tick, val))
                elif cc == 10:
                    pan.append((tick, val))
            elif hi == 0x90 and t[p + 1] > 0:
                pending[t[p]] = (tick, program, t[p + 1])
                p += 2
            elif hi in (0x80, 0x90):
                if t[p] in pending:
                    start, prog, vel = pending.pop(t[p])
                    notes.append((start, max(tick - start, 1), t[p], vel, prog))
                p += 2
            elif hi in (0xE0, 0xA0):
                p += 2
            elif hi == 0xD0:
                p += 1
        for key, (start, prog, vel) in pending.items():
            notes.append((start, 1, key, vel, prog))
        parsed.append({"notes": notes, "vol": vol, "pan": pan})
    end = max((n[0] + n[1] for tr in parsed for n in tr["notes"]), default=0)
    starts = [t for t, m in markers if m == "["]
    ends = [t for t, m in markers if m == "]"]
    loop = (starts[0], ends[0]) if starts and ends and ends[0] > starts[0] else (0, end)
    return {"div": div, "tempo": sorted(set(tempos)), "loop": loop, "tracks": parsed}


def _cc_at(timeline: list[tuple[int, int]], tick: int, default: int) -> int:
    """The controller value in force at `tick` (MIDI controllers hold)."""
    value = default
    for t, v in timeline:
        if t > tick:
            break
        value = v
    return value


def keysplit_tables(ref: Path) -> dict[str, list[int]]:
    """`sound/keysplit_tables.inc` → `{name: [program per key 0..127]}`.

    The tables are plain `.byte` rows whose `@ key` comments give the note the
    byte belongs to (the labels are offset so notes index them directly,
    see the file's own header comment).
    """
    out: dict[str, list[int]] = {}
    current = None
    for line in (ref / "sound" / "keysplit_tables.inc").read_text().split("\n"):
        m = re.match(r"\s*\.set\s+(\w+),\s*\.\s*-\s*(\d+)", line)
        if m:
            current = m.group(1)
            out[current] = [0] * 128
            continue
        if current is None:
            continue
        m = re.match(r"\s*\.byte\s+(\d+)\s*@\s*(\d+)", line)
        if m:
            out[current][int(m.group(2))] = int(m.group(1))
    return out


def programmable_waves(ref: Path) -> dict[str, Path]:
    """`sound/programmable_wave_data.inc` → `{label: .pcm path}`."""
    out = {}
    for m in re.finditer(
        r"(\w+)::\s*\n\s*\.incbin\s+\"([^\"]+)\"",
        (ref / "sound" / "programmable_wave_data.inc").read_text(),
    ):
        out[m.group(1)] = ref / m.group(2)
    return out


def resolve_voice(ref: Path, group: int, program: int, key: int, depth: int = 0):
    """The voice a `(voicegroup, program, key)` sounds: `(kind, args, group)`.

    Keysplit programs point at another voicegroup — `voice_keysplit <group>,
    <table>` picks the program from the table's `key` entry, `voice_keysplit_all
    <group>` keeps the program index (`asm/macros/music_voice.inc:130-140`).
    """
    if depth > 4:
        raise ValueError(f"voicegroup{group:03d} program {program}: keysplit recursion")
    lines = voicegroup_programs(ref, group)
    if program & 0x7F >= len(lines):
        return None
    line = lines[program & 0x7F]
    parts = line.split()
    kind = parts[0]
    args = [a.strip() for a in " ".join(parts[1:]).split(",")]
    if kind == "voice_keysplit":
        sub = int(re.sub(r"\D", "", args[0]))
        table = keysplit_tables(ref).get(args[1])
        if table is None:
            raise ValueError(f"missing keysplit table {args[1]}")
        return resolve_voice(ref, sub, table[key], key, depth + 1)
    if kind == "voice_keysplit_all":
        sub = int(re.sub(r"\D", "", args[0]))
        return resolve_voice(ref, sub, program, key, depth + 1)
    if not kind.startswith("voice_"):
        # Every voicegroup's table ends with the assembler's own padding
        # (`.align 2`) and voicegroup128 pulls in the cry table
        # (`.include`); a program index landing there holds no voice.
        return None
    return kind, args, group


def _synth_note(
    mix_l: list,
    mix_r: list,
    off: int,
    length: int,
    kind: str,
    args: list,
    key: int,
    gain_l: float,
    gain_r: float,
    rate: int,
    ref: Path,
    group: int,
    cut: int,
):
    """Add one note's samples into the two mix buffers.

    A note that runs past the loop end wraps around to the file's start (what
    the ROM's loop jump does: the tail overlaps the head), so the render loops
    without a click and without a hole at the seam.
    """
    total = len(mix_l)
    if off >= total:
        return
    waves = None

    def put(i, v):
        if i >= cut:
            i -= cut
            if i >= cut:
                return
        if 0 <= i < total:
            mix_l[i] += v * gain_l
            mix_r[i] += v * gain_r

    if kind.startswith("voice_square"):
        square1 = kind.startswith("voice_square_1")
        duty = int(args[3]) if square1 else int(args[2])
        sweep = int(args[2]) & 0x7F if square1 else 0
        at, de, su, re_ = (
            (int(args[4]), int(args[5]), int(args[6]), int(args[7]))
            if square1
            else (int(args[3]), int(args[4]), int(args[5]), int(args[6]))
        )
        freq = 440.0 * 2 ** ((key - 69) / 12)
        env = _adsr(at, de, su, re_, length, rate)
        sweep_time, sweep_shift = (sweep >> 4) & 7, sweep & 7
        sweep_period = int(sweep_time / 128.0 * rate)
        phase = 0.0
        for n, e in enumerate(env):
            if sweep_time and sweep_shift and sweep_period and n and n % sweep_period == 0:
                delta = freq / (1 << sweep_shift)
                freq = max(freq - delta if sweep & 0x08 else freq + delta, 20.0)
            phase = (phase + freq / rate) % 1.0
            v = 1.0 if phase < (0.125, 0.25, 0.5, 0.75)[duty & 3] else -1.0
            put(off + n, v * e)
        return
    if kind.startswith("voice_noise"):
        short = int(args[2]) & 1
        at, de, su, re_ = (int(args[3]), int(args[4]), int(args[5]), int(args[6]))
        env = _adsr(at, de, su, re_, length, rate)
        taps, mask = (6, 0x7F) if short else (14, 0x7FFF)
        freq = 440.0 * 2 ** ((key - 69) / 12)
        lfsr, acc, val = mask, 0.0, 1.0
        for n, e in enumerate(env):
            acc += freq / rate
            while acc >= 1.0:
                acc -= 1.0
                bit = (lfsr ^ (lfsr >> 1)) & 1
                lfsr = (lfsr >> 1) | (bit << taps)
                val = 1.0 if lfsr & 1 else -1.0
            put(off + n, val * e)
        return
    if kind.startswith("voice_programmable_wave"):
        base_key = int(args[0])
        at, de, su, re_ = (int(args[3]), int(args[4]), int(args[5]), int(args[6]))
        path = programmable_waves(ref).get(args[2])
        if path is None:
            raise ValueError(f"unknown {args[2]}")
        raw = path.read_bytes()
        table = []
        for byte in raw:
            table += [(byte >> 4) & 0xF, byte & 0xF]
        table = [(v - 8) / 8.0 for v in table]
        freq = 440.0 * 2 ** ((key - base_key) / 12)
        env = _adsr(at, de, su, re_, length, rate)
        phase = 0.0
        for n, e in enumerate(env):
            phase = (phase + freq / rate) % 1.0
            v = table[int(phase * len(table)) % len(table)]
            put(off + n, v * e)
        return
    if kind.startswith("voice_directsound"):
        base_key = int(args[0])
        sample = args[2].replace("DirectSoundWaveData_", "")
        path = ref / "sound" / "direct_sound_samples" / f"{sample}.wav"
        if not path.exists():
            raise ValueError(f"{path.name} is not in the checkout")
        if waves is None:
            with wave.open(str(path), "rb") as w:
                ch, width = w.getnchannels(), w.getsampwidth()
                frames = w.readframes(w.getnframes())
            if ch != 1 or width != 1:
                raise ValueError(f"{path.name}: expected 8-bit mono")
            data = [(b - 128) / 128.0 for b in frames]
        else:
            data = waves
        ratio = 2 ** ((key - base_key) / 12.0)
        at, de, su, re_ = (int(args[3]), int(args[4]), int(args[5]), int(args[6]))
        level, pos = 0.0, 0.0
        for n in range(length + max(rate // 64, 1)):
            if pos >= len(data):
                break
            if n < length:
                if level < 1.0 and at:
                    level += (1.0 - level) * at / 256.0
                if n > 0 and de and level > su / 255.0:
                    level += (su / 255.0 - level) * de / 256.0
            else:
                level -= level * max(re_, 1) / 256.0
            put(off + n, data[int(pos)] * 2.0 * level)
            pos += ratio * (SE_WAV_RATE / rate)
        return
    raise ValueError(f"voice '{kind}' is not supported by the renderer")


def render_music(ref: Path, label: str, volume: int, group: int, rate: int = BGM_WAV_RATE):
    """A song's intro *and* one loop, as stereo 16-bit little-endian PCM.

    Returns `(pcm, info)` where `info` records the loop, its length in frames
    and the tracks that contributed.

    The file is the sequence from tick 0 to `]` (M1071): the intro plays once —
    the 56 songs whose `[` is not at tick 0 carry 282 s of it between them —
    and the frames from `loop_start_frame` on are the loop the mixer rewinds to
    (`pos = pos - end + loop_start`, the ROM's `GOTO` back to `[`). A song whose
    `[` sits at tick 0 has an empty intro, and its file is the loop exactly as
    it was under the old `[`-anchored render: `samples()` measures from tick 0
    either way, so `[` at tick 0 is the same bytes.
    """
    song = midi_parse(ref / "sound" / "songs" / "midi" / f"{label}.mid")
    div, loop = song["div"], song["loop"]
    secs = tick_to_seconds(div, song["tempo"])
    start, end = loop
    # M1071: the render starts at the sequence's tick 0 (was `start`, the `[`
    # marker, which dropped the intro).
    render_from = 0

    def samples(tick: int) -> int:
        return int(round((secs(tick) - secs(render_from)) * rate))

    total = max(samples(end), 1)
    loop_frame = min(max(samples(start), 0), total)
    mix_l, mix_r = [0.0] * total, [0.0] * total
    notes_used = 0
    for tr in song["tracks"]:
        for note_start, length, key, vel, program in tr["notes"]:
            if not (render_from <= note_start < end):
                continue
            voice = resolve_voice(ref, group, program, key)
            if voice is None:
                continue
            kind, args, _ = voice
            off = samples(note_start)
            dur = max(samples(note_start + length) - off, 1)
            vol = _cc_at(tr["vol"], note_start, 127) * volume / 127.0
            pan = _cc_at(tr["pan"], note_start, 64) - 64
            y = max(-128, min(127, 2 * pan))
            x = (vol / 127.0) * (vel / 127.0)
            gain_l = x * (127 - y) / 256.0
            gain_r = x * (y + 128) / 256.0
            _synth_note(
                mix_l, mix_r, off, dur, kind, args, key, gain_l, gain_r,
                rate, ref, group, total,
            )
            notes_used += 1
    # Normalise to a fixed peak: the songs' own mixes land anywhere between
    # 0.5 and 1.9 here, and a fixed headroom keeps them comparable and never
    # clipping (m4a's own output stage would do the same job).
    peak = max((max(abs(a), abs(b)) for a, b in zip(mix_l, mix_r)), default=0.0)
    scale = (0.89 / peak) if peak > 0 else 1.0
    out = bytearray()
    for a, b in zip(mix_l, mix_r):
        for v in (a * scale, b * scale):
            out += int(max(-1.0, min(1.0, v)) * 32767).to_bytes(2, "little", signed=True)
    info = {
        "label": label,
        "rate": rate,
        "channels": 2,
        "frames": total,
        "seconds": round(total / rate, 3),
        "loop_start_tick": start,
        "loop_end_tick": end,
        "loop_seconds": round(secs(end) - secs(start), 3),
        # Where the loop begins *inside the file* and how long it is (M1056,
        # the intro included since M1071): the intro's own frames, then the
        # loop. The mixer rewinds to it instead of to sample 0 (the ROM's
        # `GOTO` target) — and it is 0 exactly for the songs whose `[` is tick
        # 0, whose file is the bare loop.
        "loop_start_frame": loop_frame,
        "loop_frames": total - loop_frame,
        "tracks": len(song["tracks"]),
        "notes": notes_used,
        "peak_before_scale": round(peak, 4),
    }
    return bytes(out), info


# The journey's tracks (M554, extended by M555): the map headers' own
# `music` fields in the order a player meets them, then the battle themes and
# the short cues — the world map's own `music` fields and the ROM's
# `gMPlayTable` / `music_player_table.inc` player assignments decide the set.
BGM_SONGS = [
    # Kanto, in story order
    "mus_pallet", "mus_route1", "mus_viridian_forest", "mus_pewter", "mus_route3",
    "mus_mt_moon", "mus_gym", "mus_vs_trainer", "mus_vs_gym_leader", "mus_celadon",
    "mus_ss_anne", "mus_rocket_hideout", "mus_poke_tower",
    "mus_silph", "mus_fuchsia", "mus_vermillion", "mus_cinnabar",
    "mus_victory_road", "mus_vs_champion",
    # short cues the overworld and battles ask for
    "mus_poke_center", "mus_vs_wild", "mus_victory_wild", "mus_victory_trainer",
    "mus_heal", "mus_level_up", "mus_obtain_item", "mus_evolution", "mus_evolved",
    # the Sevii islands (the port's post-game maps use these)
    "mus_game_corner",
    # M555: the second pass — title/intro, the maps between the first set's
    # stops, the routes and buildings the port's own headers name, the
    # "trainer saw you" stings, the endgame and the remaining short cues.
    "mus_title", "mus_new_game_intro", "mus_oak", "mus_oak_lab",
    "mus_route11", "mus_route24", "mus_cycling", "mus_surf",
    "mus_lavender", "mus_poke_mansion", "mus_school",
    "mus_caught",
    "mus_encounter_boy", "mus_encounter_girl", "mus_encounter_rival",
    "mus_encounter_rocket", "mus_encounter_gym_leader",
    "mus_victory_gym_leader", "mus_vs_mewtwo", "mus_vs_legend",
    "mus_obtain_badge", "mus_obtain_tmhm", "mus_obtain_key_item",
    "mus_hall_of_fame", "mus_slots_jackpot", "mus_slots_win",
    # M556: the rest of the table — the short cues (levels, evolution, delete,
    # rating, photo, the Game Freak logo), the remaining town/building and
    # event themes, the link rooms and the Sevii islands' own set. Everything
    # the song table has left except `mus_credits` (see BGM_SKIPPED).
    "mus_new_game_instruct", "mus_new_game_exit", "mus_rival_exit",
    "mus_caught_intro", "mus_evolution_intro", "mus_obtain_berry",
    "mus_heal_unused", "mus_too_bad", "mus_move_deleted", "mus_dex_rating",
    "mus_photo", "mus_game_freak", "mus_intro_fight", "mus_follow_me",
    "mus_jigglypuff", "mus_poke_flute", "mus_berry_pick", "mus_mystery_gift",
    "mus_poke_jump", "mus_teachy_tv_menu", "mus_teachy_tv_show",
    "mus_slow_pallet", "mus_poke_jump", "mus_trainer_tower",
    "mus_union_room", "mus_net_center",
    "mus_sevii_route", "mus_sevii_123", "mus_sevii_45", "mus_sevii_67",
    "mus_sevii_cave", "mus_sevii_dungeon",
    "mus_vs_deoxys", "mus_encounter_deoxys", "mus_rs_vs_trainer",
    "mus_rs_vs_gym_leader",
    # M573: the ending. `MUS_CREDITS` is the longest piece in the game (249 s
    # in one loop, the whole song) and it plays as the credits roll
    # (`IndigoPlateau_Exterior`'s `playbgm MUS_CREDITS, 0`,
    # data/maps/IndigoPlateau_Exterior/scripts.inc:12). Its own cap below lets
    # it keep the full-rung rate instead of being downsampled to nothing.
    "mus_credits",
]

# Songs the milestone's size guardrail cannot hold (M556). `mus_credits` loops
# for 249 s: even the ladder's 2000 Hz floor renders 1.90 MB, over the 1 MB
# per-song cap (and it would take ~1.5 kHz to fit 1.5 MB, i.e. useless audio).
# The index records them so the data layer can assert the gap by name.
# M573 emptied it: `mus_credits` renders under its own cap below.
BGM_SKIPPED: dict[str, str] = {}

# Per-song cap overrides (M573; re-read under M1056's bandwidth-first planner).
# The default cap alone would let a 249 s song step down to ~1.5 kHz, which is
# not the piece any more — the credits are the one place the milestone's
# "prefer fidelity, report the bytes" rule applies, so this song gets 8 MB
# (5.2 MB at M1056's 13379 Hz/BFP: the whole four-minute piece, not a loop).
#
# M947's budget reallocation named the tracks the player hears first —
# `mus_pallet`, `mus_route1`, `mus_viridian_forest`, `mus_pewter` — and sized
# caps to push them onto the ROM's own mixer rate (13379 Hz, the widest band
# the reference itself ever plays). M1056 got every song there, so the entries
# are now plain caps rather than a way to steer the planner; they are kept
# because they are still the budget the index's own `song_bytes_cap` promises:
#   * `mus_pallet` needs no entry at all (it is already 13379 Hz/BFP under the
#     default cap);
#   * `mus_route1`'s 600 KB is what its 13379 Hz form costs (527 KB) rounded
#     up — under the old planner it also sat *below* the 794 KB its 8 kHz
#     16-bit form took, which is what pushed it onto the wider rung;
#   * `mus_viridian_forest` (2.5 MB) and `mus_pewter` (1.5 MB) hold 2.18 MB and
#     1.26 MB of 13379 Hz/BFP.
BGM_SONG_CAP_OVERRIDES = {
    "mus_credits": 8 * 1024 * 1024,
    "mus_route1": 600 * 1024,
    "mus_viridian_forest": int(2.5 * 1024 * 1024),
    "mus_pewter": int(1.5 * 1024 * 1024),
}

# Labels whose render is byte-for-byte another label's (M1071), `alias -> the
# label that owns the file`. The pairs' `.mid` sources are *identical files* in
# the reference checkout (and the songs take the same volume and voicegroup),
# so the renderer — a pure function of those — can only produce the same WAV
# twice: `mus_pewter`/`mus_sevii_123`, `mus_viridian_forest`/`mus_sevii_dungeon`
# and `mus_follow_me`/`mus_teachy_tv_show`. The alias gets no file of its own;
# its index row carries the owner's `file` (both rows describe the same bytes).
# `_same_render` re-checks the claim on every run, so a pair that drifts (an
# edit to either sequence) fails the render instead of silently sharing audio.
#
# A fourth pair *was* byte-identical while the files held only the loop and is
# not any more: `mus_rival_exit`/`mus_encounter_rival` share their loop body but
# not their intro (1.43 s against 2.86 s), so M1071's intro render gives them
# different files — deduping them would drop one song's own intro.
BGM_DUPLICATE_OF = {
    "mus_pewter": "mus_sevii_123",
    "mus_viridian_forest": "mus_sevii_dungeon",
    "mus_follow_me": "mus_teachy_tv_show",
}

# The 16-bit ladder — the *fallback* since M1056 (see `plan_bgm_format`): 4
# bytes a stereo frame, top rung 8 kHz. A loop even the 4 kHz BFP rung cannot
# hold steps down this one instead, so 16-bit output should not be in the set
# at all (M1056's whole 91-song render is BFP).
BGM_RATE_LADDER = [8000, 6000, 5000, 4000, 3000, 2500, 2000]
# The same byte budget spent on *depth* instead of rate (M747), now the
# *preferred* ladder (M1056): 6-bit BFP samples at 1.625 bytes a frame, so the
# 105 s loop that used to be 2 kHz/16-bit is 13379 Hz/BFP for 2.18 MB. The
# rungs top out at the ROM's own mixer rate (`SOUND_MODE_FREQ_13379`): the GBA
# never plays its music above that band, so rendering past it would be noise
# the reference itself does not have.
BGM_RATE_LADDER_8BIT = [13379, 12000, 10000, 8000, 6000, 5000, 4000]
# The per-song default cap (M554, raised by M1056). The old 1 MB was a byte
# budget the ladder spent on *rate*: it is why 52 songs stopped at 8 kHz — the
# 16-bit top rung fitted, so `plan_bgm_format` never tried the wider BFP one.
# M1056 makes bandwidth the priority and lets the cap follow it: the widest
# song the set renders is `mus_viridian_forest`'s 2.18 MB (its own override is
# 2.5 MB), so 3 MB holds every song at 13379 Hz — the whole set lands at
# 60.8 MiB of the 64 MiB total.
BGM_SONG_BYTES_CAP = int(3.0 * 1024 * 1024)
# The BFP middle rung (M797/M798/M800): a 4-bit exponent a 16-sample block plus
# 6-bit mantissas = 13 bytes a block a channel (6.5 bits a sample), measured at
# 32-33 dB — above 8-bit PCM's 30 dB for the same bytes, and ~1.23x the rate of
# the 8-bit rung it replaces.
BGM_BFP_BITS = 6
BGM_BFP_BYTES_PER_FRAME = 2 * 13 / 16
# (M555 added ~14 MB on top of M554's 20.9 MB; M556 added the last 35 songs'
# ~17 MB; M573 adds the credits' 7.6 MB, so the cap on the whole directory sits
# at 64 MB — the *round's* own guardrail is 25 MB of new material, which the
# index records song by song.)
BGM_TOTAL_BYTES_CAP = int(64 * 1024 * 1024)


def plan_bgm_format(loop_seconds: float, cap: int) -> tuple[int, int]:
    """The (rate, bits) a loop gets under `cap` (M747; bandwidth first, M1056).

    Bandwidth first (M1056). The BFP rung tops out at the ROM's own mixer rate
    (`SOUND_MODE_FREQ_13379`) for 1.625 bytes a stereo frame — *half* the 16-bit
    ladder's 4 — so the widest rung is also the cheapest one: 13379 Hz/BFP is
    21.7 KB/s against 32.0 KB/s for 8 kHz/16-bit, i.e. smaller *and* wider.
    Every loop whose cap holds that takes it.

    The 16-bit ladder (4 bytes a frame, top rung 8 kHz) is the fallback for a
    loop even the 4 kHz BFP rung cannot hold: before M1056 it was tried first,
    which is why 52 songs sat at 8 kHz/16-bit — a 30 s loop fits the 16-bit top
    rung under the 1 MB cap, so the planner never looked at the wider BFP rung.
    """
    for candidate in BGM_RATE_LADDER_8BIT:
        if loop_seconds * candidate * BGM_BFP_BYTES_PER_FRAME + 44 <= cap:
            return candidate, BGM_BFP_BITS
    for candidate in BGM_RATE_LADDER:
        if loop_seconds * candidate * 4 + 44 <= cap:
            return candidate, 16
    return BGM_RATE_LADDER[-1], 16


def bgm_wav_bytes(render_bytes: int, bits: int) -> int:
    """The WAV file's size for a render of `render_bytes` 16-bit stereo PCM.

    The 16-bit and 8-bit rungs write the render as-is (plus the 44-byte
    header); the BFP rung codes it 13 bytes a 16-frame block a channel — 26
    bytes a frame — padded up to whole blocks (M1056: the run's total-cap
    guard has to weigh the file, not the render)."""
    if bits == BGM_BFP_BITS:
        return 44 + -(-render_bytes // 4 // 16) * 26
    if bits == 8:
        return 44 + render_bytes // 2
    return 44 + render_bytes


def _same_render(ref: Path, alias: str, owner: str, a: dict, b: dict) -> None:
    """Raise unless `alias` and `owner` are really one render (M1071).

    The map claims the two songs produce the same WAV, so the converter renders
    one file for both. That holds when the renderer's own inputs match: the
    sequences are the same bytes and the songs take the same volume and
    voicegroup. Anything else is a changed song (or a wrong map entry), and the
    run stops rather than play one song's audio for another.
    """
    midi_alias = (ref / "sound" / "songs" / "midi" / f"{alias}.mid").read_bytes()
    midi_owner = (ref / "sound" / "songs" / "midi" / f"{owner}.mid").read_bytes()
    if midi_alias != midi_owner:
        raise ValueError(
            f"{alias} is mapped to {owner} but the two sequences differ"
        )
    for field in ("volume", "voicegroup"):
        if a[field] != b[field]:
            raise ValueError(
                f"{alias} is mapped to {owner} but their {field} differs "
                f"({a[field]} vs {b[field]})"
            )


def _duplicate_row(owner_row: dict, alias: dict, cap: int) -> dict:
    """The alias label's index row: the owner's audio, the alias's own names.

    Everything about the *audio* — the file, its size, the rung, the frames and
    the loop point — is the owner's, because it is one render. `label`, `name`,
    `id`, `voicegroup`, `volume` and the cap are the alias's own, so the index
    stays a plain label -> file mapping and every `PlayBGM` id resolves.
    """
    row = dict(owner_row)
    row.update(
        {
            "label": alias["label"],
            "name": alias["name"],
            "id": alias["id"],
            "voicegroup": alias["voicegroup"],
            "volume": alias["volume"],
            "song_bytes_cap": cap,
        }
    )
    return row


def extract_bgm_wavs(ref: Path, out_root: Path, labels: list[str] | None = None,
                     resume: bool = True) -> None:
    """The journey's tracks -> assets/bgm (+ index): one WAV a *render*.

    The set is what the port's own maps and battles ask for (the map headers'
    `music` fields, the battle/victory themes, the fanfares), rendered in the
    order a player meets them. Each file is the song's intro *and* its loop
    (M1071: the render starts at tick 0, `loop_start_frame` is where `[` sits
    inside it). Each song takes the *widest* rung its cap can hold (M1056:
    [`BGM_RATE_LADDER_8BIT`] first — 13379 Hz/BFP is 21.7 KB/s against
    8 kHz/16-bit's 32.0 KB/s, so the top rung is also the cheapest — then
    [`BGM_RATE_LADDER`] for a span even 4 kHz/BFP cannot hold), under its cap
    (the default [`BGM_SONG_BYTES_CAP`], or [`BGM_SONG_CAP_OVERRIDES`] for the
    credits and M947's early-game four), and the whole set stays under
    [`BGM_TOTAL_BYTES_CAP`], the repo's size guardrail.

    The index is the label -> file mapping the loaders read: every row carries
    `file`, and rows that share one are one render (`BGM_DUPLICATE_OF`, M1071).
    The set's size counts each file once, which is what makes room for the
    intros beside the loops under the same 64 MiB.

    `resume` keeps the songs the index already has whose WAV is on disk and
    whose row is the *same render* (same rung, same frames, the loop at the
    same frame inside the file): a re-run only renders what changed — the
    `[`-anchored rows of the songs that carry an intro are the ones M1071
    re-renders, the intro-less ones (tick 0, `loop_start_frame` 0) are kept.
    """
    dest = out_root / "bgm"
    dest.mkdir(parents=True, exist_ok=True)
    songs = json.loads((out_root / "sfx" / "songs.json").read_text())["entries"]
    by_label = {s["label"]: s for s in songs}
    previous = {}
    if resume and (dest / "index.json").exists():
        for row in json.loads((dest / "index.json").read_text())["songs"]:
            previous[row["label"]] = row
    rows: dict[str, dict] = {}          # every label built so far, aliases included
    files: dict[str, int] = {}          # each WAV the rows point at, by name
    index: list[dict] = []

    def total_bytes() -> int:
        return sum(files.values())

    def build(label: str) -> dict:
        """`label`'s index row — rendered or reused now, deduped, registered."""
        if label in rows:
            return rows[label]
        e = by_label.get(label)
        if e is None:
            raise ValueError(f"{label} is not a song label")
        cap = BGM_SONG_CAP_OVERRIDES.get(label, BGM_SONG_BYTES_CAP)
        owner = BGM_DUPLICATE_OF.get(label)
        if owner is not None:
            # The alias has no file of its own: the owner's row carries the
            # audio, this one its own names (M1071). The owner may sit later in
            # the journey order, so build it here rather than at its own turn.
            canonical = build(owner)
            _same_render(ref, label, owner, e, by_label[owner])
            song = midi_parse(ref / "sound" / "songs" / "midi" / f"{label}.mid")
            secs = tick_to_seconds(song["div"], song["tempo"])
            rate, bits = plan_bgm_format(secs(song["loop"][1]) - secs(0), cap)
            if (rate, bits) != (canonical["rate"], canonical["bits"]):
                raise ValueError(
                    f"{label}'s {cap}-byte cap plans ({rate}, {bits}) while "
                    f"{owner} renders ({canonical['rate']}, {canonical['bits']}) "
                    f"— one file cannot hold both"
                )
            row = _duplicate_row(canonical, e, cap)
            stale = dest / f"{label}.wav"
            if stale.exists():
                stale.unlink()
                print(f"bgm: {stale.name} dropped — {label} is {owner}'s own render")
            print(
                f"bgm: {label} is {owner}'s render ({row['file']}, "
                f"{row['bytes']} bytes)"
            )
            rows[label] = row
            files[row["file"]] = row["bytes"]
            return row
        song = midi_parse(ref / "sound" / "songs" / "midi" / f"{label}.mid")
        secs = tick_to_seconds(song["div"], song["tempo"])
        start, end = song["loop"]
        # The file is the intro *and* the loop (M1071), so the *whole* span is
        # what has to fit the song's cap, not the loop alone.
        file_seconds = secs(end) - secs(0)
        rate, bits = plan_bgm_format(file_seconds, cap)
        frames = max(int(round(file_seconds * rate)), 1)
        loop_frame = min(max(int(round((secs(start) - secs(0)) * rate)), 0), frames)
        if bits == BGM_BFP_BITS:
            # The payload is whole 16-frame blocks a channel, and the file
            # carries the padded count (M800/M1056).
            frames = -(-frames // 16) * 16
        old = previous.get(label)
        old_file = (old or {}).get("file", f"{label}.wav")
        if (
            old is not None
            # A re-encode can land on the *same* byte count (2 kHz/16-bit and
            # 4 kHz/8-bit are the same size), so the planned rate and depth are
            # part of the key too (M747).
            and old.get("rate") == rate
            # A row from before the `bits` field existed (M747) is re-rendered
            # rather than trusted: its real depth is unknown.
            and old.get("bits") == bits
            # The row's own file is *this* render: its loop sits at the frame
            # the new one would (M1071 — a row from the `[`-anchored render has
            # `loop_start_frame` 0, so an intro song's row does not match), the
            # padding-inclusive frame count agrees, and the WAV is on disk at
            # the size the index promised.
            and old.get("loop_start_frame") == loop_frame
            and old.get("frames") == frames
            and (dest / old_file).is_file()
            and (dest / old_file).stat().st_size == old["bytes"]
        ):
            row = dict(old)
            row["file"] = old_file
            rows[label] = row
            files[row["file"]] = row["bytes"]
            print(
                f"bgm: {old_file} {row['bytes']} bytes kept — the loop is at "
                f"frame {loop_frame} either way"
            )
            return row
        pcm, info = render_music(ref, label, e["volume"], e["voicegroup"], rate=rate)
        # The guard measures what actually lands on disk, counting each file
        # once (`files`). `len(pcm)` is the *render's* 16-bit stereo size (4
        # bytes a frame), which is what the 16-bit rungs write but 2.46x what
        # the BFP rung does — with all 91 songs on BFP it would trip near the
        # end of a run that in fact fits (M1056: the credits alone are 12.7 MB
        # of render for 5.2 MB of file).
        if total_bytes() + bgm_wav_bytes(len(pcm), bits) > BGM_TOTAL_BYTES_CAP:
            raise ValueError(
                f"{label} would put the BGM set at "
                f"{(total_bytes() + bgm_wav_bytes(len(pcm), bits)) / 1024 / 1024:.1f} MB "
                f"(cap {BGM_TOTAL_BYTES_CAP / 1024 / 1024:.0f})"
            )
        path = dest / f"{label}.wav"
        if bits == BGM_BFP_BITS:
            # The BFP rung (M798): the payload is the codec's own blocks and the
            # WAV's `bits_per_sample` is the marker — which `wave` cannot write
            # (it derives that field from `sampwidth`), so the 44-byte header is
            # hand-written.
            import bfp as _bfp

            samples = list(struct.unpack("<%dh" % (len(pcm) // 2), pcm))
            coded = _bfp.encode(samples, 2)
            header = b"RIFF" + struct.pack("<I", 36 + len(coded)) + b"WAVE"
            header += b"fmt " + struct.pack(
                "<IHHIIHH", 16, 1, 2, info["rate"], info["rate"] * 2, 2, BGM_BFP_BITS
            )
            header += b"data" + struct.pack("<I", len(coded))
            path.write_bytes(header + coded)
            info["codec"] = "bfp"
            # The payload is a whole number of 16-frame blocks a channel, so the
            # file itself carries the *padded* count — the index records that
            # (the WAV's data size is what `parse_wav` divides, M800).
            info["frames"] = -(-len(samples) // 2 // 16) * 16
            # …so the loop's own length grows by the same padding (M1056: the
            # index's `loop_start_frame + loop_frames == frames` must hold).
            info["loop_frames"] = info["frames"] - info["loop_start_frame"]
            info["snr_db"] = round(
                _bfp.snr_db(samples, _bfp.decode(coded, 2, len(samples) // 2)), 2
            )
        else:
            with wave.open(str(path), "wb") as w:
                w.setnchannels(2)
                w.setsampwidth(bits // 8)
                w.setframerate(info["rate"])
                if bits == 8:
                    # 16-bit little-endian in -> unsigned 8-bit out: the top
                    # byte, biased by 128 (the port's own decoder reads an
                    # 8-bit WAV that way, the same one the cries use).
                    samples = struct.unpack("<%dh" % (len(pcm) // 2), pcm)
                    w.writeframes(bytes(((s >> 8) + 128) & 0xFF for s in samples))
                else:
                    w.writeframes(pcm)
        info.update({"name": e["name"], "id": e["id"], "voicegroup": e["voicegroup"],
                     "volume": e["volume"], "bytes": path.stat().st_size,
                     "bits": bits,
                     # The file the row's audio lives in (M1071): its own name
                     # for every label that rendered one, the owner's name for
                     # an alias. Two rows on one file are the same bytes.
                     "file": path.name,
                     # Whether the plan had to leave the *top* rung (M1056: the
                     # BFP ladder's 13379 Hz, not the 16-bit ladder's 8 kHz this
                     # used to compare against).
                     "rate_capped": rate != BGM_RATE_LADDER_8BIT[0],
                     "song_bytes_cap": cap})
        rows[label] = info
        files[path.name] = info["bytes"]
        print(
            f"bgm: {path.name} {info['bytes']} bytes, {info['seconds']} s @{rate} Hz"
            f"{' (rate capped for size)' if info['rate_capped'] else ''} "
            f"(loop {info['loop_start_tick']}..{info['loop_end_tick']} ticks, "
            f"intro {info['loop_start_frame']} frames, "
            f"{info['tracks']} tracks, {info['notes']} notes)"
        )
        return info

    for label in labels or dict.fromkeys(BGM_SONGS):
        index.append(build(label))
        # Written after *every* song (M800): a re-render of the whole set takes
        # tens of minutes, and an interrupted run must leave the index and the
        # WAVs agreeing — that is what the data battery reads.
        _write_bgm_index(dest, index, total_bytes())


def _write_bgm_index(dest: Path, index: list, total: int) -> None:
    """The BGM set's index on disk (`songs` in journey order).

    `total` counts each WAV once: rows that share a `file` (M1071's
    `BGM_DUPLICATE_OF`) are one render, not two."""
    (dest / "index.json").write_text(
        json.dumps(
            {
                "total_bytes": total,
                "song_bytes_cap": BGM_SONG_BYTES_CAP,
                "song_cap_overrides": [
                    {"label": k, "bytes": v} for k, v in BGM_SONG_CAP_OVERRIDES.items()
                ],
                "total_bytes_cap": BGM_TOTAL_BYTES_CAP,
                "skipped": [{"label": k, "reason": v} for k, v in BGM_SKIPPED.items()],
                "songs": index,
            },
            indent=1,
        )
        + "\n"
    )
    print(
        f"bgm: {len(index)} songs in {len({r['file'] for r in index})} files, "
        f"{total / 1024 / 1024:.1f} MB"
        f" ({len(BGM_SKIPPED)} skipped: {', '.join(BGM_SKIPPED)})"
    )


# ── Pokémon cries (M529) ───────────────────────────────────────────────
#
# A cry is not a sequence: it is one DPCM sample (`cry Cry_Bulbasaur` in
# sound/cry_tables.inc -> `.incbin sound/direct_sound_samples/cries/*.bin`)
# played by m4a's *cry player*, whose parameters come from `PlayCryInternal`
# (src/sound.c:374-482): the CRY_MODE_* table sets pitch/length/release/
# chorus/volume, `SetPokemonCryPitch` (src/m4a.c:1711-1718) turns the pitch
# into a key plus a 1/64-semitone tune, and the cry's own song template
# (src/m4a_tables.c:259-287) is a single held `TIE` note.
#
# So the asset is the sample itself and the *mode* rides on the play call:
# one WAV per species serves every mode (the mixer applies the mode's
# pitch/volume/length/release/reverse/chorus). The checkout's samples are
# already 8-bit mono 10512 Hz -- the GBA plays them at that rate -- so this
# keeps them 8-bit: half the size of a 16-bit copy, bit-identical to the
# ROM's own data.
#
# Which species: the port's own roster (wild encounter tables + trainer
# teams + the fixtures its scenes name), not all 386 (the index this writes
# records both counts). The cry id is `SpeciesToCryId`, which is the
# identity below the OLD_UNOWN block (src/pokemon.c:5234-5243) -- the whole
# roster is in that range.

CRY_WAV_RATE = 10512


def cry_id_map(ref: Path, out_root: Path) -> dict[str, int]:
    """`SpeciesToCryId` for every species name (national dex order).

    Below `SPECIES_OLD_UNOWN_B` the cry id *is* the species id
    (src/pokemon.c:5234-5237). The Hoenn block (national 252+) maps through
    `sHoennSpeciesIdToCryId` (src/data/pokemon/cry_ids.h) to the `CRY_*`
    constants of include/constants/hoenn_cries.h — the FRLG internal ids are
    the national ones plus 25 for that range (`SPECIES_TREECKO` = 277 while
    national TREECKO is 252, include/constants/species.h:286).
    """
    import re as _re

    names = [s["name"] for s in json.loads((out_root / "pokedex.json").read_text())["species"]]
    hoenn_const = dict(
        _re.findall(
            r"(CRY_\w+)\s*=\s*(\d+)",
            (ref / "include" / "constants" / "hoenn_cries.h").read_text(),
        )
    )
    table = _re.findall(
        r"\[SPECIES_(\w+)\s*-\s*HOENN_MON_SPECIES_START\]\s*=\s*(CRY_\w+)",
        (ref / "src" / "data" / "pokemon" / "cry_ids.h").read_text(),
    )
    hoenn_by_species = {sp: int(hoenn_const[cry]) for sp, cry in table}
    out = {}
    for i, name in enumerate(names):
        if i == 0:
            continue  # SPECIES_NONE
        # `PlayCry` takes the *internal* species id and `PlayCryInternal`
        # decrements it before `SpeciesToCryId`, so the table index is
        # `SpeciesToCryId(internal - 1)`. The port's dex is in national order
        # and FRLG's internal ids are the national ones plus 25 from Hoenn on
        # (national TREECKO 252 is SPECIES_TREECKO 277).
        internal = i if i <= 251 else i + 25
        id0 = internal - 1
        if id0 < 251:
            out[name] = id0
        elif id0 <= 275:
            # The OLD_UNOWN block (internal 252..276) shares UNOWN's cry.
            out[name] = 200
        elif name in hoenn_by_species:
            out[name] = hoenn_by_species[name]
        else:
            raise ValueError(f"{name} (national {i}) has no cry id")
    return out


def cry_roster(ref: Path, out_root: Path) -> list[str]:
    """The species the port's data actually uses, in dex order."""
    species = [s["name"] for s in json.loads((out_root / "pokedex.json").read_text())["species"]]
    order = {n: i for i, n in enumerate(species)}
    used: set[str] = set()

    def collect(obj):
        if isinstance(obj, dict):
            for k, v in obj.items():
                if k == "species" and isinstance(v, str) and v in order:
                    used.add(v)
                else:
                    collect(v)
        elif isinstance(obj, list):
            for v in obj:
                collect(v)

    for name in ("encounters.json", "trainers.json"):
        collect(json.loads((out_root / name).read_text()))
    for fixture in (
        "BULBASAUR", "CHARMANDER", "SQUIRTLE",
        "RAIKOU", "ENTEI", "SUICUNE",
        "TOGEPI", "PIDGEY", "RATTATA",
    ):
        if fixture in order:
            used.add(fixture)
    return sorted(used, key=lambda n: order[n])


# The two cries no species reaches (M573). `gCryTable` has 388 entries and its
# 265th and 268th are `Cry_Unused265` / `Cry_Unused268` — real samples in the
# checkout (`sound/direct_sound_samples/cries/unused_265.wav`), but they sit in
# the OLD_UNOWN block (251..275), which the whole game maps to the Unown's own
# cry 200 (`cry_id_map`), so nothing plays them. Rendering them keeps the bank
# complete: `cry_of_id(265)`/`(268)` resolve, and the index says they are
# unreachable by species.
CRY_EXTRA_SAMPLES = [("UNUSED_265", 265), ("UNUSED_268", 268)]


def extract_cry_wavs(ref: Path, out_root: Path) -> None:
    """The roster's cries -> assets/cries/<SPECIES>.wav (+ index.json)."""
    dest = out_root / "cries"
    dest.mkdir(parents=True, exist_ok=True)
    src_dir = ref / "sound" / "direct_sound_samples" / "cries"
    full_table = len(list(src_dir.glob("*.wav")))
    species = [s["name"] for s in json.loads((out_root / "pokedex.json").read_text())["species"]]
    ids = cry_id_map(ref, out_root)
    index = []
    total = 0
    entries = [(n, ids[n]) for n in species if n in ids] + CRY_EXTRA_SAMPLES
    for name, cry_id in entries:
        src = src_dir / f"{name.lower()}.wav"
        if not src.exists():
            raise ValueError(f"{name}: {src.name} is not in the checkout")
        with wave.open(str(src), "rb") as w:
            if (w.getnchannels(), w.getsampwidth(), w.getframerate()) != (1, 1, CRY_WAV_RATE):
                raise ValueError(f"{src.name}: expected 8-bit mono {CRY_WAV_RATE} Hz")
            frames = w.getnframes()
            pcm = w.readframes(frames)
        path = dest / f"{name}.wav"
        with wave.open(str(path), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(1)
            w.setframerate(CRY_WAV_RATE)
            w.writeframes(pcm)
        peak = max(abs(b - 128) for b in pcm) if pcm else 0
        if peak < 4:
            raise ValueError(f"{name}: the sample is (nearly) silent")
        index.append(
            {
                "species": name,
                # `SpeciesToCryId` (identity below the OLD_UNOWN block, the
                # Hoenn table above it — see `cry_id_map`).
                "cry_id": cry_id,
                "rate": CRY_WAV_RATE,
                "bits": 8,
                "channels": 1,
                "frames": frames,
                "seconds": round(frames / CRY_WAV_RATE, 3),
                "bytes": path.stat().st_size,
                "peak": peak,
                "source": f"cries/{name.lower()}.wav",
                "unreachable": name.startswith("UNUSED_"),
            }
        )
        total += path.stat().st_size
    (dest / "index.json").write_text(
        json.dumps(
            {"total_species": full_table, "roster": len(index), "cries": index}, indent=1
        )
        + "\n"
    )
    print(
        f"cries: {len(index)} species rendered ({total / 1024 / 1024:.2f} MB) "
        f"of the full table's {full_table} samples"
    )


def write_music_gen(gen_dir: Path, out_root: Path) -> None:
    """music_gen.rs — the rendered BGM files embedded as Rust, one entry a
    *file* (M1071).

    The index's rows carry `file` and the loaders follow it, so a render two
    labels share is embedded once — which is the whole point of the mapping:
    the wasm carries 88 of the 91 songs' WAVs. The per-song rate, the loop
    window and the label -> file mapping live in assets/bgm/index.json, which
    `firered_data::sfx::music_loops()` reads.
    """
    rel = os.path.relpath(out_root / "bgm", gen_dir).replace(os.sep, "/")
    songs = json.loads((out_root / "bgm" / "index.json").read_text())["songs"]
    files = dict.fromkeys(row["file"] for row in songs)
    lines = [
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// One rendered BGM file: its name under `assets/bgm/` and the WAV bytes.",
        "pub struct MusicFile {",
        "    pub file: &'static str,",
        "    pub wav: &'static [u8],",
        "}",
        "",
        "pub static MUSIC_FILES: &[MusicFile] = &[",
    ]
    for name in files:
        lines += [
            "    MusicFile {",
            f"        file: \"{name}\",",
            f"        wav: include_bytes!(\"{rel}/{name}\"),",
            "    },",
        ]
    lines += ["];", ""]
    (gen_dir / "music_gen.rs").write_text("\n".join(lines))


def write_cry_gen(gen_dir: Path, out_root: Path) -> None:
    """cries_gen.rs — the rendered cries embedded as Rust (one WAV per roster
    species, 8-bit mono at the GBA's own 10512 Hz cry rate)."""
    rel = os.path.relpath(out_root / "cries", gen_dir).replace(os.sep, "/")
    cries = json.loads((out_root / "cries" / "index.json").read_text())["cries"]
    lines = [
        "// @generated by tools/firered-asset-converter/convert.py — do not edit.",
        "",
        "/// One rendered cry: the species' own DPCM sample, 8-bit mono at",
        "/// `rate` (the GBA's cry rate — `sound/direct_sound_samples/cries`).",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub struct CryFile {",
        "    pub species: &'static str,",
        "    /// `SpeciesToCryId` (src/pokemon.c:5234): the index `PlayCry` takes.",
        "    pub cry_id: u16,",
        "    pub rate: u32,",
        "    pub frames: u32,",
        "    pub bytes: u32,",
        "    pub wav: &'static [u8],",
        "}",
        "",
        "pub static CRY_FILES: &[CryFile] = &[",
    ]
    for c in cries:
        lines += [
            "    CryFile {",
            f"        species: \"{c['species']}\",",
            f"        cry_id: {c['cry_id']},",
            f"        rate: {c['rate']},",
            f"        frames: {c['frames']},",
            f"        bytes: {c['bytes']},",
            f"        wav: include_bytes!(\"{rel}/{c['species']}.wav\"),",
            "    },",
        ]
    lines += ["];", ""]
    (gen_dir / "cries_gen.rs").write_text("\n".join(lines))



def extract_scene3(ref: Path, dest: Path) -> None:
    """The opening movie's third shot (src/intro.c's `IntroCB_Scene3_Entrance`
    and `IntroCB_Scene3_Fight`) -> assets/boot/.

      gf_s3_bg.bin       the forest (`scene_3/bg.png` through `bg.bin`'s 32x20
                         tilemap, 256x160): `Scene3_Task_BgScroll` pans it by
                         0x400 a frame while the two slide on, 0x20 after.
      gf_s3_gengar.bin   the animated Gengar layer (`gengar_anim.bin`, 256x512 —
                         `BG_SCENE3_GENGAR`, which the enum puts on *BG0*): its
                         X runs from 0x1800 up (+0x400 a frame) and
                         `Scene3_Task_GengarBounce` flips its Y between
                         0x1F000 and 0x1F000 + 0x8000 every thirty frames.
      gf_s3_nidorino.bin the five 64x64 animation frames of `nidorino.png`
                         (normal / cry / crouch / hop / attack), stacked.
      gf_s3_grass.bin    `grass.png`'s two 64x32 frames (static / rustle).
      gf_s3_gengar_back.bin  `gengar_static.png`'s three 64x64 frames — the four
                         back sprites the fight builds out of them.
      gf_s3_swipe.bin    `swipe.png`'s five 32x32 frames (the claw swipe).
      gf_s3_recoil.bin   `recoil_dust.png`'s four 16x16 frames.

    `scene_3/bg.pal` is two palettes (BG slots 1 and 2); the Gengar layer's
    tilemap is all bank 5 (`gengar.pal`, loaded into slot 5).
    """
    base = ref / "graphics" / "intro" / "scene_3"
    intro = ref / "graphics" / "intro"

    s3 = _jasc_palette(base / "bg.pal")
    bg_banks = {
        0: _jasc_palette(intro / "game_freak" / "bg.pal"),
        1: s3[0:16],
        2: s3[16:32],
    }
    (dest / "gf_s3_bg.bin").write_bytes(
        _paletted_strip(Image.open(base / "bg.png"), (base / "bg.bin").read_bytes(), 256, 160,
                        bg_banks, 3)
    )
    (dest / "gf_s3_gengar.bin").write_bytes(
        _paletted_strip(Image.open(base / "gengar_anim.png"),
                        (base / "gengar_anim.bin").read_bytes(), 256, 512,
                        {5: _jasc_palette(intro / "gengar.pal")}, 9)
    )
    (dest / "gf_s3_nidorino.bin").write_bytes(
        _sprite_sheet(base / "nidorino.png", _png_palette(intro / "scene_3" / "nidorino.png"), 64, 64, 5)
    )
    (dest / "gf_s3_grass.bin").write_bytes(
        _sprite_sheet(base / "grass.png", _png_palette(base / "grass.png"), 64, 32, 2)
    )
    (dest / "gf_s3_gengar_back.bin").write_bytes(
        _sprite_sheet(base / "gengar_static.png", _png_palette(intro / "scene_3" / "gengar_static.png"), 64, 64, 3)
    )
    (dest / "gf_s3_swipe.bin").write_bytes(
        _sprite_sheet(base / "swipe.png", _png_palette(base / "swipe.png"), 32, 32, 5)
    )
    (dest / "gf_s3_recoil.bin").write_bytes(
        _sprite_sheet(base / "recoil_dust.png", _png_palette(base / "recoil_dust.png"), 16, 16, 4)
    )

def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--ref", type=Path, help="pokefirered checkout (read-only)")
    ap.add_argument("--out", required=True, type=Path, help="assets output root")
    ap.add_argument("--gen-src", type=Path, help="generated Rust table (maps_gen.rs)")
    ap.add_argument(
        "--gen-maps-only",
        action="store_true",
        help="regenerate maps_gen.rs from existing converted <out>/maps/ without --ref",
    )
    ap.add_argument("--wild-held-items-only", action="store_true",
                    help="refresh only wild held items in the existing pokedex.json")
    ap.add_argument("--gender-ratios-only", action="store_true",
                    help="refresh only species gender ratios in the existing pokedex.json")
    ap.add_argument("maps", nargs="*", help="map directory names under data/maps/")
    ap.add_argument(
        "--boot-only",
        action="store_true",
        help="extract just the boot screens (assets/boot/) and exit",
    )
    args = ap.parse_args()

    if args.gen_maps_only:
        if args.gen_src is None:
            ap.error("--gen-maps-only requires --gen-src")
        index = json.loads((args.out / "maps" / "index.json").read_text())
        metas = [
            json.loads((args.out / "maps" / entry["name"] / "meta.json").read_text())
            for entry in index["maps"]
        ]
        write_gen_src(args.gen_src, args.out, metas)
        print(f"regenerated {args.gen_src} for {len(metas)} maps")
        return
    if args.ref is None:
        ap.error("the following arguments are required: --ref")

    if args.wild_held_items_only or args.gender_ratios_only:
        fields = (("wild_held_items",) if args.wild_held_items_only else ()) + \
                 (("gender_ratio",) if args.gender_ratios_only else ())
        _update_species_fields(args.ref, args.out, fields)
        print(f"{', '.join(fields)} -> {args.out / 'pokedex.json'}")
        return
    if args.boot_only:
        extract_boot_screens(args.ref, args.out)
        print(f"boot screens -> {args.out / 'boot'}")
        return
    require_maps = args.maps
    if not require_maps:
        ap.error("give at least one map, or --boot-only")
    layouts = load_layouts(args.ref)
    map_ids = load_map_ids(args.ref)
    # Warps/connections into maps outside the converted set are unusable at
    # runtime — emit null for those so the engine skips them.
    converted = set(require_maps)
    metas = []
    for m in require_maps:
        meta = convert_map(args.ref, args.out, m, layouts, map_ids)
        ev_path = args.out / "maps" / m / "events.json"
        ev = json.loads(ev_path.read_text())
        for w in ev["warps"]:
            if w["dest_map_name"] is not None and w["dest_map_name"] not in converted:
                w["dest_map_name"] = None
        for c in ev["connections"]:
            if c["map_name"] is not None and c["map_name"] not in converted:
                c["map_name"] = None
        ev_path.write_text(json.dumps(ev, indent=1) + "\n")
        metas.append(meta)
    write_index(args.out, metas)
    extract_dialogues(args.ref, args.out, metas)
    extract_marts(args.ref, args.out, metas)
    extract_silph_doors(args.ref, args.out)
    extract_prizes(args.ref, args.out, metas)
    extract_pokedex_entries(args.ref, args.out)
    extract_title_logo(args.ref, args.out)
    extract_title_layers(args.ref, args.out)
    extract_pokedex_moves(args.ref, args.out)
    extract_icons(args.ref, args.out)
    extract_footprints(args.ref, args.out)
    extract_wild_encounters(args.ref, args.out, metas, map_ids)
    extract_type_chart(args.ref, args.out)
    extract_items(args.ref, args.out)
    extract_growth(args.ref, args.out)
    extract_menu_descs(args.ref, args.out)
    extract_scroll_arrows(args.ref, args.out)
    extract_bag_swap(args.ref, args.out)
    extract_red_arrow(args.ref, args.out)
    extract_text_window(args.ref, args.out)
    extract_museum_fossil_pics(args.ref, args.out)
    extract_field_effects(args.ref, args.out)
    extract_player_field_move(args.ref, args.out)
    extract_ss_anne(args.ref, args.out)
    extract_intro(args.ref, args.out)
    extract_intro_more(args.ref, args.out)
    extract_controls_guide(args.ref, args.out)
    extract_naming_screen(args.ref, args.out)
    extract_berry_pouch(args.ref, args.out)
    extract_bag_screen(args.ref, args.out)
    extract_item_pc_screen(args.ref, args.out)
    extract_pokemon_storage_screen(args.ref, args.out)
    extract_pokemon_storage_sprites(args.ref, args.out)
    extract_tileset_anims(args.ref, args.out)
    extract_trainers(args.ref, args.out)
    extract_battle_terrain(args.ref, args.out)
    extract_trainer_pics(args.ref, args.out)
    extract_battle_opening(args.ref, args.out)
    extract_battle_entry(args.ref, args.out)
    extract_trainer_back_pics(args.ref, args.out)
    extract_battle_interface(args.ref, args.out)
    extract_battle_balls(args.ref, args.out)
    extract_summary(args.ref, args.out)
    extract_party_menu(args.ref, args.out)
    extract_learn_move(args.ref, args.out)
    extract_menu_info(args.ref, args.out)
    extract_hatch(args.ref, args.out)
    extract_mon_coords(args.ref, args.out)
    extract_shiny_palettes(args.ref, args.out)
    extract_npc_sprites(args.ref, args.out, metas, map_ids)
    extract_door_anims(args.ref, args.out)
    extract_mail(args.ref, args.out)
    extract_easy_chat(args.ref, args.out)
    extract_font(args.ref, args.out)
    extract_deoxys(args.ref, args.out)
    extract_song_names(args.ref, args.out)
    extract_sfx_wavs(args.ref, args.out)
    extract_bgm_wavs(args.ref, args.out)
    extract_cry_wavs(args.ref, args.out)
    extract_pokedex(args.ref, args.out)
    extract_dex_areas(args.ref, args.out)
    extract_map_sections(args.ref, args.out)
    extract_pokedex_orders(args.ref, args.out)
    extract_map_numbers(args.ref, args.out)
    extract_deoxys_rock(args.ref, args.out)
    extract_trainer_card(args.ref, args.out)
    if args.gen_src:
        write_gen_src(args.gen_src, args.out, metas)
        write_font_gen(args.gen_src.parent, args.out)
        write_door_gen(args.gen_src.parent, args.out)
        write_sprites_gen(args.gen_src.parent, args.out)
        write_battle_gen(args.gen_src.parent, args.out)
        write_text_window_gen(args.gen_src.parent, args.out)
        write_script_menu_gen(args.gen_src.parent, args.out)
        write_field_effects_gen(args.gen_src.parent, args.out)
        write_ss_anne_gen(args.gen_src.parent, args.out)
        write_pokedex_gen(args.gen_src.parent, args.out, args.ref)
        write_dex_area_gen(args.gen_src.parent, args.out)
        write_pokedex_orders_gen(args.gen_src.parent, args.out)
        write_trainer_card_gen(args.gen_src.parent, args.out)
        write_intro_gen(args.gen_src.parent, args.out)
        write_naming_gen(args.gen_src.parent, args.out)
        write_cry_gen(args.gen_src.parent, args.out)
        write_music_gen(args.gen_src.parent, args.out)
        write_sfx_gen(args.gen_src.parent, args.out)
    print(f"converted {len(metas)} maps -> {args.out / 'maps'}")
    for m in metas:
        print(f"  {m['map_name']}: {m['map_width']}x{m['map_height']} "
              f"({m['primary_tileset']} / {m['secondary_tileset']})")


if __name__ == "__main__":
    main()
