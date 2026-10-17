# Event removal verification

Studio can remove saved signs and coordinate triggers through `event.remove` and the map context panel. The draft is reversible before saving; scripts and text records remain shared and unchanged. Other event types and mixed edits to surviving anonymous events are rejected pending reference-aware editing.

Verified commands:

- `python3 -m unittest test_studio_events`: 9 checks for native updates and removal validation.
- `python3 -m unittest test_studio_dialogue`: 21 checks, including read-only removal preview, persistence, unchanged NPCs/warps and stale-save rejection.
- `node firered/tools/test_studio_event_removal_browser.cjs`: real isolated HTTP browser flow; remove, undo, remove again, open the shifted surviving event, reload the deletion draft, save and inspect actual JSON.
- `node firered/tools/test_firered_studio_ui.cjs`: existing typed forms, undo/redo, persistent drafts and map controls.

Browser and backend fixtures use temporary data and do not delete project events. This does not cover NPC/warp deletion or general record deletion.
