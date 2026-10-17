# Native escape destination ownership

`firered-data/src/escape_warp.rs` stores all eight original SaveBlock1.escapeWarp
bytes (+0x24), including padding byte 3. SetEscapeWarp (BPRE 0x080555a0) accepts
signed8 map/warp/coordinate inputs; coordinates are sign-extended into signed16
storage. Its setter does not clear padding. SetWarpDestinationToEscapeWarp
(0x080555e0) copies all eight bytes, including padding.

`trace.csv`: 2112 original CPU samples (2048 setter+copy, 64 arbitrary copies).
SHA256: `85c09bd70e6299718cb37baa258ad69147c73665bd6abf7d0494ba9c35013981`.

`entry.csv`: 400 UpdateEscapeWarp (0x0805550c) calls, with actual source and
destination map headers, five representative source maps, outdoor/indoor
arrival, directions 0–4 and eight signed geometry pairs. Outdoor-to-interior
writes are skipped for Viridian Forest; otherwise non-south facing adds one
tile to y. Coordinates passed to the native function include MAP_OFFSET 7.
This function leaves the existing destination cache unchanged.
SHA256: `f9c44eecc38ff2c0e1acba03ccd814917447b656dbfc9063c6e0728f9094e3c9`.

Both fixtures were independently audited against original-source arithmetic,
then fixed and resampled using a private ROM copy. Rust compares all destination
bytes with the native records. This proves controlled functions, not natural
scheduler behavior.

Game Save/Continue persists `escape_warp_data`. Legacy tuples migrate only when
that field is absent, preserving observed signed16 coordinates with warp ID -1;
no missing warp ID/padding/setter history is invented. Missing legacy data uses
the cleared SaveBlock1 zero bytes. Present raw bytes remain authoritative even
when the legacy tuple conflicts. DIG/rope resolve valid warp ID before raw
coordinates, falling back to map midpoint for negative coordinates, and copy
the full native destination into the volatile warp cache.

`setescapewarp` supports all four formatwarp forms (map, map+id, map+coords,
map+id+coords), including WARP_ID_NONE. Normal event entry applies native map
type/facing/Forest gates. SetupWarp's MapPosition is the event tile, which differs
from the standing actor tile during front-door entry. The real Route4 entrance
now stores (19,6), rather than applying the delta to the pre-door actor tile.

Tests cover JSON exact-width/type rejection, conflicting tuple/raw data, warp
ID precedence, complete destination copy, Continue, once-only legacy migration,
script forms and actual door entry. Linux QA uses a private prepared checkpoint
with deliberately conflicting legacy destination, real START/BAG/rope USE,
consumption, raw destination, API save and Continue, plus captured screenshots.
It does not establish natural fresh-game story acceptance or original menu save.

DIG/rope now use the [shared runtime task](../regression-rope-task/README.md)
after ShowMon/use-item acknowledgement. That task connects held spin, vertical
motion, fade/music/weather/visibility and final unlock, plus the player item
message. Full native object/camera/scheduler ownership remains pending. Invalid
map IDs use the port's guarded lookup; original undefined out-of-bounds behavior
is outside this proof. Historical receipts retain their original scope.

```sh
python3 firered/tools/compare/verify_escape_warp_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-escape-warp/replay
```
