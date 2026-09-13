#!/usr/bin/env python3
"""M420: the ROM's send-out ("Go! CHARMANDER!" -> the ball -> the mon).

Drives the ROM through tools/mgba/visual.lua (whose `shot` spends one frame, so
consecutive shots are consecutive frames). The drive (`rom_drive.txt`) walks
into the rival battle, pages twelve intro boxes, then keeps tapping A with
one-frame shots over the send-out window; `rom_frames.log` carries the frame
number of every shot.

    python3 probe_sendout.py /tmp/so1

The probes are the ones the frame table in notes.md came from:

  * the arena's clean floor point (30, 40) — the fade's per-step colour;
  * reds in x 60..236, y 15..112 that are not the enemy's healthbox — the ball
    (a descending red/white blob, ~2.5 px a frame and speeding up);
  * pinks (r>230, 120<g<215, 120<b<220) in the player's half — the silhouette
    the mon materialises from (pink 255,173,206 -> salmon 255,165,165 ->
    255,156,140 over ~10 frames);
  * the trainer's backsprite reds (the cap) x-extent — the slide-out;
  * the count of pure white in the arena — the floor flash.
"""

import re
import sys
from collections import Counter
from pathlib import Path

from PIL import Image


def load(log: Path):
    frames = []
    for line in log.read_text().splitlines():
        m = re.match(r"f=(\d+) shot (\S+)", line)
        if m:
            frames.append((int(m.group(1)), m.group(2)))
    return frames


def main() -> None:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/so1")
    log = root / "rom_frames.log"
    if not log.exists():
        log = root / "run.log"
    frames = load(log)
    print(f"{len(frames)} frames, f={frames[0][0]}..{frames[-1][0]}")
    prev_bg = prev_pink = prev_orange = None
    for f, path in frames:
        px = Image.open(path).convert("RGB").load()
        bg = px[30, 40]
        pink = sum(1 for y in range(60, 135) for x in range(15, 150)
                   if px[x, y][0] > 230 and 120 < px[x, y][1] < 215 and 120 < px[x, y][2] < 220)
        orange = sum(1 for y in range(60, 135) for x in range(15, 150)
                     if px[x, y][0] > 200 and px[x, y][2] < 120 and px[x, y][1] < 200)
        white = sum(1 for y in range(20, 110) for x in range(10, 230)
                    if px[x, y] == (255, 255, 255))
        if (bg, pink // 100, orange // 100) != (prev_bg, prev_pink, prev_orange):
            tone = Counter(px[x, y] for y in range(70, 130) for x in range(15, 150)
                           if px[x, y][0] > 230 and 120 < px[x, y][1] < 215
                           and 120 < px[x, y][2] < 220).most_common(1)
            print(f"f={f} bg={bg} pink={pink:4d} orange={orange:4d} white={white:5d} "
                  f"silhouette={tone[0] if tone else '-'}")
            prev_bg, prev_pink, prev_orange = bg, pink // 100, orange // 100


if __name__ == "__main__":
    main()
