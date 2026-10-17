# Authored NPC movement

The isolated fixture saves a new map, dialogue and three NPCs through content tools. Across 4,800 engine frames it verifies a leftward patrol visits its range endpoint and returns home, a wandering NPC visits multiple cells within both radii, and a blocked patrol waits before a wall rather than crossing it. Native behavior is preserved: range refusal returns a patrol; terrain refusal waits in place. Radius 0 is unrestricted on that axis, not stationary.

Run `check_studio_dialogue_runtime.py --npc-movement --output <new-directory>`. `visited.json` records patrol and wander positions; source project assets remain unchanged. This covers patrol/wander, not every turning pattern or scripted behavior.
