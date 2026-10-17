# Editable battle ball artwork

The twelve native 16×16 ball sheets (three sequential frames each) and the shared eight-frame 8×8 particles now use Studio UI-icon bindings, with native fallback. The original capture rules and animation choreography remain in the engine.

Manual entry: Pixel assets → native source library → UI icons → search “战斗精灵球”. Copy the chosen source, refine its palette/frames, bind it, save and build. The right-side UI-icon selector provides the same copy/bind/restore controls. Removing a bound frame is rejected; unbind before changing its frame count or deleting it.

AI uses `assets.copy-ui-icons`, `assets.recolor` or pixel operations, and `assets.bind-ui-icons`, with the exact slots documented in `docs/studio-content-tools.md`. The `ai` directory records an actual Codex 39-operation proposal for all thirteen resources, saved unchanged in an isolated project. Production artwork and user saves are untouched.

## Reproduce

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_ball_art.py --output firered/examples/studio-ball-art/ai-recheck
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --ball-art-plan firered/examples/studio-ball-art/ai/result.json --output firered/examples/studio-ball-art/runtime-recheck
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_ball_art_browser.cjs
```

Use new output directories for assistant/runtime runs. The browser test needs the local Studio server; it uses real copy APIs and mocked Python-validated save responses, leaving production assets unchanged. Pixel expectations are independently composed from saved indexed frames. Runtime checks exercise the native ball/particle renderers, mirrors and white fades, and the actual Battle renderer with explicitly seeded capture-animation state. They do not claim an input-driven full capture outcome, or complete original-game animation parity.
