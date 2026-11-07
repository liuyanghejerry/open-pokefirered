# Original diploma resources

`source.json` records the pinned pret/pokefirered input blobs and extracted
tiles, tilemap, palettes and native strings. Recreate or check them with:

```sh
python3 firered/tools/compare/extract_diploma.py --reference /path/to/pokefirered --check
```

`oracle/` contains two small compressed ROM traces and complete 240×160 RGB555
images, consumed by `game/diploma/tests.rs`. The oracle declares completed dex
bits and RED/KANTO or LEAF/NATIONAL, then executes the retail scene callback.
It is not evidence of ordinary save progression. Reproduce with a private BPRE
rev0 ROM, the source state identified by `oracle/source.json`, and the silent
adapter built from `tools/mgba/headless.c`:

```sh
python3 firered/tools/compare/reproduce_diploma_rom.py \
  --rom /path/to/rom.gba --state /path/to/source.ss1 \
  --mgba /path/to/mgba-headless --output /tmp/diploma-oracle
```

Inputs are hashed and left unchanged; the runner deletes its temporary ROM,
autosave, screenshots and logs. Only the compact reusable oracle is retained.
The Lua probe also supports `DIPLOMA_NAME_HEX` for separate name sampling.

The runtime suspends input sampling and main-loop clocks during synchronous
printing, while VBlank RNG and interrupt audio continue. Its seven/eight
interrupt printing budget is calibrated to these two captures. Other names
can shift an adjacent callback by one interrupt; arbitrary-name CPU phase,
all hardware resource inheritance and nonstandard door/stair returns remain
outside this oracle's fidelity claim.
