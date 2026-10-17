# Real Codex dynamic NPC task

Job08060e74e9904526bd51c45471c4c18d received the current unsaved PalletTown
NPC placement and requested only slotF plus a new interaction script. The original
model proposal is retained unchanged: create Studio_AI_Dynamic_Look and put the
current events with only graphics_id/script updated on the target NPC.

browser.log verifies history apply and reload, exact preservation of the prior
operation and all untouched event fields, runnable script creation, shared
validation and zero source-save requests. This is a real assistant task, not a
handwritten proposal or repaired model output.

The data-only scenario uses ordinary player interaction, then asserts youngster
appearance and VAR_OBJ_GFX_ID_F=18 (read from shared schema), save/reloads and
checks both again. The isolated runtime report is authoritative for its result;
it does not establish every dynamic slot or all map-transition initialization.

Runtime verification passed with source_assets_unchanged=true. The unchanged proposal was saved/built in isolation and actual interaction plus readback assertions passed. Final scenario-008.png was inspected. No real player saves were accessed.

Visual follow-up: the earlier post-reload screenshot did not show the NPC because
the native PalletTown_OnTransition relocates that original local ID to(5,15).
scenario-visible.json asserts(8,8) after interaction and(5,15) after reload, then
walks the player to bring it into view. runtime-visible passes with the unchanged
model proposal; scenario-011.png visibly shows the youngster by the sign. No
native map script was disabled. This is separate from preserving authored source
coordinates: native initialization can legitimately override them at runtime.
