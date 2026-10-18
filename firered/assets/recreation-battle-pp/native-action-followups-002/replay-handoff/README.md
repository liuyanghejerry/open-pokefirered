# Independent native Coat/Snatch handoff command witnesses

This is an external, independent attachment to the frozen 24+234-row original-C
package. It does not modify that package, the old 38-row fixture, or product code.
The source is pinned to `037335f4c725d7c9aecdac87066f2002b4bd7e14`.

```sh
python3 reproduce.py --output /absolute/fresh/output
```

Python 3 and GNU-compatible `cc` are the only dependencies. The generated
`replay_handoff.c` contains every complete original function body used by this
experiment. Reproduction checks literal body hashes and compiles/runs that file;
it needs no `/tmp`, upstream checkout, ROM, Rust binary, save or network.
Optional `extract_from_upstream.py --upstream PATH --output FRESH` can reconstruct
the generated C from the pinned checkout and preserved adapter seed. The frozen
trace is actual original-C stdout, not hand-authored rule expectations.

There are 37 rows: native setup, original Metronome caller prefix, real chooser
and target LCG, native interception, original script PP, real target/stack return,
called replay prefix and (Snatch only) actual stat change. The decisive values:

- Seed318 chooses ThunderWave86 while Chosen stays Metronome118; RNG values
  46165,44922,61089 choose target1. Original Coat script charges caller10→8 under
  target1 Pressure, `Cmd_various` returns attacker1/target0 (or admitted FollowMe2),
  then replay neither selects a new target nor spends PP again.
- Seed266 chooses SwordsDance14 while Chosen stays118; sole draw22541 and target0.
  Original Snatch script charges caller10→9 before original snatchset/swap makes
  attacker1/target1. Native ChangeStatBuffs raises thief stage6→8. Original base
  Snatch PP is10, setup charges10→9; MagicCoat base15→14.
- Both-pressure controls actually enter complete `PressurePPLose`, emitting the
  original nonlink controller PP update and charging the interceptor once more:
  Coat14→13 or Snatch9→8. Replay does not repeat that fee.

This is **not a full native script VM, natural prior turn, visual or end-turn
oracle**. The host explicitly admits two action-entry contexts and invokes native
commands in original script order, omitting pause/text/animation instructions.
The FollowMe witness admits that state at the original return opcode. The full
source script prefixes and detailed host/source-only boundaries are in
`script-prefixes.json` and `provenance.json`. All literal functions, metadata,
raw commands, selected branches and virtual pointer ownership are documented
there; functions compiled into the inherited unit but not reached are not claimed
to have executed. In particular no ThunderWave accuracy/paralysis, natural turn
scheduler, encrypted party persistence, rendering or heap-layout equivalence is
proved here.
