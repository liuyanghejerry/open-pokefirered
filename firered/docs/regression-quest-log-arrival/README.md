# Quest Log arrival recording and save cut

The runtime now owns a live `RecordingScene`. `setworldmapflag` tracks the
original 17 first-visit town flags before setting them; Pallet and routes do
not arm an arrival. The field sprite pass consumes that pending arrival and
records event 42 with the native region-map section number. Numbers come from
the original `region_map_sections.json` ordering and exact map metadata, not
Pokédex area indices or display-name prefix guesses.

Admission uses the existing event policy and requires a complete live selected
16-slot snapshot. An unsupported/legacy snapshot remains unknown and cannot
be silently replaced with invented empty objects. The recording callback runs
before field updates. Ordinary foot walk/run starts append native movement
actions; a turn, bump or shared animation helper is not treated as a tile step.
Map changes consult the recording owner's cut policy. Script CutRecording,
actual save initiation and new-game/load lifecycle now use that owner; saving
cuts once and then sorts the real in-memory scene bank before serialization.

Evidence is in `assets/recreation-quest-log-arrival/acceptance.json`, test logs
and `linux/observations.json`. The Linux probe loads an untouched m01 copy in
a private cwd and prepares Route1 with a debug warp. Subsequent entry into
Viridian uses actual directional input across the map connection. It checks
event 42 / region 89, actual upward walk action 0x11, START/SAVE confirmation,
Wait(1)/End, independent `--load` history preservation and START/B input.
Four captured frames were visually inspected. This is prepared arrival
evidence, not a new full natural playthrough or title Continue selection.

The road test initially used blocked Viridian coordinates (7,9), where no walk
started. The corrected test uses (21,1), asserts actual movement, and checks
the command at decoded boundaries. The original failed log is retained.

Reference: `src/quest_log.c`, `src/quest_log_events.c`, `src/overworld.c`,
`include/constants/event_objects.h` and original region-map metadata in the
local decomp reference. No new original-ROM CPU trace was captured this batch.
The earlier component/codec CPU fixtures retain their individual scope.

Still pending: NPC steps, field-input triggers, face/bump/jump/bike/surf/current
and other action owners, graphics changes, all narrative/deferred/link event
producers, complete native callback/task scheduling, recap playback and final
restoration. The Web check establishes compilation, not browser runtime or
localStorage behavior. None of this establishes complete game reproduction.
