# Whole-map cyclic shift

The fixture creates two maps, a villager, background dialogue, a coordinate trigger, hidden loot, blocked terrain and a paired warp. It saves these, applies `map.shift` (2,1) to one map through content tools, and saves map/events together.

Actual engine checks: incoming travel reaches the wrapped exit; the NPC remains ID 1 at its moved location; old/new blocked cells change correctly; NPC, sign and trigger dialogue work at shifted positions; hidden loot awards the correct quantity; save/load retains NPC position and pickup flag; the moved return warp still travels to the other map. Source project assets remain unchanged.

Run `check_studio_dialogue_runtime.py --map-shift --output <new-directory>`.

Related checks:
- `test_studio_map_shift`: raw collision/elevation bits, both wrap directions, inverse restoration, off-map sentinels and invalid parameters.
- `test_studio_regions.RegionTests.test_map_shift_wraps_tiles_and_all_events_atomically`: all event groups, no preview writes, missing companion rejection, whole-group rollback, successful save and exact inverse restoration.
- `test_studio_map_shift_browser.cjs`: shifted NPC shown before save, standalone-save rejection, reload and grouped HTTP save.

Only saved ordinary tile maps are currently supported. Save size/event edits before shifting; preserve paired event coordinates until the shift is saved. Fixed-anchor cave source documents, script constants, map connection offsets and old player save positions are not transformed.
