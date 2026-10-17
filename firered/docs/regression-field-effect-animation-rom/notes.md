# Native linear field-effect animation timing

ROM: BPRE rev0, SHA1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`.
Route 1 checkpoint SHA256:
`c48c1bc8d55776c4d79281a762913c7160c36f1739be794287800e46485d82d1`.

The probe restarts existing native grass sprite 58 with its original callback,
animation table and owner identity. `data[7]=1` represents an already departed
owner. The seek case uses the state produced by `SeekSpriteAnim(sprite, 4)`:
command 4, delay 10, beginning false, ended false, animation unpaused.

Sprite 60 initially contains a different jump impact. The dust case reuses its
allocation, assigning the original ROM dust template at `0x083A5648`, animation
and image pointers, and effect ID 10. Its original callback `0x080DCCE1` stays
unchanged. This verifies native callback/animation timing, not allocation, tile
ownership, normal gameplay spawning, or rendering of the substituted template.
ROM code is unchanged. The emulator runs a temporary ROM copy; original ROM,
save and checkpoint remain read-only.

| Case | Picture command transitions | Ended | Destroyed |
| --- | --- | --- | --- |
| grass | 11, 21, 31, 41 | 51 | 52 |
| grass_seek | starts at command 4 | 11 | 12 |
| dust | 9, 17 | 25 | 26 |

Frame 0 is the controlled starting state, before the first callback/animation
pass. Each subsequent row is after one native frame. Callbacks observe the
previous `animEnded` before `AnimateSprite` advances the animation. A destroyed
effect stays zero in this lifecycle trace even if an unrelated native spawn
later reuses its slot.

The verifier checks every alive, ended, command and active delay boundary,
then compares byte-for-byte with these fixtures. Recording only creates
missing fixtures and never overwrites existing evidence. The Rust data-layer
clock test compares all three lifecycles to these independent native rows.
The Game now uses this animation clock for grass and dust. Movement-driven
objects and their effects execute in ascending sprite order; free movement and
NPC AI still have separate phases, so the full native scheduler remains open.

Run from the repository root:

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 firered/tools/compare/verify_field_effect_animation_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/route1_grass.ss1 \
  --output assets/recreation-effect-animation
```


## Grass departure and sprite order

`field_grass_order_probe.lua` keeps the original ROM callbacks and jump action,
but makes a controlled RAM request for Route 1 object 1 to JumpLeft (0x50).
Grass sprite 57 is initialized to an already-ended animation with data[7]=0.
In the early case, before frame 4 the original 68-byte owner sprite is moved
from slot 2 to slot 61 (a checkpoint reservation with SpriteCallbackDummy) and the object's spriteId is updated. This
changes callback ordering without changing the jump's coordinate trajectory.
These are controlled CPU experiments, not normal gameplay spawn captures.

The current coordinate changes on frame 1, the previous coordinate collapses
on landing frame 16. Late grass sees that landing on frame 16, sets its flag,
and is destroyed on frame 17. Early grass sees it on frame 17 and is destroyed
on frame 18. CSV owner coordinates are sampled after the entire native frame;
the early Game callback must therefore read the preceding owner state.
The Rust regression checks both cached coordinates, flag, lifetime, animation
end and slot release. Jump coordinates are stored independently of shadow
allocation and retained until the movement lands.

The strict verifier checks all rows and existing fixture bytes:

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 firered/tools/compare/verify_field_grass_order_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/route1_grass.ss1 \
  --output assets/recreation-grass-order
