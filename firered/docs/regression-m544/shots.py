#!/usr/bin/env python3
"""M544 evidence frames: the four-cell target cursor.

Drives the Route 12 young couple (trainerbattle_double, YOUNG_COUPLE_GIA_JES)
into a real double battle and captures the picker's own markings — the chosen
battler blinks, its healthbox rides the ±1 px sway — for every cell of the
ring `sTargetIdentities` the cursor can reach from slot 0:

  1-left-foe-lit    the picker opens on the left foe (blink phase 0)
  2-left-foe-dark   eight frames later: the left foe's sprite is hidden
  3-right-foe       the cursor walked forward onto the right foe
  4-partner-lit     and on to the user's own partner (M544) — the player's
                    back sprite is the one that blinks now
  5-partner-dark    the partner's dark phase: Squirtle is off the screen
  6-partner-sway    one blink period on: the sprite is still off, so the
                    only thing moving is the box — and it has stepped down a
                    pixel (see the pixel count the script prints)
  7-right-foe       one more Right: the cursor reaches the right-hand foe
                    (the walk from the left foe lands on the partner first
                    because the commanded battler is skipped)

Run:  python3 docs/regression-m544/shots.py
"""
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game, give_starter  # noqa: E402

OUT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/docs/regression-m544")
OUT.mkdir(parents=True, exist_ok=True)

g = Game()


def shot(label):
    print("captured", label, g.st().get("mode"))
    g.cmd(cmd="capture_frame", path=str(OUT / f"target-{label}.png"))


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
    # The intro's pages, then the action menu of slot 0.
    for _ in range(3):
        g.tap("a", gap=4)
        g.step(50)
    g.tap("a", gap=4)
    g.step(50)
    # FIGHT (A) opens the move list, A on the first move the picker: the
    # cursor opens on the left foe (HandleInputChooseMove, :493).
    g.tap("a", gap=4)
    g.step(12)
    g.tap("a", gap=2)
    g.step(3)
    shot("left-foe-lit")
    g.step(8)
    shot("left-foe-dark")
    # Forward: the commanded battler is skipped, so the walk from the left
    # foe lands on the user's own partner first and on the right foe after
    # (M544's four-cell ring: PL, PR, OR, OL).
    g.tap("right", gap=2)
    g.step(3)
    shot("partner-lit")
    g.step(8)
    shot("partner-dark")
    # The sway is a ±1 px spike: `Sin(index, 1)` only leaves zero at the
    # sine's own peaks (index 64 / 192), so a fixed pair of moments may well
    # land on the rest position twice. Capture a run of frames instead and
    # keep the two that differ most.
    for i in range(20):
        g.step(1)
        shot(f"temp-{i:02d}")
    g.tap("right", gap=2)
    g.step(3)
    shot("right-foe")
finally:
    g.close()

# The swaying row is the *partner's* own box: its 128x32 doubles box
# (InitBattlerHealthboxCoords centre (171, 100) less the 64x32 corner vector)
# is the only thing that can differ between the two frames kept below —
# everything else on the screen is static while the picker sits on Squirtle.
from PIL import Image, ImageChops  # noqa: E402

PARTNER_BOX = (171 - 32, 100 - 16, 171 - 32 + 128, 100 - 16 + 32)
WHOLE = (0, 0, 240, 160)


def boxdiff(x, y, box):
    a = Image.open(OUT / f"target-{x}.png").convert("RGB").crop(box)
    b = Image.open(OUT / f"target-{y}.png").convert("RGB").crop(box)
    return sum(
        1 for p in ImageChops.difference(a, b).getdata() if p != (0, 0, 0)
    )


names = [f"temp-{i:02d}" for i in range(20)]
# A pair that differs on the box *and nowhere else* is the sway on its own:
# any blink toggle would take the sprite with it and show up screen-wide.
pairs = [
    (boxdiff(a, b, PARTNER_BOX), boxdiff(a, b, WHOLE), a, b)
    for i, a in enumerate(names)
    for b in names[i + 1 :]
]
sway = [p for p in pairs if p[0] > 0 and p[0] == p[1]]
print("sampled frames:", len(names), "| pairs:", len(pairs), "| pure-sway pairs:", len(sway))
assert sway, "the box never moved on its own through the sampled frames"
box_px, _, a, b = max(sway)
print(f"sway pair: {a} -> {b} = {box_px} px, all of it inside the partner's box")
for label, name in (("partner-sway-a", a), ("partner-sway-b", b)):
    Image.open(OUT / f"target-{name}.png").save(OUT / f"target-{label}.png")
for name in names:
    (OUT / f"target-{name}.png").unlink()
