# Quest Log deferred trainer battle: retail CPU fixtures

Nine controlled BPRE rev0 CPU executions, using the existing read-only
`pallet_outdoor.ss1` state. The probe calls original Thumb code directly:
`QL_StartRecordingAction` (0x08110aec), `TryDeferTrainerBattleEvent`
(0x08113954), and `QuestLogEvents_HandleEndTrainerBattle` (0x081139bc).
It uses isolated in-memory fixture data, masks IRQs during direct calls and
never patches ROM instructions or writes the source ROM/state/battery save.
This is **not** a natural trainer battle, full story playthrough, recap UI,
or Quest Log playback validation.

Reproduce from `firered/`:

```sh
python3 tools/compare/verify_quest_log_deferred_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-quest-log-deferred-rom-verified
```

The verifier compiles `quest_log_deferred_cpu.c` against the already unpacked
mGBA 0.10.5 headers/library under `/tmp/pokefirered-rom-tools/unpack/usr`;
use `--mgba-root` for another matching installation. It verifies the pinned
ROM SHA1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc` and state SHA256
`c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b`,
runs a temporary ROM copy, compares every byte against these fixtures, and
checks both original hashes again. It never updates repository fixtures.

Each `*-script.bin` contains all 256 bytes of the resulting native script.
`phases.csv` contains seven CPU checkpoints per case: before the call, after
writing the event, after Wait1, after clearing the deferred slot, before
SceneEnd, after Finish, and after returning to the probe caller.

Cases: gym, Elite Four, champion, ordinary trainer, pending unflushed input,
stopped action recording (new battle-end snapshot), event overflow at byte250,
32 actions before Finish, and champion with nonzero untouched padding.

The native CPU confirms event -> Wait1 -> pending actions -> FFFF Input
sentinel -> SceneEnd. `QL_RecordWait` increments the action index without
initializing a slot; `ResetActions` initialized that slot with durationFFFF,
SCENE_END type and zero data, and the flush default branch writes an Input.
Champion uses header0x2021 with one payload and preserves its final high byte.
An event overflow directly nulls the recording pointer, consumes the deferred
event and advances the scene without writing Wait/SceneEnd. A partial action
flush also leaves `sRecordSequenceStartIdx` at its original value2. This last
observation corrected the app's previous per-action start-index increment.

App tests compare eight full scripts and final indices/state against the
retail fixtures. The data writer test compares the ninth, padded champion
script. Complete live Game snapshots, natural battle/event/input hooks and
actual playback remain separate unfinished work.
