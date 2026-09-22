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
import json
import re
import sys
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parent.parent
DECOMP_DEFAULT = Path.home() / "develop" / "pokefirered"

# Symbols whose snake_case is irregular (the acronym runs in the symbol).
OVERRIDES = {
    "gItemIcon_HPUp": "hp_up",
    "gItemIcon_PPUp": "pp_up",
    "gItemIcon_PPMax": "pp_max",
    "gItemIcon_SSTicket": "ss_ticket",
    "gItemIcon_VSSeeker": "vs_seeker",
    "gItemIcon_TMHM": "tm_hm",
    "gItemIcon_TMCase": "tm_case",
    "gItemIcon_TeachyTV": "teachy_tv",
    "gItemIcon_IDCard": "id_card",
    "gItemIcon_EonTicket": "eon_ticket",
    "gItemIcon_SSAnneTicket": "ss_ticket",
}


def snake(sym: str, prefix: str) -> str:
    if sym in OVERRIDES:
        return OVERRIDES[sym]
    s = sym[len(prefix):]
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    return s.lower()


def find_asset(root: Path, sym: str, prefix: str, suffix: str) -> Path | None:
    """The icon/palette file a symbol names, trying its own snake_case first
    and a few fallbacks (the decomp's names are hand-kept)."""
    name = snake(sym, prefix)
    cands = [name]
    if sym in OVERRIDES:
        cands.insert(0, OVERRIDES[sym])
    for cand in cands:
        p = root / f"{cand}{suffix}"
        if p.exists():
            return p
    return None


def main() -> None:
    decomp = Path(sys.argv[1]) if len(sys.argv) > 1 else DECOMP_DEFAULT
    table = (decomp / "src/data/item_icon_table.h").read_text()
    pairs = re.findall(
        r"\[(ITEM_\w+)\]\s*=\s*\{(gItemIcon_\w+),\s*(gItemIconPalette_\w+)\}", table
    )
    if len(pairs) < 375:
        raise SystemExit(f"only {len(pairs)} icon-table rows parsed")

    icons_dir = decomp / "graphics/items/icons"
    pals_dir = decomp / "graphics/items/icon_palettes"
    # The past-the-end row's icon (`sItemIconTable[ITEMS_COUNT]`, the "return
    # to field arrow" the bag prints on its CANCEL row).
    tail = re.search(
        r"\[(ITEMS_COUNT)\]\s*=\s*\{(gItemIcon_\w+),\s*(gItemIconPalette_\w+)\}",
        table,
    )

    bin_out = bytearray()
    index: dict[str, dict] = {}
    items: dict[str, str] = {}
    missing: list[str] = []

    def icon_entry(icon_sym: str) -> dict | None:
        png = find_asset(icons_dir, icon_sym, "gItemIcon_", ".png")
        if png is None:
            return None
        name = png.stem
        if name in index:
            return index[name]
        img = Image.open(png)
        if img.mode != "P":
            raise SystemExit(f"{png}: expected an indexed PNG, got {img.mode}")
        if img.size != (24, 24):
            raise SystemExit(f"{png}: expected 24x24, got {img.size}")
        pal = img.getpalette() or []
        # 3x3 8x8 tiles, row-major over the 24x24 picture.
        px = img.load()
        tiles = bytearray()
        for ty in range(3):
            for tx in range(3):
                for y in range(8):
                    for x in range(8):
                        tiles.append(px[tx * 8 + x, ty * 8 + y] & 0xF)
        # The picture is 4bpp: two pixels a byte, row-major per tile.
        packed = bytearray()
        for t in range(9):
            t8 = tiles[t * 64 : (t + 1) * 64]
            for i in range(0, 64, 2):
                packed.append((t8[i] << 4) | t8[i + 1])
        entry = {"tiles": len(bin_out)}
        bin_out.extend(packed)
        entry["pal"] = len(bin_out)
        # The GBA hands a palette back through its 5-bit channels, so the
        # 8-bit PNG values are re-expanded before they reach the OBJ palette
        # (M883: the item PC's own frame shows POTION's icon at (132, 99, 173)
        # where the raw PNG says (131, 98, 172) — every channel one short).
        bin_out.extend(
            bytes(
                (v >> 3) << 3 | (v >> 5)
                for i in range(16)
                for v in (*pal[i * 3 : i * 3 + 3], 255)
            )
        )
        index[name] = entry
        return entry

    for item_id, icon_sym, pal_sym in pairs:
        entry = icon_entry(icon_sym)
        if entry is None:
            missing.append(f"{item_id} -> {icon_sym}")
            continue
        # The palette comes from the icon's own PNG palette; the table's
        # palette symbol only matters where two items share one picture
        # (timer/repeat ball, premier/luxury ball) — those cases repeat the
        # same PNG, so the picture's palette is already right.
        name = item_id.removeprefix("ITEM_")
        items[name] = next(k for k, v in index.items() if v is entry)

    if tail is not None:
        entry = icon_entry(tail.group(2))
        if entry is not None:
            items["__RETURN__"] = next(k for k, v in index.items() if v is entry)

    out = REPO / "assets"
    (out / "item_icons.bin").write_bytes(bytes(bin_out))
    (out / "item_icons.json").write_text(
        json.dumps({"icons": index, "items": items}, indent=1) + "\n"
    )
    print(
        f"wrote {len(index)} icons ({len(bin_out)} bytes) for {len(items)} items"
    )
    if missing:
        print("missing:", "; ".join(missing[:10]))


if __name__ == "__main__":
    main()
