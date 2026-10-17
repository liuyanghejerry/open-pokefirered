# Camera object animation integration

The original `SpawnCameraObject` (`src/field_specials.c:318`) spawns graphics
Youngster with movement type 8 (`MOVEMENT_TYPE_FACE_DOWN`), then sets invisible.
It still has a normal object sprite callback and an animation interpreter.

Game now selects and advances its native standard animation table for held
walks, slides, jumps, face and walk-in-place. Landing pauses before this callback's
AnimateSprite. Slow walk-in-place extends the delay on alternate callbacks.
Inanimate suppresses selection without stopping the existing program. Facing
locks preserve the visual direction used for selection. Script StepEnd/field
locks back up paused and freeze the camera; issuing a held action or release
restores the backup. Continue recreates the sprite animation from graphics and
facing, instead of persisting the old animation phase.

Three tests exercise this integration:

- `native_camera_clock_matches_original_common_held_animation_timeline`: the
  original Oak 248-frame, nine-field animation trace is applied to the camera
  through Game updates. Oak and Youngster are explicitly checked to bind the
  same standard animation table. This tests the shared callback behaviour; the
  original CPU trace is an Oak scene, **not a native camera scene oracle**.
- `native_camera_clock_inanimate_slide_preserves_program_and_continue_rebuilds_phase`:
  an existing right program continues while the camera slides down with
  inanimate enabled; Continue restores graphics defaults and a new phase.
- `native_camera_clock_idle_freeze_and_slow_in_place_use_callback_state`:
  initial face callback, freeze/pause backup and restore, 32-callback slow
  in-place action with the original alternating leg and delay rules.

Linux evidence uses a private m36 save relocated to Bill's computer with
TEMP_2 staged (Bill already inside the teleporter). Real A input executes the
original CellSeparator script, two camera pans with a long frozen wait, and
RemoveCameraObject. It is not a fresh-game trip to Bill or a ROM pixel comparison.
`assets/recreation-camera-clock-cli/run.py` reproduces the scene; its JSON records
all live camera fields. The protected checkpoint is never overwritten.

Run the camera tests with the project's configured native audio dependencies:

```sh
cargo test -p firered-app --lib --no-default-features camera -- --test-threads=8
```

Results and screenshots are recorded in
`assets/recreation-camera-clock-acceptance.json` and both project ledgers.
Player animation, complete free-NPC/effect scheduling, special action coverage,
Quest Log natural playback and whole-story/platform acceptance remain open.
