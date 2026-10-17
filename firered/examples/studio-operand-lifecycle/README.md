# Stable script resource lifecycle

This stage continues the actual Codex scene from `../studio-script-operands/ai/result.json` with explicit typed-tool/manual refinements. No additional model request is claimed.

The shared operand catalog now exports stable identities, including numeric selector aliases. Suggestions merge pending deletions and display edits using those identities. A custom trainer ID `BEN` no longer hides native trainer `YOUNGSTER_BEN` just because the native display name is BEN. Undo restores retired suggestions. Trainer removal excludes known trainer display-name fields and complete Rust line comments from bare-ID matches, while preserving script and engine-code references. Save groups retain original browser storage keys so numeric deletion submissions clear their stable-ID drafts.

Evidence:
- `backend-verified.log`: 20 tests, including identity collisions, metadata aliases, native protection, actual unused BEN retirement, real bare-ID script rejection, engine line-comment/code distinction and existing trainer retirement regressions.
- `choices.log`: pure frontend merge checks for numeric deletion, display edits, undo and immutable source.
- `browser-final/report.json`: apply/undo/reapply the retirement refinement, mask pending resources, preserve an unrelated native display-name draft, save, clear deletion drafts and reload.
- `runtime/report.json`: compile actual Codex base plus the UI-submitted refinement; the NPC grants the replacement potion, custom BEN is retired and native YOUNGSTER_BEN retains its name.
- `payload-equivalence.json`: runtime input from the earlier successful write is byte-equivalent after canonical JSON encoding to the final UI save (which additionally fixes cleanup).
- `current-backend.json` and `current-build/report.json`: current local server metadata and rebuilt browser smoke.

Earlier browser directories retain diagnostics for the real display-name false-positive and post-save ghost draft. Tests use owned mutable files and disposable projects, not formal game content or user saves. Static reference checks are still conservative outside the explicitly fixed display fields and full line comments; arbitrary engine semantics and whole-game completion are not claimed.
