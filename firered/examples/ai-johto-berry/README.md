# Real AI background-event acceptance

Codex job f74deee3cd884ad1bbde68856928fee3 completed successfully and returned
an unmodified four-record content.batch: one flag, two messages, and Johto_Berry.
The proposal changes no map binding or terrain. The model used shared preview.

Browser acceptance opens the real job from history, applies its proposal to a
fresh isolated browser draft, reloads, and rehearses the actual current script.
First claim changes POTION from 3 to 5 and sets the claimed flag. Already claimed
keeps 3. A full stack of 999 keeps 999 and does not set the flag. After each
scenario, actual Up/A map interaction repeats the matching behavior without
adding ORAN_BERRY. No content-save request or browser error occurred.

request/context/job/proposal preserve the actual request and response; first,
repeat, full observations and screenshots preserve runtime evidence. The
repeat screenshot was visually inspected. This validates one AI-authored event,
not the full game's editability or ImageGen integration. No source content was
saved and no player save was changed.

Full-bag retry acceptance: full-message.png was visually inspected; its two-line
English message renders correctly. Without changing runtime state through debug
APIs, browser input opens START/BAG, selects POTION/TOSS, discards two, and closes
the menu. The bag drops from 999 to 997. Real Up/A interaction then grants two
and sets the claim flag, ending at 999. full-retry.json and retry-browser.log
preserve evidence. Initial test assumed bag entry finished after 30 frames;
waiting through the actual page transition fixed that harness assumption.
No model proposal edits or source/player saves were needed.
