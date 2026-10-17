# Native movement authoring coverage

The runtime already understands actions which Studio's whitelist omitted.
The shared movement catalog now includes the nurse bow, obstacle break
animations, turning jumps, faster/normal/slower/slowest in-place steps,
fast-facing and slow-animation running aliases, and zero-frame delay.
Timing follows `firered-data/src/movement.rs`; existing action IDs are retained.
The UI and AI authoring schema consume the same catalog and validation.
Obstacle animation does not itself promise persistent removal or quest flags.

Evidence:
- `python.log`: two transaction tests passed, including actual isolated save/read,
  typed script references and rejection of invalid directions/delay values.
- `runtime.log`: five existing movement data/runtime-contract tests passed.
- `browser.log`: new actions selected, relative path preview checked, script
  bound, batch validated, draft restored after reload; final save mocked.
- `editor.png`: manually inspected; right step, turning jump, nurse bow and end
  display correctly with total duration 80 frames.

This extends supported authoring, not the runtime instruction set. It does not
complete map-local sequence management or prove every animation's visual result.
