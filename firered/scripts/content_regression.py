#!/usr/bin/env python3
"""Early-Kanto content regression (M356) — fixed pret/pokefirered-source
expectations exercised through the live debug server with real inputs.

Modeled on open-pokered's content_regression MVP. Python stdlib only.
Every case boots a fresh headless game, uses debug warp / give_* only as
documented setup, and drives interactions with real button inputs.

  python3 scripts/content_regression.py --list
  python3 scripts/content_regression.py --output /tmp/frlg-content
  python3 scripts/content_regression.py --only viridian-itemball-potion-once-reload --repeat 3
  python3 scripts/content_regression.py --calibrate
  python3 scripts/content_regression.py --probes        # known-gap probes (expected failures)

Output directory must not exist or must be empty (evidence is never
overwritten). Exit 1 when any selected case fails.
"""
import argparse
import hashlib
import json
import subprocess
import tempfile
import time
from pathlib import Path

from frlg import ROOT, Game, boot_fresh, require

FIXTURES = Path(__file__).resolve().parent / "oracle_fixtures"
ORACLE_COMMIT = "5fda11b"  # reference pokefirered snapshot these files were pinned from
CASES = {}
PROBES = {}


def case(name, probe=False):
    def register(fn):
        (PROBES if probe else CASES)[name] = fn
        return fn
    return register


class Session:
    """One case's game process + evidence trail."""

    def __init__(self, output):
        self.output = output
        output.mkdir(parents=True, exist_ok=False)
        self.observed = []
        self.trace_path = output / "protocol.jsonl"
        self.save = output / "play.json"
        self.g = None

    def boot(self, reload=False):
        """Fresh game (or --load continuation) with protocol tracing."""
        self.g = Game(save_path=self.save, trace=self.trace_path)
        self.g.wait("control_ready", 300)

    def observe(self, label):
        s = self.g.st()
        data = {
            "label": label,
            "state": s,
            "npcs": self.g.d.npcs(),
        }
        self.observed.append(data)
        (self.output / "observations.json").write_text(
            json.dumps(self.observed, indent=2))
        return data

    def qty(self, item):
        s = self.g.st()
        for slot in s["bag"]:
            name, _, count = slot.rpartition("x")
            if name == item:
                return int(count)
        return 0

    def stop_game(self):
        if self.g:
            self.g.close()
            self.g = None

    def reload(self):
        """Debug save + full process restart + --load continuation."""
        self.g.save()
        self.stop_game()
        self.boot(reload=True)

    def close(self):
        self.stop_game()

    def face_and_interact(self, direction):
        self.g.face(direction)
        self.g.d.press("a")
        self.g.step(4)
        return self.g.interact()

    def take_itemball(self, map_name, x, y, item):
        """Stand below the item ball at (x, y), face it, press A. The
        remake answers with a notice banner (no dialogue box); when a
        dialogue does open, page it through and return its text."""
        self.g.cmd(cmd="warp", map=map_name, x=x, y=y + 1)
        self.g.step(20)
        self.g.wait("control_ready", 300)
        self.g.face("up")
        self.g.d.press("a")
        self.g.step(6)
        st = self.g.st()
        if st["mode"] == "dialog":
            return self.g.interact()
        require(st["mode"] == "overworld", f"pickup stuck in {st['mode']}")
        return st.get("notice", "")


@case("pallet-npc-dialogue-parity")
def pallet_npc(s):
    """PalletTown FatMan dialogue must match the pinned decomp text
    (PalletTown_Text_TechnologyIncredible), and flavor talk must not
    touch the bag."""
    s.g.cmd(cmd="warp", map="PalletTown", x=13, y=16)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    text = s.face_and_interact("down")
    require("Technology is incredible" in text, f"wrong FatMan text: {text!r}")
    require("store and recall items" in text, f"truncated text: {text!r}")
    require(s.qty("POTION") == 0, "flavor dialogue granted an item")
    s.observe("fatman dialogue")


@case("viridian-city-sign-parity")
def viridian_sign(s):
    """The city sign reads the pinned decomp text and grants nothing."""
    s.g.cmd(cmd="warp", map="ViridianCity", x=20, y=17)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    text = s.face_and_interact("up")
    require("The Eternally Green Paradise" in text, f"wrong sign text: {text!r}")
    require(s.g.st()["bag"] == [], "sign read changed the bag")
    s.observe("city sign")


