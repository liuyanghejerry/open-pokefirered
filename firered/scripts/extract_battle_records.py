#!/usr/bin/env python3
"""Extract ShowBattleRecords' uncompressed BG3 tiles, palette and screen map.

Optional retail verification checks the complete byte strings, without writing
to the ROM. The palette is compiled from PNG RGB888 to GBA RGB555, as gbagfx
does; the tiles use GBA's low nibble for the left pixel.
"""
import argparse
import hashlib
import struct
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/battle_records"
RETAIL_SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"


def extract(decomp):
    source = decomp / "graphics/battle_records"
    image = Image.open(source / "bg_tiles.png")
    assert image.mode == "P" and image.size == (48, 8)
    pixels = list(image.get_flattened_data())
    assert max(pixels) < 16
    tiles = bytearray()
    for tile in range(6):
        for y in range(8):
            for x in range(0, 8, 2):
                i = y * 48 + tile * 8 + x
                tiles.append(pixels[i] | pixels[i + 1] << 4)
    colors = image.getpalette()[:48]
    palette = b"".join(struct.pack("<H", (r >> 3) | (g >> 3) << 5 | (b >> 3) << 10)
                       for r, g, b in zip(colors[::3], colors[1::3], colors[2::3]))
    tilemap = (source / "bg_tiles.bin").read_bytes()
    assert len(tiles) == 0xC0 and len(palette) == 32 and len(tilemap) == 0x800
    assert all((v & 0x3FF) < 6 and v >> 12 == 0
               for (v,) in struct.iter_unpack("<H", tilemap))
    lines = (decomp / "graphics/text_window/stdpal_0.pal").read_text().splitlines()
    assert lines[:3] == ["JASC-PAL", "0100", "16"] and len(lines) == 19
    text_palette = bytearray()
    for line in lines[3:]:
        r, g, b = map(int, line.split())
        text_palette += struct.pack("<H", (r >> 3) | (g >> 3) << 5 | (b >> 3) << 10)
    return {"tiles.4bpp": bytes(tiles), "palette.gbapal": palette,
            "tilemap.bin": tilemap, "text_palette.gbapal": bytes(text_palette)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("decomp", type=Path)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--rom", type=Path)
    args = parser.parse_args()
    assets = extract(args.decomp)
    if args.rom:
        rom = args.rom.read_bytes()
        assert hashlib.sha1(rom).hexdigest() == RETAIL_SHA1, "not BPRE rev0"
        for name, data in assets.items():
            offsets = []
            offset = rom.find(data)
            while offset >= 0:
                offsets.append(f"0x{offset + 0x08000000:08X}")
                offset = rom.find(data, offset + 1)
            assert offsets, f"{name}: no complete match in retail ROM"
            print(f"retail exact {name}: {len(data)} bytes at {', '.join(offsets)}")
    if not args.check:
        OUT.mkdir(parents=True, exist_ok=True)
    for name, data in assets.items():
        target = OUT / name
        if args.check:
            assert target.read_bytes() == data, f"stale {target}"
        else:
            target.write_bytes(data)
    print("battle records: 6 tiles, 1024 screen entries, BG and text palettes verified")


if __name__ == "__main__":
    main()
