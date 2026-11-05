# Original waitmovement callback boundary

Preserved complete original functions from pret/pokefirered commit
`037335f4c725d7c9aecdac87066f2002b4bd7e14`:

- `ScrCmd_waitmovement` and `WaitForMovementFinish`, `src/scrcmd.c`.
- `SetupNativeScript` and `RunScriptCommand`, `src/script.c`.

Run `python3 verify.py` to compare six rows at O0 and O2. The zero operand
retains the previous moving ID; a nonzero operand replaces it. In both cases
the command registers a native predicate. An unfinished movement keeps it
native; a successful predicate restores bytecode without fetching a command;
the subsequent invocation fetches the next opcode.

Operand reads, VarGet, current map and object movement completion are explicit
host leaves. The unreachable ARM null-script HALT maps to abort. This does
not emulate object movement, task scheduling, graphics or complete gameplay.
The Game integration regression additionally exercises a real Task50 delay
and StepEnd sequence and an already-stopped object through physical idle
updates, checking no opcode or variable update on the successful poll.
