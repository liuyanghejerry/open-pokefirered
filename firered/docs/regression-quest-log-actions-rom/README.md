# Quest Log original CPU action recording

This fixture was captured from the supplied BPRE rev0 ROM, using original
Thumb functions with controlled RAM and the existing Pallet state. There are
15 ordered phases, each with the complete 256-byte native action buffer and
native action-index, next-delay and playback-state globals. ROM instructions
are not patched. The verifier uses isolated input copies and checks the
original and copied ROM/state hashes before and after execution.

The phases cover initial face/input records; three unlocked callbacks;
face deduplication; a changed face; locked callback, player and NPC refusal;
input masking during lock with next-delay 1; explicit-duration player movement
bypassing lock; graphics transition during lock; an unlocked callback;
NPC movement; repeated walk retention; and 32-action saturation before and
after the next callback stops recording.

Addresses were checked from retail Thumb disassembly against the reference
`src/quest_log.c`, not inferred from stale source line numbers:

| Routine/global | BPRE rev0 address |
| --- | --- |
| QL_StartRecordingAction | 0x08110aec |
| QuestLogRecordNPCStep | 0x081124ec |
| QuestLogRecordPlayerStep | 0x08112628 |
| QuestLogRecordPlayerStepWithDuration | 0x081126ac |
| QuestLogRecordPlayerAvatarGfxTransition | 0x08112720 |
| QL_RecordFieldInput | 0x081127f8 |
| QL_TryRunActions | 0x08112b3c |
| Field-controls lock byte | 0x03000f9c |
| Next action delay | 0x0203b01a |

```sh
python3 tools/compare/verify_quest_log_actions_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-quest-log-actions-rom-verified
cargo test -p firered-app --lib --no-default-features quest_log::
```

The verifier reproduced all 15 phase rows and every buffer byte. The Rust
regression compares every recorded action's four data bytes, delay and type,
as well as phase index/delay/state. All 29 Quest Log tests passed.

This does not prove natural callback scheduling, NPC-duration variants,
escalator transitions, rendered event text or Continue recap playback.
Game currently persists scene bytes but has no active RecordingScene field,
natural field-input capture or Continue playback owner; CutRecording,
StartRecordingInputsAfterDeferredEvent and the Pokémon Center event script
specials remain no-ops. Exact live object snapshots and scene admission must
be connected before the recorder can be presented as working gameplay.
No runtime behavior changed this round; the prior 2333-test full suite is not
claimed as a new full run. No Web/Linux UI acceptance or deployment this round.
