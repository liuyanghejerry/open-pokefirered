# AI frame copy and manual refinement

Real Codex task `60134a5b4e464b86aaaf915e1b7b5a23` received the prior three-frame visual fixture and an explicit request to replace frame 2 with frame 0 without mirroring. It returned one `assets.frame.copy` operation, completed with exit 0 and passed shared proposal validation. The complete resulting asset equals the input except for frame 2.

The real browser restores the actual task, reviews the single changed frame, applies it, compares the whole asset, reloads, undoes/redoes, then makes a manual pixel edit and undoes that edit back to the AI result. No new model requests or content saves occur. Screenshots inspected.

The tool copies between existing frames of one sprite and supports optional horizontal/vertical mirrors. It preserves frame count, palette, dimensions, FPS and bindings; it does not authorize whole-frame replacement from a selection-only request. It shares standalone and project draft conflict/transaction handling with sparse pixel edits.

18 Python tests passed, including exact copy/mirror preservation and same-transaction creation→copy→paint→isolated save/reload. Real project assets and player saves were not changed. This is not runtime animation or final-art acceptance.

Review layout was also checked at 1500, 768 and 360 viewport widths. Before/after/difference figures now wrap within the sidebar instead of requiring horizontal scrolling across the whole comparison. Intrinsic 64×64 canvas pixels remain unchanged. See `layout-results.json` and layout screenshots.
