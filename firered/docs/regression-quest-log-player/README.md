# Quest Log player action issue producers

Original `PlayerSetAnimId` records only a successfully issued held movement.
`QuestLogRecordPlayerStep` checks the field lock and deduplicates only face
actions 0..3 against the last player action. The runtime now calls its
recording owner at the actual idle-facing, turn-beat, collision-beat and ledge
issue sites, keeping general animation helpers and script movement separate.

Native codes: face 0..3, fast in-place turn 0x29..0x2c, slow foot collision
0x21..0x24, normal bicycle collision 0x25..0x28, two-tile ledge jump
0x14..0x17. Ordinary tile starts now also select the supported riding modes:
flat bicycle/current 0x31..0x34, downhill/faster 0x35..0x38, uphill/normal
0x10..0x13, surfing/fast 0x1d..0x20, running 0x3d..0x40 and walking
0x10..0x13. These are movement payload IDs under command header 2, not script
event or Wait headers. Animation speed alone does not choose an action.

Tests check a one-frame turn with no tile movement, deduplicated idle facing,
one collision record per 32-frame foot or 16-frame bicycle beat, a ledge jump
with no airborne-pad turn/walk records, and actual flat-bicycle, downhill and
surf tile starts. Prepared scenes are explicit fixtures; they do not claim
natural arrival eligibility for their event payload. The arrival test now
compares arrival events across a revisited flag, rather than requiring every
scene byte to remain unchanged while normal actions flush. Its initial
byte-equality failure is retained, and does not justify suppressing actions.

Linux uses an untouched private m01 copy in an isolated cwd and prepares the
blocked Viridian (7,9) location. Actual short right/down turns record fast
turns and idle faces without tile walks. Twenty down taps, interleaved with
the TCP driver's release frames, consume forty frames and produce two
slow-down collision actions and no walk, while the location is unchanged.
The continuous-hold case is covered by raw InputState unit tests. After the
direction input queue is consumed, actual START/SAVE ends the scene;
an independent `--load` keeps the exact history and accepts START/B. Four
frames were visually inspected. The initial probe queued forty taps but
stepped only forty frames, leaving direction inputs ahead of START. The
failed run and an intermediate run with extra settle time are kept separately;
the corrected run consumes exactly twenty taps before opening the menu.

Evidence: `assets/recreation-quest-log-player/acceptance.json`, test logs,
Linux protocol/observations and screenshots. Original source references:
`field_player_avatar.c`, `quest_log.c`, `bike.c` and movement constants in the
local decomp. No new original-ROM CPU trace was captured. Web validation is
compilation only. This is prepared runtime evidence, not a natural story,
title Continue selection or complete native scheduler comparison.

Remaining work includes other forced/ride/spin/stair/surf-transition action
owners, graphics changes, actual field-input triggers, all narrative/deferred
events, initial stationary NPC spawn/full movement type coverage, full
callback scheduling, recap playback and final restoration. Full game/story,
event and platform acceptance remain open.
