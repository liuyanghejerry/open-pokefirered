# Event encounter runtime foundation

The local decomp's `asm/macros/event.inc` defines `seteventmon` as three
`setvar` statements (8004 species, 8005 level, 8006 held item), followed by
`CreateEnemyEventMon`. `src/pokemon.c` creates the enemy with its modern
fateful encounter bit set. It is not an alias for an ordinary encounter.

The runtime now carries that bit through encounter construction and capture
into `Mon.modern_fateful_encounter`. Missing fields in old serialized monsters
default to false. Ordinary setup explicitly clears the pending event identity.
The draft engine accepts the command for integration testing.

Validation command:

```sh
cargo test --manifest-path firered/Cargo.toml -p firered-app --lib --no-default-features wild_draft_run_capture_and_loss_use_actual_input_and_correct_continuations
```

This exercises actual battle input: ordinary escape, capture and loss, event
capture, and an event setup replaced by an ordinary setup. It checks held item,
ball consumption, continuation, macro variables, captured metadata, full
SaveState serialization/loading, and absent-field compatibility. A separate
existing wild draft species/held-item test also passes.

The first extended check caught a real item-variable issue: generic token_value
does not resolve ITEM_ symbols. The event macro now resolves that argument
against the ordered item table explicitly. An earlier test compile error used
a nonexistent species field; the assertion now uses Pokedex.national_no.

Not yet completed: shared authoring/AI schema and form exposure, native event
script activation, direct CreateEnemyEventMon service, event-bit script queries,
and browser acceptance. Existing native scripts remain marked non-runnable;
this evidence must not be used to claim their full story scenes work. No player
save files or native event content were changed for this validation.

## Authoring follow-up

Shared script creation and changed-record validation now handle event setup,
including same-batch species/items. The UI exposes event setup, ordinary setup
and battle start. AI schema provides `event_encounter_contract`; typed identity
migration recognizes both species and held-item operands. This supersedes the
previous paragraph's pending schema/form exposure.

13 shared service/encounter tests passed, plus the dedicated AI proposal
preview validation test. The latter uses the real shared preview API but does
not invoke a model. The real-browser test `test_studio_event_mon_browser.cjs`
loads an event script and a custom held item from the same project draft,
captures Pidgey with actual input in WASM, checks outcome 7, event metadata and
held item, and verifies zero saves, unchanged local storage and no page errors.
The finished-scene screenshot was visually checked. Native event scene
activation, direct services/query commands, and a real model-generated event
proposal still require follow-up.

## Native Lugia scene

The original `NavelRock_Base_EventScript_Lugia` closure is now runnable without
rewriting its statements. Its interaction uses the native script before the
legacy direct-battle fallback. The Deoxys scene remains blocked by
`DoDeoxysTriangleInteraction`; its gap description now names that actual blocker.

Actual capture exposed a runtime bug: `on_resume` was refused while the object
script still waited on battle, so a caught Lugia remained visible. Return-to-field
callbacks can now temporarily suspend that waiting run, retain its owner/lock,
and restore it after completion. Loading a save or whiteout clears the suspended
continuation. The old `lugia_fought` marker satisfies the native fought flag.

Tests cover the native introduction, level/event identity, defeat-and-fly-away,
escape, capture, flag cleanup, object removal, control release, captured save
round trip and old-marker spawn compatibility. The native closure also passes
shared authoring validation. Existing legendary setup, static-mon resume and
whole-script unsupported-command refusal are regression checks.

Initial test harness fixes: use idle_frames, confirm the battle introduction,
start with an empty bag before adding the Master Ball, and use debug_phase for
diagnostics. A broad interaction migration also changed Mewtwo's legacy timing;
this migration is now restricted to the fully exercised Lugia scene. Migrating
other legacy legendary interactions needs their own full scenario checks.

Native Lugia browser scene verification, explicit player-loss/whiteout acceptance,
and a real model-generated event task remain outstanding. Previous browser
capture evidence covers the custom draft event, not this native scene.

## Native script draft and browser acceptance

The full, unmodified native Lugia closure now runs as an editable draft.
Draft validation accepts ShakeScreen, StartLegendaryBattle, the encounter cry
mode, fadescreen and removeobject with typed arguments. Legendary draft battles
check the initial party and encounter setup. The runtime now routes
CRY_MODE_ENCOUNTER to the existing Encounter cry mode rather than Normal;
this turn did not perform an audible sound-quality review.

`native_lugia_draft_waits_for_intro_and_handles_player_loss` passed: no immediate
battle during the opening, a level-1 Magikarp actually loses, whiteout happens,
neither fought nor flew-away is recorded, control is released, and the suspended
callback state is cleared. An empty initial party is rejected. Initial test
harness errors exceeded the 256-input limit and expected empty-party rejection
at the wrong stage; both assertions were corrected without relaxing validation.

`test_studio_native_lugia_browser.cjs` passed against the local WASM editor.
It loads the original script, uses its real map and owner, captures level-70
Lugia with actual UI inputs, checks fateful metadata, result 7, completion and
special-battle flags, and unlocked control. No save requests, storage mutation
or browser errors occurred. `native-capture.png` shows the resumed scene with
Lugia removed and was visually checked. This supersedes the earlier pending
native browser/player-loss acceptance notes. Real model-authored event creation
and remaining unconverted native scenes are still outstanding.
