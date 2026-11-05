#!/usr/bin/env python3
"""Extract the four original Castform sheets/palettes; no rendered test archive."""
import argparse
from pathlib import Path
from PIL import Image


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    out = Path(__file__).resolve().parents[2] / "assets/castform"
    out.mkdir(exist_ok=True)
    graphics, palettes = bytearray(), bytearray()
    for form in ("normal", "sunny", "rainy", "snowy"):
        root = args.source / "graphics/pokemon/castform" / form
        for face in ("front", "back"):
            im = Image.open(root / f"{face}.png")
            assert im.mode == "P" and im.size == (64, 64)
            for ty in range(8):
                for tx in range(8):
                    for y in range(8):
                        for x in range(0, 8, 2):
                            a = im.getpixel((tx * 8 + x, ty * 8 + y))
                            b = im.getpixel((tx * 8 + x + 1, ty * 8 + y))
                            assert a < 16 and b < 16
                            graphics.append(a | b << 4)
        for color in ("normal", "shiny"):
            rows = (root / f"{color}.pal").read_text().splitlines()
            assert rows[:3] == ["JASC-PAL", "0100", "16"]
            for row in rows[3:19]:
                r, g, b = map(int, row.split())
                palettes.extend(((r >> 3) | (g >> 3) << 5 | (b >> 3) << 10).to_bytes(2, "little"))
    (out / "pictures.4bpp").write_bytes(graphics)
    (out / "palettes.u16le").write_bytes(palettes)
    print(f"Castform: {len(graphics)} picture bytes, {len(palettes)} palette bytes")


if __name__ == "__main__":
    main()
