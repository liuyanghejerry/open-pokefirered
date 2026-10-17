# Save overwrite identity and scene-bank preparation

The field runtime now follows `src/start_menu.c`'s
`SaveDialogCB_AskSaveHandleInput` predicate: ask overwrite when the stored slot
is valid/unreadable, or when `gDifferentSaveFile` is false. A new adventure with
an empty/invalid slot proceeds directly to the saving message. A new adventure
replacing a valid old slot gets the four-page `gText_DifferentGameFile` warning
and defaults to NO. An adventure that has already attempted saving gets the
ordinary overwrite question and defaults to YES.

This flag is transient. `NewGameInitData` sets it after the intro; Continue
clears it; `SaveDialogCB_DoSave` clears it after an attempt even if the write
fails. Refusing either question leaves it intact. It is not inferred from
trainer IDs or persisted in JSON.

`SaveQuestLogData` also sorts the actual four-scene RAM bank before printing
SAVING. Serialization already sorted a copy; that did not update the live bank
and its next-scene cursor. The game has no active scene-recording owner yet, so
this change does not claim to implement `QuestLog_CutRecording`, action/event
recording, recap playback, or natural Quest Log equivalence. Existing native
scene-ring fixtures and the runtime save/restore test cover the sorted bank
without inventing SceneEnd commands.

Evidence is in `assets/recreation-save-overwrite/acceptance.json`. Its Linux
script launches in a private cwd, with the old adventure only in the menu's
fixed save.json slot. It starts a fresh process and drives the intro through
both naming screens. A directory occupying save.json.tmp produces an actual
atomic-write error; the old slot must remain unchanged. The script checks
refusal/default NO, required terminal error confirmation, ordinary retry after
failure, an invalid new-game slot, and a continued adventure whose slot was
removed. Restart uses --load, not the title menu's Continue selection.

The reference rules are source-derived, not a new original-ROM CPU trace.
Text uses the existing field printer. Full text/box callback timing, every
storage failure status, original flash serialization, Quest Log ownership,
Web actual localStorage behavior, and all platform behavior remain separate
requirements. No remote deployment is part of this batch.
