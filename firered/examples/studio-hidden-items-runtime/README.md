# Authored hidden items

The fixture creates a new map and two hidden pickups through Studio content tools. Actual engine input checks a two-potion pickup with a nearly full stack: failure leaves both bag and pickup flag unchanged, making room permits retry, and later interactions do not duplicate it. A three-antidote underfoot pickup cannot be collected from the adjacent tile but works when standing on it. Actual save/load retains both flags and quantities. A native Route10 hidden Super Potion still works. Source project assets remain unchanged.

Run `check_studio_dialogue_runtime.py --hidden-items --output <new-directory>`.

The browser fixture `test_studio_hidden_items_browser.cjs` checks item-image preview, creation, quantity editing, deletion and flag retirement through actual HTTP/UI. Backend checks cover stable map-scoped flags, invalid inputs, blocking terrain, warp conflicts, protected identities, resource cards and retired flag immutability. The original map-script browser regression also passes.

Runtime interaction helpers dismiss notices and set facing through engine APIs before A input; they do not invoke the pickup handler directly. Renewable-item tuning and arbitrary loot scripts are outside this fixture.
