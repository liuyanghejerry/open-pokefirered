# Double-battle animation integration

This feature connects the existing shared move-animation interpreter to double-battle action pages and renderers. It does not claim whole-game content coverage or exhaustive original-game animation parity.

## Evidence

- `report.json`: bounded implementation and verification summary.
- `runtime-v4/report.json` and `test.log`: five compiled saved-content runtime tests.
- `runtime-v4/proposal.json`: isolated scenario plus the unchanged previous actual Codex background operations; no new AI generation is claimed here.
- `current-build/report.json`: current local browser build, keyboard movement, refresh checkpoint, FireRed boot and loading-error check.

Saved background checks compare 26 active backgrounds in four attacker/target contexts against independently composed RGBA, 3,566 unobscured field pixels per case, and compare the complete restored frame. These controlled animation scripts complement real Psychic action playback by player, opponent and partner targets, plus the native NPC challenge/victory/after-dialogue flow.

## Reproduce

From the repository root, with a new output directory:

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py \
  --double-animation-plan firered/examples/studio-move-backgrounds/ai/result.json \
  --trainer-double \
  --output firered/examples/studio-double-animation/runtime-recheck
```

The harness saves into an isolated project and checks that authoritative source assets remain unchanged. The current-build browser smoke requires a completed local Studio build; it does not publish the game.

## Remaining boundaries

Resolution still computes action results ahead of message playback. A complete HP-change timeline, all failed status-move animation gates, long-tail callback fidelity and doubles trainer-back intro animation are not established by these tests. The overall content-editor delivery audit remains incomplete.
