# Native object visibility

Uses unmodified BPRE ROM SHA1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`
and protected outdoor savestate SHA256
`c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b`.

`object_visibility_cpu.c` calls the original `UpdateObjectEventVisibility`
(`080679f8`), its offscreen helper (`08067a10`) and Sprite visibility helper
(`08067b0c`), retaining unrelated object/Sprite flag marker bits. It reads
native graphics-info pointers through `GetObjectEventGraphicsInfo` (`0805f2c8`).

- `dimensions.csv`: all 152 static native graphics entries; immutable SHA256
  `4aa35e920237fad7d06d7ed7a19a74afa9a3861a63c7cd4fecd48773914a0c00`.
- `visibility.csv`: 6 geometry classes × 26 x boundaries × 20 y boundaries ×
  coordinate-offset on/off × current ship-map on/off × object invisible on/off
  = 24,960 calls; previous offscreen alternates. Immutable SHA256
  `bc7895ad228ef36b31fbc24a2e20ee5684cea4d0e1a0283249ac0866c7417484`.

Independent source audit of `CalcWhetherObjectIsOffscreen` confirms the sprite
origin includes position, x2/y2, signed corner vector and optional global camera
offset, wrapping at 16 bits. The right/bottom edges also wrap at 16 bits.
Offscreen is x≥256, y≥176, right<−16 or bottom<−16. Only current map
SSAnne_Exterior (`0401`) and object local ID 1 extend left margin to −32;
this case does not test graphics ID or home map. Object invisible is an
independent bit. Sprite invisible is recomputed as invisible OR offscreen.

The six original dimensions include SS ANNE 128×64 (a subsprite object),
Seagallop 64×64 and Town Map 32×16. Image/OAM size cannot stand in for the
native graphics-info dimensions. `extract_object_visibility.py` reads the
maintained reference source; the verifier independently checks every generated
dimension against original CPU pointer lookup.

Game maintains offscreen in all 16 physical slots, including inactive ones.
Save/Continue retains the ObjectEvent bank separately from new live Sprite
clipping. `SpawnObjectEventOnReturnToField` and `ResetObjectEventFldEffData` do
not clear the saved offscreen bit or recompute it; the next live callback does.
Reuse clears the allocated slot; normal map reset clears the bank. Frozen
objects still receive visibility updates. Held movements sample at their actual
sprite callback; free objects continue to use the existing Game field phase.
Player clipping affects only its body; the surf blob remains an independent
Sprite. Camera objects retain their own jump y2, independently of player/camera-follow
coordinates. Game inputs follow its currently reconstructed sprite layout;
complete native Sprite/OAM corner history when dynamic graphics variables
change remains pending. This is not proof of a complete native field scheduler.

This component is only one part of the full raw native ObjectEvent owner. It
does not turn a logical-NPC snapshot into a complete Quest Log recording, or
prove continuous full-story/all-platform acceptance.

From the worktree root:

```sh
python3 firered/scripts/extract_object_visibility.py \
  --decomp /tmp/open-pokefirered-audit-reference --check
python3 firered/tools/compare/verify_object_visibility_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-object-visibility-verified
```

The verifier copies the ROM privately, reads the savestate without writing it,
checks immutable fixture hashes and does not provide a fixture-update path.
