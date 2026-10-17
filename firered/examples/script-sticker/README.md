# Sticker Man script acceptance

The original FourIsland_House2 NPC closure runs through the same engine used by Studio drafts.
The query reads persistent achievement counters; the caller script owns the awarded tiers.

## Evidence

- engine.log: query widths/masks, every reward threshold, save/load, repeat visits, complete no-achievement draft.
- menus.log: all seven nonzero achievement masks, every offered category, explicit quit and B cancel. Only the selected tier changes; the player can move afterward.
- browser.log: built and draft WASM first/repeat visits without achievements; no invented rewards, locks released, no content saves or localStorage changes.
- regression-*.log: existing multichoice, Selphy and move relearner regressions.

The menu tests exposed answer-frame input leaking back to field interaction after release/end. Runtime now consumes menu-answer and script-completion input before field interaction while allowing the remaining frame work to run.

## Still incomplete

Trainer card now renders its back using original assets, earned sticker tiers and saved statistics. A on the front opens the back, B on the back returns to the front, and A on the back closes the card, matching the original offline interaction. The four tier palettes and all three motifs are pixel-checked after save/load; card-runtime.log covers front-page regressions and these controls, card-assets.log compares converted assets against the decomp source.

Browser card interaction now passes in built/draft WASM through actual Start menu controls, with three different earned palettes checked against canvas pixels. card-browser.log and card-browser-*.png record the result. Scene observations expose card side and earned tiers to the assistant. The preview empty-name fallback is consistent with the front (RED).

Still pending: flip animation, printed party icons/tints, trainer-card editing controls and AI resource coverage. Existing zero-star front palette behavior is also outside this change. Browser achievement-counter seeding and reward menu visual coverage are not established by the no-achievement browser test.

## Printed party snapshot

UpdateTrainerCardPhotoIcons captures up to six species/personality/egg tuples and writes the original icon/tint variables. The typed snapshot persists independently of current party composition and avoids collisions between custom species and the original 30000-based Unown form encoding. Rename/retirement migrations update its species names. Old saves without a snapshot deserialize with None.

The back renders normal, black, pink and sepia photos. Egg palette index zero is now transparent even when the source PNG lacks tRNS. photo-*.png and photo-*.log cover screenshots, engine/save tests, authoring contract and reference asset checks.

Still pending: original PhotoPrinter trigger integration (money, palette menu, named tint constants, flash and cancellation), full native/draft browser photo acceptance, and photo editing/AI UI coverage. The native printer trigger has not been marked runnable by this change.

## Original printer trigger

The original Celadon Game Corner PhotoPrinter trigger is now runnable. Runtime resolves the four named MON_ICON_TINT constants and FLDEFF_PHOTO_FLASH (white fade 15 to 0, two coefficients/frame). Native player-interaction tests cover all four tint choices, charging exactly 50, B ignored in the tint menu, rejecting the initial offer and insufficient money preserving the prior photo. Full original closure runs as a draft with enough/insufficient funds. Shared authoring validation and normal fade regression pass.

Evidence: printer-engine.log, printer-authoring.log, printer-fade-regression.log. Local WASM debug build succeeded.

Still pending: browser printer acceptance and making the native trigger discoverable in the content editor/AI script catalog (currently ordinary object scripts are listed, this trigger is absent). The prior renderer/browser card tests alone do not prove the whole printer UI.

## Unified native script catalog and browser acceptance

Object, coordinate/background trigger and map callback scripts now share the editor/AI catalog. File origins remain distinct: native edits write back to triggers.json or map_scripts.json; clones/new scripts go to objects.json. Project revision includes all sources, callback bindings participate in reference checks, and cross-file failures roll back. Standalone operand edits resolve their actual source; runtime authored metadata recognizes each source. Four isolated catalog tests and nine script-engine tests pass; 21 content/service regressions pass. Stale negative tests were updated to use still-unimplemented wonder-card/Deoxys services.

The template loader was also fixed to resolve the merged catalog. Browser built/draft tests now load the actual PhotoPrinter entry through the UI, choose pink, verify B is ignored, charge exactly 50, inspect the printed photo/tint state, and open/close the trainer card. Canvas sticker checks pass, pink party photos were visually inspected, and no content writes/storage mutations occur. Scene observations include money for assistant inspection. See catalog-*.log, printer-browser.log, printer-browser-*.png.

Remaining card work includes flip animation, visual asset editing/AI asset registration and broader browser failure branches. This acceptance does not establish every native map callback opcode as draft-preview supported.
