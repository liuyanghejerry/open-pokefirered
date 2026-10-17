# Native held-step pixel profiles

ROM BPRE rev0 SHA1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`;
Route 1 checkpoint SHA256
`c48c1bc8d55776c4d79281a762913c7160c36f1739be794287800e46485d82d1`.

The CPU probe issues an original held left movement to object slot 1. It clears
single/frozen/finished and sets heldActive, writes the action ID and resets the
sprite's held action state. ROM code, movement functions, sprite pixels and
object coordinates are unchanged afterward. Each trace records pixel delta,
current/previous x and heldFinished through three frames after completion.
The original ROM/checkpoint/save remain read-only; emulator ROM copies are
made in temporary directories.

| Speed | Original action | Pixel cadence | Completion frame |
| --- | --- | --- | --- |
| Slowest | WALK_SLOWEST_LEFT 0x9D | one pixel every tenth callback | 160 |
| Slower | WALK_SLOWER_LEFT 0x0A | move/pause, starting with move | 31 |
| Slow | WALK_SLOW_LEFT 0x0E | move/move/pause | 23 |
| Normal | WALK_NORMAL_LEFT 0x12 | one pixel per callback | 16 |
| Fast | WALK_FAST_LEFT 0x1F | two pixels per callback | 8 |
| Fast2 | RIDE_WATER_CURRENT_LEFT 0x33 | 2,3,3,2,3,3 pixels | 6 |
| Faster | WALK_FASTER_LEFT 0x37 | four pixels per callback | 4 |
| Fastest | SLIDE_LEFT 0x3B | eight pixels per callback | 2 |

The held action's Step0 calls Step1 immediately. Slow actions finish as soon as
the sixteenth pixel is moved, before the next pause. Accordingly Slower is 31
callbacks, not a rounded-up 32-frame cycle; Slow is 23, not 24. In-place action
durations use their separate native table and are not changed.

The verifier checks every row against these original source rules and compares
all fixture bytes. Recording only creates missing files. Data tests compare
Speed::pixels and frames to the independent CSVs. Game tests drive the actual
movement sprite pass for scripted player/NPC/camera steps at all eight speeds,
checking every pixel and retirement boundary. The CPU traces use an NPC held
left action; this is not an end-to-end player input, camera special, water
current terrain or four-direction gameplay capture. The common native step
functions provide the basis for sharing the profiles across object types.
Free player input/NPC AI, sprite leg animation and complete scheduler alignment
are outside this regression's scope.

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 firered/tools/compare/verify_field_step_speed_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/route1_grass.ss1 \
  --output assets/recreation-step-speed
```
