#!/usr/bin/env python3
"""M553 evidence frames: two real dialogue screens, unchanged.

M553's work (the `{FONT …}` glyph-set switch, BGM pause/resume, `{PALETTE}`
falling in line with the ROM) has **no visible effect on the port's screens**:
no dialogue text in the data carries `{FONT_*}`, the music is audio, and
`{PALETTE}` is a no-op in the ROM itself. So these two frames are the control:
`before/` is the same drive on the M552 build and the two must match pixel for
pixel (see `compare.py`).

Run with `--out DIR` (default: this directory).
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

g = Game()


def shot(label):
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))
    print(f"captured {label}", flush=True)


try:
    # The sign lady (WOMAN_1 -> female -> RED).
    g.cmd(cmd="warp", map="PalletTown", x=3, y=11)
    g.step(30)
    g.face("up")
    g.tap("a")
    g.step(20)
    assert g.st()["mode"] == "dialog", "the sign lady never talked"
    shot("1-lady")
    # The player's house sign (no speaker -> DARK_GRAY).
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
