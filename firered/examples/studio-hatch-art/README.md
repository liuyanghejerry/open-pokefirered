# Editable hatch and trade art

Three native source groups now bind Studio artwork: four complete 32×32 cracking-egg frames, four 8×8 shards, and the shared hatch/trade backdrop (160 tiles, four palettes, 64×32 entries). Sprite copying converts tile-major storage to whole frames without losing indices; runtime restores the native layout. Egg and shard palettes bind independently. The background copies its native message palette into bank zero, independently of the actual message window.

The layout editor shows the entire 512×256 image, including the right screen block. Drawing and picking use its actual dimensions. Background renderers now honor horizontal/vertical flip bits, previously ignored in both scenes. Native fallback is retained. Restore the art using `sprite:null` / `tiles:null`; layout overrides are effective only with the matching tile bank bound.

## Reproduce

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_hatch_art.py --output firered/examples/studio-hatch-art/ai-recheck
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --hatch-art-plan firered/examples/studio-hatch-art/ai/result.json --output firered/examples/studio-hatch-art/runtime-recheck
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_hatch_art_browser.cjs
```

Use fresh assistant/runtime output directories. The assistant proposal contains eleven actual Codex operations: copy/recolor/bind for all three resources, plus two layout edits checking all flip axes and the far corner. It is saved unchanged in an isolated project. Independent expectations are composed from saved frames, indices, palettes and the entire layout. Renderer tests seed scene state; the hatch lifecycle test additionally triggers the scene through egg steps and runs through nickname decline and return. NPC dialogue smoke checks normal input and control release. The background test draws the actual exchange renderer without actors; a complete player-driven exchange with this edited backdrop is not claimed.

Browser saves are mocked and Python-validated; native copy APIs and layout interaction are real. No production images, user saves or deployment are changed.
