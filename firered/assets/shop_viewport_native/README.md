# BuyMenuDrawMapView original-C oracle

Reference: pret/pokefirered@037335f4c725d7c9aecdac87066f2002b4bd7e14.
`original.c` preserves five shop.c functions plus the actual ObjectEvent lookup
and elevation-match functions from event_object_movement.c. `harness.c` supplies
synthetic metatiles, objects and host services; provenance.json lists inputs and
hashes. This checks original viewport projection/selection, not complete ROM
pixels, palette allocation or PPU/OAM scheduling.

For each of 32 cases n:

- front=(10+n%4,15+n/4), player elevation=n%3;
- metatile ID=(x+5*y)&1023, type=ID%3, entries=ID*8+q+1;
- 16 object slots, active=(slot+n)%5!=0, elevation=(slot+n)%3;
- positions range around front; slot15 overlaps slot0 to check first-slot wins;
- facing=(slot+n)%5, height=16+(graphicsID%3)*16.

maps.bin stores all 3x1024 u16 BG tilemaps per case, in BG1/BG2/BG3 order.
objects.bin stores a case byte, count byte and sixteen nine-byte records:
graphicsID,subpriority,animation,centerX(s16 LE),centerY(s16 LE),two unused bytes.
Unused records are all255.

Replay without writing to the fixture:

```
cc -O2 harness.c -o /tmp/shop-viewport-oracle
/tmp/shop-viewport-oracle /tmp/shop-viewport-maps.bin /tmp/shop-viewport-objects.bin
cmp maps.bin /tmp/shop-viewport-maps.bin
cmp objects.bin /tmp/shop-viewport-objects.bin
```

The runtime separately uses existing original map tiles/palettes, object pic
mapping, animation programs, primary OAM sizes and subsprite table0. ObjectEvent
sprite invisibility and elevation-derived field priorities are not transferred
to the newly created shop sprites. Actual screenshots/ordinary-save evidence
are kept outside the fixture and described in the shop audit document.
