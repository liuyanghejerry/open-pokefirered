# Selected-event Codex authoring

The map inspector can open Codex with its selected event. A compact focus selector accompanies current workspace drafts; the backend re-resolves relationships before the worker starts, including live pending texts and trainers. Object selections track local_id across reordering and reject deleted/ambiguous identities. Loading another record or closing the inspector removes focus. The assistant shows its current target. Linked payloads omit resource data URLs and choices, and retain editable values/versions. Handler reads serialize with content saves.

Accepted evidence:
- `backend.log`: three final focused tests for pending graph/no-write, stable NPC reorder/deletion, and worker hydration without mutating caller context.
- `assistant-regression.log`: three existing worker/skill/provider checks.
- `actual-codex-report.json`: real CLI request from the browser with `Unsaved opening.$` in pending drafts; real Codex returns one patch to the correct linked intro.
- `browser-complete/report.json`: replays that exact actual result to finish apply/save/reload and focus-clear verification, avoiding a redundant model request. Screenshot visually inspected.
- `runtime/report.json`: exact submitted workspace compiles; refined intro executes and leads into correct linked trainer combat; all preserved resource pixels checked.
- `payload-equivalence.json`: compiled workspace equals final accepted UI submission.
- `current-build/report.json`: local live Studio/game smoke.

Earlier browser diagnostics: wrapper pointed to the prior test; replay APIRequestContext bypassed page routes; first real model run correctly produced/applied the patch but its test clicked an already closed inspector. A subsequent fast reload raced async assistant save-receipt cleanup; accepted test waits for the completed save receipt before reload. These diagnostics are not accepted full-run evidence. The initial backend runner accidentally included duplicated inherited tests (15 passing); final test class runs the three intended tests.

The solid-color scene is disposable test content, never added to formal game data. This stage does not establish arbitrary dynamic story visibility or whole-game authoring completeness. Other event groups retain their native index identity.
