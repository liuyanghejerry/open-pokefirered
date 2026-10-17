# Native lastHealLocation storage

`LastHealWarp` stores all eight bytes of SaveBlock1.lastHealLocation, including byte 3 padding and signed16 x/y. `setrespawn` writes the outdoor heal row and leaves padding untouched; party healing does not change this owner. New games initialize Pallet Town (6,8). Continue loads the native bytes without projecting coordinates from the legacy centre; only saves lacking this field are migrated once from a known centre/outdoor identity.

TELEPORT reads this owner. Final landing coordinates follow original `SetPlayerCoordsFromWarp`: a valid warp event first, then nonnegative raw coordinates, otherwise the map midpoint. The native raw bytes survive this resolution. Whiteout chooses the interior by raw map identity, then its OnTransition may set the canonical last-heal row. Invalid raw map whiteout still uses the previous compatibility fallback; the original unchecked out-of-range table read and Trainer Tower exception are not established by this change.

## Original CPU evidence

`last_heal_warp_cpu.c` calls unchanged BPRE `SetLastHealLocationWarp` (0x080554cc) and `SetWarpDestinationToLastHealLocation` (0x080554a4) on a private ROM copy, restoring the Pallet state for each case. The 1088 frozen records comprise all 256 u8 ids across four sentinel buffers, plus 64 raw struct-copy buffers. Valid ids 1–20 match the independently checked 20-point fixture; invalid ids preserve the old eight bytes. Every destination copy matches all bytes, including padding. Fixture SHA256: `67b93808fb6dde9b84e618e3a14b8a1fe2f1fd80cfb961d499e3087bded2ed78`.

```sh
python3 firered/tools/compare/verify_last_heal_warp_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-last-heal-warp/replay
```

Rust checks the complete byte records, strict eight-u8 JSON shape, padding, conflicting legacy identity, signed16 extremes, valid/invalid warp ids, actual centre OnTransition, healing without reset, and Continue. Landing fallback is checked against the original C source and runtime tests; this CPU fixture covers storage/copy helpers only.

Linux acceptance uses a private checkpoint whose legacy centre is Pallet but native target is noncanonical Cerulean (23,20), padding 173. Real ABRA party menu/YES/ShowMon reaches that tile and API Save/Continue preserves all eight bytes. This is a prepared checkpoint, not a fresh-game continuous story or original menu-save acceptance.

The TELEPORT rotation/ascent/fade/music/map-load/arrival task is now connected; see [runtime task](../regression-teleport-task/README.md). General destination/location lifecycle, complete weather/music/ObjectEvent/Sprite scheduling, natural Quest Log and whole-game/platform acceptance remain pending.

Arrival prerequisite audit: all 20 original outdoor heal map headers specify `WEATHER_SUNNY` (2), map types TOWN or ROUTE. Original `FadeInScreenWithWeather` takes the default branch for SUNNY and clears palProcessingState once gPaletteFade.active is false; IsWeatherNotFadingIn tests that state, not fadeInActive. Evidence: `assets/recreation-last-heal-warp/arrival-map-weather-audit.json`. This SUNNY gate is now implemented by the runtime task; generic weather and full native scheduling remain pending.
