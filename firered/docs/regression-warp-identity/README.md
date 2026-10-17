# Native warp identity and dynamic destination persistence

Game now retains SaveBlock1.location.warpId, independent of the player's
current walking coordinates. Event rituals capture the zero-based target
index and commit it when the map switches, before map scripts. Doors, fade,
stairs, falls, escalators and direct event warps share this path. Coordinate
entries, map connections, heal/field-move destinations and ferry entries use
WARP_ID_NONE (-1). Continue retains the saved ID and current player position;
legacy saves have unknown identity (-1), never guessed from warp coordinates.
Quest Log scene state capture now reads this Game field.

Script `formatwarp` supports all four forms: map alone, warp index,
coordinate pair, index plus coordinates. A valid index wins over coordinates;
otherwise valid coordinates win, then map center. The original signed-byte
conversions are retained. Dynamic source identity is the source event's
index, captured when the target event has a dynamic return, rather than an
asset-name elevator heuristic. The converted `None` destination convention
is used for dynamic returns; unavailable map destinations remain a converter
limitation, not proof of all original map metadata.

Save metadata now includes dynamic origin ID, selected destination and ID.
Loading preserves the selected floor; using it copies rather than consumes
it, as native SetWarpDestinationToDynamicWarp does. A new dynamic entry
replaces the old selection, and new-game initialization clears prior data.
Origin and selection retain the port's two-field representation; this does
not claim byte-for-byte native WarpData serialization.

References: original `overworld.c:ApplyCurrentWarp`, `SetPlayerCoordsFromWarp`,
`SetWarpDestination`, `SetDynamicWarp`, `SetWarpDestinationToDynamicWarp`;
`field_control_avatar.c:SetupWarp`; `asm/macros/event.inc:formatwarp`.

## Verification

- Initial warp filter: 24 passed. Expanded filter initially 25 passed/one
  fixture failed: Route1's north connection was mistakenly expected to be
  Pallet; actual/native metadata says Viridian. Corrected that expectation,
  final filter 26 passed (2.35s), before the final dynamic-origin coordinate
  priority consolidation. Final full app suite passed: 2337 passed, zero failed, 11 ignored (207.18s), including the final consolidation.
- New Game coverage: actual door -> ID 1 -> other tile -> save/Continue keeps
  ID 1 and current position; legacy absence -> -1; native connection -> -1.
  All script forms and valid index priority; elevator origin and selection
  IDs; chosen floor survives save; copied dynamic data persists; reentry
  replaces selection; return uses ID coordinates rather than approach tile.
- New data save regression: optional signed metadata roundtrip, old fields
  absent, out-of-range byte rejected. All 447 data tests passed (3.12s).
- Web wasm check passed (20.45s).
- Linux private m36 relocated to Pallet approach. Actual Up enters house at
  (4,8), ID1, with 80 callback observations showing ID changes at map switch;
  walk to (4,7), save/Continue keeps position and ID1; actual exit returns to
  Pallet (6,7), ID0. Five PNGs inspected. No animation error. Protected m36
  SHA256 unchanged. This is segmented Continue, not a new-game full story or
  retail same-screen/CPU comparison.

Evidence logs, private save, traces, five PNGs and acceptance receipts are
under ignored `assets/recreation-warp-identity*`. No deployment or commit.
Natural Quest Log recording, live object snapshots/rematch-array ownership
and Continue recap playback/UI remain pending.
