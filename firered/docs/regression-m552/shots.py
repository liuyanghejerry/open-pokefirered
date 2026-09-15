#!/usr/bin/env python3
"""M552 evidence frames: the dialogue box painted through the window buffer.

  1-lady   the sign lady's line — before M552 the port painted glyphs straight
           onto the screen (box 0xF8, ink 0x58, no cell background); after, the
           box is a window pixel buffer blitted through the dialog palette
           (`TEXT_COLOR_WHITE` 255 background, `TEXT_COLOR_DARK_GRAY` 98 /
           RED 230,8,8 ink, `TEXT_COLOR_LIGHT_GRAY` shadow), which is what
           makes `{HIGHLIGHT}`/`{CLEAR}`/`{SHIFT_*}` observable at all.

Run with `--out DIR` (default: this directory) to replay it against a pre-M552
build into `before/`.
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game  # noqa: E402

OUT = Path(__file__).resolve().parent
ap = argparse.ArgumentParser()
ap.add_argument("--out", type=Path, default=OUT)
ap.add_argument("--only", default="")
args = ap.parse_args()
OUT = args.out
OUT.mkdir(parents=True, exist_ok=True)
want = set(filter(None, args.only.split(",")))

g = Game()


def shot(label):
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))
    print(f"captured {label}", flush=True)


def talk(x, y, facing):
    dx, dy = {"up": (0, 1), "down": (0, -1), "left": (1, 0), "right": (-1, 0)}[facing]
    g.cmd(cmd="warp", map="PalletTown", x=x + dx, y=y + dy)
    g.step(30)
    g.face(facing)
    g.tap("a")
    g.step(20)
    assert g.st()["mode"] == "dialog", f"no box at ({x},{y})"


try:
    if not want or "1-lady" in want:
        talk(3, 10, "up")
        shot("1-lady")
    if not want or "2-sign" in want:
        g.cmd(cmd="warp", map="PalletTown", x=4, y=8)
        g.step(30)
        g.face("up")
        g.tap("a")
        g.step(20)
        assert g.st()["mode"] == "dialog", "the house sign never opened"
        shot("2-sign")
    g.close()
finally:
    pass
