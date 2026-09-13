#!/usr/bin/env python3
"""Fresh main-line playthrough (M356) — the FireRed opening chain driven
end-to-end through the debug server with real inputs, as a reachability
regression baseline (open-pokered's fresh m01–m10 analog).

  python3 scripts/playthrough_frlg.py --output /tmp/frlg-first-clear
  python3 scripts/playthrough_frlg.py --from m03   # resume from a saved run

Milestones:
  m01_boot        intro cut-scene (controls/Pikachu/Oak/naming) -> bedroom
  m02_starter     Oak intercept -> lab -> CHARMANDER -> lab rival beaten
  m03_to_viridian Mom heal -> Route 1 crossing -> Viridian City arrival
  m04_parcel      Viridian Mart parcel scene -> OAK'S PARCEL
  m05_dex         deliver to Oak -> POKéDEX + five POKé BALLs

Exit 0 only when every milestone is reached. Wild battles are fought with
real A taps; a whiteout on Route 1 consumes a retry (experience is kept,
so each attempt continues stronger).
"""
import argparse
import json
import subprocess
import tempfile
import time
from pathlib import Path

from frlg import Game, m01_boot, require

ROOT = Path(__file__).resolve().parent.parent

MILESTONES = [
    ("m01_boot", "intro cut-scene through to bedroom control"),
    ("m02_starter", "Oak intercept, CHARMANDER, lab rival beaten"),
    ("m03_to_viridian", "Mom heal, Route 1 crossing, Viridian arrival"),
    ("m04_parcel", "Viridian Mart parcel scene"),
    ("m05_dex", "parcel delivered: POKéDEX + five POKé BALLs"),
]


def enter_warp(g, tile, direction, expect_map=None, steps=20):
    """nav_to the tile in front of `tile`, step onto it, wait for control."""
    x, y = tile
    dx, dy = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}[direction]
    g.nav_to(x - dx, y - dy)
    g.face(direction)
    g.d.press(direction)
    g.step(steps)
    # the arrival may immediately open a scene dialogue (parcel scene):
    # reaching the map is enough, dialogue handling is the caller's job
    g.wait("control_ready", 600, must=False)
    if expect_map is not None:
        require(g.st()["map"] == expect_map,
                f"warp {tile} expected {expect_map}, at {g.pos()}")


def m01_boot_milestone(g, ev):
    st = m01_boot(g)
    require(st["map"] == "PalletTown_PlayersHouse_2F", f"not in bedroom: {st['map']}")
    # m01_boot types the same name the ROM frame-oracle's setup does (A on the
    # naming keyboard fills the field with A's), so the screens that print
    # `{PLAYER}` line up with the ROM's.
    require(st["pname"] == "AAAAAAA" and st["rname"] == "AAAAAAA",
            f"naming failed: {st['pname']}/{st['rname']}")
    ev("m01", st)


def m02_starter(g, ev):
    enter_warp(g, (10, 2), "up", expect_map="PalletTown_PlayersHouse_1F")
    enter_warp(g, (4, 8), "down", expect_map="PalletTown")
    # off the door tile, then north to Oak's trigger
    g.d.press("down")
    g.step(18)
    g.nav_to(12, 9)
    g.nav_to(12, 2)
    g.d.press("up")
    g.step(20)
    st = g.st()
    require(st["mode"] == "dialog", f"Oak intercept did not fire: {st['mode']}")
    text = g.interact()
    require("Hey! Wait!" in text, f"unexpected intercept text: {text!r}")
    g.wait("control_ready", 600)
    require(g.pos()[0] == "PalletTown_ProfessorOaksLab", f"not in the lab: {g.pos()}")
    # CHARMANDER ball on the lab table
    g.nav_to(10, 5)
    g.face("up")
    g.d.press("a")
    g.step(6)
    text = g.interact()
    require("CHARMANDER is your choice" in text, f"starter confirm: {text!r}")
    party = g.st()["party"]
    require(len(party) == 1 and party[0]["sp"] == "CHARMANDER" and party[0]["lv"] == 5,
            f"starter party: {party}")
    # the rival challenges by the table
    g.nav_to(5, 5)
    g.face("up")
    g.d.press("a")
    g.step(8)
    if g.st()["mode"] == "dialog":
        g.interact()
    g.battle_loop()
    st = g.st()
    require("beat_rival_in_oaks_lab" in st["flags"], f"rival flag missing: {st['flags']}")
    ev("m02", st)


