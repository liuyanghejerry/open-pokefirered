# Debug protocol state baselines

`smoke.jsonl` records 79 events from `tools/examples/golden_smoke.txt`;
`sight.jsonl` records 138 events from `tools/examples/golden_sight.txt`.
The replay test compares every state field and event/frame number. Framebuffer
hashes are recorded for diagnostics but excluded from this state regression.
These are reviewed recreation baselines, not original-ROM oracle traces.

The smoke scenario ends in the START menu at frame 81. The sight scenario
captures Calvin's native approach through frame 137: the player is locked at
Route3 (24,10), and `EventScript_DoTrainerBattleFromApproach` still owns the
script. It no longer expects the former fixed-duration approach to have entered
battle by that frame. Full sight-to-battle behavior is checked separately by
the game tests, including `sight_trainer_battles_on_contact` and
`sight_trainer_template_preserves_approach_after_camera_cull`.

After an intentional behavior or debug-schema change, generate candidates with
`RUST_MIN_STACK=33554432 cargo test -p firered-app --lib
debug_proto::tests::regenerate_golden_traces -- --ignored --test-threads=1`
from the `firered` workspace. Review changes to existing fields and frame
boundaries before updating these files, then run `debug_proto::tests`.
