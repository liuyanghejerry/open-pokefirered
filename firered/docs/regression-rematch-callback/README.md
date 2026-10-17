# Native rematch cleanup and callback distinction

Original battle_main.c HandleEndTurn_FinishBattle calls
ClearRematchStateByTrainerId for every trainer outcome before fast exit fade.
Game now clears matching mutable template/local-ID readiness at that point,
including unspawned objects and loss/draw, rather than waiting for victory.
Each matching normal/buried template consumes the original discarded
Random()%4 face-direction draw. Live selected objects retain their facing
movement type; other matches receive FACE_DOWN. Active template movement
writes retain the object's facing direction as the original override does.

The rematch-only saved return callback is tracked separately from trainer ID,
because many rematches reuse their original party. Only that callback clears
VAR_LAST_TALKED for non-defeat results. Ordinary battles preserve unrelated
last-talked slots. A interaction records the actual numeric NPC local ID even
when no runnable object script exists. Tower/wild/roamer entries and Continue
clear transient callback state. Doubles share cleanup/callback distinction on
their existing finish path; the doubles UI still lacks native exit fade.

## Native script inventory

extract_trainer_script_ids.py reads native script +2/+3 little-endian trainer
flags for all normal/buried raw map-header templates. Clone script pointers
are resolved using the target header, as native template loading does. The
initial extractor assertion encountered clone raw null pointers; it failed
before writing an asset. After resolving clones the deterministic --check
passed: 434 templates and unique script pointers, two uninterpretable trainer
flags from clone unions retained as raw IDs with no symbolic trainer match.

Data asset SHA256:
4f6f4b15254124e2e60b6076c351cf9328ec7f5cb521465d6a316f85c853ab3c.
This inventories script bytes using existing raw headers and the protected
retail ROM; it is not a natural ROM battle callback CPU trace. Unknown dynamic
script pointers outside this inventory are unsupported.

## Verification in progress

- Initial rematch filter: five passed, zero failed (0.80s), before additional
  callback coverage. Expanded seven passed (0.81s); final eight passed (0.81s).
- New Game coverage: mutable BEN template script points to CALVIN, both local
  slots clear with no live NPCs; unrelated local3/99 remain; won/lost/drew all
  clear before fade while battle remains active; exactly two discarded RNG
  draws occur once. Rematch vs ordinary saved callbacks in singles/doubles
  preserve/clear LastTalked separately. Actual A fallback updates local-ID
  LastTalked, starts a rematch, and preserves unrelated stale slot99.
- Data: all 450 passed, zero failed (3.08s); native pointer/unaligned/unknown
  lookup test added. Extraction --check and ROM hash guard passed.
- Full app session79214 exited zero: 2344 passed, zero failed, 11 ignored
  (210.22s), including all final callback changes, inventory and existing
  battle/story/Quest Log/golden regressions. Web session57249 exited zero
  (8.19s). Source hashes remained unchanged during final validation.
- Linux session9580 exited zero: copied prior actual ready checkpoint
  read-only, fought CALVIN using existing party/moves/badges, local6 cleared
  and local3 retained through Save/Continue. Ready/won/continued PNGs inspected;
  no animation error. Prior ready source, protected m36 and ROM hashes unchanged.
  This is segmented existing-save acceptance, not a fresh-game or native task
  timing/pixel comparison.

## Remaining fidelity

Original VS SEEKER use field-effect tasks, beeps, 48-frame wait, NPC responses
and raised-hand idle movement are still pending. Deferred FACE_DOWN docking
on the first native object callback, unchecked inactive object fallback,
complete native movement state resets and full sprite object flags are not
claimed implemented here. Script identities are inventory-based; arbitrary
script-pointer mutation outside it needs additional extraction. Doubles exit
fade/task sequencing remains pending. Natural Quest Log record/playback,
all-story new-game continuous acceptance and all-platform acceptance remain.

Evidence under ignored assets/recreation-rematch-callback*. No commit/deploy.
The full recreation objective remains active.
