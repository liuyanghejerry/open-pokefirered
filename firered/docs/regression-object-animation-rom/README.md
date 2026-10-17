# Native object sprite animation clock

This is a controlled BPRE rev0 CPU oracle, not a natural field/playthrough or
pixel comparison. ROM and input state are read-only. The probe reloads the state
per case, constructs an isolated usingSheet Sprite and raw AnimCmd programs in
RAM, masks IRQ during each function call, and executes original Thumb code:

- `AnimateSprite`: `0x08007824` (dispatch to native BeginAnim/ContinueAnim)
- `StartSpriteAnim`: `0x0800838c`
- `SeekSpriteAnim`: `0x080083c0` (calls native ContinueAnim at `0x0800795c`)

Addresses were identified against this exact ROM by disassembly and checked
against the native sprite.c instruction behavior. No ROM opcode is patched.
Affine animation dispatch is disabled via its ordinary RAM global; affine-mode
flip suppression remains tested. Tile start is zero, so selected tile number
records the input image index. The cases use small image indices within its
native 10-bit OAM tile field. Sprite hFlip/vFlip flags are separate from output
OAM flip bits, which are the command bits XOR the sprite flags.

`cases.json` specifies input programs, initial fields and operations. Operations
are 0=AnimateSprite, 1=Seek, 2=Start, 3=set paused, 4=set sprite h/v flip bits,
5=set affine mode. `trace.csv` is the original CPU output, eleven cases and 264
phases. Phase zero records initial RAM; later phases record each operation.
Cases include standard cycling, paused Begin, finite and adjacent loops, End at
entry, duration zero/one/63, Seek into a loop, flip changes while paused,
affine-mode flip suppression, and Start during a live paused animation.

Reproduce from the repository root:

```sh
python3 firered/tools/compare/verify_object_animation_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-object-animation-rom-verified
```

The verifier temporarily compiles the C probe against libmGBA and copies the
ROM. Its default dependency root is `/tmp/pokefirered-rom-tools/unpack/usr`;
use `--mgba-root` for another installation. It requires the exact ROM SHA1
`41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc` and state SHA256
`c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b`,
checks both input hashes again afterwards, and compares the output byte-for-byte
with the committed fixture. It never updates the fixture.

The Rust clock test compares all ten output fields at every phase. Extraction
of all 124 native field-object programs, sixteen pointer tables, 152 graphics
bindings and eight SetStepAnim position tables is separately checked by
`extract_object_animations.py DECOMP --check`. Unused tables are retained and
absent pointer slots remain null. Step selection/inanimate gating has explicit
source-based tests; this CPU probe does not call SetStepAnim or object movement.

The clock is not yet integrated into Game object callbacks or sheet rendering.
It does not prove animation selection by real movement, picture-table alias
mapping, physical sprite order, Continue visual initialization, or full gameplay.
