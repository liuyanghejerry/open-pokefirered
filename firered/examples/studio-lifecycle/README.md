# Ordered authored map lifecycle

`before/test.log` reproduces dropped resume and warp-condition hooks after an on-load dialogue. `backend-before.log` reproduces a proposal missing the parent of browser-only map bindings. These are red tests against the prior implementation, not accepted results.

The implementation uses one ordered pending map-hook queue for load/resume/warp-entry and the existing battle-return dispatch. Synchronous native scripts still complete in the current tick. A busy script/UI defers later hooks; map changes discard pending old-map work. Typed pending dependencies now carry a new map from its events, encounters, settings or lifecycle binding record.

Accepted evidence:

- `backend.log`: six dependency tests, including staged map parent and unrelated-draft/rollback coverage.
- `runtime/report.json`: three manual scene tests: fresh boot, ordinary entry and leaving during dialogue.
- `ai/report.json`: actual Codex creates six lifecycle operations on manually staged map/text; unchanged proposal saved in isolation.
- `ai-runtime/report.json`: compile the unchanged actual AI proposal and execute all three scene tests.
- `browser/report.json`: full Studio review, apply/undo/reapply/group save and refresh, including the staged map and text.
- `native-entry/report.json`: eight native map-entry and save/load regressions in disposable crates.
- `current-build/report.json`: local rebuilt Studio preview, keyboard movement, checkpoint refresh and FireRed boot/FPS.

No test map, script, text or user save was written to formal source content. This stage does not establish whole-game authoring completion or exhaustive native story/battle parity.