def mom_heal(g):
    """Back home, Mom heals the party (the post-rival line)."""
    enter_warp(g, (6, 7), "up", expect_map="PalletTown_PlayersHouse_1F")
    g.nav_to(6, 8)
    mom = next((n for n in g.d.npcs() if "Mom" in n["script"]), None)
    require(mom is not None, "Mom not found in the house")
    dx, dy = (mom["x"] - g.st()["x"], mom["y"] - g.st()["y"])
    direction = {(0, -1): "up", (0, 1): "down", (-1, 0): "left", (1, 0): "right"}.get(
        (dx and (1 if dx > 0 else -1) or 0, dy and (1 if dy > 0 else -1) or 0))
    if (abs(dx), abs(dy)) != (1, 0) and (abs(dx), abs(dy)) != (0, 1):
        g.nav_to(mom["x"], mom["y"] + 1)
        direction = "up"
    g.face(direction)
    g.d.press("a")
    g.step(6)
    g.interact()
    require(g.st()["party"][0]["hp"] == g.st()["party"][0]["max"], "Mom heal failed")


def press_through(g, direction, presses=6):
    """Tap `direction` until the map changes, fighting any wild encounter that
    interrupts the crossing (Route 1's grass sits right on the edge)."""
    for _ in range(presses):
        g.d.press(direction)
        g.step(18)
        if g.in_battle_chain():
            g.battle_loop(max_iters=400)
        if g.st()["map"] != "Route1":
            return
    g.battle_loop(max_iters=400)


def cross_route1(g, direction="north", max_attempts=4):
    """Pallet <-> ViridianCity over Route 1. Grass canyons force wild
    battles; a whiteout costs an attempt (it re-heals the party and
    respawns at home, so each retry replans from there)."""
    leaving, target = ("PalletTown", "ViridianCity") if direction == "north" \
        else ("ViridianCity", "PalletTown")
    for attempt in range(1, max_attempts + 1):
        try:
            # whiteout retries respawn in the house: walk out first
            for _ in range(20):
                m = g.st()["map"]
                if m == target:
                    return  # a whiteout respawn already delivered us home
                if m == leaving:
                    break
                if m == "PalletTown_PlayersHouse_1F":
                    g.nav_to(4, 7)
                    g.d.press("down")
                    g.step(20)
                    g.wait("control_ready", 600)
                else:
                    raise AssertionError(f"cross started from {g.pos()}")
            if direction == "north":
                g.d.press("down")
                g.step(18)
                g.nav_to(12, 9)
                g.nav_to(12, 2)
                for _ in range(4):
                    g.d.press("up")
                    g.step(18)
                    if g.in_battle_chain():
                        g.battle_loop(max_iters=400)
                    if g.st()["map"] != "PalletTown":
                        break
                require(g.st()["map"] == "Route1", f"entry: {g.pos()}")
                g.nav_to(12, 0)
                press_through(g, "up", presses=4)
            else:
                g.nav_to(24, 36)
                for _ in range(6):
                    g.d.press("down")
                    g.step(18)
                    if g.in_battle_chain():
                        g.battle_loop(max_iters=400)
                    if g.st()["map"] != "ViridianCity":
                        break
                require(g.st()["map"] == "Route1", f"entry: {g.pos()}")
                g.nav_to(12, 38)
                press_through(g, "down")
            if g.st()["map"] == target:
                return
            raise AssertionError(f"cross ended at {g.pos()}")
        except AssertionError:
            cur = g.st()
            if cur["map"] not in ("PalletTown_PlayersHouse_1F",) or attempt == max_attempts:
                raise
            print(f"  [cross] whiteout {attempt}/{max_attempts} — retrying",
                  flush=True)
    raise AssertionError("Route 1 crossing failed after retries")


