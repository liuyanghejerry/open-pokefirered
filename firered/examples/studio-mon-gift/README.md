# Once-only Pokémon gift authoring

`script.mon-gift` creates held-item Pokémon gifts with distinct party, PC, already-claimed and all-full text. A successful gift sets its own persistent flag; an all-full result leaves it unset for retry. The same capability is available in the manual new-script dialog, generating four text records and a reversible proposal. NPC binding uses existing map/event tools. Associated script editors receive the common operand metadata.

The script command catalog exposes two/three `givemon` operands. Literal levels are checked as 1–100 decimal/hex; variable levels resolve at runtime and clamp to that range. Native two-operand behavior remains available.

Accepted evidence:
- `backend-verified.log`: 22 template, form, resource, pending species/item dependency and existing script validation tests.
- `ai/report.json`: actual Codex authors the seven-operation map/four texts/gift/NPC scene and saves its unchanged proposal in isolation.
- `runtime-verified/report.json`: five tests compiled from that actual proposal: party with held item and saved repeat prevention, PC gift, all-full/free-slot retry, variable/hex/bounded levels and legacy two-operand form.
- `browser-verified/report.json`: manual dialog, resource choices, generated proposal, held-item form, invalid-level rejection/correction, save/reload and blank-script regression. The UI level was refined to 35 independently of the AI runtime fixture at level25.
- `native-regression/report.json`: existing Eevee party/PC and research-lab entry regressions in owned disposable crates.
- `current-build/report.json` and `dialog-layout.json`: current local browser smoke and final centered compact dialog layout, visually inspected.

Earlier runtime diagnostics found hex levels silently falling back through the generic token parser. Earlier browser diagnostics found the new module missing from the server resource allowlist. Both are fixed. Later dialog styling removes inherited full-height layout. No test content or user saves were written to formal source. Whole-game authoring remains incomplete; nickname selection, eggs and exhaustive original story variants are separate scope.
