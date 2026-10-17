# Authored NPC route verification

The isolated fixture saves a new map and four NPCs through Studio content tools, then runs 4,800 actual engine frames. It checks patrol bounds, wandering bounds, a patrol waiting before blocked terrain, and the UP → RIGHT → DOWN → LEFT route.

The route has radius 1 on each axis and starts at (2,9). Its native home-axis shortcut produces the cycle (2,9) → (2,8) → (3,8) → (3,9) → (2,9). Every recorded position change must follow that order, completing at least two cycles. `route-steps.json` preserves the ordered trace; `visited.json` records visited cells. Source project assets remained unchanged.

Run `check_studio_dialogue_runtime.py --npc-movement --output <new-directory>`. This exercises one route in the engine, not all 24 permutations. `test_studio_resources` separately verifies all 24 exposed names exist in the engine and their first-direction previews match.
