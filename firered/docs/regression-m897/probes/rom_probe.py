#!/usr/bin/env python3
"""M897 probe (ROM side): the TV box's page turn, one screenshot per frame.

`press A` costs no frame and `shot` runs one frame and captures what it left
on screen (docs/regression-m896's calibration), so `press A` + `shot` is the
*press frame itself* — the frame the port's probes can only reach with the
`wait_until max_frames=1` trick.  `release A` costs no frame either, so the
grid is one screenshot per frame with frame 0 = the box press.

Presses: frame 0 (the box), frame N1 (the `\\l`), frame N1+N2 (the `\\p`).
"""
import sys
from pathlib import Path

ROOT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered")
sys.path.insert(0, str(ROOT / "scripts"))

import visual_oracle as vo  # noqa: E402

OUT = Path("/tmp/m897/rom")
OUT.mkdir(parents=True, exist_ok=True)

N1 = int(sys.argv[1]) if len(sys.argv) > 1 else 260
N2 = int(sys.argv[2]) if len(sys.argv) > 2 else 80
TAIL = int(sys.argv[3]) if len(sys.argv) > 3 else 30

STATE = vo.ensure_rom_state("house_1f.ss1")

lines = [
    "load " + str(STATE),
    f"wait {vo.SETTLE_FRAMES}",
    "hold UP 32", "wait 20",        # (10,5) -> (10,3)
    "hold LEFT 64", "wait 20",      # -> (6,3)
    "hold UP 16", "wait 20",        # -> (6,2), facing the TV
]
frame = 0


def shot_at(f):
    lines.append("shot " + str(OUT / f"r_{f:04d}.png"))


# frame 0: the box press (`press` runs nothing, `shot` runs and captures it)
lines += ["press A"]
shot_at(0)
lines += ["release A"]
for f in range(1, N1):
    shot_at(f)
# frame N1: the `\l` press
lines += ["press A"]
shot_at(N1)
lines += ["release A"]
for f in range(N1 + 1, N1 + N2):
    shot_at(f)
# frame N1+N2: the page-turn press
lines += ["press A"]
shot_at(N1 + N2)
lines += ["release A"]
for f in range(N1 + N2 + 1, N1 + N2 + TAIL + 1):
    shot_at(f)

vo.run_rom_script(OUT, lines, "m897probe", vo.ensure_mgba())
print(f"rom shots: {N1 + N2 + TAIL + 1} frames (0..{N1 + N2 + TAIL})")
