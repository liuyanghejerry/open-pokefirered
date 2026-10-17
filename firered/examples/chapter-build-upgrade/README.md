# Cross-build chapter save compatibility

`baseline` runs the original real AI region proposal and full spring chapter,
including travel, real trainer battle/custom move, reward, custom species egg,
revisit and save/reload. The checker exports the resulting test-only save with its
SHA-256 in the passed report.

`upgraded` applies the same context and region proposal plus a handwritten species
rename from STUDIO_SPRING_FINCH to STUDIO_SPRING_SONGBIRD. The new native build
loads baseline/scenario-save.json through actual SaveState/load_save before its
input sequence. It verifies party/egg, permanent quest flags, item count, unlocked
region, NPC binding, repeat interaction without battle/reward, and a second reload.

Both runtime reports pass with source_assets_unchanged=true. All serialized save
fields compare identically except the egg species ID, matching dex_seen ID, and
increased play_frames (preservation.json). Thus IVs, moves/PP, nickname, hatch
progress, inventory, money, PC, map and quest state are preserved. Final chapter
screenshot was visually inspected.

This is one actual generated old-build→new-build migration, not proof for all
historical versions or all retirement/remapping combinations. No real player save
was read or written. The migration delta is handwritten, not claimed as AI output.
16 verifier tests pass, including rejection of failed reports and tampered fixtures.

Reproduce baseline with the proposal/context/scenario in
../ai-chapter-region-surgical and a fresh output directory; then run the same checker
with upgrade-proposal.json, context.json, upgrade-scenario.json and
--load-fixture BASELINE_OUTPUT using a second fresh output directory.
