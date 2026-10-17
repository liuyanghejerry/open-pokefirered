# Original NPC sprite callback and animation timeline

`oak-animation.csv` contains 248 frames (3–250) from BPRE rev0. The input Pallet
state is read-only; setting VAR_MAP_SCENE_PALLET_TOWN_OAK to 2 triggers the actual
map script. Native ScriptMovement tasks, held-action callbacks and AnimateSprite
run normally. No opcode or movement-program injection is used.

The first 12 fields exactly match the existing held-driver/coordinate fixture.
The nine added fields are animNum, animCmdIndex, animDelayCounter, animLoopCounter,
animBeginning, animEnded, animPaused, OAM hFlip and OAM vFlip. Walking lands with
paused=1 before AnimateSprite consumes its remaining delay. The next step seeks
the other leg. The final in-place action pauses and the object remains frozen.

Reproduce using the existing headless mGBA runner:

```sh
python3 firered/tools/compare/verify_npc_animation_timeline_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-npc-clock-rom-verified
```

The verifier executes an isolated ROM copy, verifies protected input hashes,
compares both fixtures strictly, and never updates them. CSV SHA256:
`12173d321f2ed49cfc2ccf9b892516f995e2f20d4b719a17db8bb7df991c98a1`.
The Game test `native_npc_clock_matches_original_oak_sprite_callback_timeline`
compares every added field frame by frame.

This is a controlled native script scene, not a fresh-game playthrough or a
screen pixel comparison. Player/camera independent clocks and complete free-AI
physical callback ordering still require integration. Obstacle blink timing
still uses the existing callback bridge. Static picture tag palettes are not a
complete live palette-slot, reflection or fade implementation.
