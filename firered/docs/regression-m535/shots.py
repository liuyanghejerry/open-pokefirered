#!/usr/bin/env python3
"""M535 evidence frames: the double battle's layout.

Drives the Route 12 young couple (trainerbattle_double, YOUNG_COUPLE_GIA_JES)
into a real double battle and captures the screen at the moments the layout
work is about:

  1-tray          the intro's first page: both party trays are sliding in
  2-sendout       the balls in flight, the trays fading out with each throw
  3-boxes         settled board: four healthboxes + all four pictures
  4-move-list     slot 0's move list over the board
  5-target-lit    the target picker on the left foe (blink phase 0)
  6-target-dark   the same picker eight frames later (sprite blinked off)
  7-target-right  the cursor walked to the right-hand foe

Run:  python3 /tmp/m535_shots.py
"""
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game, give_starter  # noqa: E402

OUT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/docs/regression-m535")
OUT.mkdir(parents=True, exist_ok=True)

g = Game()


def shot(label):
    print("captured", label, g.st().get("mode"))
    g.cmd(cmd="capture_frame", path=str(OUT / f"double-{label}.png"))


try:
    g.cmd(cmd="set_name", who="player", value="RED")
    g.cmd(cmd="warp", map="Route12", x=19, y=65)
    g.step(20)
    # Two actives: the young couple's trainerbattle_double needs a pair.
    give_starter(g, "CHARMANDER", 30)
    give_starter(g, "SQUIRTLE", 28)
    g.step(6)
    # Face Gia (19,64) and talk: the double battle starts.
    g.tap("up")
    g.tap("a")
    g.step(30)
    print("mode", g.st().get("mode"), flush=True)
    shot("1-tray")  # page 0: the trays slide in, no boxes yet
    # Page 1 starts the player's throw, page 2 the foes'; the trays fade out
    # with each side's own throw.
    g.tap("a", gap=4)
    g.step(26)
    shot("2-sendout")  # the balls in flight, the trays fading out
    # Pages 2 and 3 send the foes out; the boxes then slide in behind the
    # burst (115 px at 5 px a frame).
    g.tap("a", gap=4)
    g.step(20)
    g.tap("a", gap=4)
    g.step(140)
    shot("3-boxes")  # settled board: four boxes, no trays
    # FIGHT (A) opens the move list of slot 0.
    g.tap("a", gap=4)
    g.step(12)
    shot("4-move-list")
    # A on the first move opens the target picker on the left foe; the picker
    # blinks the chosen sprite every eight frames.
    g.tap("a", gap=2)
    g.step(3)
    shot("5-target-lit")
    g.step(8)
    shot("6-target-dark")
    g.tap("right", gap=2)
    g.step(8)  # the new target's own dark phase: the left sprite is back
    shot("7-target-right")
finally:
    g.close()
