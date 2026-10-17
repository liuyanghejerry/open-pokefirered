# Dynamic NPC graphics authoring

Runtime and AI schema already supported sixteen OBJ_EVENT_GFX_VAR_0..F slots,
but the shared graphics list omitted them, preventing newly authored dynamic NPCs.
The list now includes all sixteen slots, so forms, validation and AI share the
runtime contract. Invalid slots such as10/16/lowercasef remain rejected.

The inspector reports supported dynamic references as dynamic_graphics warnings
with the controlling VAR_OBJ_GFX_ID variable, not missing resources. The saved
project still has0 errors/264 warnings;44 previously generic unresolved-graphics
warnings now have a precise dynamic explanation (project.json). No warning was
silently discarded and no initial appearance is guessed from the static map.

- tests.log:11 integrity tests passed, including new dynamic event validation.
- runtime.log: existing native variable-driven Deoxys graphics regression passed.
- browser.log/editor.png: choose slotF from shared list, see variable help, stage,
  validate, inspect and reload. No content-save requests; screenshot inspected.
- persisted/report.json: handwritten content.batch fixture saved/built in isolation;
  actual NPC interaction sets slotF toYOUNGSTER, live NPC sprite changes, save/reload
  preserves it. Source assets unchanged; final screenshot inspected.

Fixture proposal is handwritten, not a real model output. Map thumbnails do not
execute these variables/scripts; verify dynamic appearances in running scenes.
