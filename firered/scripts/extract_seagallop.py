#!/usr/bin/env python3
"""Compile the Seagallop crossing's art (M576) into `assets/seagallop/`.

`DoSeagallopFerryScene` (`src/seagallop.c:174-247`) paints BG3 with
`graphics/seagallop/water.png` under `wb_tilemap.bin` / `eb_tilemap.bin` (the
32x32-tile map, scrolled by `ChangeBgX(3, 0x600, …)`), and rides a 64x64
ferry sprite (`ferry_sprite.png`, OAM size 3) with a 32x32 wake sprite
(`wake.png`, two frames, OAM size 2) — both through the shared
`ferry_and_wake.pal`.

Output:
  water.bin          48 8x8 tiles, one palette index per pixel (4bpp)
  water_pal.bin      16 RGBA colours from water.png's own palette
  wb_tilemap.bin     32x32 BG entries, verbatim (2 bytes each)
  eb_tilemap.bin     the same, eastbound
  ferry.bin          40 8x8 tiles (64x40), one index per pixel
  wake.bin           64 8x8 tiles (two 32x32 frames)
  ferry_pal.bin      16 RGBA colours from ferry_and_wake.pal

Usage:  python3 scripts/extract_seagallop.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "seagallop"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

TILE = 8


def png_tiles(path: Path) -> bytes:
    """An indexed PNG as row-major 8x8 tiles, one palette index per pixel."""
    img = Image.open(path)
    if img.mode != "P":
        raise ValueError(f"{path}: expected indexed PNG, got {img.mode}")
    raw = img.tobytes()
    w, h = img.width, img.height
    if w % TILE or h % TILE:
        raise ValueError(f"{path}: dimensions not tile-aligned ({w}x{h})")
    out = bytearray()
    for ty in range(h // TILE):
        for tx in range(w // TILE):
            for row in range(TILE):
                o = (ty * TILE + row) * w + tx * TILE
                out += raw[o : o + TILE]
    return bytes(out)


def png_palette(path: Path) -> bytes:
    img = Image.open(path)
    pal = img.getpalette() or []
    out = bytearray()
    for i in range(16):
        r, g, b = pal[i * 3 : i * 3 + 3]
        out += bytes((r, g, b, 255))
    return bytes(out)


def jasc_palette(path: Path) -> bytes:
    lines = path.read_text().splitlines()
    if lines[0] != "JASC-PAL":
        raise ValueError(f"unexpected palette header in {path}")
    count = int(lines[2])
    out = bytearray()
    for i in range(16):
        r, g, b = (int(v) for v in lines[3 + i].split()) if i < count else (0, 0, 0)
        out += bytes((r, g, b, 255))
    return bytes(out)


def build(decomp: Path) -> dict[str, bytes]:
    src = decomp / "graphics" / "seagallop"
    return {
        "water.bin": png_tiles(src / "water.png"),
        "water_pal.bin": png_palette(src / "water.png"),
        "wb_tilemap.bin": (src / "wb_tilemap.bin").read_bytes(),
        "eb_tilemap.bin": (src / "eb_tilemap.bin").read_bytes(),
        "ferry.bin": png_tiles(src / "ferry_sprite.png"),
        "wake.bin": png_tiles(src / "wake.png"),
        "ferry_pal.bin": jasc_palette(src / "ferry_and_wake.pal"),
    }


# `sSeagallopDestStrings` (src/script_menu.c:664-673) prints these, plus
# `gText_Other` / `gOtherText_Exit` (src/strings.c:513, :129) as the list's
# last two rows.
DESTINATION_LABELS = [
    "gText_Vermilion",
    "gText_OneIsland",
    "gText_TwoIsland",
    "gText_ThreeIsland",
    "gText_FourIsland",
    "gText_FiveIsland",
    "gText_SixIsland",
    "gText_SevenIsland",
]
OTHER_LABEL = "gText_Other"
EXIT_LABEL = "gOtherText_Exit"


def destination_text(decomp: Path) -> bytes:
    """The destination list's ten labels, resolved out of `src/strings.c`."""
    src = (decomp / "src" / "strings.c").read_text()
    texts = {}
    for name in DESTINATION_LABELS + [OTHER_LABEL, EXIT_LABEL]:
        m = re.search(re.escape(name) + r'\[\]\s*=\s*_\("((?:[^"\\]|\\.)*)"\)', src)
        if not m:
            raise ValueError(f"{name} is not a literal in src/strings.c")
        texts[name] = m.group(1)
    data = {
        "source": "pret/pokefirered src/script_menu.c:664-673 + src/strings.c",
        "destinations": [texts[n] for n in DESTINATION_LABELS],
        "other": texts[OTHER_LABEL],
        "exit": texts[EXIT_LABEL],
    }
    return (json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True) + "\n").encode()


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)
    files = build(decomp)
    files["destinations.json"] = destination_text(decomp)
    if "--check" in sys.argv:
        stale = [
            name
            for name, blob in files.items()
            if not (OUT / name).exists() or (OUT / name).read_bytes() != blob
        ]
        if stale:
            print("seagallop art is stale (%s) — re-run without --check" % ", ".join(stale))
            return 1
        print("seagallop art is up to date")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    for name, blob in files.items():
        (OUT / name).write_bytes(blob)
    print("wrote %d files into %s/" % (len(files), OUT.name))
    return 0


if __name__ == "__main__":
    sys.exit(main())