def m03_to_viridian(g, ev):
    # out of the lab first, then Mom's heal (the authentic post-rival beat)
    g.nav_to(6, 11)
    enter_warp(g, (6, 12), "down", expect_map="PalletTown")
    g.d.press("down")
    g.step(18)
    g.nav_to(6, 8)
    mom_heal(g)
    enter_warp(g, (4, 8), "down", expect_map="PalletTown")
    cross_route1(g)
    st = g.st()
    require(st["map"] == "ViridianCity", f"arrival failed: {g.pos()}")
    ev("m03", st)


def m04_parcel(g, ev):
    """Viridian Mart: entry fires the parcel scene (needs beat_rival flag)."""
    enter_warp(g, (36, 19), "up", expect_map="ViridianCity_Mart")
    st = g.st()
    if st["mode"] == "dialog":
        text = g.interact()
        require("OAK'S PARCEL" in text, f"parcel text mismatch: {text!r}")
    else:
        require("parcel_scene" in st["flags"],
                f"parcel scene did not fire: {st['mode']} {st['flags'][-3:]}")
    st = g.st()
    bag = st["bag"]
    require(any(b.startswith("OAKS_PARCEL") for b in bag), f"no parcel: {bag}")
    ev("m04", st)


def m05_dex(g, ev):
    """Back to the lab: hand the parcel to Oak, receive POKéDEX + balls."""
    enter_warp(g, (4, 7), "down", expect_map="ViridianCity")
    # Viridian -> Route 1 -> Pallet, with the same whiteout retries
    cross_route1(g, direction="south")
    g.d.press("down")   # step off the house door tile
    g.step(18)
    enter_warp(g, (16, 13), "up", expect_map="PalletTown_ProfessorOaksLab")
    g.nav_to(6, 4)
    g.face("up")
    g.d.press("a")
    g.step(6)
    text = g.interact()
    require("POKéDEX" in text, f"dex handout text: {text[:80]!r}")
    st = g.st()
    require("got_pokedex" in st["flags"], "got_pokedex flag missing")
    require(any(b.startswith("POKE_BALLx5") for b in st["bag"]),
            f"five balls missing: {st['bag']}")
    require(not any(b.startswith("OAKS_PARCEL") for b in st["bag"]),
            "parcel not handed over")
    ev("m05", st)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path,
                    help="new evidence directory (default /tmp)")
    args = ap.parse_args()
    output = args.output or Path(tempfile.mkdtemp(prefix="frlg-first-clear-"))
    require(not output.exists() or not any(output.iterdir()),
            "use an empty output directory")
    output.mkdir(parents=True, exist_ok=True)

    trace = output / "protocol.jsonl"
    g = Game(save_path=output / "play.json", trace=trace)
    progress = {"milestones": [], "engine_commit": subprocess.check_output(
        ["git", "rev-parse", "HEAD"], text=True, cwd=ROOT).strip()}
    started = time.monotonic()

    def ev(mid, st):
        progress["milestones"].append({
            "id": mid,
            "wall_seconds": round(time.monotonic() - started, 1),
            "snapshot": {k: st[k] for k in ("map", "x", "y", "money", "party",
                                            "flags", "bag", "dex") if k in st},
        })
        (output / "first-clear-progress.json").write_text(json.dumps(progress, indent=2))
        print(f"[ok] {mid} at {st['map']} ({st['x']},{st['y']}) "
              f"t={round(time.monotonic() - started, 1)}s", flush=True)

    status, error = "pass", None
    try:
        for mid, _ in MILESTONES:
            {"m01_boot": m01_boot_milestone,
             "m02_starter": m02_starter,
             "m03_to_viridian": m03_to_viridian,
             "m04_parcel": m04_parcel,
             "m05_dex": m05_dex}[mid](g, ev)
    except Exception as e:
        status, error = "fail", f"{type(e).__name__}: {e}"
        try:
            progress["failure_state"] = g.st()
        except Exception:
            pass
    finally:
        g.close()
    progress["status"] = status
    progress["error"] = error
    progress["wall_seconds"] = round(time.monotonic() - started, 1)
    (output / "first-clear-report.json").write_text(json.dumps(progress, indent=2))
    print(json.dumps({"status": status, "error": error,
                      "reached": [m["id"] for m in progress["milestones"]]}))
    return int(status != "pass")


if __name__ == "__main__":
    raise SystemExit(main())
