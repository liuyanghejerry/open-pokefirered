# Map automatic-script navigation from NPC authoring

Projected event reads now return map_callbacks metadata separate from editable
value, based on the current project snapshot's native map-script bindings.
The events form shows callback phase, script label, editing availability and
runnable status. It warns that map initialization can change NPC position,
appearance or visibility independently of the interaction script. Existing
related-content navigation opens the actual script closure and returns to events.
Unstaged form protection remains active.

12 backend integrity tests pass, including projected PalletTown transition
metadata and returned-value isolation. Browser verifies entry/return, actual
SetSignLadyPos closure visibility and preservation of an unstaged coordinate
change; no source-save requests. script.png inspected.

This exposes/edit-links existing callback scripts; it does not yet provide
creation/deletion/rebinding of callback phases for a newly authored map. That
remains a distinct authoring gap. Native gameplay behavior was not bypassed.
