#!/usr/bin/env python3
"""Bake the evolution cutscene's own art (M864) from pret/pokefirered.

Reads (read-only) from the decomp checkout:

  graphics/evolution_scene/bg.png|.bin|bg2.bin   moving background: tiles, maps
  graphics/evolution_scene/transition.pal        `sBgAnim_Pal`'s 32 colours
  graphics/evolution_scene/gray_transition_intro.pal  the scene's opening black
  graphics/evolution_scene/sparkle.png           the sparkle sprite (8x8) + its
                                                 own palette in the PNG's PLTE

and writes `assets/evolution/`:

  bg_tiles.bin     224 4bpp tiles (32 B each) of bg.png, low nibble first
  bg_map1.bin      BG1's 32x32 tilemap, verbatim (bg.bin)
  bg_map2.bin      BG2's 32x32 tilemap, verbatim (bg2.bin)
  bg_pal.bin       `sBgAnimPal`: 50 palettes x 16 colours (u16 LE) — the
                   indirection through `sBgAnim_PalIndexes` is applied here, so
                   the port's palette walk reads one flat table
  black_pal.bin    the opening 16-colour black palette (u16 LE)
  sparkle_tile.bin the 8x8 4bpp sparkle tile
  sparkle_pal.bin  its 16 colours (u16 LE), from the PNG's PLTE
  index.json       sizes + the frame counts the port's own tables carry

The moving background's *control* tables stay in Rust (they are four and four
bytes, and the decomp's comments explain them): `sBgAnim_PaletteControl` in
`crates/firered-app/src/evolution.rs`.

Usage:
  gen_evolution_assets.py [--ref /path/to/pokefirered] [--out firered/assets] [--check]
"""

import argparse
import json
import os
import pathlib
from pathlib import Path
import struct
import sys

from PIL import Image

DEFAULT_REF = (
    os.environ.get("POKEFIRERED_DIR")
    or os.environ.get("POKEFIRERED_DECOMP")
    or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")
)

# src/evolution_scene.c:107-157 `sBgAnim_PalIndexes[][16]`: each row is one of
# `sBgAnimPal`'s 50 palettes, spelling out which of `sBgAnim_Pal`'s colours it
# is built from (0 is the black the scene opens on, 13 the brightest light
# blue).
BG_ANIM_PAL_INDEXES = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 0, 0],
    [0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 0, 0],
    [0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 0],
    [0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0, 0],
    [0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 11, 0, 0],
    [0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0, 0],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 0, 0],
    [0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 12, 0, 0],
    [0, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 12, 11, 0, 0],
    [0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 12, 11, 10, 0, 0],
    [0, 5, 6, 7, 8, 9, 10, 11, 12, 13, 12, 11, 10, 9, 0, 0],
    [0, 6, 7, 8, 9, 10, 11, 12, 13, 12, 11, 10, 9, 8, 0, 0],
    [0, 7, 8, 9, 10, 11, 12, 13, 12, 11, 10, 9, 8, 7, 0, 0],
    [0, 8, 9, 10, 11, 12, 13, 12, 11, 10, 9, 8, 7, 6, 0, 0],
    [0, 9, 10, 11, 12, 13, 12, 11, 10, 9, 8, 7, 6, 5, 0, 0],
    [0, 10, 11, 12, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 0, 0],
    [0, 11, 12, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 0, 0],
    [0, 12, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 0, 0],
    [0, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0],
    [0, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 0, 0],
    [0, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 3, 0, 0],
    [0, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 3, 4, 0, 0],
    [0, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 3, 4, 5, 0, 0],
    [0, 8, 7, 6, 5, 4, 3, 2, 1, 2, 3, 4, 5, 6, 0, 0],
    [0, 7, 6, 5, 4, 3, 2, 1, 2, 3, 4, 5, 6, 7, 0, 0],
    [0, 6, 5, 4, 3, 2, 1, 2, 3, 4, 5, 6, 7, 8, 0, 0],
    [0, 5, 4, 3, 2, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 0],
    [0, 4, 3, 2, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0, 0],
    [0, 3, 2, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 0],
    [0, 2, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0, 0],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 0, 0],
    [0, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0],
    [0, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0],
    [0, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0],
    [0, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0],
    [0, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0],
    [0, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
]


def jasc(path):
    lines = pathlib.Path(path).read_text().splitlines()
    if lines[0] != "JASC-PAL":
        raise ValueError(f"not a JASC-PAL file: {path}")
    count = int(lines[2])
    return [tuple(int(v) for v in lines[3 + i].split()) for i in range(count)]


def rgb15(c):
    """One JASC colour as a GBA 15-bit value (5 bits a channel, truncating)."""
    return (c[0] >> 3) | ((c[1] >> 3) << 5) | ((c[2] >> 3) << 10)


def pack15(colours):
    return b"".join(struct.pack("<H", rgb15(c)) for c in colours)


def tiles_4bpp(img):
    """8x8 tiles, left to right then top to bottom, low nibble first."""
    idx = img.tobytes()
    w = img.width
    out = bytearray()
    for ty in range(img.height // 8):
        for tx in range(w // 8):
            for y in range(8):
                row = idx[(ty * 8 + y) * w + tx * 8 : (ty * 8 + y) * w + tx * 8 + 8]
                for x in range(0, 8, 2):
                    out.append((row[x] & 0xF) | ((row[x + 1] & 0xF) << 4))
    return bytes(out)


def build(ref):
    evo = ref / "graphics" / "evolution_scene"
    bg = Image.open(evo / "bg.png")
    sparkle = Image.open(evo / "sparkle.png")
    src = jasc(evo / "transition.pal")
    pal = bytearray()
    for row in BG_ANIM_PAL_INDEXES:
        for i in row:
            pal += struct.pack("<H", rgb15(src[i]))
    # The sparkle sprite's own 16 colours: its PNG carries them (`sparkle.png`
    # is what the decomp's build turns into `sparkle.4bpp` + `sparkle.gbapal`).
    sp = sparkle.getpalette()
    sparkle_pal = [tuple(sp[i * 3 : i * 3 + 3]) for i in range(16)]
    return {
        "bg_tiles.bin": tiles_4bpp(bg),
        "bg_map1.bin": (evo / "bg.bin").read_bytes(),
        "bg_map2.bin": (evo / "bg2.bin").read_bytes(),
        "bg_pal.bin": bytes(pal),
        "black_pal.bin": pack15(jasc(evo / "gray_transition_intro.pal")),
        "sparkle_tile.bin": tiles_4bpp(sparkle),
        "sparkle_pal.bin": pack15(sparkle_pal),
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--ref", default=DEFAULT_REF)
    ap.add_argument("--out", default="assets")
    ap.add_argument("--check", action="store_true",
                    help="diff against the baked assets instead of writing them")
    args = ap.parse_args()
    files = build(pathlib.Path(args.ref))
    out = pathlib.Path(args.out) / "evolution"
    out.mkdir(parents=True, exist_ok=True)
    bad = 0
    for name, data in files.items():
        p = out / name
        if args.check:
            if not p.exists():
                print(f"MISSING {p}")
                bad += 1
            elif p.read_bytes() != data:
                print(f"DIFF {p}: {len(data)} bytes expected")
                bad += 1
        else:
            p.write_bytes(data)
    print(f"{'checked' if args.check else 'wrote'} {len(files)} files in {out}"
          + (f" ({bad} bad)" if args.check else ""))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
