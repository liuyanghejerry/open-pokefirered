# Surf get-on/off animation regression

The original US ROM CPU executes eight controlled held actions: four directions
of JumpSpecial (0x46–0x49) and JumpSpecialWithEffect (0xA6–0xA9).
Each case contains 40 callbacks, recording 15 outputs: animation state/picture,
flips, held completion/step, sprite displacement and jump height.

The Game matrix compares all 15 fields for the first 32 callbacks, then separately
checks the following task callback keeps riding after mounting or switches to
normal graphics and removes the blob after dismounting. Free surfing uses
PlayerWalkFast (eight callbacks per tile), without setting the running-shoes flag.

Run `python3 tools/compare/verify_surf_animation_rom.py --rom ROM --state STATE
--output OUTPUT` from firered. The verifier hashes inputs before/after, uses an
isolated ROM copy and strictly compares the committed fixture without updating it.
The RAM animation table points to byte-identical original FRAME/JUMP programs;
choosing the first duplicate does not prove symbol binding. IRQ is masked during
CPU calls and usingSheet reports picture indices, not original image copying.

This does not prove natural original Surf task/input timing or pixel equivalence.
Game still commits logical actor coordinates at landing rather than InitJump's
initial coordinate shift. Complete sprite/task scheduling remains open.
The initial probe used incorrect decimal sprite position offsets; its output is
retained in assets and excluded from this fixture. Correct offsets are 0x20/0x22
(position), 0x24/0x26 (secondary position), confirmed in original sprite.h.
