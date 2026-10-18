# Conversion2 native image/affine callback reference

Pinned original: `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
This independent host-C attachment joins the original Conversion2 particle
callbacks with the complete original image and affine sprite animation flow.
It contains eight cases: native actor IDs0..3 with declared wait60 or135.
The 4,200 snapshots are C outputs, not expectations calculated from Rust.

```sh
python3 reproduce.py
python3 reproduce.py --reference /tmp/open-pokefirered-audit-reference
```

Normal O0/O2 GNU C11 compilation and execution must both exit0 with identical
trace bytes. The runner is self-contained and needs no checkout/ROM/network;
`--reference` optionally verifies the 47 literal function bodies against the
pinned original. No Cargo, game edits, saves, browser QA or deployment occurs.

## Executed original functions and ordering

The full literal `AnimateSprites` loops the original64 sprite slots. Its actual
callback executes before its image/affine update; a transparent call alias for
`AnimateSprite` adds snapshots immediately before and after invoking the full
literal `AnimateSprite`. The observer does not modify sprite fields, add ticks,
draw random values, or change the native callback order. Inactive sprites stay
inactive and are skipped by the original loop. On destruction the original
inUse check prevents another image/affine call.

The complete original BeginAnim/ContinueAnim/frame/end/delay and jump/loop
helpers and their dispatch tables are retained. The actual Conversion2 image
table is frames0,1,2,3 each duration5 then END. Complete original affine
Begin/Continue/frame/end/delay/restart/reset/GetFrame/ApplyAbsolute/ApplyRelative,
ConvertScaleParam and CopyOamMatrix execute against the actual original
Conversion affine table: absolute512/512 rotation0 duration0 then END.

The existing 13 original callback bodies are also retained (including unused
AlphaBlend/task bodies); this fixture actually runs Conversion2 init/wait,
linear translation, callback storage/restore and DestroyAnimSprite. AlphaBlend
is not run here; the sibling callback fixture already covers it. Pixel output,
full animation script VM, GPU blending and actual OAM resource allocation are
outside this fixture's scope.

## Observed results

Created sprites are an admitted template-bound state: one in-use sheet sprite
in native slot0, image/affine Beginning flags true, animation0, sheet tile base100,
affine matrix0, affine-double/object-blend 8x8, unanchored. Creation/allocator and
VRAM loading are not executed. The original OAM declaration is provided separately.

Frame1's original init callback sets imagePaused=true. BeginAnim still loads
frame0 and delay4, and BeginAffineAnim immediately sets scale512/512. The original
scale conversion produces128/128 and the bounded BIOS leaf produces matrix
[128,0,0,128]. On frame2 affine END becomes true even while the image remains
paused; the original engine can revisit the affine END and update that same
matrix on later calls.

For waits60/135, the original wait callback unpauses on frame62/137. The
AfterCallbackBeforeImage snapshot still has imageDelay4, and the same original
image call reduces it to3. Thereafter frames1/2/3 use five calls each. Image END
first appears after image processing on frame81/156, with cmd index restored3.
The original translation callback eventually installs Destroy; destruction
occurs on frame94/169, frees the admitted matrix once, decrements visual count
to0, and skips the image callback on that final loop.

These are real original host-C results for the admitted state; they are not
claims about a complete battle's global creation-frame numbering.

## Explicit leaves and ABI limits

* Native OamData, full Sprite declaration, AnimCmd, AffineAnimCmd, AffineAnimState
  and OamMatrix declarations are retained. Host pointers are64-bit, so comments
  describing original GBA offsets do not establish host/GBA binary ABI equality.
* Literal callback storage splits a u32 function pointer into data6/7. Normal
  `-fno-pie -no-pie` compilation plus a runtime address-domain assertion admits
  the one actual DestroyAnimSprite callback below UINT32_MAX. This is a bounded
  host pointer-domain admission, not a general GBA pointer decoder. Raw host
  pointer words are excluded from traces; callback identities are named.
* The BIOS ObjAffineSet leaf accepts only count1/stride2/rotation0 with the
  actual converted C2 input128/128. It records exact zero-rotation matrix
  [128,0,0,128]. No general BIOS rotation, trigonometry, rounding or GPU claim.
* Four fixed coordinate rows are explicit input geometry, not original species
  picture-offset calculations. GetBattlerSide uses the admitted native ID side.
* FreeSpriteOamMatrix records one free; DestroySprite clears inUse. The actual
  matrix allocator, image/VRAM copies and full destruction/resource bank are
  not executed. Non-sheet image copy and anchored-sprite branches abort if used.
* Task/GPU leaves are present only so the unused complete original task bodies
  compile. AlphaBlend is not executed by this main. No Random function is used.

`functions.json` records signature-through-closing-brace SHA256 spans of all47
complete original bodies. `compiled-original-functions.c` has the same bodies
plus the transparent AnimateSprites call alias; it does not rewrite those bodies.
`original-types.h`, `original-tables.h` and `original-oam-template.c` retain the
original relevant declarations and data. All host leaves and orchestration are
visible in `oracle.c`/`driver.c`, outside the literal body classification.
