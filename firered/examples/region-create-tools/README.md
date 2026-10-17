# Surgical region creation

`regions.region.create` creates a production-layout region and moves only the
listed maps. `world.region.create` creates a 20×15 player-atlas region; existing
paint/location tools complete its contents without repeating native grids.

Validation: `tests.log` records seven passing tests from RegionCreateTools and
LocationPatch. Coverage includes same-batch new maps, preservation of existing
atlas regions and pending operations, independent canvas drafts, stale revisions,
both region views in one proposal with either active canvas, and rejection of duplicate regions/maps, unknown maps, invalid terrain and bool
coordinates. These are backend tests, not proof of gameplay or model success.

A real Codex integration task is tracked separately in
`../ai-chapter-region-surgical/`; consult its actual terminal result before
claiming successful AI creation. The earlier full-document attempt in
`../ai-chapter-region/` was rejected, not applied.
