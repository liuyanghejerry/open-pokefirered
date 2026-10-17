# NPC removal through content tools and actual engine

The fixture creates three NPCs, saves them, then uses `npc.remove` to remove the first and last, followed by `npc.create` in the same proposal. This uses the actual preview and batch-save path, with no direct fixture rewrites.

The engine loads only the surviving ID 2 and replacement ID 4. Deleted names and IDs 1/3 resolve to no object. The survivor resolves through both its name and a variable-held ID. Both survivor and replacement open dialogue and release player control. Actual save/load retains the same identities and interaction. The source project's assets remain unchanged.

Run `check_studio_dialogue_runtime.py --npc-removal --output <new-directory>`.

Related checks:
- `test_studio_npc_removal`: named/numeric/variable references, native opaque specials and retired-number allocation.
- `test_studio_dialogue.DialogueTests.test_npc_removal_retires_ids_and_keeps_survivors`: unchanged previews, migration of native IDs, retired names/numbers, subsequent creation and stale-save rejection.
- `test_studio_dialogue.DialogueTests.test_npc_removal_reports_named_script_reference`: diagnostic locations and direct-save protection.
- `test_studio_npc_removal_browser.cjs`: delete, undo, select shifted survivor, refresh draft, HTTP save and actual JSON inspection.

Unresolved references are reported rather than automatically rewritten. Opaque native engine scenes require review. Shared scripts/texts/trainers remain. Warp and general record deletion are not covered.
