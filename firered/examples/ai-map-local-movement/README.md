# Real Codex map-local movement task

Job `b20ca6b8ca2445eb8f9ccec4b9f2b02e` received the complete pending Spring
Garden chapter, including the earlier real Codex egg reward and refined real
ImageGen three-facing gardener. The model returned two delta records: a local
map movement sequence and an update to the existing keeper script. The shared
validator accepted the proposal, which is preserved unchanged in proposal.json.
The task made no production content saves.

`browser.log` verifies applying this real job from Studio history, retaining all
prior operations, restoring the project draft after reload, and actual WASM
first/repeat reward branches. `greeting-4.png` and `greeting-14.png` were visually
inspected: the keeper first faces left, then down. The egg is granted once and
the previous tonic inventory remains. Browser content writes are blocked.

The first isolated runtime run (`runtime/build.log`) failed because the prior
chapter scenario expected its menu after five frames, during the new greeting.
The scenario now asserts left after those five frames, waits eight frames and
asserts down, then waits for the menu. No model instructions were modified.
`runtime-greeting` is the follow-up isolated save/build/full-chapter run.

The model was requested to use the new table and to preserve existing branches;
this tests real tool use, not autonomous discovery of an unspecified task.
Direct webpage ImageGen configuration is separate from this Codex task.

Result: `runtime-greeting/report.json` passed; source_assets_unchanged=true.
Both native scenario and saved animation probes passed. The 54-step chapter
scenario verifies greeting directions, actual battle/custom move, tonic reward,
egg gift, repeated interaction and save/reload. `preservation.json` confirms the
script is byte-structure identical apart from the two requested entry commands.
