# Original ball graphics fixture

This fixture executes the complete, literal `LoadBallGfx` function from
pret/pokefirered commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`, with
its original ball enum and sheet/palette tables. `provenance.json` pins those
sources and all 13 source PNGs. The converter is not used to produce the
expected images.

The host harness supplies explicitly declared leaves: PNGs encoded as GBA
4bpp tiles/RGB5 palettes, a tagged sheet allocation starting at tile 5, palette
loading, and an immediate copy of already decoded open-shell bytes in place
of LZ decompression. It does not emulate VRAM latency, sprite animation, OAM,
the hardware ABI, or the complete capture sequence.

Each of 12 ball kinds is loaded cold and then warm, at both `-O0` and `-O2`.
The harness checks resource-load counts and exact cold/warm/optimization
agreement. The resulting 36 RGBA frames are checked by the Rust data tests.
The shared open-shell indices use each ball's own palette. Dive, Luxury and
Premier retain their original third-frame art; Timer still receives the
shared indices despite having a nonempty source third frame.

Run from any directory, with Python, Pillow and a C compiler available:

```sh
python3 /path/to/ball-open-native/reproduce.py --output /new/output/directory
```

To additionally verify literals and resources against the pinned checkout:

```sh
python3 /path/to/ball-open-native/reproduce.py \
  --reference /path/to/pret-pokefirered --output /another/new/output/directory
```

Both modes assert the generated images equal the checked-in expected images.
Portable mode uses the frozen decoded resources; it does not independently
verify a reference checkout. Generated executables and temporary output stay
outside this fixture.
