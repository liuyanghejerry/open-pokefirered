# Sprite-owned subsprite table state

Ordinary NPC rendering previously recalculated the subsprite table from
ObjectEvent.previousElevation each draw. The original keeps an independent
Sprite.subspriteTableNum: SetSubspriteTables initializes it to 0, and a requested
ground pass writes the elevation-derived table unless FixedPriority is set.
Clearing FixedPriority does not immediately rewrite this Sprite field. Sprite
recreation resets it even when the saved ObjectEvent remains fixed.

The runtime now keeps a transient table bank for physical object slots. Real
Spawn/Begin/Finish ground callbacks update the bank after elevation refresh;
untriggered passes leave it unchanged. NPC drawing reads this cache. Releasing
or rebuilding sprites clears it; logical saves do not serialize it. The
read-only get_object_ground response exposes subsprite_table for validation.
Player and camera slots keep the same ground-cache lifecycle, but this batch
does not replace their complete rendering or special effect sprite ownership.
The debug field is the ground-owned cache: existing Rope/Teleport task phase
fields remain separate and are not projected into it. Full shared Sprite
ownership for those producers remains required.

## Original ROM evidence

```sh
python3 firered/tools/compare/verify_subsprite_state_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-subsprite-state/replay
```

The controlled CPU calls original UpdateObjectEventElevationAndPriority at
0x080681ec. 65536 rows cover four native coordinate pairs, fixed/unfixed flags,
16 previous-elevation values, all 256 packed table/mode bytes and two OAM bytes.
The chosen native coordinate pairs supply elevations 0 and 3; this probe does
not independently exercise grid elevation 15. Grid 0 preserves the cached
previous elevation, allowing all 16 lookup entries to be checked. Mode bits
and unrelated OAM bits remain unchanged. FixedPriority preserves both Sprite
fields and the cached elevation byte.

An additional 512 rows call MetatileBehavior_IsLongGrass at 0x08059f4c and
SetObjectEventSpriteOamTableForLongGrass at 0x08068154 for all 256 current
behaviors, with and without DisableCoveringGroundEffects. FireRed's predicate
always returns FALSE and the helper leaves the table and OAM bytes unchanged.
The long-grass cases retained in the original assets are therefore dormant in
ordinary FireRed ground callbacks. Earlier notes describing their runtime
selection as missing work were too broad; adding an Emerald-style predicate
would change the requested FireRed behavior.

The 66048-row trace SHA256 is
2fbb9f9878f8c4529527a586b5220ecc22b98d556367eaf78ebe05dac771acb2.
The verifier resamples a private ROM, compares the fixed fixture and audits
all rows against source-derived rules. Rust checks the original outputs with
ObjectEvent elevation updates and the exported subsprite lookup. These are
controlled function calls, not natural task/sprite scheduler equivalence.

## Primary OAM fallback

When the selected table is empty, the GBA draws the parent OAM entry. Its
shape/size is independent of the SpriteFrameImage storage rectangle. Original
ROM lookups verify all 152 primary dimensions in `primary.csv` (SHA256
fcae64bb7d672212da60a9e601e6715413603b184f9650448da916c34cf67f99).
A separate native read obtains the first TownMap and Seagallop picture tile
streams, 256+2048 bytes, from the original graphics-info pic tables. The fixed
`primary-tiles.bin` SHA256 is
760663c17be1551efedde9f8e62c2dcdff65878c345464bc8c281c7a1b49c349.

TownMap stores a16x32 tile-stream rectangle but has32x16 primary OAM; Seagallop
stores32x128 but has64x64 primary OAM. NPC fallback now samples the original tile
stream using the primary OAM width and uses the graphics-info corner vector
for both drawing and clipping. Primary flips mirror pixels inside this fixed
rectangle; subsprite flips also move their child rectangle around the parent.

`town_map.rgba` and `seagallop.rgba` reconstruct hardware-primary tile layout
from the original ROM streams, with the selected NPC_BLUE/SEAGALLOP source
palettes. They are not snapshots of the hardware palette buffer. Independent
source PNG/gbagfx packing rules match both original streams. TownMap's16x16
metatile packing means its32x16 primary hardware layout differs from the
unpacked source PNG: comparing the PNG rectangle directly was an incorrect
reference, exposed by the first test. Transparent texels are canonical black
with alpha0. Rust data and app rendering check every pixel and all four flips;
app bounds use the original parent anchor and OAM dimensions. This also closes
the malformed fallback exposed by the new table0 lifecycle.

## Runtime validation and remaining scope

App tests exercise callback gates, fixed/clear transitions and Sprite rebuilds
for player/NPC/camera slots, actual Save/Continue reconstruction for an NPC,
and rendered child priorities when a fixed parent's priority differs. Native
SUBSPRITES_ON uses the child priority. OFF/IGNORE_PRIORITY producers, affine
behavior, virtual objects, full player/surf rendering, global OAM history and
capacity still need further implementation or verification.

Linux repeats the complete private-checkpoint SS Anne departure excerpt and
checks its cached table remains 1 during the scene. It also checks fixed boat
coordinates, two horns, map return, API save, settled destination picture and
START/B input recovery. It is not fresh-game ship-story or in-game save-menu
acceptance. Final logs, hashes and screenshots are recorded in
`assets/recreation-subsprite-state/acceptance.json`.

Full new-game main/side/event stories and all dotzuki platforms remain open.

Final current-source validation: app2413 passed / 0 failed / 11 ignored (257.51s),
data493 passed / 0 failed (5.00s), Web wasm32 check passed (6.78s),
and the final Linux scene passed with8 screenshots reviewed. No complete-game
or all-platform acceptance is claimed.

The subsequent [subsprite mode batch](../regression-subsprite-mode/README.md)
clarifies Rope/Teleport control the separate mode field, not the ground-owned
table number. Those tasks now read/write a shared mode bank and ordinary NPC
and non-riding player priority rendering honors OFF/ON/IGNORE_PRIORITY. Full
special-producer and component ownership remains open.
