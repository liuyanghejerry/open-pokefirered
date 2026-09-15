#!/usr/bin/env python3
"""M545 evidence frames: the double battle's BAG action.

Drives the Route 12 young couple (trainerbattle_double, YOUNG_COUPLE_GIA_JES)
through one full turn so the party is hurt, then uses a POTION on the partner
the way the ROM's in-battle bag does:

  1-bag-open     the bag list over the battle screen (BAG + A)
  2-item-target  the item's party screen — PARTY_LAYOUT_DOUBLE with
                 "Use on which POKéMON?" (PARTY_MSG_USE_ON_WHICH_MON)
  3-item-used    back in the bag with "{mon}'s HP was restored by N point(s)."
                 (the ROM's own line) and the partner's HP bar refilled
  4-turn-spent   B closes the bag: the item became slot 0's action, so slot 1
                 gets the menu (the item spends the battler's turn)

Run:  python3 docs/regression-m545/shots.py
"""
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game, give_starter  # noqa: E402

OUT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/docs/regression-m545")
OUT.mkdir(parents=True, exist_ok=True)

g = Game()


def phase():
    return (g.st().get("dbattle") or {}).get("phase")


def hp():
    return (g.st().get("dbattle") or {}).get("hp")


def shot(label):
    print(f"captured {label} phase={phase()} hp={hp()}", flush=True)
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))


def wait_phase(want, max_frames=600):
    for _ in range(max_frames):
        if phase() == want:
            return True
        g.step(1)
    raise AssertionError(f"never reached {want} (saw {phase()})")


def fight_turn():
    """Both actives attack the left foe, then page the turn out."""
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
    # Two actives: the young couple's trainerbattle_double needs a pair. They
    # are kept low-leveled so the couple's level-24 Nidoran actually dent the
    # partner before the potion goes in.
    give_starter(g, "CHARMANDER", 20)
    give_starter(g, "SQUIRTLE", 20)
    g.cmd(cmd="give_item", item="POTION", qty=3)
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
    # Turns until the *partner* has taken damage (the couple hits whichever
    # active it likes): a potion then has something to restore there.
    st = {}
    for turn in range(4):
        fight_turn()
        st = g.st().get("dbattle") or {}
        print(f"after turn {turn + 1}: hp {st.get('hp')} max {st.get('max')}", flush=True)
        if st["hp"][1] < st["max"][1]:
            break
        if st["hp"][1] == 0:
            raise AssertionError("the partner went down — raise the levels")
    # Slot 0's menu: RIGHT onto BAG, A opens the list.
    g.tap("right", gap=3)
    g.step(4)
    g.tap("a", gap=3)
    g.step(6)
    assert phase() == "bag", f"the bag should be up (saw {phase()})"
    shot("1-bag-open")
    # A on POTION (the first row) opens the item's party screen.
    g.tap("a", gap=3)
    g.step(6)
    assert phase() == "item_target", f"the target screen (saw {phase()})"
    shot("2-item-target")
    # DOWN walks to the partner (the two actives lead the party order), A
    # hands the potion over.
    g.tap("down", gap=3)
    g.step(4)
    g.tap("a", gap=3)
    g.step(6)
    assert phase() == "bag", f"back in the bag (saw {phase()})"
    print("healed to", hp(), (g.st().get("dbattle") or {}).get("msg"), flush=True)
    shot("3-item-used")
    # B closes the bag: the item spends slot 0's turn and slot 1 is up.
    g.tap("b", gap=3)
    g.step(8)
    assert phase() == "choose1", f"slot 1's menu (saw {phase()})"
    shot("4-turn-spent")
finally:
    g.close()