```


## Translating held actions

The same CPU probe now also issues original WALK_NORMAL_LEFT (0x12), SLIDE_LEFT
(0x3B), and JUMP_2_LEFT (0x16). The original normal-jump CSVs remain unchanged.
New fixtures carry action names; the strict verifier validates all eight traces
and never overwrites existing fixtures. Slide relocates before frame 1 because
its native fastest step takes only two frames, not four.

| Action | Current coordinate transitions | Previous coordinate transitions | Grass destroyed late / early |
| --- | --- | --- | --- |
| normal walk | 26 → 25 at frame 1 | 26 → 25 at frame 16 | 17 / 18 |
| slide | 26 → 25 at frame 1 | 26 → 25 at frame 2 | 3 / 4 |
| two-tile jump | 26 → 25 at frame 1, → 24 at frame 16 | 26 → 25 at frame 16, → 24 at frame 32 | 17 / 18 |

All y coordinates stay 23 in the native padded grid. The two-tile jump leaves
the original grass at its halfway transition, before landing. The Game test
checks owner coordinates throughout the full trace, including after grass
has been destroyed, and checks callback-cached coordinates while grass lives.
A separate player regression checks scripted walk/slide without Actor's free
walking state; the new CPU experiments use the NPC object, not the player.
The shared logical movement coordinates currently feed grass callbacks; other
world consumers and the free player/NPC-AI scheduler still need integration.


## Held movement grass birth

`field_grass_birth_probe.lua` issues the original NPC held normal walk/slide,
but leaves grass creation to the original ground-effect callback. It discovers
the new effect by native callback, owner/map identity and destination (25,23),
and samples its original command/delay/Begin/End/left state for 21 frames.
Unlike the animation restart experiment, no grass state/template is written.
The checkpoint has occupied dummy reservations in tail slots 61–63. The early
case replaces slot 61's dummy with the original owner sprite before frame 1;
this is a controlled ordering experiment, not an allocation proof for arbitrary
live scenes. The native new grass is allocated at 59 in both cases.

Late owner slot 2 creates grass 59 on frame 1; its callback and Begin animation
execute that same frame (command 0, delay 9, beginning false). Early owner 61
creates grass behind the array cursor: frame 1 retains beginning true/delay 0,
frame 2 begins the animation. Both walk and slide yield the same new grass
clock. The Game regression recreates tail occupancy and both owner orders,
executes the real movement sprite pass plus fallback, and compares all rows.
Scripted walk/slide/run now create destination grass at begin-step, and an
explicit callback cursor keeps effects allocated at/before it from executing
in fallback during their birth frame. Jump landing grass/impact integration is described below;
free-actor/NPC-AI ordering remains outstanding.

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 firered/tools/compare/verify_field_grass_birth_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/route1_grass.ss1 \
  --output assets/recreation-grass-birth
```


## Jump landing grass and independent impact

The birth probe also issues original JUMP_LEFT (0x50) and JUMP_2_LEFT (0x16).
It records 71 rows per case, for owner slots 2/61. Grass is created only on
landing frame 16/32. Late grass 59 starts at command 4/delay 9; early grass
59 waits at command 4/delay 10 until the next sprite pass. It reaches End and
stays alive with left_flag=0 while the owner remains on that tile.

The native ground callback first creates the independent JumpTallGrass effect
in sprite 60, then creates ordinary grass 59 if no matching effect exists.
Impact commands are 0/1/2/3, each lasting eight passes. Late impact ends on
landing+32 and is destroyed on landing+33; early impact has both boundaries
one frame later. Game regression drives actual movement callbacks and fallback
through the entire grass/impact trace for both jump distances and both orders.
Scripted NPC/player jumps and free-player ledge landings now share the landing
routine. Camera events remain excluded from visible grass impact spawning.
Existing same-owner grass is retained with its animation unchanged; impact
creation is independent of this duplicate check.

The probe reads all four native sprite image pointers and writes the raw 256
bytes to a temporary output. The verifier decodes GBA 4bpp tiles and compares
every packed pixel against assets/field_effects/jump_tall_grass.bin. This asset
is converted from the reference's original PNG; the asset converter and its
generated Rust module both expose it. Its original GENERAL_1 palette is the
same palette as tall grass. The 16x8 sprite's centre is tile+(8,12), giving
its top-left tile+(0,8). Production dust retains its previous draw offsets;
this turn does not claim that dust rendering or global OAM/subpriority is
fully matched to native. No new end-to-end visual screenshot comparison was
performed. Full field scheduler and all other landing terrain effects remain
open.


## Hidden camera: negative ground-effect evidence and translating actions

A controlled native variation changes the Route 1 object's local ID to 127 and
sets ObjectEvent.invisible (bit 13), preserving original callbacks and held
action code. The original DoFlaggedGroundEffects explicitly returns for this
combination (event_object_movement.c:8687–8696). No destination grass or landing
impact is created for normal walk, slide, run, normal jump or two-tile jump,
in either sprite order. These ten no-effect traces are saved under camera-*
and the separate coordinate traces record original logical current/previous
coordinates and sprite x/y deltas. Walk/slide/run complete in 16/2/8 frames.

This is a RAM-controlled invisible local-127 object, not a CPU recording of
SpawnCameraObject itself. The original SpawnCameraObject source sets local ID
127 and invisible=true; that source connects the experimental condition to the
camera. The Game regression uses its actual spawned camera, drives all five
actions in both orders, compares logical current coordinates, compares native
pixel deltas for walk/slide/run, and checks absence of grass/impact throughout.
Jump pixel interpolation, previous coordinate persistence, all other action
families, actual script-spawn CPU captures and full camera grid integration are
not proved by this regression.

The attempted camera grass integration was withdrawn after the negative CPU
experiment revealed the native suppression rule. Existing hidden-camera ground
effect suppression is correct. Production changes in this step only add the
missing camera Slide and PlayerRun translating actions; these use the shared
step interpolation without moving the player or setting player run state.
Earlier ledger statements treating hidden-camera ground effects as an unfinished
feature should be read with this correction.

Run the strict verifier with the preceding ROM/state/output arguments and
`--camera`; recording only creates missing fixtures, never replaces them.
