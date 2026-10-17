# Real Codex trainer-card position task

The first real job `00f45229bd7940ea8e852f80de06e3c2` rewrote card_maps and
failed shared validation (`训练师卡布局为30×20格`). Its rejected output is retained
in rejected-job.json and was never applied or manually corrected.

Added `ui.card.positions` to modify only requested coordinates from the current
project snapshot. Four backend tests pass, covering preservation, chaining, bounds,
invalid types and input isolation (tools-tests.log).

Real replacement job `ba8b88293d2440eb9aaa02bbfb8c14e5` returned the unmodified
proposal.json: front name x24, portrait157/48, back name150/19. Existing manually
staged ID position148/18, all remaining controls, enabled state and tilemaps remain.
The history UI applied the actual job and reloaded its draft; shared validation
passed with zero source saves (browser.log).

Runtime verification uses the unchanged proposal and original context in an isolated
copy. See runtime/report.json for authoritative completion and limitations.

Runtime report passed: isolated save/build, normal card opening/flipping and reopening after reload; source_assets_unchanged=true. Final front/back screenshots were inspected. This verifies the requested moves, not a redesigned card composition.
