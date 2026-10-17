# DIG / Escape Rope vertical motion

The shared original `WarpOutObjectEventUpwards` (BPRE 0x080857f0) and
`WarpInObjectEventDownwards` (0x080858a4) are implemented in
`firered-data/src/rope_motion.rs`. The helper is now connected to the Game
[DIG / Escape Rope task](../regression-rope-task/README.md). The fixture below
retains its narrower controlled-helper scope.

`trace.csv` contains 7680 controlled original CPU calls: both helpers, starting
states 0–4, all four OAM priorities and subsprite modes, both fixedPriority
values, eight signed geometry pairs and three consecutive calls per case.
Subpriority inputs include 0, 127 and 255; saved signed halfwords test restore
truncation. Each row captures all 32 helper-storage bytes, y2, priority,
subpriority, subspriteMode, fixedPriority and the original return value before
and after the call. Independent Python arithmetic audits the original-source
branches before the immutable fixture is accepted. Rust compares every row.

SHA256: `beef6b4a5469957901688482b5672cd3dbfd0e0b92733a1d05545245dffc4563`.

Normal departure is 11 callbacks at -8 pixels. Normal arrival is 22 callbacks
at +4 pixels; initialization falls through into its first movement callback.
Arrival adds its -88 offset to existing y2 and returns to that original y2.
Priority restores at offset -16 without clearing fixedPriority; the outer task
must clear it on completion. Arithmetic wraps as signed 16-bit; unknown helper
states retain storage and return TRUE. The Rust normal-path test also checks
camera-reset and landing-sound branch signals; those signals are source-based,
not independently captured hardware audio/camera outputs.

Reproduce with a private ROM copy:

```sh
python3 firered/tools/compare/verify_rope_motion_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-rope-motion-rom/replay
cargo test --manifest-path firered/Cargo.toml -p firered-data --lib
```

ROM and state identities are checked before/after sampling. These controlled
helper calls do not establish natural scheduler timing, held face movements,
object/grid/camera preservation, rendering, item messages, escaping admission,
raw escape WarpData ownership or full DIG / Rope gameplay acceptance.