@case("viridian-itemball-potion-once-reload")
def viridian_itemball(s, expected_qty=1):
    """Visible item ball (finditem ITEM_POTION, pinned scripts.inc):
    one pickup, object disappears, never re-appears — across immediate
    re-checks, map re-entry and a save/restart cycle."""
    s.take_itemball("ViridianCity", 17, 5, "POTION")
    s.observe("pickup")
    require(s.qty("POTION") == expected_qty,
            f"expected {expected_qty} POTION, bag {s.g.st()['bag']}")
    require(not [n for n in s.g.d.npcs() if n.get("item") == "POTION"],
            "ball still on the ground after pickup")
    # map re-entry: leave and come back
    s.g.cmd(cmd="warp", map="Route1", x=6, y=12)
    s.g.step(20)
    s.g.cmd(cmd="warp", map="ViridianCity", x=17, y=6)
    s.g.step(20)
    require(not [n for n in s.g.d.npcs() if n.get("item") == "POTION"],
            "ball returned on map re-entry")
    # full restart from the save file
    s.reload()
    require(not [n for n in s.g.d.npcs() if n.get("item") == "POTION"],
            "ball returned after save/restart")
    require(s.qty("POTION") == expected_qty, "quantity lost after restart")
    s.observe("after restart")


@case("route2-itemball-ether-stack-merge-reload")
def route2_ether(s):
    """ETHER ball (finditem ITEM_ETHER): a pre-existing stack absorbs the
    pickup (2 -> 3, no new slot), the ball disappears and stays gone
    after a save/restart cycle. The debug give_* setup is documented:
    two ETHER to form the stack, nothing else touched."""
    s.g.cmd(cmd="give_item", item="ETHER", qty=2)
    s.take_itemball("Route2", 17, 54, "ETHER")
    s.observe("merged pickup")
    require(s.qty("ETHER") == 3, f"stack merge expected 3, bag {s.g.st()['bag']}")
    require(len(s.g.st()["bag"]) == 1, "pickup opened a new slot")
    s.reload()
    require(s.qty("ETHER") == 3, "merged stack lost after restart")
    require(not [n for n in s.g.d.npcs() if n.get("item") == "ETHER"],
            "ball returned after restart")
    s.observe("after restart")


@case("mart-buy-potion-and-insufficient-funds")
def mart_purchase(s):
    """Viridian City Mart (pokemart ViridianCity_Mart_Items): POTION at
    the pinned decomp price 300 — buying decrements money and stacks the
    bag; under the price the clerk refuses with no state change."""
    s.g.cmd(cmd="warp", map="ViridianCity_Mart", x=2, y=4)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    s.g.face("up")
    s.g.d.press("a")
    s.g.step(4)
    s.g.wait("shop_open", 300)
    stock = s.g.st().get("shop", {}).get("stock")
    require(stock == ["POKE_BALL", "POTION", "ANTIDOTE", "PARALYZE_HEAL"],
            f"unexpected stock: {stock}")
    # cursor sits on POKE_BALL; step down to POTION (300) and buy one
    s.g.d.press("down")
    s.g.step(4)
    s.g.d.press("a")
    s.g.step(6)
    st = s.g.st()
    require(st["money"] == 3000 - 300, f"money after buy: {st['money']}")
    require(s.qty("POTION") == 1, f"bag after buy: {st['bag']}")
    # drain the wallet below the price; the same real input must refuse
    s.g.cmd(cmd="set_money", amount=100)
    s.g.d.press("a")
    s.g.step(6)
    st = s.g.st()
    require(st.get("shop", {}).get("message") == "Not enough money!",
            f"expected refusal message, got {st.get('shop', {}).get('message')!r}")
    require(st["money"] == 100, "refusal changed money")
    require(s.qty("POTION") == 1, "refusal granted an item")
    # leave the shop through B
    for _ in range(6):
        s.g.d.press("b")
        s.g.step(4)
    require(s.g.st()["mode"] == "overworld", "did not exit the shop")
    s.observe("mart after buy + refusal")


def clerk_talk(s):
    """Reach the wandering Route1 clerk (WANDER_UP_AND_DOWN, range ±1) and
    A-talk to it, following its live position like the decomp NPC drive."""
    def clerk():
        return next(n for n in s.g.d.npcs()
                    if n["script"] == "Route1_EventScript_MartClerk")
    for _ in range(8):
        n = clerk()
        try:
            s.g.nav_to(n["x"] + 1, n["y"])
            s.g.face("left")
        except AssertionError:
            s.g.nav_to(n["x"], n["y"] + 1)
            s.g.face("up")
        s.g.d.press("a")
        s.g.step(6)
        st = s.g.st()
        if st["mode"] == "dialog":
            return s.g.interact()
        if st.get("notice"):
            return st["notice"]
    raise AssertionError("could not reach the wandering clerk")


