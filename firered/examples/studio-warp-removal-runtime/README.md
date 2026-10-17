# Atomic authored warp removal

The fixture creates two maps with three paired warps, saves them, then uses `warp.remove` to delete A's middle warp and redirect its incoming link to A's former warp 2 (now index 1). All references to later indices are adjusted in the same batch.

Actual engine travel verifies B's middle entrance reaches the replacement at x=8; A's removed location no longer transfers; the later bidirectional entrance still works; the earlier entrance works after save/load. Source project assets remain unchanged.

Run `check_studio_dialogue_runtime.py --warp-removal --output <new-directory>`.

Additional checks:
- `test_studio_warp_removal`: invalid/referenced removals, newly introduced incoming references, omitted batch members and self-references.
- `test_studio_regions.RegionTests.test_warp_removal_reindexes_references_and_rolls_back_as_a_group`: real saved cross-map data, preview without writes, single-record rejection, failed second-map rollback and successful complete save.
- `test_studio_warp_removal_browser.cjs`: map context, replacement selection, preview/apply, reload recovery and grouped HTTP save.

Maps referenced by scripts or handwritten engine scenes require manual review before compacting warp indices. One removal is supported per batch. Door/stair art and old game-save migration are not changed by this operation.
