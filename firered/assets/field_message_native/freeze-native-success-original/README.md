# Native predicate success boundary

`original-function.c` preserves the complete `RunScriptCommand` from
pret/pokefirered commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`,
`src/script.c`. `verify.py` compiles it at O0 and O2 and checks four rows.
The readiness predicate and one bytecode command are declared host leaves.
The unreachable ARM null-script HALT is mapped to abort for host compilation.
This fixture does not emulate freeze tasks, objects, graphics or hardware.

A successful native predicate sets BYTECODE mode and returns without fetching
an opcode. Only the following call fetches the next command. The Legacy
`ScriptWait::Freeze` success branch incorrectly fell through to command
execution. Its fix preserves the successful wait result and returns instead.

Runtime checks:

- `successful_legacy_freeze_callback_defers_the_next_opcode`: stationary
  `lock` and `lockall`, untouched next opcode and retained control ownership.
- Existing moving-player and moving-selected-NPC freeze checks.
- `the_box_lands_then_prints_its_first_glyph_the_frame_after`: actual uploaded
  window pixels, P+4 blank box and P+5/P+9/P+13 glyphs at MID speed.
- `typewriter_cadence_matches_decomp`: actual CPU painted stream, one VBlank
  before pixels, including the seven-frame gap across CHAR_NEWLINE.

The visible arrival expectations remain the original measured values from
`docs/regression-m895`, `regression-m896` and `regression-m899`; the checks read
the shared native window rather than the retired decorative Dialogue object.
Full trainer scripts, every wait opcode and whole-game parity are outside
this fixture's scope.
