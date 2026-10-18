# Native action followups 002: independent original C evidence

Original source is pinned to `pret/pokefirered` commit
`037335f4c725d7c9aecdac87066f2002b4bd7e14` (BPRE rev0). This directory
contains six independently scoped experiments, not a replacement battle engine.
It requires Python 3 and a GNU-compatible C compiler. It does not require an
upstream checkout, `/tmp`, ROM, save file, Rust binary, Cargo, or network access.

From the repository root, reproduce every module into a fresh external directory:

```sh
python3 firered/assets/recreation-battle-pp/native-action-followups-002/reproduce.py --output /absolute/fresh/output
```

The output contains actual compiler logs, binaries, traces and a receipt. The
wrapper verifies the entire fixture inventory before compiling; trace checks
compare actual C output byte for byte with the preserved C-generated rows. They
do not compute a second hand-written rules model or take Rust output as a golden.

- `original-commands/` is the previously frozen, unchanged 72-file self-contained
  package. Its 24 called-selection rows and 234 command-prefix rows retain their
  original hashes. Read its README and provenance for every full original body,
  line range, source hash, compiled/source-only distinction, adapter and admitted
  intermediate state. It actually executes controller-selected physical slots,
  Metronome selection/target LCG, native command PP, selected move-end history,
  and healing command prefixes. Complete prior turns, all script phases, accuracy,
  damage, end-turn effects and all animation callbacks are not executed there.
- `single-animation-rng/` is a separate four-row literal-C experiment. It executes
  the complete named Wish parent/step and child initializer, Morning Sun GreenStar
  initializer and original LCG. The source-derived 15 Morning Sun parent calls
  are supplied by the host; the full animation VM, GreenStar children/step
  callbacks, visual coordinates and rendering are not executed. The exact
  boundaries are in `provenance.json`. Its RNG counts belong to this animation
  experiment and must not be merged into the command-prefix RNG claims.

- `single-green-star-lifecycle/` adds a separate 78-row experiment executing the
  complete original GreenStar initializer, both step callbacks, child callback
  and LCG. The host dispatches those callbacks once per loop and supplies fixed
  coordinates (120,80); it does not execute the original animation VM, its frame
  scheduling, OAM rendering or complete battle state. It observes the two
  staggered children, hiding, child completion and the original parent join/free
  barrier. This attachment does not alter either earlier module's trace.

- `replay-handoff/` independently executes native Coat/Snatch setup, Metronome
  chooser, interception, original script PP, target/stack return and positive
  stat-change commands. Its 37 rows include the original Pressure extra-PP leaf.
  Two action entries and a FollowMe return state are explicitly admitted; the host
  directly invokes commands in original script order, omitting text/pause/visual
  opcodes. It is not a full original script VM or natural prior-turn oracle.
- `baton-pass-history/` independently executes complete SwitchInClearSetData and
  Cmd_moveend at their actual Choice/UpdateLast phases, plus native caller/called
  attack prefixes and chooser. Incoming book/item or FAILED qualification are
  admitted at native entry; controller party transfer, switch qualification,
  complete script VM and other MoveEnd phases are not executed. Its 32 rows
  retain the original Chosen/Current switch-history quirks and Choice ownership.
  See each module's provenance and README for exact full-body hashes, native
  source-only scripts, host data/virtual pointer adapters and scope boundaries.

- `nature-power-prefix/` independently executes original NaturePower terrain
  selection, GetMoveTarget, called native PP, and the isolated UpdateLast phase.
  Its five rows distinguish original target draw13011 from next LCG draw12602.
  The next draw is observed via Random only; original accuracy/effect application
  is not executed. The caller physical slot2 is charged7→5 under called target3
  Pressure while unrelated called book slot0 PP11 is untouched. This admits the
  parent action entry and GRASS terrain; it does not execute a full script VM,
  natural UI/prior-turn acquisition, animation or end-turn flow.

Preserved trace hashes:

| Module | Rows | SHA256 |
| --- | ---: | --- |
| original called selection | 24 | `106edc2e92ed2f6781e21510ad6b9958867170bc8391c4a0433ee66841347cae` |
| original command prefixes | 234 | `9fae37f55f7622111078d8644dc4d6db4c8bf05f88b61ca0caeeb6463ad4ad3e` |
| independent animation RNG | 4 | `ae0b6c27ac89f93996022c422d1713f4eee07c07a22771ad7adc663235d16c16` |
| independent GreenStar callback lifetime | 78 | `c1f6b26faedc3ef21cd45bc1bcfccc0d0114fd3234845fc51f11da0026d71c5c` |
| independent Coat/Snatch command handoff | 37 | `8c1f508cc6f207523d8bc6e506585b4f3129615788304c948f37ae2d3b073c04` |
| independent switch / MoveEnd history | 32 | `b2e265a8812eebbaf45186c822c642b8ccb375cdad474c68d22a41fd9a36e4ef` |
| independent NaturePower target / caller PP | 5 | `430ba667faa7935637c1c3c1f19ac0c7890b4ebe3758f4195553540a7eabf0dd` |

The frozen `original-commands/` package still aborts on its out-of-scope
PressurePPLose leaf; its 24+234 rows and original inventory are byte-for-byte
unchanged. The newly exercised Coat/Snatch paths belong only to the independent
`replay-handoff/` module. None of these experiments should be represented as a
complete original-C battle emulator, natural full prior turn, full animation VM,
GBA ABI/heap equivalence or full end-turn execution. Source-only bodies are
preserved evidence and must not be reported as executed branches.
