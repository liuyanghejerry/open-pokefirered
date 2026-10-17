# Native ObjectEvent to Quest Log capture

`ObjectState::from_native` and `SceneSnapshot::capture_native_objects` bridge
the full 16 × 36-byte ObjectEvent array to the 16 × 20-byte Quest Log records.
They read every physical slot, including inactive/retired records. No active
filter, sprite-image substitution, coordinate interpolation or template
position inference is performed. Native currentCoords include MAP_OFFSET.

The native flags compact from bits 0,3,4,5,8..16,23..25 to Quest Log bits
0..15. Fixed priority becomes byte2 bit0, facing direction bits1..4, and the
two elevation nibbles remain byte3. playerCopyableMovement becomes animId.
Flags intentionally omitted by QL_RecordObjects (single/held movement,
move-ground trigger, reflection/shadow/water/sand state and unused flags) do
not leak into the compressed record. Fresh capture clears spare bits and
alignment bytes after ClearSavedScene.

## Original CPU evidence

`tools/compare/quest_log_objects_cpu.c` executes retail QL_RecordObjects at
0x0815a008 without changing ROM instructions. That call is reached from
SetNPCInitialCoordsAtScene in the original QL_StartRecordingAction path.
The probe imports the existing protected Pallet state and records:

- The unmodified live 16-object array.
- Each of 32 native flag bits separately, with distinct field bytes per slot.
- All flags and alternating flag combinations.

The 35 arrays contain 560 records. Each 896-byte case in `objects.bin` is the
576-byte original input followed by the 320-byte original compressed output.
The destination region starts cleared; the scene header and all bytes after
the object region are seeded 0xcc and checked unchanged. The fixed fixture
SHA256 is `631faf36042cbffe190a368566404c2f39e79e1f11690de10a8f296851ae9800`.
An independent source mapping audit passed before fixing this fixture; a
second original CPU run matched it exactly. The verifier has no update mode.

```sh
python3 tools/compare/verify_quest_log_objects_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-quest-log-objects-verified
cargo test -p firered-data --lib
```

The Rust regression compares all 11200 compressed bytes against the fixed
CPU results. It begins with dirty destination object bytes, checks all slots
are overwritten, verifies capture does not mutate the native source, and
checks surrounding scene flags/variables remain unchanged. The probe is a
controlled serializer call, not natural Quest Log scheduling or playback.

Game still lacks a full native live/retired ObjectEvent owner. Its existing
scene helper remains caller-supplied; this bridge does not fabricate missing
flags or connect an incomplete natural recording. Natural admission/action
recording, complete field state, Continue recap/restoration and full-story/
platform acceptance remain required. No commit or deployment.

Final verification: all 455 data tests passed (3.10s), 34 app Quest Log
tests passed (0.90s), Web wasm check passed (8.56s). Initial test construction
used a nonexistent NativeScene::default; corrected to import a zeroed native
scene before these final checks. The prior full 2357-app-test run validates
the player-copyable owner; it predates this data bridge and is not claimed
as a new full app run. Protected ROM/state/checkpoint hashes are unchanged.