@case("route1-clerk-sample-potion")
def route1_clerk(s):
    """Fixed-source Route1_EventScript_MartClerk: the sample POTION once
    per save (FLAG_GOT_POTION_ON_ROUTE_1) — pitch + grant on the first
    talk, Text_ComeSeeUsIfYouNeedPokeBalls on repeats, no duplicate after
    a save/restart cycle. (Fixed in M357; was a --probes gap probe.)"""
    s.g.cmd(cmd="warp", map="Route1", x=6, y=31)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    text = clerk_talk(s)
    require("give you a sample" in text, f"pitch text changed: {text!r}")
    s.observe("sample granted")
    require(s.qty("POTION") == 1, f"sample missing, bag {s.g.st()['bag']}")
    require(s.g.st().get("notice") == "Obtained the POTION!",
            f"notice: {s.g.st().get('notice')!r}")
    text = clerk_talk(s)
    require("POKé BALLS" in text, f"repeat text: {text!r}")
    require(s.qty("POTION") == 1, "sample duplicated on repeat")
    s.reload()
    text = clerk_talk(s)
    require("POKé BALLS" in text, f"post-restart text: {text!r}")
    require(s.qty("POTION") == 1, "sample duplicated after restart")
    s.observe("after restart")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--only", help="comma-separated case IDs")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--probes", action="store_true",
                    help="run the known-gap probes (expected failures) instead of the suite")
    ap.add_argument("--output", type=Path,
                    help="new evidence directory (default /tmp)")
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--calibrate", action="store_true",
                    help="mutate the Viridian POTION expectation from 1 to 2; "
                         "runs that single case — it must fail")
    args = ap.parse_args()
    if args.list:
        for section, table in (("cases", CASES), ("probes", PROBES)):
            for name in table:
                print(f"{name}{'  [probe]' if section == 'probes' else ''}")
        return 0
    if args.repeat < 1:
        ap.error("--repeat must be positive")
    table = PROBES if args.probes else CASES
    selected = args.only.split(",") if args.only else list(table)
    if args.calibrate:
        selected = ["viridian-itemball-potion-once-reload"]
    if len(set(selected)) != len(selected):
        ap.error("duplicate case ID")
    for name in selected:
        if name not in table:
            ap.error(f"unknown case ID '{name}'")

    # Oracle integrity: pinned pret/pokefirered fixtures must be byte-stable.
    oracle = json.loads((FIXTURES / "oracle.json").read_text())
    for entry in oracle["files"]:
        digest = hashlib.sha256((FIXTURES / entry["fixture"]).read_bytes()).hexdigest()
        require(digest == entry["sha256"],
                f"oracle fixture changed: {entry['fixture']}")

    output = args.output or Path(tempfile.mkdtemp(prefix="frlg-content-"))
    require(not output.exists() or not any(output.iterdir()),
            "use an empty output directory to preserve evidence")
    output.mkdir(parents=True, exist_ok=True)

    results = []
    start = time.monotonic()
    for attempt in range(1, args.repeat + 1):
        for name in selected:
            print(f"== {name} attempt {attempt}", flush=True)
            s = Session(output / f"{name}-{attempt}")
            began = time.monotonic()
            result = {"id": name, "attempt": attempt, "status": "pass"}
            try:
                s.boot()
                if args.calibrate:
                    # calibration: same real interaction, wrong expectation
                    viridian_itemball(s, expected_qty=2)
                else:
                    table[name](s)
                s.observe("final")
            except Exception as error:
                result.update(status="fail", error=f"{type(error).__name__}: {error}")
                if s.g:
                    try:
                        s.observe("failure")
                    except Exception as capture_error:
                        result["capture_error"] = str(capture_error)
            finally:
                s.close()
            result["wall_seconds"] = round(time.monotonic() - began, 3)
            results.append(result)
            print(json.dumps(result), flush=True)

    report = {
        "oracle_commit": oracle["commit"],
        "oracle_repository": oracle["repository"],
        "engine_commit": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], text=True, cwd=ROOT).strip(),
        "calibration": args.calibration if hasattr(args, "calibration") else args.calibrate,
        "setup": "fresh headless overworld, documented debug setup (warp/give_item/"
                 "set_money), real-input navigation and interaction",
        "wall_seconds": round(time.monotonic() - start, 3),
        "results": results,
    }
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Report: {output / 'report.json'}")
    return int(any(r["status"] != "pass" for r in results))


if __name__ == "__main__":
    raise SystemExit(main())
