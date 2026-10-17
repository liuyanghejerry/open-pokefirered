# Live Quest Log object components

`quest_log_object_component` reads Quest Log's selected ObjectEvent fields in
physical slot order. Active identities come from live NPC/player/camera state;
currentCoords and the ground/animation/visibility/copyable fields come from the
existing slot-owned components, not interpolated sprite pixels. Retirement
captures identity, facing/elevation and persistent flags before releasing the
sprite; reading a retired slot clears only Active and retains its selected
fields. Reuse reconstructs the record. ResetObjectEvents starts known empty
slots. Camera identity follows SpawnCameraObject: graphics 18, movement 8,
local ID 127. The trackedByCamera ObjectEvent bit belongs to the player even
when the camera helper follows a camera object's sprite.

The optional JSON save field `quest_log_object_components` preserves these
selected records across Continue. It is not SaveObjectEvents' full raw
16 x 0x24-byte block. Unknown legacy or unsupported identities are null; they
remain unknown after serialization. `snapshot_quest_log_objects` succeeds only
when every slot is represented. `capture_live_quest_log_scene_state` uses that
snapshot before preparing scene variables, so rejected captures do not mutate
those backups. Ordinary map reset provides a new known pool.

The read-only debug command `get_quest_log_objects` reports selected component
availability and all 16 entries. Its `complete` flag means all selected entries
are available, not native scheduler/Quest Log/game completion.

Evidence: `assets/recreation-quest-log-live-objects/acceptance.json` and the
retirement/Continue/reuse/legacy-reset/camera unit test. Linux uses a private
legacy m09 copy, debug map preparation to Pallet, then actual navigation to
trigger culling, API save, independent --load restart, and START/B input.
Screenshots are inspected. Original archives and protected ROM/state inputs
are unchanged. This is prepared runtime evidence, not natural story arrival.

The mappings follow current field owners and reference `quest_log_objects.c`,
`field_player_avatar.c`, `overworld.c`, `field_specials.c` and
`event_object_movement.c`. No new original-ROM CPU comparison was captured.
Raw ObjectEvent padding and unselected fields, all source timing/producer
correspondence, scene event admission, action recording, SaveQuestLogData's
live CutRecording owner, recap playback/final restoration, and the Web actual
runtime remain to be completed and verified. Existing source-derived / CPU
fixtures retain their documented individual scope.
