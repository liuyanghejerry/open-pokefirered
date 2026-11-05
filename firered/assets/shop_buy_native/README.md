# Buy-menu native resources and scroll oracle

Reference: `pret/pokefirered@037335f4c725d7c9aecdac87066f2002b4bd7e14`.

`frame.4bpp` and `frame.gbapal` are gbagfx conversions of
`graphics/shop_menu/shop_menu.png`; normal.bin and tm.bin are the two original
shop tilemaps. `provenance.json` records exact SHA256s and matching compressed
ROM offsets. Every asset was checked against the entire decompressed payload
in FireRed U BPRE rev0, SHA256 3d0c79f1627022e18765766f6cb5ea067f6b5bf7dca115552189ad65a5c3a8ac.
The original loader adds 0xb3dc to nonzero tilemap entries; rendering here uses
relative tile indices and the original palette. Selecting an item recolors the
description region using palette6; the normal state uses palette11.

To regenerate graphics with the reference gbagfx tool:

```
gbagfx REFERENCE/graphics/shop_menu/shop_menu.png OUTPUT/frame.4bpp
gbagfx REFERENCE/graphics/shop_menu/shop_menu.png OUTPUT/frame.gbapal
```

`original-scroll.c` is the verbatim
ListMenuUpdateSelectedRowIndexAndScrollOffset function from src/list_menu.c.
The harness supplies header-free item tables, matching shop lists, and runs
all valid positions for 1..32 total rows (including CANCEL), normal/TM capacities
6/5, in both directions. Each eight-byte record is mode,total,top,row,down,
expected_top,expected_row,return_code. There are 8646 cases. Regenerate outside
this directory:

```
cc -O2 harness.c -o /tmp/shop-scroll-oracle
/tmp/shop-scroll-oracle > /tmp/shop-scroll-cases.bin
cmp scroll-cases.bin /tmp/shop-scroll-cases.bin
```

These resources and the oracle do not prove complete shop reproduction.
The external map/object viewport, transition tasks, OAM ordering and complete
ROM frame comparisons still require separate implementation and verification.
