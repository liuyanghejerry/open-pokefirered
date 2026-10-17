# Unified manual save acknowledgements

The Studio API wrapper now normalizes successful shared-batch, record, map, pixel-asset, region and world-map save responses into one acknowledgement path. It snapshots submitted payloads, removes only unchanged drafts, rebases newer edits and live forms, and reports canonical resource identities to the assistant. Batch save retains original storage keys for numeric deletion aliases. Non-save POST requests are not copied again.

The assistant persists which proposal targets have already been saved. Partial saving hides whole-group apply/undo, survives reload, and the assistant save button submits only remaining targets. Completed groups clear their job/recovery metadata without cancelling a newer job. Pixel direct save compares against the submitted snapshot rather than the subsequently mutated bundle; inactive editor caches do not overwrite saved snapshots.

Evidence:
- `component-final/report.json`: acknowledgement lifecycle plus partial save/reload and remaining-only callback submission, using real frontend modules and mock transport.
- `browser-complete/report.json`: real isolated Studio with typed-tool proposal/AI transport fixture: manually save the custom pixel bundle, refresh partial group, manually save player region, then manually save the native POTION record through its numeric editor entry. The complete proposal/job clears, world name and item price persist. Concurrent palette changes persist through direct save/reload/retry; final palette read from backend. Screenshot visually inspected.
- `browser-cache/report.json`: preceding two-target workflow with a preloaded region cache.
- `ack-regression/report.json`: preceding delayed-refresh/rejected-save/shared save/main+related typing regression.
- `identity-regression/report.json`: actual prior Codex base scene, numeric retirement alias/display-name collision/undo and unrelated native edit retention.
- `current-build/report.json`: current local Studio/embedded game keyboard and refresh smoke.

No new model request or engine change; generated proposal transport is deterministic and the tests write only owned temporary content. Earlier browser diagnostics used a wrong selector (`px-bundle` instead of `px-bundles`), now corrected. The first plan attempted to rename the world via generic record.patch; schema validation correctly rejected the protected name, and the accepted plan uses world.region.

Limits: the normalized main save endpoints are covered, not every specialized import/removal endpoint. Shared-file sibling draft revisions and lost/cross-tab acknowledgements remain separate scope. The complete browser scenario saves different source documents. Whole-game content authoring remains incomplete.
