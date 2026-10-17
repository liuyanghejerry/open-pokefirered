# Committed save acknowledgement

The shared content-save path acknowledges successful writes synchronously before asynchronous catalog/form refresh: unchanged sent drafts are removed, newer local edits are retained with the returned revision, active main/related form revisions are rebased, and fully saved applied assistant proposals lose their recovery records and completed job handle. Restored late polls cannot resurrect the retired proposal. A newer running job is preserved. Failed saves retain recovery. Partial receipts do not discard unsaved proposal targets.

Evidence:
- `component-final/report.json`: real assistant module with deterministic API transport: synchronous complete acknowledgement, partial/failed receipt retention, completed-job retirement, newer-job preservation, restored late-poll exclusion.
- `recovery.log`: existing transient polling/reload/cancellation/missing-handle regression. Its harness now serves imported modules instead of returning HTML for JavaScript dependencies.
- `browser-final/report.json`: full isolated Studio with real content saves and the unchanged prior actual Codex result replayed. Rejected save retains recovery; successful save cleans state while catalog refresh is blocked; immediate reload shows saved content and no old assistant. Related-form and main-form edits during pending save survive, use the new source revision, continue after acknowledgement while view refresh is blocked, reload and save successfully. Formal source assets unchanged.
- `payload-equivalence.json`: initial scene matches the previously compiled selected-NPC AI scene. No new engine compile is claimed for later text-only refinements, which are verified through real API saves/reloads.
- `current-build/report.json`: live local Studio/embedded game smoke.

The earlier `browser` failure exposed a real stale related-editor revision written on blur after acknowledgement. Connected editor revision rebasing fixes it; `browser-verified` and final expanded browser run pass. Expected BrokenPipe diagnostics arise when intentionally refreshing during blocked view requests.

Limits: not recovery from server commits whose acknowledgement never reaches the client, not cross-tab transactions, and not every specialized editor's independent save path. Sequential partial proposal saves and all shared-file sibling drafts are not claimed fully covered. Whole-game authoring remains incomplete.
