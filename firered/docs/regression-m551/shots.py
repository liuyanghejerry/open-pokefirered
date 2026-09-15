#!/usr/bin/env python3
"""M551 evidence frames: who speaks in what colour, and where the keys sit.

  1-lady    Pallet Town's sign lady (`OBJ_EVENT_GFX_WOMAN_1` -> female ->
            `TEXT_COLOR_RED`)
  2-sign    the player's house sign — no speaker, so `TEXT_COLOR_DARK_GRAY`
  3-man     the fat man at (13,17) (`OBJ_EVENT_GFX_FAT_MAN` -> male -> BLUE)
  4-symbols the naming screen's SYMBOLS page on the ROM's column table
            (`sPageColumnXPos`: six keys 22px apart)
  5-letters the same screen's letters page (three-and-five grouping)

Run with `--out DIR` (default: this directory) so the same drive can be
replayed against a pre-M551 build into `before/`.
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


def shot(label, note=""):
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))
    print(f"captured {label} {note}", flush=True)


def talk_to(x, y, facing):
    """Stand next to `(x, y)`, face it and press A; leaves the box open."""
    dx, dy = {"up": (0, 1), "down": (0, -1), "left": (1, 0), "right": (-1, 0)}[facing]
    g.cmd(cmd="warp", map="PalletTown", x=x + dx, y=y + dy)
    g.step(30)
    g.face(facing)
    g.tap("a")
    g.step(20)
    st = g.st()
    assert st["mode"] == "dialog", f"no box at ({x},{y}) facing {facing} ({st['mode']})"
    return st


try:
    if not want or "1-lady" in want:
        # The sign lady (3,10): stand below her and press A.
        talk_to(3, 10, "up")
        shot("1-lady")
    if not want or "2-sign" in want:
        g.cmd(cmd="warp", map="PalletTown", x=4, y=8)  # below the house sign (4,7)
        g.step(30)
        g.face("up")
        g.tap("a")
        g.step(20)
        assert g.st()["mode"] == "dialog", "the house sign never opened"
        shot("2-sign")
    if not want or "3-man" in want:
        talk_to(13, 17, "up")
        shot("3-man")

    if not want or {"4-symbols", "5-letters"} & want:
        g = Game()
        g.cmd(cmd="newgame")
        for _ in range(200):
            if (g.st().get("intro") or {}).get("naming"):
                break
            g.tap("a")
            g.step(3)
        assert (g.st().get("intro") or {}).get("naming"), "the naming screen never opened"
        g.step(30)
        shot("5-letters")
        # PAGE twice: UPPER -> LOWER -> SYMBOLS.
        for _ in range(4):
            g.tap("down")
        g.tap("a")
        g.step(10)
        g.tap("a")
        g.step(20)
        shot("4-symbols")
    g.close()
finally:
    pass
