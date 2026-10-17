# Branch state actions

Runtime fixture: `check_studio_dialogue_runtime.py --choice-npc --output <new-directory>`.

This run saved an authored choice script in an isolated project. YES sets VAR_STUDIO_CHOICE to 7 and enables FLAG_STUDIO_CHOICE. NO and B/cancel set the variable to 2 and clear the initially enabled flag. Assertions verify state after each response, actual save-file reload, and restored walking. The saved proposal contains the generated actions. The report wording predates its expanded scope description; test.log and the fixture assertions establish the state/persistence checks. Source assets are unchanged.

The browser fixture `test_studio_choices_browser.cjs` also passes: add a state action in the form, preview, apply, save, and inspect the resulting script in isolated assets.
