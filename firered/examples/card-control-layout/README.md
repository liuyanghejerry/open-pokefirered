# Trainer-card control layout verification

Twelve optional `card_positions` groups support numeric editing, bounded dragging,
undo/redo, shared project validation and runtime rendering. Missing coordinates
retain native defaults. This fixture moves front/back names and the portrait only.

- `backend.log`: three card-layout tests pass, including legacy records and bounds.
- `runtime.log`: ten native trainer-card tests pass; component movements change only their old/new pixel bounds.
- `browser.log`, `editor.png`: manual inputs, drag, undo/redo, project staging and reload pass with pending pixel assets.
- `scene-browser.log`, `built-*.png`, `draft-*.png`: actual WASM front/back comparison passes; unrelated pixels unchanged; no source saves or player storage changes.
- `persisted/report.json`: isolated proposal validation, save, native build, normal menu opening/flipping, reload and reopening pass; source assets unchanged.
- `persisted/scenario-036.png`: reopened card visually inspected with the shifted name and portrait.

`proposal.json` is a handwritten verification fixture, not model output. The vivid
magenta browser asset and coordinate shifts exercise editing and are not a final
card design. AI can use the shared content.batch schema; an actual model-generated
position-edit task has not yet been accepted. Badge/star/photo/sticker positioning
is not provided by these twelve groups. This does not establish complete game editing.
