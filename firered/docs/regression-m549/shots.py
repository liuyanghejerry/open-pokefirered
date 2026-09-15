#!/usr/bin/env python3
"""M549 evidence frames: the apostrophe on a real screen.

Two screens whose text carries the ASCII `'` — 0xB4 in the game's own
charmap, the code the converter used to drop:

  1-battle  "STARYU's SUPER POTION | restored health!" — the battle message
            M548 already caught mid-fight (docs/regression-m548/3-restored
            .png). This one goes through the **small** font (latin_small).
  2-nes     the bedroom's NES, "{PLAYER} played with the NES." /
            "…Okay! / It's time to go!" — the overworld dialogue box, i.e.
            the **normal** font (latin_normal). Its second page carries both
            an apostrophe and an ellipsis (the charmap's `…`, 0xB0).
  3-lab     Oak's lab sign, "OAK POKéMON RESEARCH LAB" — the `é` (0x1B) a
            third of the dialogue corpus is spelled with (360 texts say
            POKéMON), which the box used to drop as a blank cell.

Run with `--out DIR` (default: this directory) so the same drive can be
replayed against a pre-fix binary into `before/`:

  python3 docs/regression-m549/shots.py
  python3 docs/regression-m549/shots.py --out docs/regression-m549/before
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game, m01_boot  # noqa: E402

OUT = Path(__file__).resolve().parent
ap = argparse.ArgumentParser()
ap.add_argument("--out", type=Path, default=OUT)
ap.add_argument("--only", default="")
args = ap.parse_args()
OUT = args.out
OUT.mkdir(parents=True, exist_ok=True)
want = set(filter(None, args.only.split(",")))

g = Game()


def battle():
    return (g.st().get("battle") or {})


def phase():
    return battle().get("phase")


def msg():
    return battle().get("msg", "")


def shot(label):
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))
    print(f"captured {label}", flush=True)


def wait_menu(max_frames=900):
    for _ in range(max_frames):
        if phase() == "menu":
            return True
        if phase() is None:
            return False
        g.step(1)
    return False


def run_turn_watching(slot=0, max_frames=1500):
    """Play one turn (FIGHT -> the slot-th move) while watching every window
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
            captured = "used"
        elif "restored health" in line and captured == "used":
            shot("1-battle")
            captured = "1-battle"
        if phase() == "menu" and captured:
            return captured
        if phase() is None:
            return captured
        g.step(1)
    return captured


try:
    # ── 1. the battle message (small font) ────────────────────────────────
    if not want or "1-battle" in want:
        g.cmd(cmd="set_name", who="player", value="RED")
        # M548's setup: a level-10 SNORLAX with SEISMIC_TOSS walks STARYU down
        # to under a quarter of its HP without ever knocking it out, which is
        # `ShouldUseItem`'s AI_ITEM_HEAL_HP trigger.
        g.cmd(cmd="give_pokemon", species="SNORLAX", level=10,
              moves=["SEISMIC_TOSS"])
        g.cmd(cmd="warp", map="CeruleanCity_Gym", x=9, y=6)
        g.step(40)
        g.face("left")
        g.tap("a")
        for _ in range(40):
            if phase() is not None:
                break
            g.step(10)
        assert phase() is not None, "the Misty fight never started"
        for _ in range(60):
            if wait_menu(60):
                break
            g.tap("a", gap=4)
            g.step(20)
        assert phase() == "menu", f"battle menu expected (phase={phase()})"
        for _ in range(6):
            st = battle()
            hp, mx = st.get("foe_hp", 0), st.get("foe_max", 1)
            if 0 < hp * 4 < mx:
                break
            if run_turn_watching():
                break
        captured = None
        for _ in range(6):
            captured = run_turn_watching()
            if captured == "1-battle":
                break
        assert captured == "1-battle", "the restore page was never captured"
        print(f"battle line: {msg()!r}", flush=True)
    g.close()

    # ── 2. the bedroom NES (normal font, dialogue box) ────────────────────
    if not want or "2-nes" in want:
        g = Game()
        m01_boot(g)
        g.face("up")
        g.tap("a")
        g.step(30)
        st = g.st()
        assert st["mode"] == "dialog", f"the NES box never opened ({st['mode']})"
        # Page 0 is "{PLAYER} played with the NES."; page 1 is the one with
        # the marks ("…Okay!" / "It's time to go!"). `dpage`/`dready` come from
        # the debug box state, the same shape the other harnesses read.
        for _ in range(12):
            st = g.st()
            if st.get("dpage") == 1 and st.get("dready"):
                break
            g.tap("a")
            g.step(40)
        g.step(10)
        st = g.st()
        assert st.get("dpage") == 1, f"still on page {st.get('dpage')}"
        assert "'s time" in (st.get("dtext") or [""])[1], f"wrong page {st.get('dtext')!r}"
        shot("2-nes")
        print(f"page {st.get('dpage')}: {st.get('dtext')!r}", flush=True)
        g.close()

    # ── 3. Oak's lab sign (the é) ─────────────────────────────────────────
    if not want or "3-lab" in want:
        g = Game()
        g.cmd(cmd="warp", map="PalletTown", x=16, y=17)
        g.step(30)
        g.face("up")
        g.tap("a")
        g.step(40)
        st = g.st()
        assert st["mode"] == "dialog", f"the lab sign never opened ({st['mode']})"
        for _ in range(8):
            if g.st().get("dready"):
                break
            g.tap("a")
            g.step(30)
        shot("3-lab")
        print(f"lab sign: {g.st().get('dtext')!r}", flush=True)
        g.close()
finally:
    pass
