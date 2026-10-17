# AI-created move relearner

Actual editor Codex job: `0b03530c66814ea3b21cd049761b6b18`, completed with exit 0.
The original request, job response and proposal are preserved unchanged. One
content.batch contains 10 operations: eight texts, a script and a PalletTown
event update. Existing events compare exactly after removing the appended NPC.
The initial HTTP request used a hyphenated request ID and was rejected before
starting a model; the accepted hex ID launched one actual model job.

Normal scenario passed shared validation, isolated save/build and real game
inputs: talk to the new NPC at (8,8), select Charmander, learn Scratch, pay one
Big Mushroom, release control, and reload the in-memory save preserving moves
and payment. `normal/report.json` confirms source_assets_unchanged=true. Final
screenshot inspected. No player save was opened or changed. This does not prove
browser acceptance or every branch. Cancel/no-material and replacement/egg
branches of this generated script need separate acceptance.

The isolated runner now copies scripts/ because script service validation
loads the extractor capability list. The first isolated save failed on that
missing dependency; the unchanged proposal passed after fixing the runner.
Scenario fixtures now accept a bounded initial bag with runtime item/capacity
checks, without allowing mid-scenario bag mutation. Eleven Python harness
checks passed. Model usage: input 353208, cached 287360, output 3747.

Party cancellation also passed isolated save/build and actual inputs: original Growl and one Big Mushroom remain, control is released. See cancel/. No-materials, replacement and egg acceptance for this AI-generated closure remain pending.

## Browser acceptance and missing materials

`no-material/report.json` passes isolated save/build and actual NPC inputs with
an explicitly empty initial bag. Growl remains unchanged, no mushroom is taken,
and control returns. Source assets remain unchanged.

`test_studio_ai_relearner_browser.cjs` opens the actual completed job in Studio
history, applies its original proposal to the disposable browser's local draft,
reloads, and loads the new STUDIO_AI_RELEARN script. Real draft/WASM then drives
the four-move flow twice. Cancellation preserves all four moves and one Big
Mushroom; success replaces only the third slot with Scratch and consumes one.
Both paths release control. The test blocks and counts new assistant-start and
content-save requests: both zero. No page errors, and scene runs preserve local
draft storage. Browser choice/cancel/replace screenshots inspected. This proves
the editor can resolve the generated script and its newly staged text without
saving. No second model invocation. Egg/no-move rejection for this generated
closure still needs its own acceptance; native relearner coverage is separate.
