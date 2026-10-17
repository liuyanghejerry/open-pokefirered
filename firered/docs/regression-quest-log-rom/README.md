# Quest Log native scene fixture

`pallet_scene.bin` is the first 0x668-byte scene read from the supplied retail
BPRE rev0 ROM running the existing `pallet_outdoor.ss1` field state. It starts
with a warp into Pallet Town (map 3.0, x=6, y=7) and contains a departure from
home followed by native NPC actions. It is an in-progress recording, so the
remaining script contains zero Input records rather than an invented SceneEnd.

SHA256: `ffb8186dee15472d2369996545134f46148f5afeaf3af1b218b9273a0456d1c7`.

Reproduce without changing the fixture, original ROM or battery save:

```sh
python3 tools/compare/verify_quest_log_scene_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-quest-log-rom
cargo test -p firered-data quest_log::
```

The verifier requires the existing `/tmp/mgba-headless` Lua runner (or
`--mgba PATH`). It verifies the unique retail command-size table at 0x08456aa0,
all four scene slots, the first scene's byte identity and the source-derived
32-command scan. It does **not** prove native CPU playback, recap text,
transitions, input recording, save-ring rotation or restoration after playback.

The scene flags occupy `0x148..0x268` (288 bytes), and the 256 little-endian
variables occupy `0x268..0x468`. Some offset comments in the reference
`global.h` are stale: treating `0x2c8` as the variable boundary silently
misclassifies the first 48 variables as flags. The verifier also reads live
SaveBlock1 flags at `0xEE0` and vars at `0x1000`. In this fixed state, all 256
scene vars match the live array; the only flag difference is
`FLAG_SYS_QL_DEPARTED` (scene set, live clear). It checks explicit values for
`VAR_MASSAGE_COOLDOWN_STEP_COUNTER`, the player's upstairs map scene, and
`VAR_QLBAK_MAP_LAYOUT`. These are field-layout checks, not playback evidence.


The portable app `quest_log::ActionPlayer` follows `ResetActions` and
`QL_TryRunActions` in the reference `src/quest_log.c`. Its timing fixture is
**source-derived**, not a retail CPU playback trace: after the initial
zero-delay actions, local object 2 receives movements at frames
15, 143, 160, 192, 209, 337, 369, 386, 450, 482 and 546. The decoded stream
contains 31 actions and one narrative event; the native cleared 32-action
buffer contributes a final default Movement action before the runner stops.

```sh
cargo test -p firered-app quest_log::
cargo check -p firered-web --target wasm32-unknown-unknown
```

These checks cover delay decrement versus action execution, same-frame zero
and 0xffff chains, input persistence across locks, transitions, per-object
pending slots, and scene-end cursor semantics. The scene owner and field/UI
integration are still required; passing these tests does not show a working
Continue recap or prove its frame/pixel identity against retail playback.


`ActionRecorder` now reconstructs the entire 256-byte Pallet script from the
initial player-face/Input pair, the native departure event, and the captured
NPC movement/delay sequence. This verifies serialized output against the
retail RAM fixture, not timing of native CPU recording calls. Additional tests
cover the input mask `0x00ff00f3`, face-only deduplication, explicit-duration
lock bypasses, escalator no-delay state, CutRecording's Wait(1)/SceneEnd,
plain Finish's SceneEnd, and 32-action/256-byte overflow behavior.

`ScriptWriter` performs atomic bounded writes and preserves the failed/NULL
recording pointer state. It is the common action/event output buffer; event
repeat merging, scene snapshots/ring ownership and live field capture are not
yet connected to the game.

`VarStore::native_snapshot` and `restore_native_snapshot` bridge the script
store to all 256 save-block slots, including temp vars and the four rematch
backup slots. They preserve special EWRAM vars and exclude port-only symbolic
keys. Names and numeric spellings share one canonical value; named special
vars such as `VAR_RESULT` are not battery-save data. The native name table can
be regenerated or checked against the reference checkout:

```sh
python3 scripts/extract_vars.py /path/to/pokefirered --check
cargo test -p firered-data vars::
```

This bridge does not yet cause Game to capture scenes or replay Continue.

`FlagSet` now provides the same bridge for all 0x900 save-block bits, including
unnamed and temporary flags while preserving special EWRAM on restoration.
`prepare_scene_vars` writes party/PC counts, four 16-bit rematch words and the
map layout into the real variable store before capture. Counts refer to
occupied Pokémon slots, including eggs, rather than Pokédex entries. Native
rematch restoration writes 30 for each recorded ready bit, touches only the
first 64 of 100 bytes, and keeps the last 36 untouched. Layout restoration uses
the map header when the backup is zero.

The ROM probe additionally reads layout and the 100 rematch bytes from live
SaveBlock1 and checks their scene backups. This fixed Pallet state has layout
78 and four zero rematch words. Nonzero rematch restoration and Pokémon-count
packing are covered by source-derived port tests, not a retail CPU trace.

`quest_log_objects` encodes the 20-byte `QuestLogObjectEvent` records and
restores the compressed state with map-template identity/ranges and a grid
behavior reader. Live object coordinates include `MAP_OFFSET=7`; template
coordinates do not. The fixture player is local ID 255 at (13,14), the first
NPC is local ID 1 at (12,22), and the other slots keep inactive sentinel IDs.
Fresh capture clears unused bits/alignment bytes; raw import retains them.

Restoration follows native template search (last matching ID wins) and
previous-tile search priority: current, left, right, up, down. If no behavior
matches, the cleared previous coordinate stays (0,0). These restoration rules
are source-derived tests, not a direct CPU replay. Game must still supply
live native object flags and coordinates, restore templates, create sprites,
and copy the restored object array into its saved field state.

The field spawn path now resolves variable object graphics from native
`VAR_OBJ_GFX_ID_0..F` slots rather than a universal youngster placeholder.
`object_graphics` supplies all 152 graphics IDs and 16 variable IDs, mirrors
the native u16-to-u8 truncation, and uses little boy (ID16) for an invalid
graphics-info lookup. Resolution is one pass, not recursive. Script numeric
evaluation also recognizes `OBJ_EVENT_GFX_*`, so map-script variable writes
can select the real graphic. This fixes field spawn behavior; it does not
yet record that graphic in a Game Quest Log scene.

```sh
python3 scripts/extract_object_graphics.py /path/to/pokefirered --check
cargo test -p firered-data object_graphics::
```

Trainer Tower floor initialization now writes native facility-class graphics
slots from the 83 single and 10 double class tables. Single floors use slot1,
double floors use slots0/3 from the first trainer's paired class, and knockout
floors use slots2/0/1. Game updates floor NPC sheets without resetting their
movement and exposes both doubles trainers' interaction entries. Map-entry
tests cover all four challenge modes and a joint battle from the second NPC.

The sprite converter includes these variable-selected classes even when no
map has a static graphics reference. All 34 distinct class sheets must exist
and contain visible pixels; the newly imported `tuber_m_land` sheet follows
the existing indexed-PNG conversion. These are source-derived asset and Game
tests; native floor-script frame/pixel identity remains unverified.
