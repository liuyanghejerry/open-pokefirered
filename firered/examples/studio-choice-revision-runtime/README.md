# Revising an authored choice

The runtime fixture creates and saves the choice first, then saves `revision-proposal.json` at the same script ID with `replace:true`, adding branch-specific VAR_STUDIO_REVISED actions. Actual player inputs verify those added actions execute via the existing NPC binding, alongside state persistence, conditional events and restored control. See test.log/report.json. Source project assets remain unchanged.

Browser verification: `test_studio_choices_browser.cjs` creates and saves a choice, opens the script module, adds another state action through the structured form, saves, and checks generated source.
