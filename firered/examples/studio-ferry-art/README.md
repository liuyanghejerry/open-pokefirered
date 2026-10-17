# Editable Seagallop artwork

The boat (64×40), four source wake frames (32×32 each), and the sea bank (48 tiles, one palette, two 32×32 layouts) now use Studio bindings. Whole-frame copying retains original indexed pixels and palette roles. Boat and wake palettes bind independently; native fallback remains. The crossing uses the first three wake source frames; the fourth is retained rather than silently discarded.

The native water map uses palette bank 4 for the single extracted water palette. Copying normalizes that bank to editor bank zero while retaining tile IDs and flips. This is a representation conversion, not a second water palette. Pixel index zero is opaque in this background. Both layout canvases expose all 32×32 cells; image/source edits do not change destinations or speed.

The harbor script previously left the field fade fully black across the crossing and destination. The scene now starts a fresh field fade-in, fades out on departure from the crossing, and fades in the destination. Full-game verification compares the actual scripted midpoint against the independently composed saved frame and asserts visible arrival.

The crossing renderer now honors background tile flips and the complete six-pixel scroll step, and mirrors each entire boat/wake sprite rather than each tile separately.

## Reproduce

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_ferry_art.py --output firered/examples/studio-ferry-art/ai-recheck
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --ferry-art-plan firered/examples/studio-ferry-art/ai-v2/result.json --output firered/examples/studio-ferry-art/runtime-recheck
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_ferry_art_browser.cjs
```

Use new assistant/runtime output directories. `ai-v2` records the actual Codex eleven-operation proposal saved unchanged in isolated assets: three copy/recolor/bind groups and two directional layout edits. The initial attempt exposed missing native bank translation and is retained as failure evidence.

Independent expected frames are composed from saved indexed art and layouts in Python, including both sea directions, all flip axes, sub-tile scrolling, wake spawn order, whole-sprite mirroring and clipping. Runtime verification additionally drives the native harbor sailor script through destination selection, crossing and arrival. Browser saves are mocked and Python-validated; copy APIs, layout interaction and reload canvas pixels are real. No source-art overwrite, deployment or user save changes.
