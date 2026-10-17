# Game-owned Quest Log scene state backup

`FireRedGame::capture_quest_log_scene_state` connects the existing native
scene serializer to Game's actual map identity, saved logical position,
mutable object-template bank, flags, variables and occupied Pokémon slots.
It prepares the native party/PC count variable, four rematch backup words and
current layout backup before capturing all 256 variables and 288 flag bytes.
Eggs and fainted Pokémon count; Pokédex progress does not affect these counts.

Game now supplies its tracked native warp ID (see regression-warp-identity).
Game now also supplies the owned 100 rematch bytes (regression-rematch-owner).
The field owner must still supply all 16 live object states. The helper deliberately does not infer these from sprite
positions, map warp-coordinate matching or trainer-name readiness lists.
Invalid start types, out-of-range logical coordinates or storage shapes are
rejected before changing variables. Capturing state does not admit an event,
start a recording scene, or mutate the existing Quest Log history.

Reference: `src/quest_log.c:QL_StartRecordingAction`, `SetPokemonCounts`,
`BackUpTrainerRematches`, `BackUpMapLayout`, `SetGameStateAtScene`.

## Verification

The new Game regression constructs two party members (one fainted, one egg)
and three boxed Pokémon, clears the dex, edits a signed template coordinate,
sets temp/special variables, and sets Game-owned rematch bytes at bit boundaries.
It verifies counts 2/3, native scene/map/warp metadata, all supplied object
bytes, every flag/variable, all templates and rematch words including the
native omission of slots 64..99. Invalid capture leaves variables untouched.
Both normal and warp scene start types are retained.

Objects in this test come from the prior retail Pallet binary fixture to
verify exact pass-through. They are not a snapshot of this test's Game map;
this is a state-backup/helper test, not natural Game object capture or an
original full-scene byte comparison. All 31 Quest Log tests passed (0.33s),
and Web wasm check passed (2.16s). Logs are under ignored
`assets/recreation-quest-log-scene-owner*`.

## Remaining integration

Game still needs exact native object state storage/capture and natural event admission and active recording
lifecycle, field input and movement/gfx hooks, Continue playback/UI and final
save restoration. This helper is not currently called by natural gameplay.
Missing native object fields include several ground-effect/animation flags;
supplying zero placeholders would lose state. Game now owns the separate
16-slot player-copyable movement component (regression-player-copyable-rom),
but this helper still receives complete caller-supplied object states.

No full app suite or Linux gameplay recap run this round; the previous full
2333-test result is not claimed for new scene integration. No deployment or
commit. The full recreation objective remains active.

The exact raw ObjectEvent-to-scene conversion is now available and compared
against original CPU records (regression-quest-log-objects-rom). Game still
needs the complete raw field owner to call it from natural recording.
