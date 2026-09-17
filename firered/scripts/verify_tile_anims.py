#!/usr/bin/env python3
"""Verify the port's tileset animations against the decompilation's own art.

`assets/tileset_anims.json` + `.bin` are the port's copy of
`src/tileset_anims.c`'s tables: each animation names the VRAM tile offset it
writes to, how many 8x8 tiles a frame covers, its cadence against the tileset's
counter, and where its frames live in the blob. The frames themselves come from
`data/tilesets/{primary,secondary}/<tileset>/anim/<anim>/<n>.png`.

This walks every animation in the JSON, decodes each frame PNG into 8x8 tile
index bytes (the layout the port's blob uses) and reports any byte that differs.
Exit status is 1 when anything mismatches, so it can sit in a battery.

Usage:  python3 scripts/verify_tile_anims.py [decomp-root]
"""
import json
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_DECOMP = Path("/Users/liuyanghe02/develop/pokefirered")


def frame_bytes(path: Path, tiles: int) -> bytes:
    """The PNG's 8x8 tiles as one palette-index byte per pixel."""
    img = Image.open(path)
    if img.mode != "P":
        raise ValueError(f"{path}: expected indexed PNG")
    px = img.load()
    cols = img.width // 8
    out = bytearray()
    for t in range(tiles):
        bx, by = (t % cols) * 8, (t // cols) * 8
        for y in range(8):
            for x in range(8):
                out.append(px[bx + x, by + y] & 15)
    return bytes(out)


def tileset_dir(decomp: Path, name: str) -> Path | None:
    """The tileset's directory: the JSON's keys are the ROM symbols lowercased
    with the underscores dropped (`celadoncity`, `mtember`), the directories
    keep them (`celadon_city`, `mt_ember`)."""
    want = name.replace("_", "").lower()
    for kind in ("primary", "secondary"):
        base = decomp / "data" / "tilesets" / kind
        if not base.is_dir():
            continue
        for d in sorted(base.iterdir()):
            if d.is_dir() and d.name.replace("_", "").lower() == want:
                return d
    return None


def anim_dir(tileset: Path, name: str) -> Path | None:
    base = tileset / "anim"
    if not base.is_dir():
        return None
    want = name.replace("_", "").lower()
    for d in sorted(base.iterdir()):
        if d.is_dir() and d.name.replace("_", "").lower() == want:
            return d
    return None


def main() -> int:
    decomp = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_DECOMP
    anims = json.loads((ROOT / "assets" / "tileset_anims.json").read_text())
    blob = (ROOT / "assets" / "tileset_anims.bin").read_bytes()
    checked = mismatched = missing = 0
    for tileset, data in anims["tilesets"].items():
        ts_dir = tileset_dir(decomp, tileset)
        for anim in data["anims"]:
            folder = anim_dir(ts_dir, anim["name"]) if ts_dir else None
            if folder is None:
                print(f"  ? {tileset}/{anim['name']}: no source directory")
                missing += 1
                continue
            off, size, frames, tiles = (
                anim["blob_offset"],
                anim["frame_bytes"],
                anim["frames"],
                anim["tiles"],
            )
            bad = 0
            for i in range(frames):
                got = blob[off + i * size : off + (i + 1) * size]
                want = frame_bytes(folder / f"{i}.png", tiles)
                if got != want:
                    bad += 1
            checked += 1
            mismatched += bad
            state = "ok" if bad == 0 else f"{bad}/{frames} frames differ"
            print(
                f"  {'x' if bad else 'v'} {tileset}/{anim['name']}: "
                f"{frames} frames, offset {anim['tile_offset']}, {tiles} tiles, "
                f"period {anim['period']} phase {anim['phase']} -> {state}"
            )
    print(
        f"{checked} animations checked, {mismatched} mismatching frames, "
        f"{missing} without source art"
    )
    return 1 if mismatched or missing else 0


if __name__ == "__main__":
    sys.exit(main())
