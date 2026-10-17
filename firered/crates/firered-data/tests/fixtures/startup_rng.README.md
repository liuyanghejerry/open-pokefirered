# Startup RNG oracle fixtures

Generated from the user-provided BPRE rev0 ROM (SHA1
`41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`) by
`tools/compare/verify_startup_rng_rom.py ROM.gba output.json`, using Unicorn
ARM Thumb execution of the actual ROM routines:

- `08000564`: SeedRngAndSetTrainerId, calling SeedRng at `08044ee8`.
- `08054928`: InitPlayerTrainerId, calling Random at `08044ec8`.
- `08131754`: GetDefaultName.

`startup_rng.bin` contains 65,536 rows in timer-value order, each two little
endian u32 values: the RNG state and full trainer ID after the two routines.
For each case the virtual timer low register is supplied explicitly, control
is `0x80`, and RNG initially `0xdeadbeef`; the CPU run verifies exact reseeding,
stopped timer control, generated ID low storage, and final identity arithmetic.
Generate binary rows with `struct.pack('<II', state, id)` from JSON `samples`.

`startup_names.json` is the output `names` array: 38 real ROM calls, both genders
and every Random()%19 result. It includes raw input/output RNG states and decoded
names. The routine performs its real Random call, division and string copy.

These fixtures prove arithmetic/control flow and name-table contents. They do
not prove hardware timer progression, real VBlank ordering, boot-clock alignment,
or the live game's seed/identity handoff. The ID fixture calls initialization
immediately after reseeding with no intervening VBlank. Integration must preserve
the actual shared stream and supply its state at the real initialization callback.
