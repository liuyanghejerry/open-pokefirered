# Linked resource previews

Map relationship panels now show resource cards with pixel-editor navigation and content-record navigation. Read-only resource resolution includes pending species, item and pixel bundles, validates referenced revisions, removes deleted bindings, and uses the effective species front for trainer parties, trades, encounters and prizes. Hidden items use the effective item art. Related form edits and undo refresh previews; response ordering prevents old requests overwriting newer state. Draft identities use stable resource names.

Evidence:
- `backend.log`: nine initial resource tests.
- `backend-expanded.log`: six final overlay tests, including trade/encounter/prize/hidden-item pixels and stale species/item rejection.
- `browser-final/report.json`: field change/undo, deliberately delayed response ordering, opening the linked pixel sprite, palette refinement, workspace save and reload. Source assets unchanged.
- `browser-final/saved-art.png`: inspected map relationship panel with distinct fixture colors. These solid sprites are test data, not final game art.
- `runtime-verified/report.json`: exact submitted workspace compiles; all portrait/species/item/OW pixels match preview, and the NPC starts the correct trainer battle.
- `payload-equivalence.json`: runtime input equals final browser submission.
- `current-build/report.json`: live local Studio build and embedded game keyboard/refresh smoke.

The earlier `runtime/test.log` failure was a test-only wrong Rgba import; the fixture now uses the actual engine type. No formal game content or user saves were modified. This stage does not claim whole-game editing is complete.
