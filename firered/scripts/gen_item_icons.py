#!/usr/bin/env python3
"""Regenerate firered/assets/item_icons.{bin,json} from the pret/pokefirered
decomp.

The bag, shop and PC screens show the selected item's own icon: a 24x24 4bpp
picture (`graphics/items/icons/<name>.png`) with its 16-colour palette
(`graphics/items/icon_palettes/<name>.pal`), picked per item by
`src/data/item_icon_table.h`'s `sItemIconTable[ITEM_*] = {icon, palette}`.

The runtime blits the picture at the ROM's icon slot: `CreateItemMenuIcon`
puts a 32x32 OAM sprite at x2 = 24, y2 = 140 (centre), and
`CopyItemIconPicTo4x4Buffer` copies the 3x3 tiles of the 24x24 art into the
sprite's top-left — so the picture lands at screen (8, 124) with index 0
transparent, like every OBJ.

Output:
  assets/item_icons.bin   every distinct icon: 288 bytes of 4bpp tiles
                          (24x24 = 3x3 8x8), then 64 bytes of RGBA palette
  assets/item_icons.json  {"icons": {name: {tiles, pal}}, "items": {ITEM: name}}

Usage: python3 scripts/gen_item_icons.py [path/to/pokefirered]
"""
import argparse
import hashlib
import json
import os
import re
import struct
from pathlib import Path

from extract_teachy_tv_native import lz, pal, png4

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_REF = Path(os.environ.get("POKEFIRERED_DECOMP", Path.home() / "develop/pokefirered"))
ROM_SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
ICON_TABLE = 0x3D4294  # sItemIconTable, BPRE v1.0


def generate(reference, rom):
    declarations = (reference / "src/data/graphics/items.h").read_text()
    files = dict(re.findall(r'(gItemIcon(?:Palette)?_\w+)\[\]\s*=\s*INCBIN_U32\("([^"]+)"\)', declarations))
    table = (reference / "src/data/item_icon_table.h").read_text()
    pairs = re.findall(r"\[(ITEM_\w+|ITEMS_COUNT)\]\s*=\s*\{(gItemIcon_\w+),\s*(gItemIconPalette_\w+)\}", table)
    constants = dict(re.findall(r"^#define\s+(ITEM_\w+|ITEMS_COUNT)\s+(\d+)\b",
                                (reference / "include/constants/items.h").read_text(), re.M))
    if set(int(constants[name]) for name, _, _ in pairs) != set(range(376)) or len(pairs) != 376:
        raise ValueError("expected one table entry per BPRE item and the closing arrow")
    if rom is not None and hashlib.sha1(rom).hexdigest() != ROM_SHA1:
        raise ValueError("expected FireRed USA v1.0")
    blob = bytearray()
    icons, items, sheets, palettes = {}, {}, {}, {}
    for item, sheet, colors in pairs:
        image_path = reference / files[sheet].replace(".4bpp.lz", ".png")
        palette_path = reference / files[colors].replace(".gbapal.lz", ".pal")
        if sheet not in sheets:
            raw = png4(image_path)
            if len(raw) != 288:
                raise ValueError(f"expected nine tiles in {image_path}")
            sheets[sheet] = (raw, len(blob))
            # ItemIcon::pixel uses the upper nibble for the left pixel.
            blob.extend((v >> 4) | ((v & 15) << 4) for v in raw)
        if colors not in palettes:
            raw = pal(palette_path)
            if len(raw) != 32:
                raise ValueError(f"expected 16 colors in {palette_path}")
            palettes[colors] = (raw, len(blob))
            for (color,) in struct.iter_unpack("<H", raw):
                for shift in (0, 5, 10):
                    channel = (color >> shift) & 31
                    blob.append((channel << 3) | (channel >> 2))
                blob.append(255)
        tiles, tile_offset = sheets[sheet]
        rgb555, palette_offset = palettes[colors]
        if rom is not None:
            index = int(constants[item])
            pointers = struct.unpack_from("<II", rom, ICON_TABLE + index * 8)
            for pointer, expected in zip(pointers, (tiles, rgb555)):
                offset = pointer - 0x08000000
                if not 0 <= offset < len(rom) or rom[offset] != 0x10 or lz(rom, offset) != expected:
                    raise ValueError(f"{item} differs from the retail icon table at slot {index}")
        entry = {"tiles": tile_offset, "pal": palette_offset}
        # Keep the first pair's existing icon key for authored references.
        name = image_path.stem
        if name in icons and icons[name] != entry:
            name = f"{name}_{palette_path.stem}"
        icons[name] = entry
        items["__RETURN__" if item == "ITEMS_COUNT" else item.removeprefix("ITEM_")] = name
    return bytes(blob), {"icons": icons, "items": items}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path, nargs="?", default=DEFAULT_REF)
    parser.add_argument("--verify-rom", type=Path, help="verify every tile and palette against the retail pointer table")
    parser.add_argument("--check", action="store_true", help="compare with checked-in assets without writing them")
    args = parser.parse_args()
    blob, index = generate(args.reference, args.verify_rom.read_bytes() if args.verify_rom else None)
    files = {"item_icons.bin": blob, "item_icons.json": (json.dumps(index, indent=1) + "\n").encode()}
    for name, content in files.items():
        path = ROOT / "assets" / name
        if args.check:
            if path.read_bytes() != content:
                raise SystemExit(f"{path} differs from generated data")
        else:
            path.write_bytes(content)
    print(f"{len(index['items'])} entries, {len(index['icons'])} picture/palette pairs, {len(blob)} bytes")


if __name__ == "__main__":
    main()
