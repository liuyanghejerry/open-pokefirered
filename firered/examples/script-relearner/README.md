# Scripted move-relearner services

Reference semantics come from the local decomp's `src/party_menu_specials.c`,
`src/party_menu.c` and `src/learn_move.c`.

ChooseMonForMoveRelearner opens party selection. VAR_0x8004 receives the selected
slot, or 6 on cancel. Selection additionally sets VAR_0x8005 to the number of
available level-up moves; cancel preserves its prior value. VAR_RESULT is not
used. Eggs report zero available moves.

TeachMoveRelearnerMove reads the slot in VAR_0x8004, opens the existing move list
and replacement workflow, then returns 0/1 in VAR_0x8004. It does not charge any
mushrooms: the calling script owns payment after success. The learned message
must be dismissed before the script continues. Scripted mode is cleared on
completion, cancellation, save loading and whiteout. The legacy NPC workflow remains as a compatibility fallback; native integration
is described below.

Validation:
- `script_relearner_returns_selection_and_teaching_without_charging`: cancel,
  slot/count variables, egg, actual learned move and unchanged mushroom count.
- Shared authoring service/schema test passed.
- All four existing `move_maniac` engine regression tests passed.
- `test_studio_relearner_services_browser.cjs`: real editor draft/WASM party
  cancel and teaching, returned variables, Scratch added to Charmander,
  mushrooms unchanged, zero saves/errors and unchanged draft storage.
  Both final screenshots were visually inspected; the field is visible.

The unit test initially invoked a choice handler directly, leaving a pending
choice; it now uses the normal choice dispatcher. No real model was invoked,
this initial service-only check did not change player saves or native scene data. The model-facing schema describes outputs and
payment ownership so authored scenes can call these services safely.

## Native NPC and payment integration

The original Move Maniac closure is now runnable and the NPC invokes it before
the legacy fallback. Statements are unchanged. `native_relearner_charges_only_after_success_and_uses_selected_mushroom`
drives the actual NPC and covers one Big Mushroom, two Tiny Mushrooms, either
choice when both are available, party cancellation, and no materials. It checks
that moves change before any payment, the exact deducted quantity, release,
and learned-move save round trips. The initial cancellation test pressed before
the party menu finished loading; it now waits for entry before choosing.

All four compatibility-workflow regressions remain and call the fallback
directly; actual native entry is covered separately. Shared authoring validates
the full native closure. `test_studio_native_relearner_browser.cjs` repeats all
six payment cases using the BUILT script in real editor/WASM, verifies counts,
control release, zero save requests/errors and unchanged storage. Payment and
finished screenshots were visually inspected. Scene observations include
`choices.labels`, `choices.cursor` and `choices.ignore_b` for AI diagnostics.

This supersedes the earlier pending NPC/payment migration. Full native draft
preview, native egg/no-relearnable-move and four-move replacement branches, and
real model-authored relearner acceptance still need their own verification.
No player save file was modified. Seven native object-script gaps remain.

## Full native script draft preview

The unchanged Move Maniac closure can now run as an editor draft. Preview
validation accepts `checkitem`, the egg query, and known `multichoice` menus;
unknown menu IDs, invalid coordinates, booleans and argument counts are rejected.
The Rust draft test exercises the no-materials exit and invalid menu inputs.
`test_studio_relearner_draft_browser.cjs` repeats all six native payment cases
with `source=draft`, actual WASM and button inputs. It verifies learning before
payment, exact quantities, cancellation, release, unchanged storage, zero save
requests and no page errors. Payment and finished screenshots were inspected.
Evidence: draft-validation.log, draft-browser.log, draft-payment-choice.png,
draft-finished.png. These supersede the pending full-native-draft check above.
No new model invocation or player save modification was involved.

`native_relearner_draft_rejects_eggs_and_exhausted_moves_without_payment`
also executes the full closure with real input dispatch. An egg and a level-5
Magikarp already knowing Splash each return to party selection; cancellation
then releases control with moves and mushroom count unchanged. This is a native
engine test (egg is set on the scene instance), not browser egg-seed support.
The first compile missed the MenuState import; the qualified enum fixed it and
the test passed. Evidence: draft-rejection.log. Native four-slot replacement
and real model-authored relearner acceptance remain to be verified.

## Four-move replacement and cancellation

Full native draft testing exposed two runtime defects: summary cancellation
reopened the same summary indefinitely, and replacement success used duplicated
legacy payment code instead of returning to the native caller. Summary cancel
now asks whether to stop teaching, matching learn_move.c state 29 -> 24. The
scripted move list's B/CANCEL now asks whether to give up, returns false through
the service contract on Yes, and keeps the list on No. Replacement success uses
maniac_finish, preserving the learned-message wait and caller-owned payment.

Five relearner engine tests and four legacy compatibility regressions pass.
The new full-closure test uses actual inputs and checks unchanged other slots,
materials still present when learning occurs, exact final payment and release.
The service test additionally verifies refusing and accepting give-up. Test
iteration initially omitted the enum qualification for diagnostic output and
then revealed the two runtime defects; only final passing results are archived.
`test_studio_relearner_replacement_browser.cjs` passes both paths in the rebuilt
local WASM: cancellation preserves all moves/materials; replacing the third
slot teaches Scratch and costs one Big Mushroom. Zero saves/page errors and
unchanged editor storage; final screenshots inspected. No player save changed,
no new model request. This supersedes the outstanding native four-slot check;
real model-authored relearner acceptance and broader project completion remain.
