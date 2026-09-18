#!/usr/bin/env python3
"""Regenerate firered/assets/battle_transitions/ from the pret/pokefirered
decomp.

`B_TRANSITION_POKEBALLS_TRAIL` (the trainer battle opening's first body,
src/battle_transition.c:1100-1200) sends five 32x32 Poké Balls across the
field; the art is `graphics/battle_transitions/sliding_pokeball.png` with its
own palette (`.pal`), drawn through `sSpriteTemplate_Pokeball`'s
`gObjectEventBaseOam_32x32` OAM, so index 0 is transparent like every OBJ.

`B_TRANSITION_GRID_SQUARES` (`GridSquares_Init/Main`, `src/battle_transition.c:
2590-2630`) keeps one 8x8 tile on BG0 and *swaps its art* every three frames:
`grid_square.png` is a vertical strip of the square shrinking away, fifteen
stages, drawn in the Poké Ball palette's black (index 15) over the transparent
backdrop.

Output:
  assets/battle_transitions/sliding_pokeball.bin  32x32 RGBA (4096 bytes)
  assets/battle_transitions/grid_square.bin       8x120 RGBA (3840 bytes)

Usage: python3 scripts/gen_battle_transitions.py [path/to/pokefirered]
"""
import sys
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parent.parent
DECOMP_DEFAULT = Path.home() / "develop" / "pokefirered"


def jasc_pal(path: Path) -> list[tuple[int, int, int]]:
    lines = path.read_text().splitlines()
    if lines[0].strip().upper() != "JASC-PAL":
        raise SystemExit(f"{path}: not a JASC-PAL file")
    count = int(lines[2])
    out = []
    for line in lines[3 : 3 + count]:
        r, g, b = (int(v) for v in line.split())
        out.append((r, g, b))
    return out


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

    # The grid square's own strip: an 8-bit picture whose two values are the
    # palette index in the high nibble (0 = transparent, 255 = index 15), run
    # through the same Poké Ball palette the ROM loads for it
    # (`GridSquares_Init`'s `LoadPalette(sFieldEffectPal_Pokeball, …)`).
    grid = Image.open(decomp / "graphics/battle_transitions/grid_square.png")
    if grid.size != (8, 120):
        raise SystemExit(f"grid_square.png: expected 8x120, got {grid.size}")
    pal = jasc_pal(decomp / "graphics/battle_transitions/sliding_pokeball.pal")
    gpx = grid.load()
    gout = bytearray()
    for y in range(grid.size[1]):
        for x in range(grid.size[0]):
            i = (gpx[x, y] >> 4) & 0xF
            if i == 0:
                gout.extend((0, 0, 0, 0))
            else:
                r, g, b = pal[i]
                gout.extend((r, g, b, 255))
    dest = REPO / "assets/battle_transitions/grid_square.bin"
    dest.write_bytes(bytes(gout))
    print(f"wrote {dest} ({len(gout)} bytes)")


if __name__ == "__main__":
    main()
