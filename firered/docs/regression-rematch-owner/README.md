# Native local-ID rematch owner

Game replaces its trainer-name readiness vector with the exact 100-byte
TrainerRematches array. NPC local IDs select entries; physical ObjectEvent
slots and trainer-party database IDs do not. SaveState stores the full array
and the high readiness step counter; legacy absent fields default to zero.
Continue restores them rather than taking the map-warp reset path. Quest Log
scene capture now uses Game's owned array rather than a caller-supplied buffer.

Normal warp and connection map loads clear all readiness bytes, the CHARGING
flag and high counter, retaining the low item-charge counter. Actual player
arrivals update the low counter while the item is in the bag and the high
counter while CHARGING is set. At high counter 100 readiness expires even if
the item is no longer in the bag. New-game initialization clears this state.

Readiness is checked using the talking NPC's local ID, or VAR_LAST_TALKED for
engine/script calls. Script startup records the numeric last-talked identity.
Readiness survives battle start. The subsequent regression-rematch-callback
milestone moves matching mutable-template cleanup before exit fade for all
trainer outcomes and restricts LastTalked cleanup to the rematch callback. Native party selection from the previous
milestone is retained, using individual trainer flags and story gates.

VS SEEKER scans active current-map objects with live slots within inclusive
logical x +/-7 and y +/-5. Unfought trainers respond without RNG. Fought
trainers with native rematch candidates consume Random()%100; 29 refuses,
30 accepts. Duplicate trainer IDs still draw before the first visible
response overrides them. Accepted duplicate instances outside the viewport
are marked too. No eligible trainer leaves charge, RNG and existing readiness
unchanged. Accepted responses set CHARGING and reset the high counter; use
resets low charge. A refusal does not erase previous readiness.

References: original src/vs_seeker.c GetVsSeekerResponseInArea,
StartAllRespondantIdleMovements, GetCurVsSeekerResponse, IsTrainerVisibleOnScreen,
MapResetTrainerRematches, UpdateVsSeekerStepCounter, ClearRematchStateOfLastTalked
and ClearRematchStateByTrainerId; overworld.c normal/connection load resets.

## Verification in progress

- Initial compile rejected an ObjectEvent slot index passed to the owner API.
  First correction attempted the repository-relative path from firered cwd,
  failed before editing, and the second compile retained that error. Both
  logs are preserved. Corrected the owner argument in the repository cwd.
- First runnable filter: four passed/two fixture failures. A controlled second
  NPC had no live slot; the Continue fixture pressed Right while facing Down
  and asserted before the actual step. Spawned the controlled second object
  in range and reset slots, then faced Right and waited the actual walk. No
  probability/range/state/coordinate assertions were weakened.
- Final VS SEEKER filter: six passed, zero failed (0.80s), including legacy
  real battle chain and CHAZ script, RNG 29/30 and duplicate draws, exact
  logical range edges, offscreen duplicate marking, no-eligible retention,
  no-draw unfought response, full array/high counter Save/Continue, legacy
  defaults, ordinary map reset and a real step expiring readiness.
- Data: all 449 passed (3.11s). Web wasm check passed (7.51s).
- First full app session60266: 2340 passed, one golden failure, 11 ignored
  (213.37s). The exact divergence was two newly added diagnostic fields,
  st.trainer_rematches and st.vs_seeker_ready_steps. Added zero values to
  baseline records and verified all existing record values were unchanged.
  Golden target: one passed (5.87s). Final full app session94177 exited zero:
  2341 passed, zero failed, 11 ignored (232.83s).
- Linux first session41245 completed the actual base CALVIN fight, bag use,
  accepted local IDs 3 and 6, Save and Continue. It then failed navigation to
  (30,11), a raw wall. The failed run and trace are preserved.
- Linux resume session41814 continued the saved ready state and selected the
  actual adjacent walkable lane (29,11)<->(28,11). Passed: exactly 100 actual
  step delta, low charge 100, high counter zero and all 100 readiness bytes
  cleared. Ready/continued/expired PNGs inspected; no animation error.
  Private m36 was relocated to Route3 without changing original party,
  moves, badges or defeated flags. These are segmented existing-save runs,
  not fresh-game or original task/pixel comparison.

## Remaining native fidelity

The original VS SEEKER use field-effect task, 15/16/11 beeps, 48-frame response
wait, NPC response movements, raised-hand idle movement and randomized facing
reset are not implemented here. Consequently their timing and RNG draws are
not claimed identical. Visibility uses port active-slot identity, not original
sprite data[0] bytes. Offscreen response propagation still uses current-map NPC instances.
Subsequent callback cleanup uses the mutable template bank, including unspawned
objects; the complete response/idle task owner remains pending.
Quest Log still lacks natural record/admission/action hooks and Continue recap.
All-story new-game continuous playthrough and all-platform acceptance remain.

Evidence under ignored assets/recreation-rematch-owner*. No commit/deployment.
The full recreation objective remains active.
