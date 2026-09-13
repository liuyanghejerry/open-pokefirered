#!/usr/bin/env python3
"""M418: the ROM's DoBounceEffect phase, one frame at a time.

Drives the ROM through tools/mgba/visual.lua (whose `shot` spends one frame, so
consecutive shots are consecutive frames):

    load states/battle_oaks_lab_rival.ss1
    wait 30 / hold DOWN 32 / wait 30 / hold LEFT 64 / wait 30 / hold DOWN 16 / wait 90
    39 x (hold A 4, wait 84)      -> the action menu is up
    60 x shot                     -> m00..m59, the menu's first 60 frames
    hold A 4                      -> the FIGHT tap, switch to the move list
    94 x shot                     -> v00..v93, past the switch (v02)

Run it with the sidecar `visual_script.txt` (script path, log path) next to
tools/mgba/visual.lua, then point this script at the frame directory:

    python3 probe_bounce_phase.py /tmp/mv4

Probes (both deliberately avoid the sprites' own idle animations):
  * healthbox: the first row in x 140..220 holding (255,255,222). The box only
    ever translates, so its cross-correlation residual at the best dy is exactly
    0 — a 1-px bounce cannot hide.
  * player mon: the first row in x 74..97 (head/back columns) holding an orange
    pixel (r>200, b<120). The tail flame columns animate and must be left out.

The table this prints is the one in notes.md: the box alternates 78/77 with the
odd one-frame 79 (index == 64), the mon alternates 78/77 nine frames ahead, and
both periods are 256/7 frames.
"""

import sys
from pathlib import Path

from PIL import Image


def healthbox_top(px) -> int | None:
    for y in range(60, 112):
        for x in range(140, 220):
            if px[x, y] == (255, 255, 222):
                return y
    return None


def mon_top(px) -> int | None:
    for y in range(60, 112):
        for x in range(74, 97):
            r, g, b = px[x, y]
            if r > 200 and b < 120:
                return y
    return None


def main() -> None:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/mv4")
    names = sorted(p.name for p in root.glob("[mv]*.png"))
    print("frame  box_top  mon_top")
    for name in names:
        px = Image.open(root / name).convert("RGB").load()
        print(f"{name}  {healthbox_top(px)}      {mon_top(px)}")


if __name__ == "__main__":
    main()
