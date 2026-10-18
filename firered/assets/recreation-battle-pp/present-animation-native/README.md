# Present animation callback evidence

Reference: `pret/pokefirered` `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
Run `python3 /absolute/path/to/present-animation-native/reproduce.py` with
Python 3 and `cc`; no ROM, checkout, network, Cargo or repository writes.

The 3,834-row trace executes literal original query, bag-path and healing
particle callbacks, the original image-animation commands, sine table and
sprite-position helpers across twelve admitted coordinate/side pairs. It
includes the actual affine-animation restart request. Affine interpolation,
matrix allocation, OAM/VRAM drawing and audible sound are outside this C
experiment; the script entries are retained separately. Runtime VM tests
independently check both script branches and their sound-request chain.

Each native function/table hash and host leaf is declared in `functions.json`
and `provenance.json`. This is callback evidence, not a complete natural battle.
