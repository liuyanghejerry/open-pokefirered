# Quest Log successful field-input triggers

Original `ProcessPlayerFieldInput` clears `gFieldInputRecord`, retains its
dpad direction, and sets only the cause of a successful trigger. The caller
then invokes `QL_RecordFieldInput`, which masks the record with 0x00ff00f3.
It does not store every raw button, unsuccessful A press or subsequent menu
input. START and SELECT bits are masked out, but their successful triggers
still occupy an input command.

The runtime now records successful START opening, non-null NPC script
selection, generic background-script selection, PC metatile and recognized
flavor-text interactions, and resolved door entry. NPC/interaction causes
use pressedA (bit 0); doors use heldDirection2 (bit 5), with native dpad
numbers DOWN=1, UP=2, LEFT=3, RIGHT=4. A selected null NPC script creates no
input record. The producer runs before immediate port-side script execution,
so a script's CutRecording retains the initiating input. The START and door
owners explicitly pass the lock created by original `ShowStartMenu` and
`DoDoorWarp`; their next-action delay is 1. This is source ownership, not
inference from a newly opened modal.

Tests verify an unsuccessful A adds no action, successful START adds one
masked input with delay 1, menu navigation adds none, NPC A+UP stores only
[1,0,2,0], and actual door selection stores [0x20,0,2,0] with delay 1.
Initial test-only mistakes were an incorrect enum import and clearing the
A edge by calling begin_frame after press; both logs are retained. The door
fixture was corrected to stand at (6,8) before Pallet's original (6,7) door.

Linux uses untouched private m01 copies in separate cwds. First it prepares
Viridian (20,13), opens and closes START, talks to the existing woman using A,
pages the dialogue, saves through START/SAVE and independently `--load`s.
Second it prepares the same live scene, then Pallet (6,8), turns and enters
the actual house door with directional input, saves through the menu, and
independently `--load`s. Parsed streams stop at End to avoid counting unused
zero-filled script capacity as input. Seven final frames were inspected.
This is prepared runtime evidence, not a new full natural story or title
Continue selection. See `assets/recreation-quest-log-input/acceptance.json`.

References: original `field_control_avatar.c`, `quest_log.c`, `start_menu.c`
and `field_fadetransition.c` in the local decomp. No new original-ROM CPU trace
was captured; Web validation is compilation only. Full native timing and
trigger priority are not proven by these checks.

Remaining input owners include OnFrame/sight triggers, step scripts and wild
encounters, walking-into-sign distinctions, arrows/stairs and other warp
types, registered-item success, hidden items, water interactions and special
background handlers before the generic dispatcher. Remaining Quest Log work
also includes graphics/other actions, narrative/deferred events, full callback
scheduling, recap playback and final restore. All game/story/event/platform
acceptance remains open.
