# Quest Log ordinary NPC action producers

`ObjectEventSetSingleMovement` in original `event_object_movement.c` calls
`QuestLogRecordNPCStep` when recording. It writes local ID, map number, map
group and the actual movement action, once on issue. Held script movements
use a different entry and must not be fabricated as ordinary NPC actions.

The runtime now records normal NPC AI walk starts, slower-wander starts,
face/dock actions of wandering, look-around, face-and and rotating objects,
and normal walk-in-place actions on back-and-forth/route collisions. The
producer uses native action numbers (face 0..3, slower walk 8..11, normal walk
16..19, normal walk-in-place 37..40) and the NPC's own exact map metadata.
It records neither interpolation nor completion as a new action. NPC faces
retain repeated actions; only the native player producer deduplicates faces.
Recording checks the shared field-controls lock, including boulder and VS
Seeker owners. The recording callback's delay gate also uses that lock.

Tests prepare a scene explicitly and drive the real NPC AI. Two objects
approach the same tile: first records walk-right, second records a collision
walk-in-place-left, with original local/map identity. Four interpolation
ticks add no action; a VS Seeker reset lock blocks a new action even with
`script_lock` false. Another test checks repeated rotating faces and the
slower-walk action code. Initial test compilation mistakes (freeze tuple and
test-scope `Self`) are retained in the evidence directory.

Linux uses an untouched m01 private copy in an isolated cwd and prepares
Viridian (18,23). Its existing NPC 7 then wanders without NPC/party/flag/RNG
injections. Five hundred idle frames produce both face and normal-walk
commands with local ID 7 and map (group 3, number 1), while the player remains
still. Actual START/SAVE ends the scene, and an independent `--load` retains
the exact history and accepts START/B. This is prepared runtime evidence,
not a natural story arrival or title Continue selection. See
`assets/recreation-quest-log-npc/acceptance.json` and Linux observations.

No new original-ROM CPU trace was captured. This follows the original source
producer and existing runtime movement owners; it does not establish whole
native scheduling equivalence. Remaining work includes initial stationary
spawn actions and full NPC movement-type coverage, field-input/graphics and
other player actions, narrative/deferred events, playback/recap and final
restore, full story/event acceptance and all delivery platforms. The Web
check establishes compilation only. Earlier batches remain scoped to their
own source versions and evidence.
