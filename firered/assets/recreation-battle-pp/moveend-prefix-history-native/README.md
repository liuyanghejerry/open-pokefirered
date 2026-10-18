# MoveEnd history preceded by original accuracy and type commands

Pinned original `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
Run `python3 reproduce.py` (optional `--reference <pinned checkout>`). Both
-O0 and -O2 builds execute copied C and must reproduce all 80 JSON rows.
No Cargo, ROM, game process, networking or save access is required.

The entry is an explicitly admitted command boundary, not a whole legal turn.
All four banks initially hold LastLanded=SAND_ATTACK(28), LastHitByType=GROUND(4)
and a declared old source. The four native actors each execute 20 controls.
Complete literal Cmd_accuracycheck, JumpIfMoveFailed, AccuracyCalcHelper,
JumpIfMoveAffectedByProtect, CheckWonderGuardAndLevitate, Cmd_typecalc,
ModulateDmgByType, AttacksThisTurn, TrySetDestinyBondToHappen,
Cmd_presentdamagecalculation and Cmd_orbyte are executed where applicable.
Full original Random, canceller/AtkCanceller (sleep/Protect controls), move
355-entry table, accuracy ratios and type-effect table are retained. MM enters
complete literal Cmd_moveend at UPDATE_LAST_MOVES with original endMode1;
complete HandleAction_ActionFinished then runs from a safe admitted cursor.
Earlier MoveEnd phases, scheduler, real controller packets, printers and movie
VM are outside the executed composition.

The original functions are hashed and checked against copied compiled bodies;
--reference checks all 32 named complete functions, original table declarations
and source-only script-route excerpts. Inherited host functions not listed in
functions.json are NOT claimed to be complete literal original functions.
The host declares a name-based superset of BattleMon/Protect/Enigma fields and
does not claim native structure layout. AbilityBattleEffects retains the old
fixture's bounded query branches; ABSORBING accepts only NONE/WONDER_GUARD/
LEVITATE and returns no absorption. All admitted cases lack absorbing abilities.
Held item is NONE; item param returns0 and unexpected items abort. Tutorial
accuracy branches abort if reached; no tutorial battle flag is admitted.
Coordinates/target producers are not invoked here. Text/record/register/packet
leaves merely record or admit the requested operation. One failure pointer is
a declared symbolic target used by every conditional script operand. The orbyte
control retains the original u32 pointer read and is admitted only at checked
low addresses under -fno-pie/-no-pie; no general host/GBA ABI equivalence follows.

Observed distinctions (see observed-summary.json, not handwritten expected data):

- Present/Tackle random miss, normal-accuracy semi-invulnerability and Protect
  run actual pre-MM clear-to-zero. MM subsequently sets Landed=65535 and leaves
  the type0. Miss diagnostics execute CheckWonderGuardAndLevitate itself.
- Wonder Guard and Levitate actual typecalc also clear0. Pure Normal/Ghost
  matrix immunity only sets flags8, preserving the old Ground4 at that point.
- Present damage/full-HP choices following pure matrix immunity retain4 through
  MM. Its wounded-heal chooser clears flag8; successful MM writes Normal0.
  Only selection/history commands run: no actual target HP commit is claimed.
- NO_ACC_CALC_CHECK_LOCK_ON while semi-invulnerable jumps directly, without
  JumpIfMoveFailed or MISSED. The subsequent original orbyte FAILED then MM
  preserves4. A lock-on bypass control instead advances the original command.
- ButItFailed-only and sleep retain4 before/after MM; AF independently clears
  its current actor's incoming banks, including the self-sleep control.

This attachment corrects an earlier overgeneralized review: MM preserving a
prior type on failure alone does not establish whether an earlier real command
already cleared it. Conversely, pure matrix typecalc is not the same clearing
path as ability typecalc. No production equivalence or gameplay pass is inferred
from this command-boundary evidence alone.
