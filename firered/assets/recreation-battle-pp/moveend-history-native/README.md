# Four-bank MoveEnd history and ActionFinished reference

This is an independent, normal host-C compatibility fixture for FireRed revision
`037335f4c725d7c9aecdac87066f2002b4bd7e14`. It does not run the Rust recreation,
whole battle VM, game UI, animations, or a complete turn scheduler.

Run from any directory:

```sh
python3 reproduce.py
python3 reproduce.py --reference /tmp/open-pokefirered-audit-reference
```

Both commands compile and execute the self-contained C fixture at `-O0` and `-O2`
in private temporary directories. Output must match all 50 frozen JSON lines
byte for byte. `--reference` additionally compares the 21 complete literal
functions against the original checkout. GNU C11 is used because inherited
original controller-transfer code uses GNU `void *` arithmetic. Compile flags
are recorded explicitly; `-w` suppresses legacy duplicate-macro/unused warnings.
No Cargo, network, ROM mutation, save mutation, or product build is performed.

## Executed original code and admitted boundaries

`oracle.c` retains the **entire literal Cmd_moveend**, and enters its
`MOVEEND_UPDATE_LAST_MOVES` state with original `endMode=1`. Thus only that
original switch case is executed before the original mode logic reaches the
command end. The harness does not replace it with a rewritten smaller history
function. The complete original `SpecialStatusesClear` and
`HandleAction_ActionFinished` then run. The full original 355-move table and
`GET_MOVE_TYPE` macro supply move effect/type values.

This entry is an explicitly admitted command boundary: incoming result flags,
attacker, target, chosen/current moves, absence/faint markers and existing
history can be fixtures. It does not prove that every such input is reachable
through a whole legal game turn. The absence and zero-HP controls specifically
do not claim that UseMove would dispatch to this command when already absent.
The safe ActionFinished cursor is always inside the four-action host array;
this fixture does not cover the native fourth-action address alias.

The eight self AGILITY/Conversion2 vectors cover actor IDs 0..3. AGILITY also
executes complete literal attack-canceller/attack-string/PP and statbuffchange
bodies. Conversion2 **history** success is an admitted effect result; its type
selection algorithm is not run here (the separate action-finished-native
fixture covers that command). Selected/called/current metadata is preserved.

The sleep controls run the complete original canceller from status1 sleep=3
and initial OBEYS clear. It actually chooses the original asleep script, leaves
sleep=2 and sets UNABLE. The original script excerpt proves its route to
MoveEnd; omitted text/animation/goto VM instructions are not claimed to run.
The capped AGILITY control actually runs original ChangeStatBuffs, obtaining
original missed bit1. The protected Psybeam row admits the original missed
result rather than claiming a complete accuracy command ran.

The late SandAttack chain actually runs AGILITY's admitted original prefix and
stat change, its history and AF, then SandAttack's original prefix and stat
change. The target accuracy falls 6 to5; the successful accuracy result is
admitted (no accuracy RNG), and the status move writes Ground/source3 onto
bank0 after bank0's earlier self action has finished. A following Conversion2
history row preserves this state until its own MoveEnd. No complete scheduler,
Pidgey species assertion, Conversion2 effect, or game round transition is claimed.

The five called Metronome/Coat/Snatch sequences reuse the previously frozen
identity fixture's original commands and original caller-selection seeds.
Interception arms, the native called selector, canceller handoff, stack return,
OR-word marker command, role swap, replay prefix, and SwordsDance stat command
are executed; movies, text, pauses, ThunderWave paralysis and full effect scripts
are outside the scope. The selected-target PsychUp case uses the actual original
move table's Snatch-affected selected-target metadata; its Snatch arm is admitted
and its stage-copy effect is omitted. Its native canceller, role/stack commands,
MoveEnd and AF are executed.

## Bank meaning and conclusions from the C execution

