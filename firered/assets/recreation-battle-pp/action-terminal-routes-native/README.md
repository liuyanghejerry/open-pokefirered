# Original battle terminal command routes

This small independent reference executes all four complete original `Cmd_end`, `Cmd_end2`, `Cmd_finishaction`, and `Cmd_finishturn` bodies from pinned `pret/pokefirered` commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`. No game-product Rust, private ROM or previous frozen oracle is changed or used to generate expectations.

Run `python3 reproduce.py`. It verifies frozen hashes/literal functions, normally compiles the self-contained `oracle.c` in a temporary directory, executes it, and requires its 384 JSONL rows to be byte-identical to `trace.jsonl`. Only Python's standard library and a C11 compiler (`CC`, default `cc`) are required. The actual normal run is recorded in `normal-reproduce-receipt.json`.

Each row sets active battler 0..3, result flags 0/9/255, battler count 1/2/4, and unique turn positions 0/last/count, with initial action `B_ACTION_EXEC_SCRIPT` 10. These are admitted scalar input boundaries. The host directly calls the named literal C command and logs before/after `flags`, `active`, `action`, `turn` and `count`. The actor field denotes this declared initial active battler; these four commands do not reference `gBattlerAttacker`.

The actual C results distinguish:

| Command | Result flags | Active battler | Action | Turn index |
| --- | --- | --- | --- | --- |
| `end` | Clears to 0 | Clears to 0 | TRY_FINISH 11 | Retains |
| `end2` | Retains | Clears to 0 | TRY_FINISH 11 | Retains |
| `finishaction` | Retains | Retains | FINISHED 12 | Retains |
| `finishturn` | Retains | Retains | FINISHED 12 | Sets to battler count |

The separate `terminal-script-routes.original.s` and `script-routes.json` preserve literal source slices proving which opcode each route uses: ActionSwitch→end2; PlayerUseItem→end; all four AI item scripts→finishaction; PokeFlute→finishaction. `terminal-opcodes.original.inc` contains the original assembly macros with opcodes 0x3D/0x3E/0xF6/0xF7; `terminal-dispatch.original.c` contains the four original command-table entries. File/line/body SHA evidence is in `functions.json`.

The fixture does **not** execute the script fragments as a VM, `HandleAction_TryFinish`, ability/faint/replacement callbacks, or `HandleAction_ActionFinished`. The earlier `action-finished-native` fixture independently covers the latter functions. This witness proves the entry terminal dispatch distinction, not an entire asynchronous battle. In particular, `end2` is not an alias for `finishaction`: a voluntary switch acquires TryFinish after its own script, while AI item and PokeFlute bypass it. Product tests must separately drive real controllers, Spikes KO/EXP and required replacement to confirm those barriers.

`functions.json` records exact extracted original strings. `oracle.c` contains those command bodies and original action constants byte-for-byte; the host declarations/vector loops/log formatting around them are adapters. No script pointer decoding, address-domain adapter or diagnostics are needed here. This directory is independent of the previously frozen reference fixture.
