# Icefall native script activation

Reference: https://github.com/pret/pokefirered/blob/master/src/field_tasks.c ; constants from include/constants/metatile_labels.h, metatile_behaviors.h and field_tasks.h.

Implemented STEP_CB_ICE and STEP_CB_DUMMY only. ICE observes position changes, records the native nine FLAG_TEMP_1..9 positions, waits four countdown ticks before replacing thin/cracked ice with 0x35A/0x35B, retains elevation, plays the native sound, and raises VAR_TEMP_1 for the native fall script. SetIcefallCaveCrackedIceMetatiles restores visited native positions. Map entry clears transient step state; unsupported callback IDs are rejected by authoring/extraction/preview. The Three Icefall 1F callbacks are runnable and bypass the broader FourIsland handwritten-map exclusion. Player set_invisible/set_visible movement now actually affects the player and resets on map entry.

Validation: three Icefall runtime tests cover walking crack/break/fall at (8,3), B1F same-coordinate arrival, hidden/visible state, released controls, revisit reset, exact countdown, stationary behavior, disabled callback, elevation and selective restore. 25 authoring service tests and 83 scene preview tests pass. Web debug build succeeds. Browser direction buttons perform the actual walk/return sequence; screenshots show first crossing, empty hole during falling, visible player in B1F. All three screenshots were inspected. No player saves or content writes from browser testing.

Scope limits: native map/tileset semantics; not arbitrary replacement graphics/coordinates. The native root's map_script_2 table can be validated for content editing; direct standalone preview of table roots is not yet implemented. Isolated edited-content save/build acceptance and saved-game restoration nuances remain to verify. Full editor/AI objective remains active.

## Saved edits and conditional-table preview

`saved-proposal.json` is a manual isolated fixture that adds a persistent variable assignment after the hole warp. The formal content transaction saves it to the owning native map-script file; an independent game build walks the original ice twice, falls into B1F, executes the added post-warp assignment and preserves it across reload. `saved-runtime/report.json` passed and confirms source assets unchanged.

Scene compilation now interprets leading map_script_2 rows as an ordered one-shot conditional table. No match ends, first match transfers to its branch, and the legacy extractor’s appended following body is not executed as fallthrough. The browser linker qualifies table branch targets like other jumps, preserving source records. Native tests cover nonmatch/first-match/second-match and variable RHS; linker and flow tests pass.

`test_studio_icefall_table_browser.cjs` loads the original OnFrame record in the actual content editor, previews condition 0 and 1, and confirms staying on 1F versus falling into B1F at the same coordinates. Both screenshots were visually inspected, controls release, and zero saves/page errors occur. Debug WASM was rebuilt. This closes the prior saved-edit and direct table-preview limits; saved-game restoration of a cracked tile itself still requires a separate check.

Screenshot review caught finished=true during the final warp fade. Completion now also waits for warp_anim to clear. The browser test was rerun against rebuilt WASM and the final B1F screenshot shows a visible player after full fade-in.

## Continue-save puzzle state

Compared CB2_ContinueSavedGame/InitMapFromSavedGame against the normal map loaders in https://github.com/pret/pokefirered/blob/master/src/overworld.c. Continue now retains saved temporary flags and variables before map callbacks; ordinary map transitions still clear them. VarStore serialization includes the map-temp block and omits the special scratch block (including named aliases VAR_RESULT, VAR_ITEM_ID, etc.). Old saves with no temporary variable entries keep zero defaults. This does not claim every native continue-game behavior matches the original.

29 app save-filter tests and four variable-store tests passed. The native Icefall test serializes a cracked-tile save to JSON and loads a separate instance, verifies on-load restoration and no immediate re-break, then walks off/back to fall; the actual warp resets temps. `cracked-save-runtime-final/report.json` validates the same ordinary-input sequence after formal content save in an isolated build, including post-warp edited-script state and another reload; source assets remain unchanged. The first cracked-save-runtime report predates the named scratch-alias correction; use the final report for the final implementation. Debug web build succeeded.

Updated coverage: ../editor-coverage-audit/after-icefall.json reports zero errors, 289 warnings and 28 unconverted scripts. These are static coverage diagnostics, not a claim that all gameplay/editor requirements are complete.
