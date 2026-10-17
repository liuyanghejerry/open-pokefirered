#!/usr/bin/env python3
"""Import gMapLayouts IDs (including holes) and complete native grids/borders.

Does not regenerate map graphics or events. Optional ROM verification checks
every layout through the retail pointer table, before writing any artifacts.
"""
import argparse
import hashlib
import json
import struct
from pathlib import Path

BASE = 0x08000000
TABLE = 0x0834EB8C
SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"


def build(ref, assets, rom):
    native = json.loads((ref / "data/layouts/layouts.json").read_text())["layouts"]
    pairs, maps = {}, {}
    for path in sorted((assets / "maps").glob("*/meta.json")):
        meta = json.loads(path.read_text())
        pairs.setdefault((meta["primary_tileset"], meta["secondary_tileset"]), meta["map_name"])
        header = json.loads((ref / "data/maps" / meta["map_name"] / "map.json").read_text())
        native_layout = header["layout"]
        native_layout = native_layout[0] if isinstance(native_layout, list) else native_layout
        assert meta["layout_id"] == native_layout, meta["map_name"] + " header layout differs"
        maps[meta["map_name"]] = native_layout
    rows, data = [], bytearray()
    if rom is not None:
        assert hashlib.sha1(rom).hexdigest() == SHA1, "expected retail BPRE rev0"
    ids = {layout["id"]: i + 1 for i, layout in enumerate(native) if layout}
    for index, layout in enumerate(native):
        pointer = struct.unpack_from("<I", rom, TABLE - BASE + index * 4)[0] if rom else None
        if not layout:
            if rom: assert pointer == 0, f"slot {index + 1}: native hole differs"
            rows.append(None)
            continue
        border = (ref / layout["border_filepath"]).read_bytes()
        grid = (ref / layout["blockdata_filepath"]).read_bytes()
        expected_border = 2 * layout["border_width"] * layout["border_height"]
        assert len(border) == expected_border or (expected_border == 0 and len(border) == 8), layout["id"]
        assert len(grid) == 2 * layout["width"] * layout["height"]
        if rom:
            header = pointer - BASE
            w, h, bp, gp = struct.unpack_from("<4I", rom, header)
            assert (w, h) == (layout["width"], layout["height"]), layout["id"]
            assert tuple(rom[header + 24:header + 26]) == (layout["border_width"], layout["border_height"])
            assert rom[bp - BASE:bp - BASE + len(border)] == border, layout["id"] + " border"
            assert rom[gp - BASE:gp - BASE + len(grid)] == grid, layout["id"] + " grid"
        row = dict(symbol=layout["id"], width=layout["width"], height=layout["height"],
                   border_width=layout["border_width"], border_height=layout["border_height"],
                   primary_tileset=layout["primary_tileset"], secondary_tileset=layout["secondary_tileset"],
                   graphics_map=pairs.get((layout["primary_tileset"], layout["secondary_tileset"])),
                   border_words=len(border) // 2, offset=len(data))
        data += border + grid
        rows.append(row)
    output = {"layouts": rows, "maps": {name: ids[symbol] for name, symbol in maps.items()}}
    return {"table.json": (json.dumps(output, indent=2) + "\n").encode(), "blocks.bin": bytes(data)}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--ref", required=True, type=Path)
    p.add_argument("--assets", type=Path, default=Path(__file__).resolve().parents[2] / "assets")
    p.add_argument("--rom", type=Path)
    p.add_argument("--check", action="store_true")
    args = p.parse_args()
    outputs = build(args.ref, args.assets, args.rom.read_bytes() if args.rom else None)
    dest = args.assets / "map_layouts"
    for name, content in outputs.items():
        path = dest / name
        if args.check:
            assert path.read_bytes() == content, f"stale: {path}"
        else:
            dest.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
    table = json.loads(outputs["table.json"])
    print(json.dumps(dict(slots=len(table["layouts"]), layouts=sum(x is not None for x in table["layouts"]),
        mapped_maps=len(table["maps"]), block_bytes=len(outputs["blocks.bin"]), rom_verified=bool(args.rom)), indent=2))


if __name__ == "__main__":
    main()
