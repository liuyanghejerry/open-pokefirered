# TELEPORT runtime task

The party TELEPORT callback now resets field/avatar state, shows the selected party member, then creates the actual teleport task. ShowMon completion no longer directly changes maps. DIG and ESCAPE ROPE still need their different native tasks.

## Implemented flow

- CreateTask begins with zero data. Task1 locks controls, freezes active non-player object events except held movements, suppresses camera deltas and captures actual facing/Sprite y.
- Departure runs the original 57 spin callbacks and 33 ascent callbacks. ObjectEventTurn starts/seeks face animations; Sprite base y moves by 168 pixels without moving ObjectEvent coordinates, actor pixels, camera or step counters. Airborne priority becomes 1; normal player subsprite mode becomes IGNORE_PRIORITY (2).
- Task4 waits for both palette completion and map music state completion. The music request uses the stale volatile warp destination before copying lastHealLocation. Cold boot initializes that cache to eight zero bytes; ordinary Continue leaves it alone. Completed map entries update its map identity, and raw TELEPORT handoff copies all eight last-heal bytes including padding. This does not establish every native destination producer or general location WarpData lifecycle.
- Map load starts special map music and fade-in, freezes the new field and writes native player invisible. All 20 ordinary outdoor heal headers specify SUNNY. Its weather update runs after priority-zero TELEPORT and before palette update; it observes the preceding palette state. Arrival initialization waits for weather palProcessingState to leave SCREEN_FADING_IN, then clears raw invisible and computes y2 from real Sprite/camera/corner geometry.
- Arrival runs the original descent/deceleration, near-ground move effects and final spin. The original comparison of saved subsprite mode (task14) against direction is preserved, so the normal mode1 player finishes facing SOUTH. The ending callback unlocks, unfreezes and restores camera tracking.

## Evidence

The unchanged original CPU fixtures cover 3048 scalar phase records and 764 arrival initialization records. The verifiers replay private ROM copies and guard the source ROM/state hashes. The integrated Game departure is additionally compared on every callback against 360 original records (four facings × 90). Runtime tests check coordinate/step/camera preservation, both music/palette gates, distinct weather readiness, initial zero task data, actual selected party mon, cold-boot versus previously used warp cache, all 20 destinations, input return and post-completion Continue.

Linux acceptance uses a private prepared checkpoint: first-party BULBASAUR and second-party ABRA, a conflicting legacy Pallet centre and native Cerulean warp with padding173. Real START/POKéMON/second member/TELEPORT/YES performs ShowMon, spin, ascent, full black, new-map hidden weather wait, visible descent and landing spin. After controls return, API Save/Continue keeps the destination and native bytes, and actual directional input moves again. PNGs and per-frame task/visibility records are in `assets/recreation-teleport-task`. This is not a continuous fresh-game story or original menu-save proof.

## Remaining scope

The task is integrated, but whole-ROM scheduler equivalence is not proved. It uses the existing screen palette fade clock; complete native palette timing, generic rain/fog/weather lifecycle, all music states and temporary/fanfare tracks, raw CameraObject/PlayerAvatar/ObjectEvent direction and Sprite/OAM history, all warp destination producers and location bytes remain pending. Normal-player mode1 is grounded in the original normal graphics subsprite table; arbitrary altered player subsprite modes and mid-task API-save restoration are not established here. Natural save menus remain inaccessible while controls are owned by the task.

DIG/Rope, natural Quest Log recording and Continue recap, complete main/side/event story from a fresh game, and all-platform acceptance remain part of the full recreation goal. No commit or remote deployment is part of this batch.
