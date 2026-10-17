# Birth Island native-script integration (in progress)

Current status: original triangle and return-to-field scripts are enabled. The
hand-written eight-touch/level-50 interaction has been removed. A runtime test
executes all ten puzzle stages through the native script, waits through the
shatter/approach/cry sequence, verifies a level-30 Deoxys battle, wins it, and
checks the original flew-away flag and script release. Eleven Deoxys tests pass;
the unsupported-script guard is separately tested against a genuinely unsupported
Seven Island party-selection service. Browser and authored-draft acceptance,
capture/run outcomes, and transition/save checks remain outstanding.

The notes below record the incremental implementation and earlier gates.

Implemented: `deoxys_puzzle.rs` reproduces FRLG field_specials.c's 11 coordinates,
10 step limits, result codes, movement durations, over-budget reset and final
awakening decision. The actual completed-step hook increments the island-only
counter and wraps at 100. Five engine tests pass, including exact-limit and
one-over-limit cases at every stage, actual walking/idle/map scope, and the
existing fallback regression.

Remaining before enabling the original script:
- Full original event integration.
- Destroy-rock effect, original approach, cry and battle outcome branches.
- Return/transition/save behavior and removal of the eight-touch fallback.
- Extractor, shared authoring schema and full native/draft browser acceptance.

Local reference: /tmp/open-pokefirered-audit-reference/src/field_specials.c
and data/maps/BirthIsland_Exterior/scripts.inc. No player save was changed.

Motion integration: DoDeoxysTriangleInteraction now updates original variables,
result and awakening flag, records template coordinates, plays the native
movement/reset cue, and starts a fixed-point slide. waitstate blocks until its
final snap. Five-frame moves and 60-frame resets plus the snap frame follow
field_effect.c; palette/shatter and the original object script remain gated.
Seven tests pass, including all original five checks, fixed-point interpolation,
script wait/release, reset and already-awakened counter preservation.

Palette integration: fixed the missing METEORITE → birth_island_stone PNG alias
and removed the events-layer ordinary-boulder substitution. Converter now
extracts original indexed pixels and eleven GBA-quantized RGBA frames. Native
rock rendering selects the current interaction stage without changing shared
NPC palettes; authored NPC bindings take precedence. SetDeoxysTrianglePalette
uses the same dynamic renderer. Independent extraction checks and eight engine
tests pass, including every rendered stage and a custom NPC override. The
stage-preview.png contact sheet has been visually inspected. Full shattering
and original script/browser acceptance remain outstanding.

Shatter implementation: original four 8x8 fragments are extracted with the final
rock palette. The task starts shaking, bursts on tick 122, sends fragments at
(±16, ±12) pixels/frame, and damps shake amplitude every 21 ticks. The task clears
on tick 206; waitfieldeffect resumes only afterward. Background metatile colors
flash white and fade at alternating BG/OBJ palette updates; actor colors remain
unchanged. Hidden/missing rock does not restart the effect. Ten Deoxys Rust tests
and independent byte comparisons for all fragments pass. The complete original
cutscene, its object argument/map handling and browser visual QA remain pending;
this does not enable the original object script yet.

Target validation: destroy-rock now resolves field-effect argument 0 through the
map local-ID table, rejecting missing/player/hidden targets. Each animation tick
checks target identity and cancels if the object was removed or replaced, so it
cannot hide a replacement NPC. Eleven focused engine tests pass (target-tests.log).
Map group/number expression resolution and argument checks, full native script
enablement, and browser acceptance remain outstanding.

Map operands: converter extracts all 425 original map constants and their group/
number pairs into map_numbers.json. Runtime resolves MAP_GROUP/MAP_NUM using
these identities instead of silently reading an unknown variable as zero. The
rock effect validates arguments 1/2 against Birth Island, rejecting other maps.
Eleven Deoxys tests, one native operand test, and two extraction tests pass;
all map pairs compare to the original group order. Full native event enablement
and browser acceptance are still pending.

Editor draft integration: the full native closure now passes shared authoring
validation and independent ScenePreview draft compilation. The draft runs a
normal stage and the final shatter/approach/level-30 battle. Draft validation
checks field-effect argument slots, map expressions, local IDs and known effects;
invalid operand cases are rejected. AI service schema documents puzzle variables,
result codes, waitstate and native palette/custom-art precedence. Twenty-one
Python service tests and two focused draft runtime/validation tests pass.
Browser WASM build/visual checks and capture/run/save scenarios remain pending.

Browser audit FAILED visual acceptance despite successful battle entry. Fresh
WASM build and real Studio built/draft flows produce the expected red rock,
background flash, and Deoxys battle without saves, storage changes or browser
errors. Frame 450 reveals the approaching object is a YOUNGSTER, not Deoxys.
Root cause: spawn_npcs replaces every OBJ_EVENT_GFX_VAR_* with youngster;
OBJ_EVENT_GFX_DEOXYS_N is neither numerically resolved nor extracted as a
dynamic target. Next required work: original graphics constant/variable mapping,
real normal-form overworld assets, authored overrides, and re-run screenshots.
Do not treat browser.log success (battle entry only) as full visual acceptance.

Dynamic graphics fix: converter records 152 original graphics IDs and includes
resolvable native sprites even if referenced only indirectly. Spawn resolves
OBJ_EVENT_GFX_VAR_* from saved script variables; setvar updates current objects
and honors authored NPC asset providers. Deoxys uses its original 32x32 source
frames and nine-picture/two-image lookup. Fourteen focused Rust tests pass.
Fresh WASM built/draft browser runs show Deoxys (not youngster) at frame 450;
both fixed screenshots were visually inspected. Earlier failed screenshots are
retained as before evidence. Capture/run, save/revisit, broader dynamic-graphics
coverage, and full-project completion audit remain pending.

Battle/save acceptance: actual menu inputs catch with MASTER_BALL or escape
using RUN after the native cutscene. Tests check outcomes 7/4, script unlock,
special-battle flag cleanup, capture completion, fateful metadata, JSON save
roundtrip into a fresh game, and harbor/island revisit. Escape resets the puzzle;
capture hides both objects. Legacy deoxys_fought is read as completed without
creating a Pokemon, preserving the old one-time encounter. Sixteen focused
Deoxys tests pass (save-outcomes-tests.log). These are isolated in-memory saves,
not user saves. Broader dynamic-NPC coverage and whole-project audit remain open.

Shared object geometry: converter reads 152 frame dimensions from original
graphics-info pointers and definitions. Runtime NPC sheets and Studio resource
cards consume the same object_graphics_sizes.json. Removed Studio meteorite
substitution with an ordinary boulder. Five resource tests compare complete
frames (meteorite, Deoxys forms, Snorlax, biker); extraction tests reproduce
geometry and verify all extracted strips fit it. Sixteen Deoxys runtime tests
still pass. This does not certify every native animation picture table.
