# Revising conditional dialogue

This fixture first saves a variable-condition and a flag-condition script, then uses `script.condition` with `replace:true` to exchange their condition types at the same script IDs. After a choice, actual save/load and player interaction execute those revised scripts via the original background-event bindings. YES, NO and cancel cover matching and nonmatching conditions; assertions also check state persistence and released controls.

Run `check_studio_dialogue_runtime.py --choice-npc --output <new-directory>`. See revision-proposal.json and test.log. Browser coverage in test_studio_choices_browser.cjs edits a saved condition from the NPC map context and checks persisted generated commands.
