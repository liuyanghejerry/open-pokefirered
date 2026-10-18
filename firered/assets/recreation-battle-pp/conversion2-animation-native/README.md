# Conversion 2 native animation callbacks

Pinned original: `037335f4c725d7c9aecdac87066f2002b4bd7e14`.

`python3 reproduce.py` builds 13 complete original C functions with declared
geometry/allocator/register host leaves and byte-compares all 8,545 TSV rows.
The 64 admitted entries cover four self-actor positions and every script
initial offset/delay (60..135); the separate alpha task runs through its actual
destruction. No guessed lifetime or Random model produces these expectations.
The original callback pointer pack is kept under an explicit low-address
`-no-pie` admission; this is not a claim of host/GBA pointer ABI equivalence.

The original conversion PNG, 256 imported indices and all 16 palette entries
are checked independently. The neighboring `conversion2-image-affine-native`
fixture executes the complete native image/affine callback chain and is also
reproduced by this runner when installed. Its BIOS rotation-zero affine leaf
and admitted sprite creation are explicitly bounded by its own provenance.

`move_anim/conversion2_tests.rs` compares the production callback core to this
TSV; executes the compiled image/affine and full imported Move_CONVERSION_2 VM
with native Main-CB1/CB2 ordering; and compares actual sprite framebuffer pixels
against the original indexed material with the native 128 inverse matrix,
16x16 AffineDouble canvas and alpha coefficients. That bounded software raster
comparison is distinct from the C state traces. Neither claims original GBA
whole-scene raster equality, full battle-script/PP/MoveEnd fidelity, allocation
failure semantics, or actual Native/Web gameplay acceptance.
