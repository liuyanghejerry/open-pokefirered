# FireRed jump landing selection, animation and art

Evidence uses unmodified English BPRE SHA1
`41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc` and the protected Pallet outdoor
savestate SHA256 `c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b`.
The verifier compiles the maintained C probe, copies the ROM privately, reads the
savestate without writing it, and compares immutable fixtures. It has no fixture
update option.

## Original CPU fixtures

- `selection.csv`: 256 current-metatile behavior bytes × landing flag × disable
  flag = 1024 original calls to `GetGroundEffectFlags_JumpLanding` at `0x08067f2c`.
  Physical object slot 3 contains marker flags `0x80000001`, landing bit 5 and
  disable bit 25. Output starts with `0x804`; existing output bits and object
  flags remain unchanged. SHA256
  `4a2f65e53e5260e10501440b3d687f8356eca68fb315a2b35044910a88f1b085`.
- `animations.csv`: five actual template programs, 81 frames each = 405 original
  `AnimateSprite` calls/samples at `0x08007824`. The controlled sprite 60 uses
  each template's native animation/image tables. SHA256
  `fda11f7246205fee6882b4c33efb5d2c2cddc265aaae1f08e82fd4b0f3e96571`.

Independent decomp source audit: `src/event_object_movement.c` selects the first
of tall grass, long grass, puddle, surfable, shallow-flowing water, any tile.
FireRed's `MetatileBehavior_IsLongGrass` always returns FALSE; no behavior
naturally selects the long-grass effect. CPU confirms tall grass on `02/d1`,
small splash on `16/17`, big splash on `10/11/12/13/15/1a/1b/50/51/52/53/f1`,
and dust on all remaining bytes. Missing landing or disabled landing adds no
flag. This follows original native behavior bytes rather than port water tests.

The original impact templates at `083a5648/083a5698/083a583c/083a58e0/083a59a4`
all use `UpdateJumpImpactEffect` (`080dcce1`). Their programs are dust 3×8,
tall grass 4×8, big splash 4×8, small splash 3×4, long grass 4/4/8/8/8/8.
The verifier independently decodes ROM command tables and checks every image
pointer, picture size, palette tag, callback and runtime packed image byte.

## Source artwork quirk

`src/data/field_effects/field_effect_objects.h`'s long-grass image table addresses
source pictures 0,1,2,3,4,6 although `jump_long_grass.png` has six pictures.
The last ROM pointer `08399788` reads the next linked array: the first picture
of `unused_grass.png`. The maintained converter reproduces these actual ROM
bytes, including this unused effect's quirk. It neither substitutes picture 5
nor generates an empty picture. All six 16×16 runtime pictures total 768 bytes.

## Runtime scope

Ordinary/script jumps and player ledge jumps select their landing effect;
Surf's special jump and the VS SEEKER raise-hand action retain their distinct
native behavior. Tall-grass deduplication and callback birth order remain as in
the earlier grass fixtures. Impact elevation is the object's cached previous
elevation; water/dust use the owner's sprite priority, tall/long grass priority
2. Native 16×8 helper centre `(8,12)` plus OAM corner `(-8,-4)` gives draw origin
`(0,8)`; 16×16 centre `(8,8)` plus corner `(-8,-8)` gives `(0,0)`.

The movement extractor preserves both enable/disable landing commands instead
of rejecting their entire sequence. The persistent disable component owns all
16 physical slots. Retirement retains
it, reuse clears the allocated slot, map reset clears the bank, sprite-only
rebuild retains it. Save/Continue restores it before map callbacks; legacy absent
fields default false and malformed arrays are rejected. The debug RPC is read
only. This component does not imply a complete native object snapshot or
natural Quest Log recording.

These are controlled original-function probes, not proof of the complete native
field scheduler, all ground effects, or a continuous new-game story run.

Run from the worktree root:

```sh
python3 firered/tools/compare/verify_jump_landing_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-jump-landing-verified
```
