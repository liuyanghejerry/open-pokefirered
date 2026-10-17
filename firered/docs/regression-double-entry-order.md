# Double initial entry order

`battle_main.c:2856–2891` sorts native battler ids [0,1,2,3] with the
pairwise GetWhoStrikesFirst(..., TRUE) loop before initial abilities. Equal
speeds spend a fresh Random & 1 per compared pair; selected move priorities
are ignored. ON_SWITCHIN effects are speed sorted, then Intimidate and Trace
are native-id scans (battle_util.c:2217–2290).

DoubleBattle now uses that initial ordering for both its immediate standalone
constructor and its deferred live send-out completion. Weather, Intimidate
and Trace are separate passes; copied weather/Intimidate is not activated by
the Trace script, which only prints the copied ability. Switch-in entry
processing also applies Intimidate before Trace.

Trace selects randomly only when both living opposing slots have nonempty,
non-NONE abilities. One eligible slot is taken without a draw; none leaves
Trace unchanged without a draw. Native candidates remain in flank order.

Double effective speed now applies weather multiplier before stage ratio,
then Thunder Badge speed boost for player slots, Macho Brace and paralysis.
Game passes FLAG_BADGE03_GET separately from the offensive/defensive badge
boost struct. Existing Quick Claw comparison still uses random_turn_number.
Its initial value across battles is not established by this stage.

Three tests cover weather/Intimidate/Trace pass order, no immediate copied
ability reactivation at initial entry or switch-in, six fresh equal-speed
pair coins, zero/one/two Trace candidates including a fainted slot, and the
integer ordering of weather/stage/badge/brace/paralysis. The existing Game
shared-RNG integration now includes its genuine equal-speed comparison
before Trace, and verifies field and battle audits remain equal.

Native evidence uses a controlled private v57 save: only the Twins defeated
marker is removed and player ability/speed fixtures are changed to fast
Drizzle and slow Drought. Normal Route14 NPC interaction reaches send-out.
Weather stays clear during intro and ends in permanent sun after entry.
This checks the native code path, not a naturally acquired legal party.
The original checkpoint remains unchanged. Evidence and full test results:
assets/recreation-double-entry-order.

This is source-backed semantic ordering, not a new original-CPU oracle.
Live entry pages are now processed sequentially; see
regression-double-entry-pages.md. Original battle-script instruction/controller
timing still requires a trace. Forecast and original global
Trace/Intimidate armed status handling on complex simultaneous replacements,
exact startup Quick Claw state, original CPU phase and the complete renderer
remain unproven. Whole-game completion is not claimed.
