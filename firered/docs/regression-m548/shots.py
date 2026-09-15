#!/usr/bin/env python3
"""M548 evidence frames: the enemy AI drinking a potion.

Misty (LEADER_MISTY) is one of the 60 FRLG trainers whose `.items` list is
not empty (`assets/trainers.json`: one SUPER_POTION). Her lead STARYU (18)
sits low enough that two SCRATCHes from a level-20 CHARMELEON drop it under
`maxHP / 4`, which is `ShouldUseItem`'s AI_ITEM_HEAL_HP trigger
(battle_ai_switch_items.c:594-601). The foe's action that turn is the item
(B_ACTION_USE_ITEM) and the ROM's page runs three beats
(data/battle_scripts_2.s:134-149):

  1-foe-low      the healthbox after the whittling turn (below a quarter)
  2-trainer-used "LEADER MISTY | used SUPER POTION!"
  3-restored     "STARYU's SUPER POTION | restored health!"

Run:  python3 docs/regression-m548/shots.py
"""
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game  # noqa: E402

OUT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/docs/regression-m548")
OUT.mkdir(parents=True, exist_ok=True)

g = Game()


def battle():
    return (g.st().get("battle") or {})


def phase():
    return battle().get("phase")


def msg():
    return battle().get("msg", "")


def shot(label):
    print(f"captured {label} msg={msg()!r}", flush=True)
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))


def wait_menu(max_frames=900):
    for _ in range(max_frames):
        if phase() == "menu":
            return True
        if phase() is None:
            return False
        g.step(1)
    return False


def run_turn_watching(slot=0, max_frames=1500):
    """Play one turn (FIGHT → the slot-th move) while watching every window
    for the foe's item page. Returns the last label captured."""
    if not wait_menu():
        return None
    g.tap("a", gap=3)  # FIGHT
    g.step(6)
    for _ in range(slot):
        g.tap("down", gap=3)
        g.step(3)
    g.tap("a", gap=3)  # the move
    g.step(6)
    captured = None
    for _ in range(max_frames):
        line = msg()
        if "used SUPER POTION" in line and captured is None:
            shot("2-trainer-used")
            captured = "2-trainer-used"
        elif "restored health" in line and captured == "2-trainer-used":
            shot("3-restored")
            captured = "3-restored"
        if phase() == "menu" and captured:
            return captured
        if phase() is None:
            return captured
        g.step(1)
    return captured


try:
    g.cmd(cmd="set_name", who="player", value="RED")
    # A level-10 SNORLAX with SEISMIC_TOSS: the hit is exactly its level (10)
    # whatever the stats, so STARYU (18, 38 max HP) walks down to 8 — under
    # `maxHP / 4` — without ever being knocked out, and the fat mon outlasts
    # the foe's return hits.
    g.cmd(cmd="give_pokemon", species="SNORLAX", level=10, moves=["SEISMIC_TOSS"])
    # Misty's tile is (8,6); stand beside her at (9,6) — out of the gym
    # trainer's row-7 sight line — and face left.
    g.cmd(cmd="warp", map="CeruleanCity_Gym", x=9, y=6)
    g.step(40)
    g.face("left")
    g.tap("a")
    for _ in range(40):
        if phase() is not None:
            break
        g.step(10)
    assert phase() is not None, "the Misty fight never started"
    # Through the intro to the action menu.
    for _ in range(60):
        if wait_menu(60):
            break
        g.tap("a", gap=4)
        g.step(20)
    assert phase() == "menu", f"battle menu expected (phase={phase()})"

    # Whittle the foe down until `maxHP / 4` is crossed, then watch the next
    # turn for the item page.
    for _ in range(6):
        st = battle()
        hp, mx = st.get("foe_hp", 0), st.get("foe_max", 1)
        print(f"foe {st.get('foe')} {hp}/{mx}", flush=True)
        if 0 < hp * 4 < mx:
            shot("1-foe-low")
            break
        if run_turn_watching():
            break
    # The turn the foe spends on the potion.
    for _ in range(6):
        if (OUT / "3-restored.png").exists():
            break
        run_turn_watching()
    st = battle()
    print(f"after: {st.get('foe')} {st.get('foe_hp')}/{st.get('foe_max')}", flush=True)
    assert (OUT / "2-trainer-used.png").exists(), "the AI item page was never captured"
    assert (OUT / "3-restored.png").exists(), "the restore page was never captured"
finally:
    g.close()