All three banks are output in **native ID order 0,1,2,3** at `before`,
`before_moveend`, `after_moveend` and `after_action_finished`. Their declarations
are original `u16 LastLanded[4]`, **u16 LastHitByType[4]**, `u8 LastHitBy[4]`.
Static assertions enforce element widths. `original-history-declarations.h`
contains original declaration lines. This is numeric native-declaration width,
not an assertion that every host struct matches GBA addresses or layout.
One explicitly diagnostic row uses u16 type sentinels 0x100,0x1234,0xffff and0;
those sentinels are not legal elemental type values. Other rows use valid types.

The old 42-row identity fixture has a narrower u8 type bank and remains unchanged.
It is evidence about role identity only; it is not cited as raw u16 history proof.
Its full source/trace SHA are recorded in provenance.

The full original UPDATE_LAST_MOVES shows and the new output confirms:

* attacker absence and originally chosen BatonPass block the history group;
* target FAINTED marker blocks only LastHitBy; zero HP alone is not that marker;
* LastHitBy[target]=attacker is independent of OBEYS/NO_EFFECT/UNABLE;
* OBEYS and no NO_EFFECT write current move/type; other results write landed
  UNAVAILABLE and preserve old type;
* LastPrinted is handled outside the absence/BatonPass gate;
* AF clears only the final native attacker's incoming landed/type and preserves
  all four LastHitBy sources;
* Normal type0 is a real value; landed NONE0 and UNAVAILABLE65535 are distinct;
* legal selected PsychUp/Snatch enters MoveEnd as attacker1/target0/SWAP but the
  original history stage restores attacker0/target1. AF consequently clears0.
  The five older called replay profiles still finish as attacker1.

In particular, failed self AGILITY and sleeping self AGILITY that reach this
stage also set source=self. A blanket success-only source-write guard would be
incorrect. Nonself Psybeam failure or sleep writes target3 source0 while actor0
retains its incoming source1 even after AF clears actor0's incoming move/type.

## Host leaves, adapters and exclusions

The old host declaration subset is enlarged to the complete original
SpecialStatus definition (20 bytes) and the original BattleMove definition.
Other host structs are narrow field containers, not a complete ROM ABI.
`functions.json` hashes 21 requested complete literal functions.
`host-functions.json` classifies the inherited host support and original-body
attachments; the complete source remains reviewable. Some functions have a
literal body and a logging wrapper under an original preprocessor alias,
notably GetMoveTarget and Random. The wrapper records values/call counts and
calls the literal original; it does not draw extra random values.

Opaque/adapted leaves are deliberately bounded:

* held-item lookup accepts only ITEM_NONE; ability dispatch supports the admitted
  no-blocking/Pressure cases and counts calls, not all ability side effects;
* the statbuff Protect leaf only admits not-protected and returns false; it
  aborts if asked to resolve a protected stat change. The protected-result row
  does not call this leaf;
* pointer adapters resolve fail-script tokens and one explicit marker-OR token
  0x1001 to host gHitMarker. They are not general GBA address decoders;
* native scripts are static pointer-identity tokens except the explicit command
  bytes used by the driver. UI/text/sound/palette/sprite leaves are no-ops;
* original controller emission builds packets, but controller consumption,
  encrypted party storage, link transport and permanent party application are
  not executed;
* host party/species field lookup and live-count helpers are restricted field
  adapters. CountAlive/default-target UI, obedience, damage, item effects,
  various UI/controller, sprite and other out-of-scope paths abort if called;
* no full MoveEnd contact/item/faint/EXP/learn/replacement/TryFinish barrier or
  ability-induced native-attacker mutation is claimed. Only the admitted
  UPDATE_LAST_MOVES role restoration and immediate original AF are compared.

`original-script-routes.s` and `script-routes.json` are literal source witnesses
for effect/terminal routing, not an executed whole script interpreter.

## Development failures retained separately

The first local attempt stopped at an intentionally aborting obedience leaf in
the late-action host fixture, because its action-local admission omitted OBEYS.
Its stdout/stderr are preserved as `run-first.*` outside the packaging manifest.
The host's admitted ordinary-action OBEYS condition was made explicit, leaving
all original bodies unchanged. Final normal O0/O2 and standalone reproduction
succeed. This was a harness admission error, not a recreation/game failure.
