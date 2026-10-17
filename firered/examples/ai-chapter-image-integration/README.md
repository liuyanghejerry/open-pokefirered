# Combined AI chapter and image pipeline acceptance

This fixture combines the actual unchanged Codex proposal from
`../ai-chapter-egg/proposal.json` with the real three-facing ImageGen sprite
refined in `../image-pipeline-persisted`. Only the existing chapter context's
`spring-gardener-ow` asset is substituted and rebound to its original
`OBJ_EVENT_GFX_STUDIO_SPRING_GARDENER` identity. This integration step was
performed by the coding agent, not returned by that original model job.

The project context revision is freshly captured, then the shared validator
checks the complete context and original model proposal before isolated saving.
The scenario preserves the original chapter playthrough and adds an explicit
three-frame NPC binding assertion and screenshot after final save/reload.

Coverage: actual travel from Pallet Town through the new path to the garden;
custom location labels/music; custom quest interface and cancellation;
trainer battle with custom move; once-only custom medicine reward;
custom-species egg gift; reload and repeat interaction without duplicate rewards;
persisted ImageGen-derived NPC graphics in the same compiled project.

The native engine test cannot prove audible browser output or final art quality.
The existing browser chapter evidence separately exercises actual audio playback.
Direct webpage ImageGen generation still requires local API configuration.

Result: `runtime/report.json` passed with `source_assets_unchanged=true`.
All 50 steps completed. The final reload screenshot (`scenario-049.png`) and
custom quest UI (`scenario-016.png`) were visually inspected.
