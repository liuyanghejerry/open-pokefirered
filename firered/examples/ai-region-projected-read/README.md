# AI projected region reads

`project-read --table regions --id layout` and
`project-read --table world_maps --id atlas` now read the validated pending
project transaction. Previously these writes/previews were supported but the
symbolic project-read API rejected the tables, encouraging a model to read stale
saved data. Returned values are detached copies, with project revision and
saved-source revision. Invalid identifiers and stale contexts reject.

If the task has an independent matching region canvas snapshot, project-read
explicitly directs the model to CURRENT EDITOR CONTEXT.region_editor.value;
it does not mislabel the project transaction as the final canvas state.

`tests.log`: four WorldProjection tests, including same-batch map creation,
relocation into a new region, new atlas region/location/map binding, no writes,
copy isolation, conflicting canvas context, bad IDs and stale revision checks.
Existing atlas projection/save-roundtrip and invalid atlas tests remain included.
This is read-path coverage, not new-region runtime or real-model acceptance.
