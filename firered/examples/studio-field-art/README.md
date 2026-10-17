# Editable field-effect artwork

Eight native source groups now use Studio UI-icon bindings: grass rustles, dust, the healing ball, Center/HoF monitors, fifteen emote frames, and indoor/outdoor field-move pattern tiles. Original timing, placement and field logic remain in the engine.

The seven indexed sources preserve original 4bpp indices and all sixteen palette entries, including duplicate colors and transparent entry zero. Healing glow selects indices, so RGB deduplication would change behavior. The emote source is native RGBA. The stripe "frames" are 8×8 tile IDs, not an animation cycle; the existing native tilemap and scroll consume them.

Manual entry: Pixel assets → native source library → UI icons → search “场景特效”. Copy, refine, bind, save and build. AI uses the same `assets.copy-ui-icons`, pixel/palette operations and `assets.bind-ui-icons`. Restore the native art with `sprite:null`.

## Reproduce

From the repository root, using new output directories:

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_field_art.py --output firered/examples/studio-field-art/ai-recheck
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --field-art-plan firered/examples/studio-field-art/ai-v2/result.json --output firered/examples/studio-field-art/runtime-recheck
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_field_art_browser.cjs
```

The actual Codex proposal is saved unchanged in isolated assets. The current checker chooses an ink actually used by each source, making the palette edit visible. The compiled runtime compares saved indices, palettes, frames, glow rendering, every grass/dust/emote/monitor picture and scrolling patterns. Effect states are seeded for rendering tests; the retained NPC test also exercises actual input, dialogue and release. Native gameplay regressions verify existing effect flows separately. This does not claim an input-driven demonstration of every edited field effect, editing field-move tilemap layouts, or all game artwork.

Browser copy/preview uses the real local API; save responses are mocked and Python-validated. Production artwork and user saves are unchanged; no deployment.
