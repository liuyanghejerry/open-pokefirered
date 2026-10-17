# Water collision and Surf navigation

The player collision classifier now checks map collision/undefined cells,
connection availability and directional blockers before cached elevation,
then object occupancy. Party Surf knowledge never overrides those checks.
The shoreline prompt requires native elevation-mismatch result and cached
player elevation 3. Dismount only converts an elevation mismatch into its
special action when the shore is elevation 3 and no active current-position
object at elevation 0/3 occupies it, including invisible objects.

Reference: `event_object_movement.c:GetCollisionAtCoords` and
`field_player_avatar.c:CheckForObjectEventCollision`, `CanStopSurfing`,
`IsPlayerFacingSurfableFishableWater` in the local original decomp audit.
Native movement range and full camera task restrictions are not implemented
by this change. No original natural Surf CPU/same-screen comparison is claimed.

## Evidence

- Three `water_collision` tests passed: foot water refusal even with Surf;
  actual A/YES water entry and eight-callback movement; raw blocking before
  elevation before objects; cached and wildcard elevations; wall/invisible
  shore object/directional bank dismount refusal.
- Surf filter: initially 12 passed / one legacy fixture failed because it
  assumed foot entry. Already-Surf fixture now uses water map entry; final
  13 passed. Actual prompt-entry coverage is retained independently.
- Elevation test: one passed after replacing the old party-move bypass with
  actual Surf prompt; shore raw collision remains blocked and can convert to
  dismount. Seafoam filter: five passed, negative bank assertion unchanged;
  controlled Surf outlet assertion distinguishes raw mismatch from dismount.
- Linux private m36 save relocated to Route19 (15,13), existing party/moves/
  badges unchanged. Pad walking refused; `nav_to(15,16, water=True,
  elev_aware=True)` used original A prompt, reached exactly (15,16); return
  reached (15,13), fully dismounted. All three PNGs inspected. Protected save
  SHA256 remains cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5.
- Web wasm check passed (5.79s). Full app suite passed: 2333 passed, zero failed, 11 ignored (226.30s).

Runtime/debug logs, private input, JSONL and screenshots are under ignored
`assets/recreation-water-collision*`. Linux scenario is a segmented Continue
check, not a complete fresh-game playthrough. Data was not regenerated or
retested this round. No deployment or commit.
