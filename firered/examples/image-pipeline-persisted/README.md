# Image draft → persisted NPC acceptance

The real existing ImageGen draft `4c649735560e41f99fa8e0398680f74d`
(春泉园丁 · 三朝向参考草稿) was opened through the Studio browser import
and pixel refinement workflow. The indexed bundle has three distinct 16×32
frames and retains its source draft reference. A pixel edit and undo/redo were
exercised; this is a workflow sample, not user-approved final art.

`proposal.json` is a handwritten verification fixture, **not model output**.
It registers the refined bundle as `OBJ_EVENT_GFX_STUDIO_IMAGE_GARDENER`,
creates a message/script, and binds the existing PalletTown sign lady to it.
The browser refinement check mocked the final save; this separate run closes
that boundary by actually saving and building in a disposable project.

Run from the repository root (choose a fresh output directory):

```sh
python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/image-pipeline-persisted/proposal.json \
  --context firered/examples/image-pipeline-persisted/context.json \
  --scenario firered/examples/image-pipeline-persisted/scenario.json \
  --output /tmp/image-pipeline-runtime-new
```

Captured contexts are revision-bound; if the project changes, revalidate and
capture a fresh equivalent context instead of disabling revision checks.

`runtime-three/report.json`: passed; source assets unchanged.
`runtime-three/build.log`: native engine compiled and gameplay scenario passed.
The scenario asserts the three-frame sprite binding, approaches/interacts with
actual game inputs, checks the dialogue, then saves/reloads and checks the
binding again. `scenario-005.png` (dialogue) and `scenario-010.png` (reload)
were visually inspected: the gardener is visible in both and the intended text
is rendered. No real player saves were opened or modified.

An earlier single-frame trial was correctly rejected by NPC asset validation;
three-facing source art was used instead of duplicating a single frame.

This proves persisted asset registration and runtime use. It does not prove
new in-editor API generation (local API configuration remains unavailable),
all direction animations, or final art quality. The generated source remains
available for further user refinement.
