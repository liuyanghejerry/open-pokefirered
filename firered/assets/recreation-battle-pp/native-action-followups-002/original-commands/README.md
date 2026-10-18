# Native action follow-ups 002: original C command evidence

Source: [pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14](https://github.com/pret/pokefirered/tree/037335f4c725d7c9aecdac87066f2002b4bd7e14), BPRE revision 0. Product baseline for the audit was `f6f16a1ea99e7fa3bba8fd99d82b4d99256ec011`.

This independent fixture preserves two actual host-C outputs, **24 rows and
234 rows**. It does not replace or change the earlier 38-row Encore fixture.
All expected trace bytes came from compiling and executing original C bodies;
the checker does not recompute game rules or consult a Rust implementation.

Reproduce without an upstream checkout, ROM, save, network, or Cargo:

```sh
python3 /path/to/this/fixture/reproduce.py --output /path/to/new/native-action-reproduction
```

The output directory must be new and outside this fixture. The script checks
all preserved hashes, verifies complete literal bodies and ability fragments,
compiles both C translation units with a GNU-compatible C compiler, runs them,
and compares each output byte with the frozen native-C output. Binaries,
compiler logs, traces, and a receipt are written only to that new directory.
Original FRLG C contains GNU extensions such as `void *` arithmetic; this
fixture deliberately uses `-std=gnu11`.

Frozen trace hashes:

| Trace | Rows | SHA256 |
| --- | ---: | --- |
| `called-selection.trace.jsonl` | 24 | `106edc2e92ed2f6781e21510ad6b9958867170bc8391c4a0433ee66841347cae` |
| `command-prefix.trace.jsonl` | 234 | `9fae37f55f7622111078d8644dc4d6db4c8bf05f88b61ca0caeeb6463ad4ad3e` |

Optional re-extraction from an explicitly supplied original checkout:

```sh
python3 /path/to/this/fixture/extract_from_upstream.py --upstream /path/to/pinned/pokefirered --output /path/to/new/reextraction
python3 /path/to/this/fixture/check.py --directory /path/to/new/reextraction
```

That path checks the checkout commit and hashes of all 294 preserved source
inputs. It uses the included `upstream-adapter-seed.c`, whose hash is pinned;
it has no dependency on a previous fixture's location. The normal reproduction
path never calls the extractor or reads any upstream directory.

## What is original, compiled, and exercised

`provenance.json` records exact upstream paths, complete function line ranges,
SHA256 hashes, and each translation unit containing each complete literal body.
It preserves **46 complete original functions**, three original structs, the
complete original battle-script file, native ability-dispatch fragments, two
complete native species entries as data evidence, and the upstream input hashes.
Complete-body presence means the compiler received that body; it does not mean
all branches ran. Bodies retained from the previous adapter can be compiled
but unused. Original `AbilityBattleEffects` and `Cmd_datahpupdate` are explicitly
source-only in their full form.

The 24-row translation unit actually executes complete original
`Cmd_metronome`, `GetMoveTarget`, `Cmd_ppreduce`, `Random`, position helpers,
and the original nonlink controller PP packet/flag functions. It records the
chooser and target RNG boundaries separately. Its ability adapter includes
only complete original COUNT_OTHER_SIDE, COUNT_ON_FIELD, and CHECK_ON_FIELD
case bodies. It is not the full ability engine.

The 234-row translation unit additionally executes:

- Complete `HandleInputChooseMove`, `HandleInputChooseTarget`,
  `PreviewDeterminativeMoveTargets`, and `BtlController_EmitTwoReturnValues`.
  Actual D-pad DOWN selects physical move slot 2; target navigation uses the
  original target controller and A. Complete `HandleTurnActionSelectionState`
  receives that packet at its real WAIT_ACTION_CASE_CHOSEN boundary, calls
  complete `TrySetCantSelectMoveBattleScript`, and is followed by complete
  `HandleAction_UseMove` and `Cmd_ppreduce`. This proves the selected later
  duplicate slot remains the PP owner. The other action-selection phases,
  link handshakes, and sorting a new turn are outside this harness.
- Complete `AtkCanceller_UnableToUseMove`, `Cmd_attackcanceler`,
  `Cmd_attackstring`, supporting original sleep/Uproar/imprison helpers, and
  real `Cmd_return`. Covered cancellations are sleep, taunt, and zero PP.
  Metronome's original prefix has no setup `ppreduce`; its called command's
  PP reduction uses the caller's physical slot and the actual called target.
  Lightning Rod's flag is consumed by the original called canceller, which
  pushes the real return cursor and selects the announcement script; original
  `Cmd_return` resumes it without another target RNG call. Announcement text,
  pauses, animation and the later accuracy command are not run here.
- Complete native weather recovery, Rest eligibility/Rest, Stockpile,
  Swallow, Heal Bell/Aromatherapy, Wish, and Ingrain commands. Some rows
  explicitly supply command-entry state, then call original PP and command
  bodies in the order evidenced by the original scripts. This is command
  prefix evidence, not a replacement script VM or full-turn trace.
- Complete `Cmd_moveend`, invoked with native mode 1 at its real
  UPDATE_LAST_MOVES state. The original case writes LastPrinted/Last from
  Chosen and LastResulting from Current. Other move-end phases are not run.
  Complete original `Cmd_copymovepermanently` then consumes that actual native
  history: Sketch learns Metronome rather than the called Mean Look.

The command translation unit's partial ability dispatcher contains the
**literal original prologue, required complete case bodies, and postlogue**.
Those fragments are separately hashed. It executes original MOVES_BLOCK
(Soundproof), COUNT_OTHER_SIDE, COUNT_ON_FIELD and CHECK_ON_FIELD branches.
All other dispatch cases abort rather than fabricate an answer. The full
original ability function remains preserved for context and is not claimed to
be compiled whole.

## Important observed boundaries

Metronome's own native target metadata is DEPENDS. The complete controller
prefix therefore starts with the opposing left target. Its chooser changes
Current, retains Chosen=Metronome and both caller positions, and runs original
`GetMoveTarget` once for the called move. RANDOM does not get the action-entry
routine's second draw after this called selection. The traces distinguish
chooser draws, target draws and later work; they do not count an unexecuted
accuracy RNG draw as targeting.

The seed-1363 pressure case starts with the real controller target 1 without
Pressure, calls Mean Look, and resolves target 3 with Pressure. Complete native
`Cmd_ppreduce` changes caller PP 10 to 8, while the existing Mean Look book slot
keeps its PP. Separate rows retain later duplicate Metronome slot 2 as owner,
changing PP 7 to 5 while the earlier Metronome slot and called move slot remain
unchanged.

All three weather recovery moves share the original script. Command outputs
cover 135 weather/Cloud Nine/Air Lock combinations, full/near-full HP, minimum
one recovery, and wide unsigned-16-bit HP arithmetic. The wide HP and
absent-but-alive controls are **controlled structural states**, not claims of
ordinary retail route reachability. `raw_damage` is the original negative
healing request. The actual HP application/clamp in `Cmd_datahpupdate` is not
executed. Full HP sets target=self, retains prior damage, and does not query
weather abilities.

Weather `gLastUsedAbility` is an actual register side effect, not the lookup
filter argument. With initial register Soundproof=43 and battler 0 Static=9,
weather zero retains 43 without helper calls; active sun with no suppressor
ends with 9 after the two original queries; full HP retains 43 without queries.
The original ability prologue reads battler 0's ability when `special=0`;
it does not automatically set the register to Air Lock=76. Successful native
case-19 matches can then set the matching suppression ability.

Rest full HP writes raw damage=-maxHP before failing but leaves status intact.
Swallow with no stock preserves the old target/damage; full HP with stock clears
the stock and selects self. The fourth Stockpile command retains stock 3 and
sets MOVE_RESULT_MISSED while still spending the original PP. The preserved
script shows its subsequent animation path; this command fixture does not run
that animation. Sleep Talk-called Rest is supplied at its declared called
entry with the original NO_PPDEDUCT marker; its sleep gate fails without a
second PP payment. It does not claim to execute Sleep Talk's earlier chooser.

## Host adapters and explicit exclusions

These are semantic host globals and source-compatible fields, **not GBA struct
layout, memory addresses, encrypted Pokemon data, IRQ timing or heap evidence**.
`GetMonData` reads the few declared host-party fields used by the covered
commands; only the native Pikachu/Whismur ability rows are represented by the
host species table. Heal Bell/Aromatherapy execute native live-status changes
and emit the actual native party heal bitmask packet. Applying that packet to
the persisted party/PC is not part of this fixture.

UI/audio/printing leaves are omitted or no-ops. All four declared battlers are
alive for controller count/navigation tests. Controller completion is a
synchronous host acknowledgment. Pointers to native script destinations are
host sentinels; T1/T2 failure pointers do not claim a raw-GBA bytecode address
space. The obedience boundary is admitted with initial HITMARKER_OBEYS; the
out-of-scope obedience helper aborts if unexpectedly reached. Other unsupported
helpers, including replay Pressure adapters and unrelated move-end phases,
abort. No Coat/Snatch replay case is claimed by these 24+234 rows.

Metronome seeds are supplied at the declared original chooser-command entry,
after omitted visual/pause callbacks. Real native C LCG execution produces
the subsequent values. The complete prior frame/animation RNG stream is not
claimed. The command-only healing rows with unchanged RNG do **not** prove
that full healing moves have no RNG: original Wish/GreenStar animations can
consume their own RNG outside this prefix. Full script VM scheduling, later
accuracy/damage, animation/controller rendering, end-turn Wish/Ingrain effects,
story progress and actual platform gameplay require separate verification.
