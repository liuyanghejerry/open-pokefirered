# Project reference audit

Current static audit: zero errors, 264 warnings. Before the correction, 39
false missing-text errors resulted from checking braillemessage against normal
text instead of the runtime's separate braille table. The inspector now selects
the same table as the runtime. Nine integrity tests pass, including missing
braille rejection and rejecting a braille label used as ordinary dialogue.

Warnings remain real coverage limitations: unconverted/unresolved native scripts,
dynamic graphics and off-map native entry positions. No warnings were suppressed.
A clean static audit does not certify builds or gameplay.

AI authoring schema now exposes native graphics constants/numeric IDs, shared
frame dimensions, and the 16 dynamic object variable slots, with instructions
to verify dynamic appearances in scene previews. The schema contract test passes.

Engine target audit: inspector now reads engine.scripts records instead of the
engine metadata keys. Regression rejects a call to metadata key compiled while
accepting an actual engine script target. Ten integrity tests pass. The running
resource/transaction/service regression completed: 75 tests passed in 456.7s.
The 119 native-script-unresolved warnings name seven Johto interaction labels;
most use inline event text, so this count is not a count of broken gameplay.
They still need explicit coverage classification rather than silent suppression.
