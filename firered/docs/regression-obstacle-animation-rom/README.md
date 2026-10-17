# Original obstacle held callback and animation timing

`trace.csv` contains 80 callbacks each for CutTree (action 0x69) and
RockSmashBreak (0x68), sampled after callback + AnimateSprite. The C probe loads
a read-only Pallet state, uses an existing field object/sprite, and controls only
RAM inputs: held action, empty callback data, inanimate bit, diagnostic usingSheet
mode and an animation pointer table. The FRAME programs point to byte-identical
original ROM data (tree 083A31A8; rock 083A3194). The eight-frame program has three
identical copies; choosing the first copy does not establish its symbolic name.
The loaded object's original callback at 080609D5 executes the normal native
held-action dispatch. AnimateSprite at 08007824 then executes native Seek,
FRAME and END behaviour. ROM opcodes are unchanged; IRQ is masked only during
direct calls. This is controlled callback execution, not a natural HM scene.

Each row records fourteen outputs: animation number, command, delay, loop,
beginning, ended, paused, picture index, OAM flips, ObjectEvent.invisible,
heldMovementFinished, callback step and blink delay. usingSheet with tile start
zero makes OAM tile index a diagnostic image index; it is not image-copy or
screen pixel validation.

| Boundary | Cut tree | Smash rock |
| --- | ---: | ---: |
| Last FRAME duration exhausted | 24 | 32 |
| AnimateSprite executes END | 25 | 33 |
| Callback observes END, sets delay32 | 26 | 34 |
| First visibility toggle | 27 | 35 |
| Last toggle, forced invisible, step3 | 58 | 66 |
| Next callback finishes held action | 59 | 67 |

The END observation callback does not also toggle visibility. The last blink
callback does not finish the action. MovementAction_Finish leaves animPaused
false; subsequent ScriptMovement StepEnd/freeze is a separate operation.

Reproduce without updating fixtures:

```sh
python3 firered/tools/compare/verify_obstacle_animation_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-obstacle-clock-rom-verified
```

The verifier compiles against `/tmp/pokefirered-rom-tools/unpack/usr`, runs an
isolated ROM copy, verifies protected input hashes, compares the fixture strictly
and checks independent boundary assertions. Trace SHA256:
`a30cd17ba3f832d24d172c433adb6a3529f1551a814a1c9465d5a1226c6c6911`.
Game's `native_obstacle_clock_matches_original_callback_and_animation_cpu`
compares every output before field-controller cleanup. The actual original Cut
script is tested separately through ordinary Game updates, including StepEnd.
Player/camera clocks, complete physical scheduling, all-story continuous
acceptance and other object-state gaps remain outside this fixture's scope.
