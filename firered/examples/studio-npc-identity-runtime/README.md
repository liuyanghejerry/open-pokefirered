# Stable NPC identity foundation

The fixture creates a map and three NPCs through content tools, then assigns sparse IDs 11, 27 and 42 directly in the isolated fixture layout. This deliberate fixture modification tests the engine loader; it is not a claim that the editor supports arbitrary ID editing or NPC deletion.

The actual engine loads those explicit IDs. Name lookup, numeric lookup, a variable-held ID, and VAR_LAST_TALKED agree after removing the first runtime NPC and reversing the remaining runtime list. Save/reload restores the map templates with their explicit IDs, and interaction opens and releases dialogue. A native Route23 guard still resolves through its original header number. Source project assets remain unchanged.

Run `check_studio_dialogue_runtime.py --npc-identity --output <new-directory>`.

New NPC creation allocates an immutable `object_id`; legacy objects without it retain their one-based template index. `test_studio_npcs` and `test_studio_dialogue.DialogueTests.test_authored_npc_identity_is_allocated_and_locked` verify allocation, reserved IDs/names, and rejection of direct identity changes. Reference-aware NPC deletion and retiring removed IDs remain follow-up work.
