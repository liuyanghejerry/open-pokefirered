# Native field shadow CPU oracle

BPRE revision 0 ROM SHA-1: `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`.
Pallet checkpoint SHA-256: `c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b`.
Timeline SHA-256: `57b5929c6f6498647c064cc0d9148a852b48e0d05ef2b12a14df66fd4b21567e`.

The probe requests native held movement `JUMP_IN_PLACE_DOWN` (0x52) through
controlled RAM state matching ObjectEventSetHeldMovement's fields. It does not
call that C function, invoke a script special, or replay ordinary gameplay input.
The original ROM callbacks, movement action, art allocation, sprite animation,
VRAM transfer and FieldEffectStop execute normally. Each run uses a fresh temporary
ROM copy; the supplied ROM/checkpoint/save are read-only.

The checkpoint already occupies tail slots 61–63 (callbacks 0x0800760D), so the
new shadow uses first-free tail slot **60**, not a fixed 62. The Lua probe checks
first-free against pre-frame occupancy. The port's cleared effect-pool test obtains
62 because it models the player arrow at 63 but does not yet represent every native
field/weather sprite. These different pool baselines are not a full allocation
trace match.

The native shadow is alive in frames 1–15, uses subpriority 148, palette slot 0
and black palette entry 15, and follows player main x/y with +12 vertical offset.
The player arc rises separately in y2. Frame 16 clears hasShadow and destroys the
shadow; frames 16–20 stay stopped. The held action's high arc is original ROM data.
The medium mask has 64 opaque pixels. At frame 1 the sprite's tile-copy request is
queued and VRAM still contains zeros; frame 2, after the next VBlank, supplies the
64 native tile-order bytes. The verifier independently converts their two-tile
layout and low-first GBA nibbles to the port's linear high-first format, comparing
every pixel with the PNG extraction.

Reproduce:

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu \
python3 tools/compare/verify_field_shadow_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-shadow-native
python3 scripts/extract_field_shadows.py /tmp/open-pokefirered-audit-reference --check
```

The runtime tests cover mask pixels/ground position, both graphics heights,
allocation failure/flag persistence, grass suppression, owner hiding/removal,
concurrent player/NPC jumps, camera jump isolation and setobjectxy resetting
hasShadow during an interrupted jump. They do not prove exact
absolute Game-frame equivalence with this controlled CPU request, every field
sprite callback phase, dynamic palette contents or stable OAM ordering across
frames. Those remain part of the full recreation work.


## Shadow callback ordering

`field_shadow_order_probe.lua` requests original NPC held action JUMP_RIGHT
(0x51). The late case retains owner sprite 1 and shadow 60. The early case copies
all 68 bytes of the owner sprite into dummy reservation 61 before frame 4, updates
ObjectEvent.spriteId and clears old sprite inUse. The same native movement callback
continues; the shadow callback, ROM, movement table and action are unchanged.
This is controlled RAM relocation, not an ordinary allocation/destruction event.

Both 21-row timelines have identical owner x/y/y2 and hasShadow. From frame 4,
early shadow 60 reads the state before owner 61's callback: one pixel behind, and
still alive in frame 16 even though the owner cleared hasShadow that frame. It dies
in frame 17. Late shadow 60 reads updated owner 1 and dies in frame 16.

- late-order.csv SHA-256: `2be7b9d3e2ff508159d2b7954f070c492bff75dd5eb4bc690725ddae48eacf04`
- early-order.csv SHA-256: `aa54043e3628d664c98e647ff30ada56f150e292271ee116abb4347f0bbb9de3`

```sh
LD_LIBRARY_PATH=/tmp/pokefirered-rom-tools/unpack/usr/lib/x86_64-linux-gnu python3 tools/compare/verify_field_shadow_order_rom.py   --rom ../assets/recreation-oracle-resumed/rom.gba   --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1   --output ../assets/recreation-shadow-order-native
```

The Game comparison drives the same movement executor directly (without the
ScriptMovement driver's scheduling delay), comparing all twenty native callback
samples with normalized pixel origins. Sprite IDs differ because pool baselines
differ; the ordering relation matches. The native trace exposed the executor's
arc indexing error: a one-based elapsed counter was used as the zero-based native
sTimer index. Scripted and ledge jumps now use elapsed minus one when sampling the
arc; the data table API remains zero-based.

Runtime snapshots before object movement select earlier/later shadow readings
using actual sprite IDs, including flag/terrain state and newly created effects
behind the callback cursor. This fixes sampling and the landing boundary. It is
not yet a unified AnimateSprites scheduler: effect release still occurs in the
existing effect pass, so allocator interleaving, newly reused IDs, tasks/script
phases, other effects, pixel resource transfers and full camera integration remain.


## Actual callback execution and slot reuse

The `reuse` native case preserves the early trace through frame 16. Before frame
17 it requests a second original held JUMP_RIGHT on owner sprite 61. Shadow 60
executes first, sees hasShadow cleared by the prior landing, destroys itself and
releases its resources. Owner 61 then begins the new jump and reallocates shadow
60. The array cursor has passed 60, so the new sprite retains creation x/y `(0,0)`
through that frame; its next callback samples frame 17 owner coordinates.

reuse-order.csv SHA-256:
`6e00144e4fb306382b33d67af70d941366f490fbfe90819083d8e69aa3c714a3`.

The verifier checks both prior timelines unchanged, the reuse trace's first 17
rows identical to early, literal creation origin and the following before-owner
pixel samples. Recording adds missing fixtures only and strictly verifies existing
ones; it never overwrites an existing oracle. The normal reproduction command
above now verifies all three cases.

Game's movement-driven object callbacks and their associated shadows now execute
in live ascending sprite-ID order, instead of executing the movement Vec first and
sampling shadows afterward. Destroying an early shadow releases its slot before a
later object allocation. A synthetic runtime test also reverses task Vec order,
uses two objects and checks the freed slot is reused and its replacement does not
execute twice. The native comparison now drives this actual callback pass; the
continuous second jump uses a bound ScriptMovement task so the next held action
begins on the frame following landing.

Cached shadow x/y now represent the actual shadow sprite centre, not linked owner
main coordinates. This is necessary to preserve literal `(0,0)` before the first
callback; callback geometry and drawing apply the stored vertical offset once.

The pass migration is still incomplete: free player movement, ledges, ordinary
NPC AI, grass/dust and the camera helper remain in their old update phases. Their
shadow fallback still uses before/after snapshots. This is not full absolute-frame
ScriptContext/Task/AnimateSprites equivalence or a complete pool/tile/OAM system.
