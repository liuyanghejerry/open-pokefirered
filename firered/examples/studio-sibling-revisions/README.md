# Shared-source sibling revisions

Successful main save requests can carry pending record identity/revision descriptors, without pending draft values. Under the write lock, the backend snapshots supported SHA-256 table records before/after the write. Only matching original revisions whose effective editable values are unchanged receive a `rebased` receipt. Native item icon/default fields, move descriptions/default animation, species cries and trainer member held-item defaults participate; per-pass auxiliary files are cached. Unsupported composite revision/resource kinds remain conservative.

The client updates only matching current stored revisions, retains newer local values, and updates active/related form revision references. These receipts never count as saved AI targets. Actual saves still use normal validation, and stale/changed records are not automatically merged. Pixel bundles already have per-bundle revisions and require no shared-file inference.

Evidence:
- `backend-verified.log`: five final tests: native sibling and numeric alias save after rebase; changed/stale records excluded; species/move shared-source boundary; changed derived item icon excluded; invalid descriptors/failed write do not acknowledge.
- `browser-final/report.json`: real isolated content API, deterministic two-item proposal transport: manually save POTION, pending ANTIDOTE retains its exact edited data with a new revision, refresh restores partial proposal, assistant submits only ANTIDOTE and both changes persist. Source assets unchanged.
- `manual-regression/report.json`: manual pixel/world/native record saves, partial proposal recovery and in-flight pixel editing retained.
- `current-build-verified/report.json`: refreshed local server and current Studio/game keyboard/refresh smoke. The first final smoke attempt ran while the confirmed build job was still active; the same job was polled to success before rerunning.

The initial backend invocation included ten imported fixture tests (14 passing). Final isolated module runs the intended five tests. Earlier four-test evidence predates the additional derived-icon guard.

No formal game data, user saves, new model invocation or engine changes. Limits: only listed table-file SHA revisions, not arbitrary composite revisions or every specialized mutation endpoint. Lost acknowledgement and cross-tab saves remain outside this scope. Whole-game authoring is not complete.
