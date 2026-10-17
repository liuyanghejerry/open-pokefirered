# Cape Brink native tutor integration

Reference: local decomp `src/field_specials.c` (CapeBrinkGetMoveToTeachLeadPokemon
and HasLearnedAllMovesFromCapeBrinkTutor), `src/party_menu.c` (ChooseMonForMoveTutor),
and `data/scripts/move_tutors.inc`.

The original tutor closure is enabled and the NPC now invokes it before the
legacy shortcut. The old shortcut accepted friendship >=150 and discarded the
first move when the set was full. Native eligibility requires exactly 255,
the first non-egg member (including a fainted member), and the appropriate final
Kanto starter. Each ultimate move has its own once-only flag.

The two services are exposed in AI schema with their variable outputs and side
effects. HasLearnedAllMovesFromCapeBrinkTutor is NOT a pure query: it marks the
current lesson before testing whether all three are marked. Call it only after
successful teaching. Tutor indices 15–17 target VAR_0x8007 directly. The generic
full-moveset tutor path had been clearing the menu before opening its summary;
it now creates the learn prompt and leaves all four moves intact before choice.

Native and service tests cover the three species, 254/255 boundary, egg skipping,
fainted lead, output variables, repeated-lesson rejection, three completion flags,
and full-moveset prompt state. Native interaction tests also cover friendship
0/150/200/254 rejection and 255 success, control release and visible field return.
Shared authoring validates the original closure and both services.

The first browser run passed flags but produced a completely black screenshot.
The tutor callback now restores the field palette after the script's fade-out.
Scene completion also waits for an active palette fade to end. These issues were
found by viewing the screenshot, not inferred from numerical success alone.

Browser acceptance uses the BUILT native script, not a rewritten draft. It teaches
a bonded Charizard, checks the native lesson flag and control release, verifies
unchanged storage and zero saves/errors, and rejects an all-black finished canvas.
Full native script draft-preview coverage, browser interaction with cancel/replace
choices, and a real model-authored tutor task still need follow-up. No player save
was changed. Remaining object-script gaps are tracked separately in the project.

## Full native draft, cancel and replacement

`native_cape_draft_preserves_moves_on_cancel_and_replaces_selected_slot` passes
with the unmodified native closure loaded as a draft. It drives real inputs up
to the four-move summary, verifies no mutation before selection, and separately
cancels or chooses slot 2. Cancel retains all four moves and does not mark the
lesson; replacement changes only SCRATCH into BLAST_BURN and marks the lesson.

`test_studio_cape_draft_browser.cjs` repeats both paths in the real editor/WASM,
checks source=draft, the offered move and cursor, all resulting moves, flags,
control release, storage isolation, zero save requests and zero browser errors.
Screenshots were inspected. That inspection caught a stale four-moves notice;
the tutor completion now clears it on cancel and replaces it with the learned
message on success. Final screenshots show the correct outcomes.

Scene observation now exposes party moves/PP, selection target/move/purpose,
summary row and field notice to the editor/AI. These values remain read-only.
This supersedes the earlier pending draft/cancel/replace browser checks. No real
model was invoked for these tests; model-authored tutor acceptance remains open.
