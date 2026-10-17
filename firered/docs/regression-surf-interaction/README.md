# Shoreline Surf interaction

A on eligible shoreline now runs the extracted original `EventScript_UseSurf`
closure. It selects the first party mon with SURF, buffers its nickname, locks
objects, asks YES/NO, prints the used-Surf line, starts FLDEFF_USE_SURF, releases
and ends. B/NO leaves the player on shore. Badge05, party Surf availability,
not already surfing and the existing shore elevation predicate gate the entry.
Fast-water refusal runs `EventScript_CurrentTooFast` before the badge check.
Water dispatch follows NPC, background and furniture interactions.

Direct script entry has no party-return fade/black hold. The existing Surf task
freezes non-player object animations on its first step and restores them at end.
The party-menu entrance retains its own fade sequence.

Three actual A-input unit tests cover cancellation/confirmation/party slot/task
completion and freeze restoration, four negative gates, and native fast-water
refusal without a badge. Previous Surf clock/real party tests remain.

Evidence is original decomp script/C behavior plus Game tests and Linux input;
this turn does not claim an original ROM natural A/YES scene or pixel comparison.
Complete task/sprite scheduling, starting jump logical coordinates, special toss
clock and Quest Log playback remain open. The preexisting shore predicate is not
a complete original GetCollisionAtCoords implementation; collision fidelity
requires further work beyond the interaction entry.
