# Explicit hole-warp script support

Reference: https://github.com/pret/pokefirered/blob/master/src/scrcmd.c (ScrCmd_warphole) and https://github.com/pret/pokefirered/blob/master/src/field_tasks.c (IcefallCaveIcePerStepCallback).

warphole MAP uses the player’s current tile as the destination coordinate. The caller owns the original delay/hide/sound sequence. The executor enters the destination, applies the existing fall arrival fade without replaying those delays, waits for destination map callbacks and resumes the caller. Shared authoring validation and scene preview accept explicit existing map destinations. MAP_UNDEFINED/fixed-hole state is rejected rather than guessed.

Tests: authored destination load callback is observed by the resumed script, coordinates are retained, arrival fade ends, controls release; nonexistent/undefined destinations and malformed arguments reject. 24 authoring service tests and 25 warp regressions passed. This is a prerequisite for Icefall content, not a completed ice puzzle: STEP_CB_ICE, crack flags/metatile restoration and full native fall/ice input acceptance remain outstanding. No Icefall records were falsely marked runnable.
