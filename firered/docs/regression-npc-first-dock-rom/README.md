# Original NPC first movement callback

`npc_first_dock_cpu.c` executes unpatched BPRE rev0 sprite wrappers from
`sMovementTypeCallbacks` at `0x0839fbc8`. It restores the protected Pallet
outdoor state for each case, uses physical ObjectEvent slot 3 and Sprite 10,
preserves graphics/map buffers, and resets their movement state. The selected
object is not a sight trainer. Quest Log playback and CPU interrupts are
disabled. A hook at original `Random` (`0x08044ec8`) counts business calls;
every recorded RNG value is independently checked against the native LCG.
There is no VBlank RNG advance in this controlled callback fixture.

Eight movement types, four seeds and three initial modes give 96 cases.
Modes are immediately runnable, frozen for eight callbacks, and completed
held FACE_DOWN retained for eight callbacks. The latter retains both native
heldActive and heldFinished until explicit removal. Each case records frame
zero and 160 callbacks, for 15,456 rows. Freeze and retained held movement
consume no ordinary movement delay/direction draws. After release, their RNG,
movement state, delay and facing match the runnable case shifted by eight
callbacks. The original ROM and state hashes are checked before and after
verification; emulator ROM/save sidecars live in a temporary private copy.

| Movement family | First runnable callback | Next callback |
| --- | --- | --- |
| LOOK_AROUND / FACE_DOWN_AND_UP | One Random; Medium delay | First decrement |
| FACE_UP_AND_LEFT | One Random; Short delay | First decrement |
| WANDER_AROUND / vertical / horizontal | One Random; Medium minus one | Next decrement |
| ROTATE_COUNTERCLOCKWISE | No Random; delay 48 | First decrement |
| FACE_DOWN | No Random; no delay | No Random |

With seed zero, the first Random is state 24691 and the first Medium/Short
delay is 32. LOOK_AROUND first draws at callback 1 and first turns at callback
33; a wanderer stores 31 at callback 1 and first picks at callback 32. Rotation
sets 48 at callback 1. This distinguishes initial callback execution from
pre-drawing delays at map creation: the former Game adapter pre-drew and
therefore started its countdown one callback early.

The fixed trace SHA256 is
`b71307d5fe1700a2c9ac952c65a5aaefc0287a741e35f91d0b0123e0f8c5814c`.
The verifier compiles the current probe, repeats the complete matrix and
compares every trace byte with the fixed fixture. It also checks first-draw
tables, blocking modes and each row's counted LCG calls. It has no fixture
update path.

```sh
python3 firered/tools/compare/verify_npc_first_dock_rom.py \
  --rom assets/recreation-naming-return/rom/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-npc-first-dock-rom/accepted
```

This is controlled original CPU evidence, not natural sprite ordering,
map creation, trainer sight, accepted autonomous walking or end-to-end field
scheduler acceptance. The retained checkpoint geometry causes the measured
wander direction attempts to be refused. It does not prove Game's current
private NPC stream correct. The original probe itself provides no native/Web
build or visual acceptance.

## Deferred Game initialization

Game now marks a fresh NPC's first dock pending and executes it only in the
unfrozen ordinary movement branch, after the held-movement guard. A completed
held action keeps the pending state until explicitly cleared. Map creation,
addobject, camera spawning and Continue do not draw delays. Return-to-field
sprite recreation discards the old partial action, starts at the retained
logical coordinate, clears held movement and marks initialization pending.
The initial face is recorded in Quest Log when its native action executes.

The integration compares frame zero through ten of all 96 original cases
(1,056 rows), including every seeded RNG state and delay. This is initial
callback integration coverage; it does not compare all 160 original callbacks
against Game. A second regression drives addobject, completed held face,
clear, sprite rebuild and freeze/unfreeze. Existing trainer and wander tests
now distinguish an initial delay draw from a turn/pick. Rotation still spends
no random draw, and walk loops still start their step on the first callback.

Final full app regression: 2,537 passed, zero failed, 11 ignored. Linux build
and Web wasm check passed. A private v57 checkpoint copy verified lobby idle
movement, 180 frozen menu callbacks, resumption, save and new-process load;
four native screenshots were inspected. This does not claim natural arrival,
complete renderer fidelity or browser visual acceptance.
Artifacts: `assets/recreation-npc-deferred-init`.

## Shared NPC Random

Game has removed the separate `npc_rng` member. Initial docks, subsequent
docks, facing and wander direction use the same field `rng` as VBlank,
scripts and wild creation. Ordinary NPC callbacks run in ascending allocated
Sprite ID, as original `AnimateSprites` does, rather than template-vector
order. Objects without an allocated sprite do not run an AI callback.

A regression deactivates two real Pallet objects and adds them back in reverse
order. Their template-vector handles keep their original order, while their
new Sprite IDs reverse the callback order. One actual update consumes one
VBlank and two original initial-dock draws in Sprite order. The script helper
then executes Random alongside four VBlanks on the same stream; freezing both
NPCs leaves only VBlank. Initial callback coverage still compares all 1,056
original rows, now directly against the shared field stream.

Individual movement-table regressions freeze unrelated NPC callbacks while
retaining their slot identities and collision occupancy. Multi-object order,
shared script calls and frozen/live idle use separate integration coverage.
The Rock Smash rejected-encounter regression includes the five first NPC
docks after the script helper's release, in addition to the two slot/level
draws. Its final raw RNG is checked after all seven business calls and four
VBlanks. Enemy creation and accepted transition still match the previous
85-draw original oracle. The grass-depth test observes action issuance rather
than direction-dependent floor rounding of an interpolating sprite.

This removes NPC stream isolation; it does not claim complete original frame
phase, all effect callbacks, BattleScene's separate RNG, script Random bound
semantics or full scheduler parity. Further evidence is under
`assets/recreation-npc-shared-rng`.

Final shared-stream checks: full app 2,538 passed, zero failed, 11 ignored
(192.90s); Linux build and Web wasm check passed. On the final native binary,
a private checkpoint lobby run consumed 168 shared draws through 160 idle
updates (160 VBlank + eight NPC calls). An open menu consumed exactly 180
shared draws through 180 updates, with all NPC positions/facings frozen.
Save/new-process load passed; the four final PNGs match the inspected earlier
run byte for byte. Source checkpoints were unchanged. Golden state changes
are limited to rng/rng_calls and 14 sight NPC records; every other state field
and the old framebuffer hashes were preserved. These state-only goldens do
not provide visual original-game acceptance.
