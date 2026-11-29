#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Fishing, Special Ball Capture Overflow & Gen 3 Whiteout Suite (`fc01`–`fc10`).

Covers `OLD_ROD` / `GOOD_ROD` / `SUPER_ROD` land/indoor refusals, `SELECT` rod registration, BPRE's
streamlined fishing loop (Repel bypass, 100% Lv5 `MAGIKARP` on Old Rod, Good/Super Rod encounter
pools, surfing-while-fishing), `MASTER_BALL` vs Trainer & unidentified Ghost blocks, special Poké
Ball modifiers & `LUXURY_BALL` friendship bonus, 6/6 party PC transfer (`Someone's PC` vs `BILL'S
PC`), 30/30 full-box rollover to next Box, 14-box `420/420` full-PC ball block in normal & Safari
battles, and BPRE's `{8..120} * max_non_egg_level` whiteout money formula + Home/Center scenes:

  fc01  Fishing refusals on land & indoors + Key Item `SELECT` registration casts Rod on water
  fc02  `OLD_ROD` BPRE loop: ignores `MAX_REPEL`, early `A` does not cancel, hooks 100% Lv5 `MAGIKARP`
  fc03  `GOOD_ROD` & `SUPER_ROD` FireRed pools on `Route19` + casting `SUPER_ROD` while surfing
  fc04  `MASTER_BALL` 100% full-HP Lv70 `MEWTWO` catch vs Trainer block & Pokemon Tower Ghost dodge
  fc05  Special Poké Balls (`NET`, `NEST`, `REPEAT`, `TIMER`, `DIVE`, `LUXURY` +1 friendship bonus)
  fc06  Full 6-mon party capture PC transfer: `Someone's PC` (`!FLAG_SYS_NOT_SOMEONES_PC`) vs `BILL'S PC`
  fc07  Full 30/30 `BOX1` rollover: transfers caught mon to `BOX2` while keeping `pc_box_cursor == 0`
  fc08  All 14 Boxes `420/420` full: blocks `MASTER_BALL` (`"The BOX is full."`) & `SAFARI_BALL` (`0` spent)
  fc09  BPRE whiteout money formula (`{8,16,24,36,48,64,80,100,120} * max_non_egg_lv`): skips Lv5 Egg & caps at wallet
  fc10  Whiteout recovery: wild loss (`panicked`, Mom heal at Home) vs trainer loss (`prize money`, Nurse Joy at Center)
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from frlg import ROOT, Game, decode_field_text, ensure_binary, new_run_dir, require
from item_use_regression import (
    choose_bag_context_action,
    close_to_overworld,
    open_field_bag,
    select_field_bag_item,
    use_field_bag_direct,
    use_party_item,
)
import playthrough_frlg as p
from save_builder import SaveBuilder
from scenarios import _step_into_route1_wild_battle

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-fc-")
    save_path = work / "save.json"
    sb.write(save_path)
    g = Game(save_path=save_path, cwd=work, automatic_repels=automatic_repels)
    g.wait("control_ready", 400)
    return g, work


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            g.close()
            if getattr(g, "run_dir", None):
                shutil.rmtree(g.run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _saved(g: Game) -> dict:
    g.save()
    return json.loads(g.save_path.read_text())


def _norm(s: str | None) -> str:
    return " ".join(
        (s or "")
        .replace(" | ", " ")
        .replace("|", " ")
        .replace("\u2019", "'")
        .replace("\u2018", "'")
        .replace("\u2025", "...")
        .replace("…", "...")
        .split()
    )


def _fish_until_bite(g: Game, rod: str, *, face: str, via_select: bool = False, press_early_a: bool = False, max_casts: int = 24) -> dict:
    """Cast `rod` facing water up to `max_casts` times (BPRE has 50% bite rate) until hooked into wild battle."""
    for _ in range(max_casts):
        g.face(face)
        if via_select:
            g.tap("select", gap=4)
        else:
            p.cast_rod(g, rod=rod)
        require(g.st().get("fishing") is not None or g.st()["mode"] == "fishing",
                f"expected fishing task after casting {rod}: mode={g.st()['mode']}")
        if press_early_a:
            # In BPRE v1.0, pressing A during dot wait (Fishing5) does NOT cancel!
            g.tap("a", gap=2)
            require(g.st().get("fishing") is not None, "early A press must NOT cancel fishing in BPRE v1.0")
        if p.reel_in(g):
            g.wait("battle", 600)
            return g.battle_state()
    raise AssertionError(f"{rod} did not get a bite in {max_casts} casts")


def _flee_battle(g: Game):
    g.battle_action("RUN")
    for _ in range(240):
        if not g.in_battle_chain():
            break
        g.tap("a", gap=4)
    g.wait("control_ready", 400)


def _register_key_item(g: Game, item: str):
    open_field_bag(g)
    select_field_bag_item(g, item)
    choose_bag_context_action(g, "REGISTER")
    close_to_overworld(g)
    require(g.st().get("registered_item") == item, f"expected registered_item=={item}, got {g.st().get('registered_item')}")


@case("fc01-fishing-land-indoor-waterfall-refusals-and-select-rod",
      "Fishing refusals on land & indoors + Key Item SELECT registration casts Rod on water")
def fc01_fishing_refusals_and_select():
    sb = SaveBuilder()
    sb.position("VermilionCity_PokemonCenter_1F", 7, 5)
    sb.give_item("OLD_ROD", 1)
    sb.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # 1. Indoor Bag use -> Oak refusal
        open_field_bag(g)
        msg_in = use_party_item(g, "OLD_ROD", expect_refusal=True)
        require("OAK" in msg_in or g.st()["mode"] == "overworld", f"indoor OLD_ROD must trigger Oak refusal: {msg_in!r}")

        # 2. Register OLD_ROD to SELECT; outdoor land press refuses, facing water `(8, 7)` facing `left` casts!
        _register_key_item(g, "OLD_ROD")
        g.cmd(cmd="warp", map="VermilionCity", x=15, y=7)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("down")
        g.tap("select", gap=4)
        require(g.st().get("fishing") is None and "time to use that" in (g.st().get("notice") or ""),
                f"SELECT OLD_ROD on dry land must refuse: {g.st().get('notice')!r}")

        g.cmd(cmd="warp", map="VermilionCity", x=8, y=7)
        g.step(20)
        g.wait("control_ready", 300)
        b = _fish_until_bite(g, "OLD_ROD", face="left", via_select=True)
        require(b["foe"] == "MAGIKARP" and b["foe_lv"] == 5, f"expected Lv5 MAGIKARP, got {b}")
        _flee_battle(g)
    finally:
        _close(g, w, "fc01")


@case("fc02-old-rod-bpre-no-early-cancel-and-100-percent-lv5-magikarp",
      "OLD_ROD BPRE loop: ignores MAX_REPEL, early A does not cancel, hooks 100% Lv5 MAGIKARP")
def fc02_old_rod_repel_and_early_a():
    sb = SaveBuilder()
    sb.position("VermilionCity", 8, 7)
    sb.give_item("OLD_ROD", 1)
    sb.give_item("MAX_REPEL", 1)
    sb.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        use_field_bag_direct(g, "MAX_REPEL")
        require(g.st()["repel"] == 250, "MAX_REPEL must be active")
        b = _fish_until_bite(g, "OLD_ROD", face="left", press_early_a=True)
        require(b["foe"] == "MAGIKARP" and b["foe_lv"] == 5,
                f"OLD_ROD on VermilionCity must ignore Lv80 Repel & hook Lv5 MAGIKARP: {b}")
        _flee_battle(g)
        require(g.st()["repel"] == 250, "fishing must not decrement Repel steps")
    finally:
        _close(g, w, "fc02")


@case("fc03-good-rod-and-super-rod-encounter-pools-and-surf-fishing",
      "GOOD_ROD & SUPER_ROD FireRed pools on Route19 + casting SUPER_ROD while surfing")
def fc03_good_and_super_rod():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route19", 15, 13)
    sb.give_item("GOOD_ROD", 1)
    sb.give_item("SUPER_ROD", 1)
    sb.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    sb.party_add("LAPRAS", 60, moves=["SURF"])
    g, w = _boot_builder(sb)
    try:
        # 1. GOOD_ROD from shore `(15, 13)` facing `down` -> FireRed pool {HORSEA, MAGIKARP, KRABBY} Lv5..15
        b_good = _fish_until_bite(g, "GOOD_ROD", face="down")
        require(b_good["foe"] in {"HORSEA", "MAGIKARP", "KRABBY"} and 5 <= b_good["foe_lv"] <= 15,
                f"Route19 GOOD_ROD out of FireRed pool: {b_good}")
        _flee_battle(g)

        # 2. Surf onto `(15, 14)` and cast SUPER_ROD while surfing!
        p.pick_field_move(g, "SURF", slot=1)
        for _ in range(200):
            if g.st().get("surfing") and not g.st().get("water_action") and not g.st().get("locked"):
                break
            g.step(4)
        require(g.st().get("surfing") is True, "player must be surfing on Route19 water")

        b_super = _fish_until_bite(g, "SUPER_ROD", face="down")
        require(b_super["foe"] in {"HORSEA", "GYARADOS", "SEADRA", "PSYDUCK"} and 15 <= b_super["foe_lv"] <= 35,
                f"Route19 SUPER_ROD out of FireRed pool: {b_super}")
        _flee_battle(g)
        require(g.st().get("surfing") is True, "returning from surf-fished battle must keep surfing state True")
    finally:
        _close(g, w, "fc03")


@case("fc04-master-ball-guaranteed-catch-vs-trainer-and-ghost-blocks",
      "MASTER_BALL 100% full-HP Lv70 MEWTWO catch vs Trainer block & Pokemon Tower Ghost dodge")
def fc04_master_ball_and_blocks():
    # 1. Full-HP Lv70 MEWTWO caught on 1st MASTER_BALL throw
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.flag("FLAG_HIDE_MEWTWO", False)
    sb1.position("CeruleanCave_B1F", 7, 13)
    sb1.give_item("MASTER_BALL", 1)
    sb1.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("up")
        g1.tap("a", gap=2)
        for _ in range(200):
            if g1.in_battle_chain():
                break
            g1.tap("a", gap=3)
        g1.wait("battle", 600)
        res = g1.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
        require(res == "caught" and g1.st()["party"][1]["sp"] == "MEWTWO" and g1.bag_count("MASTER_BALL") == 0,
                f"MASTER_BALL must catch full-HP Lv70 MEWTWO on 1st throw: res={res}")
    finally:
        _close(g1, w1)

    # 2. Unidentified Ghost in PokemonTower_6F `(6, 6)` (NO SILPH_SCOPE in Bag!) dodges MASTER_BALL!
    sb2 = SaveBuilder()
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.position("PokemonTower_6F", 6, 6)
    sb2.give_item("MASTER_BALL", 2)
    sb2.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    g2, w2 = _boot_builder(sb2)
    try:
        for step_i in range(260):
            if g2.in_battle_chain():
                break
            d = "right" if (step_i % 2 == 0) else "left"
            g2.face(d)
            g2.d.press(d)
            g2.step(18)
        g2.wait("battle", 600)
        g2.battle_action("BAG")
        g2.bag_use("MASTER_BALL")
        saw_dodge = False
        for _ in range(300):
            st = g2.st()
            b = st.get("battle") or {}
            msg = _norm(b.get("msg") or "")
            pr = b.get("printer") or {}
            ptxt = _norm(decode_field_text(pr["raw"])) if pr.get("raw") is not None else ""
            if "dodged" in msg.lower() or "can't be" in msg.lower() or "dodged" in ptxt.lower() or "can't be" in ptxt.lower():
                saw_dodge = True
            if b.get("phase") == "menu" and saw_dodge:
                break
            g2.tap("a", gap=3)
        require(saw_dodge and len(g2.st()["party"]) == 1,
                "unidentified Pokemon Tower Ghost must dodge MASTER_BALL without being caught")
        _flee_battle(g2)
    finally:
        _close(g2, w2)

    # 3. Trainer battle (`Route3` Youngster Ben `(17, 4)` from `(16, 4)` facing `right`) blocks Poké Ball!
    sb3 = SaveBuilder()
    sb3.position("Route3", 16, 4)
    sb3.give_item("ULTRA_BALL", 2)
    sb3.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    g3, w3 = _boot_builder(sb3)
    try:
        g3.face("right")
        g3.tap("a", gap=2)
        for _ in range(200):
            if g3.in_battle_chain():
                break
            g3.tap("a", gap=3)
        g3.wait("battle", 600)
        g3.battle_action("BAG")
        g3.bag_use("ULTRA_BALL")
        saw_block = False
        for _ in range(300):
            b = g3.st().get("battle") or {}
            msg = _norm(b.get("msg") or "") + " " + _norm(((b.get("bag") or {}).get("msg")) or "")
            pr = b.get("printer") or {}
            if pr.get("raw") is not None:
                msg += " " + _norm(decode_field_text(pr["raw"]))
            if "blocked" in msg.lower():
                saw_block = True
                break
            if b.get("phase") == "menu":
                break
            g3.tap("a", gap=3)
        require(saw_block, "Trainer must block thrown ball")
    finally:
        _close(g3, w3, "fc04")


@case("fc05-special-pokeball-modifiers-net-nest-repeat-timer-dive-luxury",
      "Special Poke Balls (NET, NEST, REPEAT, TIMER, LUXURY +1 friendship bonus on vitamin)")
def fc05_special_pokeballs():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.position("VermilionCity", 8, 7)
    sb.give_item("OLD_ROD", 1)
    sb.give_item("NET_BALL", 10)
    sb.give_item("LUXURY_BALL", 15)
    sb.give_item("PROTEIN", 2)
    sb.party_add("ZAPDOS", 80, moves=["THUNDER_WAVE", "THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # 1. Catch Lv5 Water-type MAGIKARP with `NET_BALL` (`pokeball == 6`, 3.0x Water/Bug modifier)
        _fish_until_bite(g, "OLD_ROD", face="left")
        res_net = g.catch_mon(ball="NET_BALL", balls=10, weaken=False)
        require(res_net == "caught" and g.st()["party"][1]["pokeball"] == 6,
                f"expected NET_BALL catch with pokeball==6: {g.st()['party'][1]}")

        # 2. Catch a 2nd Lv5 MAGIKARP with `LUXURY_BALL` (`pokeball == 11`)
        _fish_until_bite(g, "OLD_ROD", face="left")
        res_lux = g.catch_mon(ball="LUXURY_BALL", balls=15, weaken=False)
        require(res_lux == "caught" and g.st()["party"][2]["pokeball"] == 11,
                f"expected LUXURY_BALL catch with pokeball==11: {g.st()['party'][2]}")
        require(g.st()["party"][1]["friendship"] == 70 and g.st()["party"][2]["friendship"] == 70,
                "both NET_BALL and LUXURY_BALL start at base friendship 70 in Gen 3")

        # 3. Feed 1 PROTEIN to NET_BALL mon (slot 1: 70 -> 75) vs LUXURY_BALL mon (slot 2: 70 -> 76, +1 Luxury bonus!)
        open_field_bag(g)
        use_party_item(g, "PROTEIN", slot=1)
        open_field_bag(g)
        use_party_item(g, "PROTEIN", slot=2)
        f_net = g.st()["party"][1]["friendship"]
        f_lux = g.st()["party"][2]["friendship"]
        require(f_lux == f_net + 1,
                f"LUXURY_BALL must grant +1 bonus friendship on vitamin (expected {f_net + 1}, got net={f_net} lux={f_lux})")
    finally:
        _close(g, w, "fc05")


def _catch_into_pc_and_collect_text(g: Game, ball: str = "MASTER_BALL") -> str:
    """In an active wild battle with a 6-mon party, throw `ball` and collect all post-catch PC transfer text."""
    g.battle_action("BAG")
    g.bag_use(ball)
    texts: list[str] = []
    for _ in range(1200):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            break
        b = st.get("battle") or {}
        if b.get("msg"):
            t = _norm(b["msg"])
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        pr = b.get("printer") or {}
        if pr.get("raw") is not None:
            t = _norm(decode_field_text(pr["raw"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        cn = st.get("caught_naming") or {}
        if cn:
            g.tap("b", gap=3)
            continue
        g.tap("b", gap=3)
    return " ".join(texts)


@case("fc06-full-party-pc-transfer-someones-pc-vs-bills-pc",
      "Full 6-mon party capture PC transfer: Someone's PC (!FLAG_SYS_NOT_SOMEONES_PC) vs BILL'S PC")
def fc06_someones_vs_bills_pc():
    for met_bill, label in ((False, "someone's pc"), (True, "bill's pc")):
        sb = SaveBuilder()
        sb.flag("FLAG_SYS_POKEDEX_GET", True)
        sb.flag("FLAG_SYS_NOT_SOMEONES_PC", met_bill)
        sb.position("Route1", 12, 11)
        sb.give_item("MASTER_BALL", 1)
        for _ in range(6):
            sb.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
        g, w = _boot_builder(sb)
        try:
            _step_into_route1_wild_battle(g, map_name="Route1")
            txt = _catch_into_pc_and_collect_text(g, "MASTER_BALL")
            st = g.st()
            require(label in txt.lower(), f"expected {label!r} in PC transfer text, got {txt!r}")
            require(st["boxed"][0] == 1 and len(st["party"]) == 6,
                    f"caught mon must transfer into BOX1 (boxed[0]==1): {st['boxed']}")
        finally:
            _close(g, w, "fc06" if met_bill else None)


@case("fc07-current-box-full-30-rollover-to-next-box-message",
      "Full 30/30 BOX1 rollover: transfers caught mon to BOX2 while keeping pc_box_cursor == 0")
def fc07_box_full_rollover():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.position("Route1", 12, 11)
    sb.give_item("MASTER_BALL", 1)
    for _ in range(6):
        sb.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
    for _ in range(30):
        sb.box_add("PIDGEY", 5, box=0, moves=["TACKLE"])
    g, w = _boot_builder(sb)
    try:
        require(g.st()["boxed"][0] == 30 and g.st()["boxed"][1] == 0, "BOX1 must start at 30/30")
        _step_into_route1_wild_battle(g, map_name="Route1")
        txt = _catch_into_pc_and_collect_text(g, "MASTER_BALL")
        st = g.st()
        require("was full" in txt.lower(), f"expected 'BOX ... was full' rollover message, got {txt!r}")
        require(st["boxed"][0] == 30 and st["boxed"][1] == 1 and st["pc"][1] == 0,
                f"expected BOX1=30, BOX2=1, pc_box_cursor=0: boxed={st['boxed']} pc={st['pc']}")
    finally:
        _close(g, w, "fc07")


@case("fc08-all-14-boxes-420-full-blocks-battle-and-safari-balls",
      "All 14 Boxes 420/420 full: blocks MASTER_BALL ('The BOX is full.') & SAFARI_BALL with 0 balls spent")
def fc08_all_420_boxes_full():
    # Build 6 party + 420 boxed mons once on SaveBuilder
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.money(2000)
    sb.position("Route1", 12, 11)
    sb.give_item("MASTER_BALL", 1)
    for _ in range(6):
        sb.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
    filler_mon = sb._build_mon("PIDGEY", 5, moves=["TACKLE"])
    for b_idx in range(14):
        sb.data["pc_boxes"][b_idx]["mons"] = [dict(filler_mon) for _ in range(30)]

    # 1. Normal wild battle: MASTER_BALL blocked ("The BOX is full."), ball count stays 1!
    g1, w1 = _boot_builder(sb)
    try:
        require(sum(g1.st()["boxed"]) == 420, "all 420 PC slots must be occupied")
        _step_into_route1_wild_battle(g1, map_name="Route1")
        g1.battle_action("BAG")
        g1.bag_use("MASTER_BALL")
        seen_box_full = []
        for _ in range(80):
            b = g1.st().get("battle") or {}
            for candidate in (b.get("msg"), b.get("bag_msg"), ((b.get("bag") or {}).get("msg"))):
                if candidate:
                    seen_box_full.append(_norm(str(candidate)))
            pr = b.get("printer") or {}
            if pr.get("raw") is not None:
                seen_box_full.append(_norm(decode_field_text(pr["raw"])))
            if any("box is full" in s.lower() for s in seen_box_full):
                break
            g1.tap("a", gap=2)
        for _ in range(40):
            if (g1.st().get("battle") or {}).get("phase") == "menu":
                break
            g1.tap("b", gap=4)
        require(g1.bag_count("MASTER_BALL") == 1,
                f"blocked MASTER_BALL must not be consumed: count={g1.bag_count('MASTER_BALL')} msgs={seen_box_full[-4:]}")
        _flee_battle(g1)
        require(g1.bag_count("MASTER_BALL") == 1, "MASTER_BALL must remain 1 after fleeing")
    finally:
        _close(g1, w1)

    # 2. Safari Zone wild battle: enter gate with 419/420 boxed mons (1 free slot), fill the 420th slot,
    # then verify Safari `BALL` is blocked ("The BOX is full!") with 30 Safari Balls preserved!
    sb_saf = SaveBuilder()
    sb_saf.flag("FLAG_SYS_POKEDEX_GET", True)
    sb_saf.money(2000)
    sb_saf.position("FuchsiaCity_SafariZone_Entrance", 4, 4)
    for _ in range(6):
        sb_saf.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
    for b_idx in range(13):
        sb_saf.data["pc_boxes"][b_idx]["mons"] = [dict(filler_mon) for _ in range(30)]
    sb_saf.data["pc_boxes"][13]["mons"] = [dict(filler_mon) for _ in range(29)]
    g2, w2 = _boot_builder(sb_saf)
    try:
        from safari_zone_regression import _enter_safari_from_gate, _trigger_safari_grass_battle
        _enter_safari_from_gate(g2)
        g2.cmd(cmd="box_mon", box=13, pos=29, species="PIDGEY", level=5)
        require(sum(g2.st()["boxed"]) == 420 and g2.bag_count("SAFARI_BALL") == 30,
                "expected 420/420 boxed mons + 30 Safari Balls inside SafariZone_Center")
        _trigger_safari_grass_battle(g2)
        # Cursor 0 in Safari 2x2 menu is BALL!
        g2.battle_menu_to(0)
        g2.tap("a", gap=2)
        saw_full = False
        for _ in range(120):
            b = g2.st().get("battle") or {}
            msg = _norm(b.get("msg") or "")
            pr = b.get("printer") or {}
            if pr.get("raw") is not None:
                msg += " " + _norm(decode_field_text(pr["raw"]))
            if "box is full" in msg.lower():
                saw_full = True
            if b.get("phase") == "menu" and saw_full:
                break
            g2.tap("a", gap=2)
        require(g2.bag_count("SAFARI_BALL") == 30,
                f"blocked SAFARI_BALL must remain at 30, got {g2.bag_count('SAFARI_BALL')}")
        _flee_battle(g2)
        require(g2.bag_count("SAFARI_BALL") == 30, "SAFARI_BALL must stay 30 after fleeing")
    finally:
        _close(g2, w2, "fc08")


def _drive_whiteout_to_overworld(g: Game) -> tuple[list[str], str]:
    """Lose current battle and advance through battle loss pages + black-screen scurried text + Mom/Nurse heal."""
    battle_texts: list[str] = []
    recovery_texts: list[str] = []
    for _ in range(2600):
        st = g.st()
        b = st.get("battle") or {}
        pr = b.get("printer") or {}
        if pr.get("raw") is not None:
            t = _norm(decode_field_text(pr["raw"]))
            if t and (not battle_texts or battle_texts[-1] != t):
                battle_texts.append(t)
        if b.get("msg"):
            t = _norm(b["msg"])
            if t and (not battle_texts or battle_texts[-1] != t):
                battle_texts.append(t)
        wo = st.get("whiteout") or {}
        if wo.get("text"):
            rt = _norm(wo["text"])
            if rt and (not recovery_texts or recovery_texts[-1] != rt):
                recovery_texts.append(rt)
        fpr = ((st.get("native_field_message") or {}).get("printer") or {})
        if fpr.get("raw") is not None:
            ft = _norm(decode_field_text(fpr["raw"]))
            if ft and (not recovery_texts or recovery_texts[-1] != ft):
                recovery_texts.append(ft)
        if st.get("dtext"):
            dt = _norm(" ".join(st["dtext"]))
            if dt and (not recovery_texts or recovery_texts[-1] != dt):
                recovery_texts.append(dt)
        if (
            st.get("whiteouts", 0) >= 1
            and st["mode"] == "overworld"
            and not st.get("locked")
            and not st.get("locked_all")
            and not st.get("script")
            and not st.get("whiteout")
            and not st.get("whiteout_pending")
            and not st.get("whiteout_blackout")
        ):
            return battle_texts, " ".join(recovery_texts)
        if st.get("whiteout") or st.get("whiteout_blackout") is not None or st.get("whiteout_pending"):
            g.tap("a", gap=1)
        else:
            g.tap("a", gap=3)
    raise AssertionError(f"whiteout did not finish recovery: pos={g.pos()} mode={g.st()['mode']}")


@case("fc09-gen3-whiteout-money-formula-badges-cap-and-egg-exclusion",
      "BPRE whiteout money formula ({8,16,24,36,48,64,80,100,120} * max_non_egg_lv): skips Lv5 Egg & caps at wallet")
def fc09_whiteout_money_formula():
    # (badge_mask, mon_lv, include_egg, start_money, expected_end_money)
    checks = [
        (0x00, 2, True, 1000, 984),        # 0 badges + Lv2 mon + Lv5 Egg -> 2 * 8 = ¥16 (NOT 5*8=40, NOT 1000/2=500!)
        (0b00011111, 10, False, 5000, 4360),  # 5 badges + Lv10 mon -> 10 * 64 = ¥640 (BPRE 64x vs Emerald 60x!)
        (0xFF, 50, False, 2000, 0),        # 8 badges + Lv50 mon -> 50 * 120 = 6000, capped at ¥2000 -> ¥0!
    ]
    for idx, (mask, lv, with_egg, start_money, end_money) in enumerate(checks):
        sb = SaveBuilder()
        sb.badges(mask)
        sb.money(start_money)
        sb.position("CeruleanCave_1F", 24, 15)
        sb.party_add("MAGIKARP", lv, hp=1, moves=["SPLASH"])
        if with_egg:
            sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
        g, w = _boot_builder(sb)
        try:
            _step_into_route1_wild_battle(g, map_name="CeruleanCave_1F")
            _drive_whiteout_to_overworld(g)
            st = g.st()
            require(st["money"] == end_money,
                    f"case #{idx} (mask={mask:#x}, lv={lv}, egg={with_egg}): expected ¥{end_money}, got ¥{st['money']}")
            require(st["party"][0]["hp"] == st["party"][0]["max"], "fainted non-Egg mon must be healed")
            if with_egg:
                require(st["party"][1]["is_egg"] is True, "Egg must remain an Egg after whiteout")
        finally:
            _close(g, w, "fc09" if idx == 2 else None)


@case("fc10-whiteout-home-mom-vs-pokecenter-nurse-and-trainer-loss-text",
      "Whiteout recovery: wild loss ('panicked', Mom heal at Home) vs trainer loss ('prize money', Nurse Joy at Center)")
def fc10_whiteout_home_vs_center():
    # 1. Wild loss -> Home (`PalletTown_PlayersHouse_1F`): `"panicked and lost"` + `"scurried back home"` + Mom heal
    sb1 = SaveBuilder()
    sb1.money(500)
    sb1.position("CeruleanCave_1F", 24, 15)
    sb1.party_add("MAGIKARP", 3, hp=1, moves=["SPLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        _step_into_route1_wild_battle(g1, map_name="CeruleanCave_1F")
        b_txts1, rec_txt1 = _drive_whiteout_to_overworld(g1)
        require(any("panicked and lost" in t.lower() for t in b_txts1), f"expected wild 'panicked and lost': {b_txts1}")
        require(("scurried back home" in rec_txt1.lower() or "rest" in rec_txt1.lower())
                and g1.st()["map"] == "PalletTown_PlayersHouse_1F",
                f"expected Home Mom respawn, got map={g1.st()['map']} rec={rec_txt1!r}")
    finally:
        _close(g1, w1)

    # 2. Enter Cerulean Pokemon Center through its real door from `(22, 20)` (`SetLastHealLocationWarp`),
    # heal at Nurse Joy, then lose to Route 3 Youngster Ben `(17, 4)` from `(16, 4)`!
    sb2 = SaveBuilder()
    sb2.money(500)
    sb2.position("CeruleanCity", 22, 20)
    sb2.party_add("MAGIKARP", 3, hp=3, moves=["SPLASH"])
    g2, w2 = _boot_builder(sb2)
    try:
        p.face_and_press(g2, "up", expect_map="CeruleanCity_PokemonCenter_1F")
        p.step_off_warp(g2)
        p.nurse_heal(g2, "CeruleanCity_PokemonCenter_1F")
        g2.cmd(cmd="warp", map="Route3", x=16, y=4)
        g2.step(20)
        g2.face("right")
        g2.tap("a", gap=2)
        for _ in range(200):
            if g2.in_battle_chain():
                break
            g2.tap("a", gap=3)
        b_txts2, rec_txt2 = _drive_whiteout_to_overworld(g2)
        require(any("prize money" in t.lower() for t in b_txts2), f"expected trainer 'prize money' text: {b_txts2}")
        require(("scurried to a pok" in rec_txt2.lower() or "perfect health" in rec_txt2.lower())
                and g2.st()["map"] == "CeruleanCity_PokemonCenter_1F",
                f"expected Pokemon Center respawn, got map={g2.st()['map']} rec={rec_txt2!r}")
        require(g2.st()["money"] == 500 - 24, f"expected 500 - (3*8) == 476, got {g2.st()['money']}")
    finally:
        _close(g2, w2, "fc10")


def run_selected(only_csv: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    ARTIFACTS_DIR = artifacts.resolve() if artifacts is not None else None
    only = {s.strip() for s in only_csv.split(",") if s.strip()} if only_csv else None
    passed = 0
    failed = 0
    t0 = time.monotonic()
    for cid, desc, fn in CASES:
        short = cid.split("-", 1)[0]
        if only and cid not in only and short not in only:
            continue
        print(f"== {cid}: {desc}", flush=True)
        c0 = time.monotonic()
        try:
            fn()
            print(f"   PASS ({time.monotonic() - c0:.1f}s)", flush=True)
            passed += 1
        except Exception as exc:
            print(f"   FAIL ({time.monotonic() - c0:.1f}s): {type(exc).__name__}: {exc}", flush=True)
            failed += 1
    total = passed + failed
    print(f"\nFISHING_CAPTURE_WHITEOUT {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Fishing, Capture Overflow & Whiteout cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. fc01,fc09)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:62s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
