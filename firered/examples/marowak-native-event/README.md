# Native Marowak event migration

Tower 6F now dispatches the original trigger closure through the editable
script runner. Its battle no longer marks the scene complete at battle start.
The native instruction order and texts are unchanged; only runnable metadata
was enabled. Escape follows the native upward retreat; victory plays the
spirit dialogue/cry before setting the scene variable. Defeat aborts the run
and whites out. The branch unit test injects battle outcomes (including a
fainted player for loss); native-browser.log instead drives real input through
escape, retry, actual victory and a cleared-tile recheck.

Scope encounters use 31 IVs, Serious nature, female gender when possible. The
configured species and level remain editable, extending the original special
which hardcoded MAROWAK/30. Native MAROWAK/30 therefore retains its attributes.
The introduction pages the ghost greeting and Scope message, runs the 93-frame
mosaic transform derived from AnimTask_TransformMon, identifies the mon, then
sends out the player. Battle cry suppression avoids revealing the hidden
species. Mosaic rendering uses the port sprite anchor, not a claim of complete
frame-by-frame GBA raster identity. Teleport/Minimize sound requests are tested;
no claim of browser audibility from screenshots.

The manual saved-proposal.json changes level to 35 and adds a post-victory
variable. saved-runtime-final/report.json proves shared validation, isolated
save/build, actual-input victory, edited variable, reload and no retrigger;
source_assets_unchanged=true. This is a handwritten fixture, not a model job.
The final screenshot shows the edited level and was inspected. An earlier
saved-runtime predates the Scope text line-layout fix; use the final directory.

Tests: 8 ghost, 1 native branch matrix, 85 scene regressions, 26 authoring
services and 17 isolated scenario-tool tests. Two real WASM browser flows pass
without saving content; introduction captures were inspected, with a clipped
message caught and corrected before final captures. Current coverage.json:
0 errors, 286 warnings, 27 unconverted scripts (plus dynamic references).

Native fixed attributes/reference:
https://github.com/pret/pokefirered/blob/master/src/battle_setup.c
Reveal script and mosaic task:
https://github.com/pret/pokefirered/blob/master/data/battle_anim_scripts.s
https://github.com/pret/pokefirered/blob/master/src/battle_anim_effects_3.c

Remaining overall work includes editable ghost-art binding, the other native
script gaps, full-game requirement audit and the unconfigured ImageGen service.
