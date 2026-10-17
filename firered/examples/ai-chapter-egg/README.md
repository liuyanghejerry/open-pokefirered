# AI chapter extension acceptance

Real Studio Codex job `aaf9daf8dc914ea1a679c717581849f7` received the full unsaved
Spring Garden chapter and produced only five delta operations: a persistent egg
receipt flag, three dialogue texts, and an update to the existing keeper script.
The shared proposal validator accepted it without repairing the model response.
`request.json` and `context.json` preserve the submitted inputs; `job.json` and
`proposal.json` preserve the actual result.

Run `test_studio_ai_chapter_egg_browser.cjs` with the local Studio service.
It applies the real job through assistant history, retains all 29 existing
operations, reloads the editor, and runs the resulting script in WASM. The first
completed-quest visit gives a custom-species egg and sets the receipt flag. A
separate already-received scenario must not add an egg. Original tonic items
remain unchanged. No content-save request or player save is allowed.

The browser test uses seeded flags for its two branches. The separate
`runtime-verified/report.json` records a compiled isolated project run: walk from
Pallet Town into the new maps, complete the real trainer battle, receive the
original item reward, claim the egg, serialize/reload the save, and revisit
without receiving a second egg. `runtime-pc` and `runtime-full` additionally run the actual battle with six
party members: the former stores one egg in the PC and preserves it across
reload/revisit; the latter starts with all 420 PC slots occupied, checks the
no-space dialogue and absent receipt flag, and repeats after reload without
changing storage. Clearing capacity through the PC UI and then claiming the
previously refused gift remains a separate unverified path. No player save is read or modified.

`baseline-browser.log` records the unchanged combined chapter's actual battle,
once-only item reward, medicine use, and audio playback. The sample packages
were re-exported through the shared validated exporter against the current base;
their content operations were preserved exactly.
