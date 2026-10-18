# Choice -> history -> ActionFinished, original C attachment

Pinned original revision: `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
This separate 12-case fixture leaves the older 50-row four-bank and 42-row
identity attachments unchanged. It uses no Rust output to form expectations.

```sh
python3 reproduce.py
python3 reproduce.py --reference /tmp/open-pokefirered-audit-reference
```

Both variants compile and execute ordinary local GNU C11 at O0 and O2 and require
byte-identical JSON output. No Cargo, game/save/ROM changes, network, UI claims,
or complete native ABI claims are involved.

## Actual command order

The complete original `Cmd_moveend` is unmodified. Its first invocation enters
state6 `MOVEEND_CHOICE_MOVE`, with original endMode2 and endState15. It naturally
runs Choice6, ChangedItems7, AttackerInvisible8, AttackerVisible9 and returns
with state10 after emitting the original sprite-visibility controller packet.
The host logs this return, acknowledges only that emitted packet, and invokes
the same original command again. A distinct target generates another return
at state11; a restored self target skips that extra packet. The command then
naturally runs ItemEffectsAll11, KingsRockShellBell12, Substitute13 and
UpdateLastMoves14. Original mode2 reaches endState15, sets COUNT, advances
script PC by3 and stops before MirrorMove15/NextTarget16. Complete literal AF
runs immediately afterward. No intermediate moveendState is installed by the
host: all states after entry6 come from the original command itself.

The literal original `BtlController_EmitSpriteInvisibility` constructs its real
4-byte packets through the inherited original local buffer transfer. Native
MarkBattlerForControllerExec sets the bit. The host completion of that visibility
packet is explicitly an adapter, not a complete sprite/controller implementation.
The driver never dispatches another command while that bit remains busy.

The first actual return is always state10, before UPDATE has run. Therefore its
Choice, native attacker/target and four history banks separately witness the
pre-swap Choice owner. `after_update_last` witnesses the restored owner;
`after_action_finished` witnesses the original cleanup owner.

## Twelve meaningful inputs

Six selected PsychUp/Snatch vectors run the original canceller handoff,
snatchsetbattlers, marker OR, swap, return, and replay prefix. At the admitted
Choice entry they have attacker1, target0 and SWAP set. The item/Choice and
PsychUp effect-result fields are explicit fixture inputs, not a whole legal
turn's prior item lifecycle. Original PsychUp metadata is selected-target and
Snatch-affected. The thief can legally know both SNATCH and PSYCH_UP.

1. Thief1 holds Band and knows original chosen PsychUp244: Choice writes bank1.
2. Only caller0 holds Band: Choice writes no bank, despite later restoring0.
3. Neither holds Band: no Choice write.
4. Thief1 holds Band but does not know244: original move-validation loop clears1.
5. Failed effect bit32: does not suppress ordinary Choice capture; history becomes
   UNAVAILABLE while LastMoves/LastResulting still follow OBEYS.
6. OBEYS clear: suppresses Choice capture; restored attacker0 LastMoves/Resulting
   become UNAVAILABLE. The original source write remains independent.

Four more vectors use selected/called self SwordsDance/Snatch and
selected/called ThunderWave/Coat. Called selectors run the original Metronome
body with declared selector-entry seeds266/318; Current14/86 and Chosen118
remain independent. Self Snatch finishes as attacker1/target1. Coat finishes
as attacker1/target0 with no pending SWAP restoration. SwordsDance's original
stat command is executed; ThunderWave paralysis and PsychUp stage copying are
omitted effect-body leaves with admitted success flags.

Two admitted ordinary BatonPass command boundaries isolate its Choice exception:
success skips capture, while FAILED permits capture226. The original history
BatonPass gate blocks the later history group in both. No actual switch-in or
BatonPass replacement is claimed.

## Conclusions observed from the literal C execution

For selected nonself PsychUp/Snatch with thief Band/known chosen:

* before Choice: native attacker1/target0/SWAP;
* first native return: Choice `[0,244,0,0]`, still attacker1/target0;
* UPDATE restores attacker0/target1, writes LastMoves0=244 and target1 incoming
  PsychUp/Normal/source0;
* AF clears incoming move/type of0 and leaves Choice1=244 intact.

Thus one owner cannot be used for both Choice and the later history/AF. Restoring
scheduled caller0 before Choice is observably wrong in the caller-only Band
control. Keeping thief1 as all later owners is observably wrong for LastMoves
and AF. Selected/called self Snatch and Coat remain separate valid controls.

All history arrays retain original element declarations: u16 landed, u16 type,
u8 source, in native ID order0..3. Original full355 move data and complete
SpecialStatus are retained. Other host containers are narrow field adapters;
this does not establish a complete GBA address/register ABI.

## Explicit bounded leaves and admissions

`ItemId_GetHoldEffect` is a **bounded original-data admission**, accepting only
ITEM_NONE0 -> HOLD_EFFECT_NONE0 and ITEM_CHOICE_BAND186 -> hold29. The complete
original item record and its source metadata are in `choice-band-original.json`.
It is not the complete original item lookup/runtime. Items and initial Choice
locks are admitted at state6 after the native role handoff, rather than claims
about prior whole-turn item acquisition or a prior Snatch action's lock.

`ItemBattleEffects` admits only original MOVE_END3/KINGSROCK_SHELLBELL4 calls,
argument battler0/checkMoveTurn=false, and a four-battler field containing only
None/Band items; it returns no side effect in this bounded domain. No other
held-item behavior is claimed. The complete command's original item phases,
looping and order are retained; the leaf implementation is deliberately bounded.

Other inherited adapters are unchanged from the frozen 50-row host: local
script-token/marker-OR pointer maps, logging wrappers around literal Random and
GetMoveTarget, neutral/Pressure ability support, no-op text/sound/palette leaves,
field-only party/species containers, and aborting out-of-scope obedience,
damage/item/visibility helpers. This fixture has no semi-invulnerable status;
WasUnableToUseMove's out-of-scope branch is short-circuited and not executed.
No contact/faint/EXP/learn/replacement/TryFinish or complete effect VM is run.

The 22 audited complete literal functions, including full Cmd_moveend, AF,
SpecialStatusesClear, native handoff commands and sprite packet emitter, are
recorded in `functions.json`. The bounded item adapters and test orchestration
are not mislabeled as literal original functions. `history-support.c` contains
host snapshot/setup utilities; its unused UPDATE-only helper is never called
by this attachment's main. `legacy_identity_main` is also compiled but not run.
