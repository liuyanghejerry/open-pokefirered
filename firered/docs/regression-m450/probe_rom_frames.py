#!/usr/bin/env python3
"""M449/450: the ROM's foe's send-out, one frame at a time.

Reads the 1-frame capture `drive.txt` produced (shots + run.log) and prints the
table notes.md carries: the foe's ball (its own palette reds in the 16x16
canvas on the mon's spot, (176, 64)), the white burst and the pink silhouette
the mon rises in. The player's throw's own frames come out of the same capture
— its ball's red blob walks (60, 60) -> (68, 111) over t=32..62 and the pink
(255, 181, 247) grows from t=67.

    python3 probe_rom_frames.py /tmp/m449-foe
"""
import re
import sys
from pathlib import Path

from PIL import Image

REDS = {(214, 41, 41), (173, 0, 0), (132, 0, 0)}
PINK = (255, 181, 247)


def main() -> None:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/m449-foe")
    shots = root / "shots"
    frames = []
    for line in (root / "run.log").read_text().splitlines():
        m = re.match(r"f=(\d+) shot (\S+)", line)
        if m:
            frames.append((int(m.group(1)), m.group(2)))
    # Foe frames: the trainer picture starts sliding at f=21568 = that throw's
    # t=0 (the opponent's Task_StartSendOutAnim has no delay); the shots from
    # s0183 on are consecutive frames.
    print("=== the foe's throw (t = frame - 21568)")
    for i in range(183, 250):
        f, path = frames[i]
        px = Image.open(path).convert("RGB").load()
        reds = sum(1 for y in range(54, 74) for x in range(166, 186)
                   if px[x, y] in REDS)
        white = sum(1 for y in range(0, 104) for x in range(240)
                    if px[x, y] == (255, 255, 255))
        pink = sum(1 for y in range(30, 104) for x in range(140, 215)
                   if px[x, y] == PINK)
        print(f"t={f - 21568:3d} f={f}: ball-reds={reds:3d} white={white:5d} pink={pink:4d}")


if __name__ == "__main__":
    main()
