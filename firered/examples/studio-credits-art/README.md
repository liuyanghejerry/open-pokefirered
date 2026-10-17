# Editable end-credit artwork

Eighteen native source groups now use screen-layer bindings: THE END, copyright, three scrolling grounds and thirteen scene images. Copying preserves every source pixel and color through multi-palette layers, including opaque sixteen-color sprites. Nonaligned sizes are padded at right/bottom; runtime crops to the original dimensions. Binding always takes the complete ordered layer list.

Player/rival sources retain their 64×384 six-pose sheets. The consumer now displays one 64×64 pose selected by scroll time, rather than drawing stacked figures. Closing PNGs are tile atlases, not cropped pictures. Two original tilemaps (see source-provenance.json) now compose full 240×160 pages; copyright precedes THE END. The native reference copyright map is blank and remains so unless edited. THE END is reconstructed from the original tilemap rather than rescaled atlas fragments.

## Reproduce

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_credits_art.py --output firered/examples/studio-credits-art/ai-recheck
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --credits-art-plan firered/examples/studio-credits-art/ai-v2/result.json --output firered/examples/studio-credits-art/runtime-recheck
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_credits_art_browser.cjs
```

Use new assistant/runtime output directories. The actual Codex 54-operation proposal is saved unchanged into isolated assets. Independent RGBA expectations are composed from the saved layers and cropped to original sizes. Runtime compares getters for all eighteen groups, eight scheduled scene groups across eight scroll times (including all six walk poses), both closing-page pixels and a full-game skip/close/return flow. Scene-art comparisons exclude separately rendered native staff glyph pixels, rather than treating text as artwork. Native credits regression verifies existing champion/roll behavior separately.

The four second-pose mon images are editable and verified at their actual getters but not newly scheduled into the eight-scene cycle. Staff text editing, arbitrary scene timing and full original-game animation parity are outside this artwork feature. Browser saves are mocked and Python-validated; native copy APIs and editing are real. No production artwork overwrite, deployment or user save edits.
