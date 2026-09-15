#!/usr/bin/env python3
"""M546 evidence frames: the battle bag's own screen and the PP chooser.

Drives the Route 12 young couple (trainerbattle_double, YOUNG_COUPLE_GIA_JES)
through one attack (which drains a move's PP), then uses an ETHER on the
partner the way the ROM's in-battle bag does — the bag page is the *field*
bag's (only the A menu differs in battle), and the PP item asks which move in
`ShowMoveSelectWindow`'s own box:

  1-battle-bag    BAG from the action menu: the real bag page (pocket tabs,
                  list, description window, item icon, bag sprite)
  2-bag-menu      A on the ETHER row: its A menu — USE / CANCEL, the battle
                  rows (no TOSS/GIVE/REGISTER; item_menu.c:1344-1358)
  3-which-move    USE → the party screen ("Use on which POKéMON?") → the
                  partner → the move window with "Restore which move?"
  4-pp-restored   the move picked: the bag is back with "PP was restored."

Run:  python3 docs/regression-m546/shots.py
"""
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game, give_starter  # noqa: E402

OUT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/docs/regression-m546")
OUT.mkdir(parents=True, exist_ok=True)

g = Game()


def phase():
    return (g.st().get("dbattle") or {}).get("phase")


def shot(label):
    print(f"captured {label} phase={phase()}", flush=True)
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))


def wait_phase(want, max_frames=600):
    for _ in range(max_frames):
        if phase() == want:
            return
        g.step(1)
    raise AssertionError(f"never reached {want} (saw {phase()})")


def fight_turn():
    for _ in range(2):
        g.tap("a", gap=3)  # FIGHT
        g.step(6)
        g.tap("a", gap=3)  # first move
        g.step(4)
        g.tap("a", gap=3)  # confirm the target
        g.step(10)
    wait_phase("resolve")
    for _ in range(80):
        if phase() in ("choose0", "done"):
            return
        g.tap("a", gap=1)


try:
    g.cmd(cmd="set_name", who="player", value="RED")
    g.cmd(cmd="warp", map="Route12", x=19, y=65)
    g.step(20)
    give_starter(g, "CHARMANDER", 20)
    give_starter(g, "SQUIRTLE", 20)
    g.cmd(cmd="give_item", item="POTION", qty=3)
    g.cmd(cmd="give_item", item="ETHER", qty=2)
    g.step(6)
    g.tap("up")
    g.tap("a")
    g.step(30)
    for _ in range(3):
        g.tap("a", gap=4)
        g.step(50)
    g.tap("a", gap=4)
    g.step(50)
    # One turn of attacks: SCRATCH and TACKLE each spend a PP, so the ETHER
    # has something to restore.
    fight_turn()
    # Slot 0's menu: RIGHT onto BAG, A opens the bag page.
    g.tap("right", gap=3)
    g.step(4)
    g.tap("a", gap=3)
    g.step(6)
    assert phase() == "bag", f"the bag should be up (saw {phase()})"
    shot("1-battle-bag")
    # ETHER is the second ITEMS row (POTION is first).
    g.tap("down", gap=3)
    g.step(4)
    g.tap("a", gap=3)
    g.step(6)
    shot("2-bag-menu")
    # USE → the item's party screen; DOWN onto the partner, A → the move
    # window.
    g.tap("a", gap=3)
    g.step(6)
    assert phase() == "item_target", f"the party screen (saw {phase()})"
    g.tap("down", gap=3)
    g.step(4)
    g.tap("a", gap=3)
    g.step(6)
    shot("3-which-move")
    # A on the first move: the PP comes back and the bag returns.
    g.tap("a", gap=3)
    g.step(8)
    msg = (g.st().get("dbattle") or {}).get("msg")
    assert phase() == "bag", f"back in the bag (saw {phase()}, line {msg!r})"
    print("bag line:", (g.st().get("dbattle") or {}).get("msg"), flush=True)
    shot("4-pp-restored")
finally:
    g.close()
