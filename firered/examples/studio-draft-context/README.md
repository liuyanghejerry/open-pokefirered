# Pending map relationships

The relationship reader accepts browser context through POST `/api/studio/context` and the `context` CLI subcommand. Source records are overlaid read-only with stable alias checks, relevant revision checks, new-map support, and pending script/text/movement/trainer traversal. Native GET behavior is retained.

The map NPC panel can bind an existing executable object script, including browser-only new scripts, using the ordinary reversible proposal flow. The panel re-resolves pending bindings and texts. Linked pending records explicitly use the workspace save button, keeping normal atomic validation and rollback.

Evidence:
- `backend-verified.log`: eight focused current-state tests including new-map relations, edited text snapshots, stale revisions, map-property revisions and native entry/trigger/NPC/movement/trainer graph regressions.
- `browser-accepted/report.json`: actual Codex browser-only map/NPC/gift scene extended by manual new dialogue; bind new script, apply/undo/reapply, inline text edit, save workspace from panel and refresh.
- `runtime/report.json`: exact UI workspace compiled and executed; changed NPC text and save/load work, old gift script remains. `payload-equivalence.json` matches the earlier submitted runtime input with the accepted browser payload.
- `runtime/pending-cli.json`: CLI reads the pending workspace before saving without writes. `cli-native.json` reads native map relationships.
- `current-backend.json` and `current-build/report.json`: live POST metadata and local browser smoke.

Early backend diagnostics used symlinked crate/map fixtures; those paths escaped the disposable root. The corrected new tests own both directories. The broad diagnostic run had 36 source/legacy successes and three such fixture errors; the accepted focused suite reruns all four corrected new tests plus directly affected native graph cases. Browser diagnostics caught test pointer interception by the open inspector and a pre-bootstrap reload search race; accepted tests wait for the application and close the inspector before selecting the NPC again.

The base scene came from an actual Codex run in `studio-mon-gift`; this stage's refinement was manual/typed-tool work, not another model request. No formal game content or user save was changed. Static relationship fields do not evaluate arbitrary script visibility, and linked pending art/resource card previews remain a separate source-backed gap. Whole-game authoring is incomplete.
