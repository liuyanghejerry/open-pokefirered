# Map-local movement editing — backend milestone

`map_movements` is a project authoring table keyed by existing map identity.
Each value maps movement labels to ordered instruction arrays. Data remains in
`assets/movements.json` / `maps`; runtime lookup stays map-first, then common.
The shared project transaction and projected-record API support this table.
Unchanged native unsupported instructions are preserved. New/edited sequences
use the common movement validator. Newly shadowing a common label is rejected.
Removal of a referenced local label is conservatively rejected across scripts;
callers can be changed in the same transaction. No claim of fully scoped
interprocedural script reference inference is made.

`backend.log`: isolated transaction test passed: same label with different
movements on two maps persists separately; common namespace is unchanged;
referenced deletion, invalid action and nonexistent map reject without saving.

Remaining before acceptance: visual sequence management and refresh recovery,
scene draft projection of map-local overrides, AI schema usage guidance,
map rename/delete regression, and actual runtime/playtest evidence. The new
backend table alone is not considered a completed feature.

Visual management milestone: `browser.log` passes map selection, creation,
action editing/path preview, shared validation, project draft refresh recovery
and mocked final save. `editor.png` visually inspected. Common sequence editor
regression also passed (`common-regression.log`) after sharing its route preview
and action controls with the map-local editor. Unsaved scene rehearsal remains
pending; the UI currently states save/build before runtime rehearsal.

Scene rehearsal milestone: `runtime.log` tests actual differing player facing
on PalletTown/ViridianCity for the same label, common fallback, masking removed
native local labels, and rejection of unknown maps/actions. `wasm-build.log`
records the successful browser build. `scene-browser.log` exercises actual
editor projection of unsaved full map dictionaries into WASM in both maps;
`scene-pallet.png` and `scene-viridian.png` were visually inspected.

The first browser run exposed an unchanged native PalletTown sequence with
trailing data after step_end. Runtime preview now accepts only byte-for-byte
unchanged source rows via the original parsed sequence; changed rows retain
strict validation. No silent truncation or arbitrary invalid-action acceptance.

Still pending: map lifecycle regression, per-map choreography timeline resolution,
and a combined cross-map script preview (rather than two initial map choices).

Lifecycle/timeline milestone: `lifecycle.log` records actual isolated create,
rename, subsequent edit and map deletion with scoped rows migrated/removed.
`cross-map-runtime.log` executes a single script which first faces left in
PalletTown, then warps to ViridianCity and faces right using the same label.
`timeline-browser.log` checks the two map-local durations (8 vs 20 frames) and
actual WASM completion. `choreography-regression.log` passes existing multi-stage
common movement compilation, timing, source guards, undo/redo and restoration;
the test now waits for asynchronous undo/redo completion before assertions or
reload. `timeline.png` was visually inspected. The initial browser retry was
needed only because the local service had not finished restarting.

`map-lifecycle-regression.log`: all 14 MapRename/MapDelete regression tests passed.
The initial module-wide invocation also collected imported unrelated test classes;
it was explicitly interrupted and replaced with these intended named classes.
