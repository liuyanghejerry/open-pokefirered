# Encore execution-entry evidence from original C

Pinned source: [pret/pokefirered at 037335f4c725d7c9aecdac87066f2002b4bd7e14](https://github.com/pret/pokefirered/tree/037335f4c725d7c9aecdac87066f2002b4bd7e14), BPRE revision 0.

This fixture preserves the 38-row output actually produced by compiling and
running literal original C. It is self-contained: reproducing the trace needs
Python 3 and a C11 compiler, and does not need an upstream checkout, ROM, save,
network, Rust binary, or Cargo. No ROM or personal save is included.

From the repository root, use a new output directory:

```sh
python3 firered/assets/recreation-battle-pp/encore-execution-native/reproduce.py --output /tmp/encore-original-c-reproduction
```

The script verifies `SHA256SUMS`, verifies original function bodies against the
extraction receipt, compiles `oracle.c`, executes it, and compares every output
byte against `trace.jsonl`. It refuses an existing output directory or any
output inside this preserved fixture. The output includes the host executable,
compiler log, fresh trace, check result, and reproduction receipt. The `/tmp`
output above is only an example; there is no dependency on its prior contents.

`check.py --trace /path/to/fresh/trace.jsonl` can also check an independently
produced trace. Its representative numeric assertions describe observations
from the frozen original-C output; they are not a second implementation of
Encore, and do not turn the host adapter into a full battle engine.

Optional upstream re-extraction, also to a new output directory:

```sh
python3 firered/assets/recreation-battle-pp/encore-execution-native/extract_from_upstream.py --upstream /path/to/pinned/pokefirered --output /tmp/encore-upstream-reextraction
python3 firered/assets/recreation-battle-pp/encore-execution-native/check.py --trace /tmp/encore-upstream-reextraction/trace.jsonl
```

That optional script verifies the checkout commit and extracts complete
functions, constants, native move initializers, and the complete battle script
file. The normal reproduction command never invokes it. The original
`oracle.c` and trace are retained byte for byte from the independently replayed
external audit:

- `oracle.c`: `3fa5ecad0cb50316060f209e095e370aeefc12220d7d1ee823f8df29c2d58433`
- `trace.jsonl`: `21f28dfa3379abbb4d0a2656713affe357848cc618f6f7df4ee0e28e27348d10`

## Executed scope and preserved evidence

`provenance.json` records source paths, complete function line extents and
SHA256 hashes, full input source hashes, the original `DisableStruct`, and
whether each complete function is actually compiled in the host oracle.
`source/` preserves every extracted complete function plus the complete
original `battle_scripts_1.s`. `oracle.c` includes literal complete bodies of:

- `HandleAction_UseMove`, `GetMoveTarget`, `Cmd_trysetencore`;
- `Cmd_metronome`, `Cmd_jumptocalledmove`;
- `GetBattlerSide`, `GetBattlerPosition`, `GetBattlerAtPosition`,
  `GetBattlerTurnOrderNum`, and `Random`.

The harness supplies semantic host globals, exact original covered move
metadata, setup states, and logging around the original LCG. Host structures
are field-compatible adapters, not GBA byte-layout replicas. Only the original
`AbilityBattleEffects` `COUNT_OTHER_SIDE` leaf is present; the rest of the
ability engine is outside this oracle. Script-effect pointers and the failed
Encore jump pointer are host adapters. Attack scripts, PP expenditure, accuracy,
damage, controllers, heap behavior, and CPU timing are not executed here.

The complete original `DoBattlerEndTurnEffects`, `CheckMoveLimitations`,
`AreAllMovesUnusable`, `GetWhoStrikesFirst`,
`SetActionsAndBattlersTurnOrder`, `SetMoveEffect`, and `Cmd_moveend` are
preserved as source evidence only. **The full end-turn engine has not been
compiled or run by this fixture.** No rephrased expiry algorithm is substituted
for it. Executing that engine would require authentic enclosing state and
script scheduling for its other effects; its retained source is not a passing
execution test. Natural product battle tests are still needed to prove the
complete lifecycle.

## Observed execution semantics

`HandleAction_UseMove` chooses in this order: no-valid-moves Struggle;
multi-turn/recharge lock; valid Encore ID at its recorded slot; overwritten
Encore slot; changed pending slot; ordinary selected move. Encore rewrites both
current/chosen move IDs and both current/chosen positions at action entry, then
retargets. It leaves the original input selection arrays and established action
order unchanged. The harness records those arrays separately.

`Cmd_trysetencore` takes the first slot matching `gLastMoves`, tests that slot's
PP, and rejects Struggle, Encore, and Mirror Move. A later duplicate with PP
does not rescue an empty first match. If the recorded slot is subsequently
overwritten, its new move executes and Encore ID/position/timer are cleared;
the old move remaining in another slot does not change this. The timer-start
nibble remains intact. Failure cases and controlled invalid-state precedence
cases are retained in the trace, rather than discarded to obtain passing rows.

`GetMoveTarget` SELECTED consumes `Random() % gBattlersCount` until it finds a
nonabsent opposing battler, including in singles. USER/BOTH do not draw target
RNG. Double RANDOM can draw once in `GetMoveTarget` and again in the later
`HandleAction_UseMove` RANDOM branch: seed 1 produces stored target 1, final
target 3. With Follow Me at 3, the first stage stores 3 without a target draw,
but the later stage still draws final target 1. The Lightning Rod and absent
controls retain their original source branches.

The full retained end-turn function shows a different cleanup boundary:
`battle_util.c:999` checks the stored slot, silently clears Encore ID/timer on
mismatch, otherwise decrements the timer and ends on zero or that slot's PP
zero with `BattleScript_EncoredNoMore`. Those end-turn branches retain the
stored position and timer-start nibble. This paragraph is source evidence,
not an executed end-turn golden.

## Legal called-move lock prerequisite

The executed complete `Cmd_metronome` changes Current only. The executed
`Cmd_jumptocalledmove(TRUE)` also changes Current only; FALSE changes both
Current and Chosen. Real original LCG seeds select Hyper Beam 63 or Skull Bash
130 while Chosen remains Metronome 118.

The complete retained `Cmd_moveend` writes `gLastMoves = gChosenMove` and
`gLastResultingMoves = gCurrentMove`. The original recharge/charging scripts
and `SetMoveEffect` store `gLockedMoves = gCurrentMove`, with the corresponding
recharge or multi-turn state. Thus a legal Metronome-called charge/recharge
route can leave LastMoves/Encore at Metronome 118 while the active lock is the
different called ID 63 or 130. The next action-entry routine selects that lock
before Encore. Direct ordinary Hyper Beam/Skull Bash controls do not prove this
different-ID route by themselves.

Rows named `source-derived-metronome-encore-vs-*` execute original Metronome
selection and original next action entry, but supply intermediate state at the
source-proven `SetMoveEffect`/`Cmd_moveend` boundary. They do **not** run the
whole previous turn or establish its full accuracy/damage/PP/controller RNG
stream. A natural `Battle.update` test must separately prove that route.
Rows named `structural-*` isolate precedence on controlled state combinations;
their names do not assert ordinary retail reachability.

## Trace fields

Each row retains current/chosen IDs and slots; input-selected ID and slot;
stored and final targets; Encore ID/slot/timer/start; raw hit marker; action;
four PP slots; physical turn order; Lightning Rod status and ability records;
and the complete observed random values. `rng_state_before_action` and
`rng_calls_before_action` separate entry from a preceding Encore duration
roll. `action_target_calls` is a delta, so an earlier Metronome target call is
not mistaken for a new call in the later locked action. Positions 0/1/2/3 mean
original player-left/opponent-left/player-right/opponent-right, not a port's
alternative internal index ordering.
