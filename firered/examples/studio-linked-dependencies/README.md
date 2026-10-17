# Linked new-content dependencies and script execution

This stage continues whole-game Studio authoring; it does not establish whole-game completion.

- `backend.log`: five dependency, unrelated draft, namespace, stale-record and rollback tests.
- `regression.log`: 17 linked-dependency / script-flow / currency tests on the final Python implementation.
- `resolver-data.log`: native compiled closure preservation plus runnable external/standard helper lookup.
- `ai/report.json`: an actual Codex request produces one `region.place` operation on a user-like staged scene; preview promotes 17 required records and saves the unchanged proposal in isolation. The staged scene is a manual fixture, not claimed as model-authored.
- `browser-accepted/report.json`: full Studio apply, undo, reapply, group save and refresh. Unrelated new item and dirty native potion remain in browser drafts and outside saved content. Screenshot waits for the native map preview.
- `runtime-final/report.json`: compile the unchanged actual AI proposal; execute native `giveitem` on entry, NPC gift and saved repeat dialogue, trainer battle with custom species/move/held item, and additional explicit cross-record call/conditional/goto and native `finditem` fixtures. A pending entry reward also verifies restored inventory is available before hooks and new dialogue survives loading.
- `native-entry-verified/report.json`: original save/load, temporary state, lab entry and map-script regressions in owned disposable crates. User save locations are never used.
- `current-build/report.json`: rebuilt local 8081 Studio preview, keyboard movement, checkpoint refresh, FireRed boot/FPS and browser error check.

Earlier `runtime*` directories retain diagnostics. They exposed missing external statement resolution and a real save-load ordering bug: fresh-map hooks started before saved flags/inventory were restored. `runtime-final` is the accepted five-test runtime result. `native-entry` is an incomplete fixture setup missing the tools include directory; the corrected fixture is `native-entry-verified`.

Typed promotion follows supported explicit fields, not arbitrary text or runtime-computed references. Existing-record edits remain explicit rather than being silently pulled into a different save group. Unsupported native closures and arbitrary engine/special-function parity are not claimed. Test scenes were saved only in disposable copies, not formal game assets.
