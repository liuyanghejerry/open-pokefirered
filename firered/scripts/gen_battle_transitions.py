#!/usr/bin/env python3
"""Regenerate firered/assets/battle_transitions/ from the pret/pokefirered
decomp.

`B_TRANSITION_POKEBALLS_TRAIL` (the trainer battle opening's first body,
src/battle_transition.c:1100-1200) sends five 32x32 Poké Balls across the
field; the art is `graphics/battle_transitions/sliding_pokeball.png` with its
own palette (`.pal`), drawn through `sSpriteTemplate_Pokeball`'s
`gObjectEventBaseOam_32x32` OAM, so index 0 is transparent like every OBJ.

Output:
  assets/battle_transitions/sliding_pokeball.bin  32x32 RGBA (4096 bytes)

Usage: python3 scripts/gen_battle_transitions.py [path/to/pokefirered]
"""
import sys
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parent.parent
DECOMP_DEFAULT = Path.home() / "develop" / "pokefirered"


def main() -> None:
    decomp = Path(sys.argv[1]) if len(sys.argv) > 1 else DECOMP_DEFAULT
    png = decomp / "graphics/battle_transitions/sliding_pokeball.png"
    img = Image.open(png)
    if img.mode != "P":
        raise SystemExit(f"{png}: expected an indexed PNG, got {img.mode}")
    if img.size != (32, 32):
        raise SystemExit(f"{png}: expected 32x32, got {img.size}")
    pal = img.getpalette() or []
    if len(pal) < 48:
        raise SystemExit(f"{png}: palette has only {len(pal) // 3} colours")
    px = img.load()
    out = bytearray()
    for y in range(32):
        for x in range(32):
            i = px[x, y] & 0xF
            if i == 0:
                out.extend((0, 0, 0, 0))
            else:
                out.extend((*pal[i * 3 : i * 3 + 3], 255))
    dest = REPO / "assets/battle_transitions/sliding_pokeball.bin"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(bytes(out))
    print(f"wrote {dest} ({len(out)} bytes)")


if __name__ == "__main__":
    main()
