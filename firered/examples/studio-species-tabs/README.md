# Integrated species editor sections

Species forms retain their existing models, controls and draft/save paths while grouping them into Basic Stats, Images/Audio, Growth/Evolution and Dex tabs. Top-level visual bindings move beside the gallery. Only one panel is exposed at once; tabs stay reachable while scrolling, support Arrow/Home/End keys, remember the section and show per-section pending/conflict status. The shared dex gallery is not repeated above dex fields. Hidden-panel audio stops on section changes.

Assistant growth/dex links select the corresponding section; current section accompanies assistant context and is displayed to the user. Async species image updates replace only the gallery, preserving uncommitted typing and focus.

Evidence:
- `final-ui/report.json`: final isolated full browser workflow, including delayed image response preserving active uncommitted HP input, field/section status, keyboard navigation, save/reload, sticky navigation from deep progression, 800px layout, selected-section assistant request, and newly created species image/progression save. Original source assets unchanged. Desktop, dex and narrow screenshots inspected. Assistant request in this test is intercepted for context inspection, not a model call.
- `linked-final/report.json`: prior linked species/growth/dex independent save order and AI navigation regression, adapted to explicit tab selection.
- `cry-verified.log`: native cry picker cancellation/filtering, imported WAV audition through the real browser, selection, undo/redo, draft recovery and save/reload. Audio locator now targets the resources panel.
- `authoring-regression.log`: existing broad Studio browser creation/map/NPC/region/encounter regression passes with tab-aware steps. Its fixture now owns crates/maps and all mutable species files, avoiding writes through linked egg/tutor files.
- `item-creation-regression.log`: four native/custom item tests pass. This stage caught and fixed the prior cached-icon edit accidentally introducing an undefined `icons` guard in item creation.
- `current-build/report.json`: current local Studio/game smoke.

Earlier UI diagnostics used an unscoped display-name locator matching hidden modal fields and measured a DOM node during an async rerender. Accepted checks scope the form and deterministically wait for gallery replacement. No engine change or fresh model request; this stage validates editor usability and saved content, not new battle mechanics. Whole-game authoring remains incomplete.
