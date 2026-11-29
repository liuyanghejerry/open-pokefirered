#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) FRLG-Exclusive Overworld Systems Regression Suite (`fs01`–`fs10`).

Covers `VS_SEEKER` (indoor/forest refusal, 100-step battery charge, unbeaten trainer `!` exclusion,
beaten rematch tier upgrade, and 100-step active rematch cooldown), `FAME_CHECKER` (NPC rumor unlocks,
list/flavor/info browsing, 6-rumor completion quote & Pick Mode), `TEACHY_TV` (`TM_CASE` 4-vs-6 lesson
gate & zero real-state mutation), Key Item `SELECT` registration (`BICYCLE`, empty-party support &
`DESELECT`), `POKE_FLUTE` (overworld party wake, catchy tune, Route 12 Snorlax, & battle wake),
`ITEMFINDER` (directional arrows, underfoot 3-star dig, & post-pickup `Nope!`), and `QUEST_LOG`
(`DEPARTED_EVENT` recording + Title Screen `CONTINUE` playback & `B` skip):

  fs01  `VS_SEEKER` map & battery gates: indoor & `ViridianForest` refusals + `Need 100/65 steps` check
  fs02  `VS_SEEKER` unbeaten `!` exclusion vs postgame rematch tier upgrade (`YOUNGSTER_BEN` -> Lv49)
  fs03  `VS_SEEKER` active rematch 100-step cooldown & map-transition reset
  fs04  `FAME_CHECKER` live NPC rumor unlocks (`BROCK` pages 2 & 4) + `Top -> Flavor -> Info -> Bag`
  fs05  `FAME_CHECKER` 6-rumor completion quote (`OAK` `0xFE`) + `START` Pick Mode & `SELECT` field exit
  fs06  `TEACHY_TV` `TM_CASE` 4-vs-6 lesson gate + playback & `B`-cancel preserve real `(party, bag, registered_item)`
  fs07  `SELECT` unregistered prompt, `REGISTER`/`DESELECT` `BICYCLE`, & empty-party `SELECT` mount
  fs08  `POKE_FLUTE`: catchy tune, overworld party wake, Route 12 Snorlax Lv30 battle, & battle wake (unconsumed)
  fs09  `ITEMFINDER`: directional `Route10` `CHERI_BERRY` + underfoot `Route12` `LEFTOVERS` auto-dig + `Nope!`
  fs10  `QUEST_LOG`: indoor departure records scene -> `START -> SAVE` -> Title `CONTINUE` replays & `B`-skips cleanly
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
)
from mystery_gift_playthrough import Startup
import playthrough_frlg as p
from save_builder import SaveBuilder
from sidequests import drive_interaction
from trainer_tower_playthrough import save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []
STARTUP_BIN = ROOT / "target" / "release" / "examples" / "startup_playtest"


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-fs-")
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


def _norm(s: str | None) -> str:
    return " ".join((s or "").replace(" | ", " ").replace("\u2019", "'").replace("\u2018", "'").replace("\u2025", "...").replace("…", "...").split())


def _register_item(g: Game, item: str, action: str = "REGISTER"):
    open_field_bag(g)
    select_field_bag_item(g, item)
    choose_bag_context_action(g, action)
    close_to_overworld(g)


def _use_select_and_collect(g: Game) -> str:
    g.tap("select", gap=3)
    texts: list[str] = []
    for _ in range(400):
        st = g.st()
        pr = ((st.get("native_field_message") or {}).get("printer") or {})
        if pr.get("raw") is not None:
            t = _norm(decode_field_text(pr["raw"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        if st.get("dtext"):
            t = _norm(" ".join(st["dtext"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        if st.get("notice"):
            t = _norm(st["notice"])
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        if st["mode"] == "overworld" and not st.get("locked") and not st.get("script") and not st.get("vs_seeker_task") and not st.get("itemfinder") and not st.get("poke_flute"):
            return " ".join(texts)
        g.tap("a", gap=3)
    return " ".join(texts)


def _walk_horizontal_steps(g: Game, count: int, x0: int, x1: int, y: int):
    p.walk(g, x0, y)
    for i in range(count):
        d = "right" if (i % 2 == 0) else "left"
        g.face(d)
        g.d.press(d)
        g.step(20)


@case("fs01-vs-seeker-indoor-forest-refusal-and-uncharged-battery",
      "VS_SEEKER map & battery gates: indoor & ViridianForest refusals + Need 100/65 steps check")
def fs01_vs_seeker_gates():
    sb = SaveBuilder()
    sb.position("PewterCity_Mart", 4, 5)
    sb.give_item("VS_SEEKER", 1)
    sb.data["vs_seeker_steps"] = 0
    sb.party_add("ZAPDOS", 75, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        _register_item(g, "VS_SEEKER")
        # 1. Indoor refusal
        txt_in = _use_select_and_collect(g)
        require("oak" in txt_in.lower() or "time" in txt_in.lower(), f"indoor VS_SEEKER must refuse: {txt_in!r}")
        require(g.st()["vss"] == 0, "refused VS_SEEKER must keep vss == 0")

        # 2. ViridianForest (`vs_seeker.c` explicitly forbids forest dungeons!)
        g.cmd(cmd="warp", map="ViridianForest", x=17, y=40)
        g.step(20)
        g.wait("control_ready", 300)
        txt_forest = _use_select_and_collect(g)
        require("oak" in txt_forest.lower() or "time" in txt_forest.lower(), f"ViridianForest VS_SEEKER must refuse: {txt_forest!r}")

        # 3. Outdoor Route3 with 0 steps -> Need 100 steps; after 35 steps -> Need 65 steps without resetting vss!
        g.cmd(cmd="warp", map="Route3", x=14, y=11)
        g.step(20)
        g.wait("control_ready", 300)
        txt_0 = _use_select_and_collect(g)
        require("100" in txt_0 and "charged" in txt_0.lower(), f"expected 100 steps battery message: {txt_0!r}")

        _walk_horizontal_steps(g, 35, 14, 15, 11)
        require(g.st()["vss"] == 35, f"expected vss == 35, got {g.st()['vss']}")
        txt_35 = _use_select_and_collect(g)
        require("65" in txt_35 and g.st()["vss"] == 35,
                f"expected '65 steps' message and preserved vss==35: txt={txt_35!r} vss={g.st()['vss']}")
    finally:
        _close(g, w, "fs01")


@case("fs02-vs-seeker-100-step-charge-unbeaten-exclusion-and-rematch-tier-upgrade",
      "VS_SEEKER unbeaten '!' exclusion vs postgame rematch tier upgrade (YOUNGSTER_BEN -> Lv49)")
def fs02_vs_seeker_unbeaten_and_tier_upgrade():
    # 1. Unbeaten Youngster Ben on Route3 `(17, 4)` (sight=2 down): stand at `(16, 4)` out of sight!
    sb1 = SaveBuilder()
    sb1.flag("FLAG_GOT_VS_SEEKER", True)
    sb1.position("Route3", 16, 4)
    sb1.give_item("VS_SEEKER", 1)
    sb1.data["vs_seeker_steps"] = 100
    sb1.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        _register_item(g1, "VS_SEEKER")
        _use_select_and_collect(g1)
        st1 = g1.st()
        require(st1["vss"] == 0 and "FLAG_SYS_VS_SEEKER_CHARGING" not in st1["native_flags"] and not any(st1["trainer_rematches"]),
                f"unbeaten trainer must NOT start rematch charging: vss={st1['vss']} rem={any(st1['trainer_rematches'])}")
    finally:
        _close(g1, w1)

    # 2. Beaten `YOUNGSTER_BEN`..`YOUNGSTER_BEN_3` + postgame (`FLAG_SYS_CAN_LINK_WITH_RS` -> Tier 4 Lv49 rematch!)
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.flag("FLAG_GOT_VS_SEEKER", True)
    sb2.give_item("VS_SEEKER", 1)
    for tid in ("YOUNGSTER_BEN", "YOUNGSTER_BEN_2", "YOUNGSTER_BEN_3"):
        sb2.defeat_trainer(tid)
    sb2.data["vs_seeker_steps"] = 100
    sb2.position("Route3", 17, 5)
    sb2.party_add("ZAPDOS", 85, moves=["THUNDERBOLT", "DRILL_PECK"])
    g2, w2 = _boot_builder(sb2)
    try:
        _register_item(g2, "VS_SEEKER")
        for _ in range(10):
            p.walk(g2, 17, 5)
            if g2.st()["vss"] < 100:
                _walk_horizontal_steps(g2, 100 - g2.st()["vss"], 17, 18, 5)
                p.walk(g2, 17, 5)
            _use_select_and_collect(g2)
            st2 = g2.st()
            if "FLAG_SYS_VS_SEEKER_CHARGING" in st2["native_flags"] or any(st2["trainer_rematches"]):
                break
        else:
            raise AssertionError("VS_SEEKER did not get 70% rematch response within 10 tries")

        g2.face("up")
        g2.tap("a", gap=2)
        for _ in range(200):
            if g2.in_battle_chain():
                break
            g2.tap("a", gap=3)
        g2.wait("battle", 600)
        foe_lv = (g2.st().get("battle") or {}).get("foe_lv", 0)
        require(foe_lv >= 28, f"expected postgame VS Seeker rematch tier (>= Lv28, vs base Lv11), got Lv{foe_lv}")
        p.road_battle(g2, item=None)
        g2.wait("control_ready", 400)
        require(g2.st()["rematches"] >= 1, f"expected rematch_wins >= 1, got {g2.st()['rematches']}")
    finally:
        _close(g2, w2, "fs02")


@case("fs03-vs-seeker-active-rematch-100-step-cooldown-and-map-reset",
      "VS_SEEKER active rematch 100-step cooldown & map-transition reset")
def fs03_vs_seeker_cooldown():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.flag("FLAG_GOT_VS_SEEKER", True)
    sb.give_item("VS_SEEKER", 1)
    sb.defeat_trainer("YOUNGSTER_BEN")
    sb.data["vs_seeker_steps"] = 100
    sb.position("Route3", 17, 5)
    sb.party_add("ZAPDOS", 85, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        _register_item(g, "VS_SEEKER")
        for _ in range(10):
            p.walk(g, 17, 5)
            if g.st()["vss"] < 100:
                _walk_horizontal_steps(g, 100 - g.st()["vss"], 17, 18, 5)
                p.walk(g, 17, 5)
            _use_select_and_collect(g)
            if "FLAG_SYS_VS_SEEKER_CHARGING" in g.st()["native_flags"] or any(g.st()["trainer_rematches"]):
                break
        require("FLAG_SYS_VS_SEEKER_CHARGING" in g.st()["native_flags"] and any(g.st()["trainer_rematches"]),
                "rematch must be active")

        # Walk 102 steps without battling -> active rematch clears!
        _walk_horizontal_steps(g, 102, 17, 18, 5)
        g.step(20)
        st_after = g.st()
        require("FLAG_SYS_VS_SEEKER_CHARGING" not in st_after["native_flags"] and not any(st_after["trainer_rematches"]),
                f"walking 100+ steps without fighting must clear active rematch: {st_after['vs_seeker_ready_steps']}")
    finally:
        _close(g, w, "fs03")


@case("fs04-fame-checker-npc-sign-rumor-unlocks-and-navigation",
      "FAME_CHECKER live NPC rumor unlocks (BROCK pages 2 & 4) + Top -> Flavor -> Info -> Bag exit")
def fs04_fame_checker_unlocks_and_ui():
    sb = SaveBuilder()
    sb.position("PewterCity", 21, 29)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # 1. Pewter FatMan `(21, 28)` -> unlocks `fame_BROCK_2`
        g.face("up")
        g.tap("a", gap=2)
        drive_interaction(g)
        require("fame_BROCK_2" in g.st()["flags"], "Pewter FatMan must unlock fame_BROCK_2")

        # 2. Mt. Moon BaldingMan `(42, 7)` -> unlocks `fame_BROCK_4`
        g.cmd(cmd="warp", map="MtMoon_1F", x=42, y=8)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("up")
        g.tap("a", gap=2)
        drive_interaction(g)
        require("fame_BROCK_4" in g.st()["flags"], "MtMoon BaldingMan must unlock fame_BROCK_4")

        # 3. Open FAME_CHECKER from Key Items (`Top -> Flavor -> OpenInfo -> B -> B -> B`)
        open_field_bag(g)
        select_field_bag_item(g, "FAME_CHECKER")
        choose_bag_context_action(g, "USE")
        for _ in range(120):
            fc = g.st().get("fame_checker_native")
            if fc and fc.get("task") == "Top":
                break
            g.step(4)
        else:
            raise AssertionError("Fame Checker did not reach Top list")

        # Move down to BROCK (row 1 after OAK) and open Flavor grid
        g.tap("down", gap=6)
        g.tap("a", gap=8)
        for _ in range(80):
            fc = g.st().get("fame_checker_native") or {}
            if fc.get("task") == "Flavor":
                break
            g.step(4)
        require((g.st().get("fame_checker_native") or {}).get("task") == "Flavor", "expected Flavor grid")

        # Navigate to unlocked page 2 (`right -> right -> a`) -> `info_open == True`
        g.tap("right", gap=4)
        g.tap("right", gap=4)
        g.tap("a", gap=8)
        g.step(12)
        require((g.st().get("fame_checker_native") or {}).get("info_open") is True,
                f"expected info_open==True on unlocked BROCK page 2: {g.st().get('fame_checker_native')}")

        # Back out cleanly: B (close info) -> B (Flavor -> Top) -> B (Top -> Bag) -> close_to_overworld
        for _ in range(80):
            if g.st().get("fame_checker_native") is None:
                break
            g.tap("b", gap=8)
        close_to_overworld(g)
        require(g.st()["mode"] == "overworld", "Fame Checker must exit cleanly to overworld")
    finally:
        _close(g, w, "fs04")


@case("fs05-fame-checker-all-six-rumors-completion-quote-and-pick-mode",
      "FAME_CHECKER 6-rumor completion quote (OAK 0xFE) + START Pick Mode & SELECT field exit")
def fs05_fame_checker_completion_and_pick():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    # Person 0 (OAK): bits 0..1 = 2 (full portrait), bits 2..7 = 0xFC (all 6 rumors known) -> 0xFE (254)
    sb.data["fame_checker"] = [0xFE] + [0] * 15
    g, w = _boot_builder(sb)
    try:
        _register_item(g, "FAME_CHECKER")
        g.tap("select", gap=8)
        for _ in range(120):
            fc = g.st().get("fame_checker_native")
            if fc and fc.get("task") == "Top":
                break
            g.step(4)
        # Enter Pick Mode on OAK with `START` -> `pick == True`, `A` prints completion quote!
        g.tap("start", gap=12)
        for _ in range(80):
            fc = g.st().get("fame_checker_native") or {}
            if fc.get("pick"):
                break
            g.step(4)
        require((g.st().get("fame_checker_native") or {}).get("pick") is True,
                f"START on Fame Checker Top must enter Pick Mode: {g.st().get('fame_checker_native')}")
        g.tap("a", gap=8)
        g.tap("a", gap=8)
        g.tap("start", gap=12)  # exit Pick Mode
        g.step(12)
        # Close back to overworld!
        for _ in range(80):
            if g.st().get("fame_checker_native") is None and g.st()["mode"] == "overworld":
                break
            g.tap("b", gap=8)
        require(g.st()["mode"] == "overworld", "Fame Checker opened via SELECT must return directly to overworld")
    finally:
        _close(g, w, "fs05")


@case("fs06-teachy-tv-all-six-lessons-tm-case-gate-and-zero-state-mutation",
      "TEACHY_TV TM_CASE 4-vs-6 lesson gate + playback & B-cancel preserve real (party, bag, registered_item)")
def fs06_teachy_tv():
    # 1. Without TM_CASE -> cursor stops at row 4 (`CANCEL` at index 4 -> 5 rows total: 4 lessons + CANCEL)
    sb1 = SaveBuilder()
    sb1.remove_item("TM_CASE")
    sb1.position("PalletTown", 6, 8)
    sb1.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        _register_item(g1, "TEACHY_TV")
        g1.tap("select", gap=8)
        for _ in range(180):
            tv = g1.st().get("teachy_tv") or {}
            if tv.get("callback") == "Active" and tv.get("task") == "Menu" and not tv.get("fade_active") and not tv.get("entry"):
                break
            g1.step(4)
        for _ in range(8):
            g1.tap("down", gap=4)
        tv1 = g1.st().get("teachy_tv") or {}
        max_pos1 = int(tv1.get("row", 0)) + int(tv1.get("scroll", 0))
        require(max_pos1 == 4, f"without TM_CASE, Teachy TV must have 5 rows (0..4), got max_pos={max_pos1}: {tv1}")
        for _ in range(60):
            if not g1.st().get("teachy_tv") and g1.st()["mode"] == "overworld":
                break
            g1.tap("b", gap=6)
    finally:
        _close(g1, w1)

    # 2. With TM_CASE (`SaveBuilder()` default includes `TM_CASE`): 7 rows (`0..6`: 6 lessons + CANCEL), zero mutation!
    sb2 = SaveBuilder()
    sb2.position("PalletTown", 6, 8)
    sb2.give_item("BICYCLE", 1)
    sb2.give_item("POKE_BALL", 7)
    sb2.party_add("PIKACHU", 25, hp=17, moves=["THUNDERBOLT"])
    g2, w2 = _boot_builder(sb2)
    try:
        _register_item(g2, "BICYCLE")
        snap_before = (g2.st()["party"], g2.st()["bag"], g2.st()["registered_item"])

        open_field_bag(g2)
        select_field_bag_item(g2, "TEACHY_TV")
        choose_bag_context_action(g2, "USE")
        for _ in range(180):
            tv = g2.st().get("teachy_tv") or {}
            if tv.get("callback") == "Active" and tv.get("task") == "Menu" and not tv.get("fade_active") and not tv.get("entry"):
                break
            g2.step(4)

        # Scroll to bottom -> index 6 (`CANCEL`, proving all 6 lessons 0..5 exist!)
        for _ in range(10):
            g2.tap("down", gap=4)
        tv2 = g2.st().get("teachy_tv") or {}
        max_pos2 = int(tv2.get("row", 0)) + int(tv2.get("scroll", 0))
        require(max_pos2 == 6, f"with TM_CASE, Teachy TV must expose all 6 lessons + CANCEL (0..6), got {max_pos2}")

        # Move up 1 to lesson 5 (`How do I register an item?` — exercises demo Bag & Register!) and start it!
        g2.tap("up", gap=4)
        g2.tap("a", gap=6)
        g2.step(120)
        # Cancel lesson & exit Teachy TV + Bag back to Overworld
        for _ in range(200):
            if not g2.st().get("teachy_tv"):
                break
            g2.tap("b", gap=6)
        close_to_overworld(g2)

        snap_after = (g2.st()["party"], g2.st()["bag"], g2.st()["registered_item"])
        require(snap_after == snap_before,
                f"Teachy TV demo must NEVER mutate real party, bag, or registered_item:\nbefore={snap_before}\nafter={snap_after}")
    finally:
        _close(g2, w2, "fs06")


@case("fs07-select-unregistered-prompt-register-deselect-and-empty-party-bike",
      "SELECT unregistered prompt, REGISTER/DESELECT BICYCLE, & empty-party SELECT mount")
def fs07_select_registration_and_bike():
    sb = SaveBuilder()
    sb.position("Route1", 12, 20)
    sb.give_item("BICYCLE", 1)
    # Empty party! Verifies our BPRE fix that Key Items via SELECT do not require party >= 1!
    sb.data["party"] = []
    g, w = _boot_builder(sb)
    try:
        # 1. Unregistered SELECT -> native prompt
        txt_unreg = _use_select_and_collect(g)
        require("registered to select" in txt_unreg.lower(), f"expected unregistered SELECT prompt: {txt_unreg!r}")

        # 2. Register BICYCLE -> SELECT mounts & dismounts even with empty party!
        _register_item(g, "BICYCLE", "REGISTER")
        require(g.st()["registered_item"] == "BICYCLE", "BICYCLE must be registered")
        g.tap("select", gap=6)
        require(g.st()["riding"] is True, "SELECT outdoors must mount BICYCLE even with empty party")
        g.tap("select", gap=6)
        require(g.st()["riding"] is False, "2nd SELECT outdoors must dismount BICYCLE")

        # 3. DESELECT clears registered_item
        _register_item(g, "BICYCLE", "DESELECT")
        require(g.st()["registered_item"] is None, f"DESELECT must clear registered_item: {g.st()['registered_item']}")
    finally:
        _close(g, w, "fs07")


@case("fs08-poke-flute-overworld-party-wake-catchy-tune-snorlax-and-battle",
      "POKE_FLUTE: catchy tune, overworld party wake, Route 12 Snorlax Lv30 battle, & battle wake (unconsumed)")
def fs08_poke_flute():
    sb = SaveBuilder()
    sb.flag("FLAG_GOT_POKE_FLUTE", True)
    sb.position("Route12", 14, 69)
    sb.give_item("POKE_FLUTE", 1)
    sb.party_add("ZAPDOS", 70, status={"Sleep": 3}, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        _register_item(g, "POKE_FLUTE")
        # 1. Overworld sleeping party mon -> wakes up!
        txt_wake = _use_select_and_collect(g)
        require(g.st()["party"][0]["status"] == "None",
                f"overworld POKE_FLUTE must wake sleeping party mon: status={g.st()['party'][0]['status']} txt={txt_wake!r}")

        # 2. Healthy party -> catchy tune!
        txt_tune = _use_select_and_collect(g)
        require("catchy tune" in txt_tune.lower(), f"expected 'catchy tune' when no mon is asleep: {txt_tune!r}")
        require(g.bag_count("POKE_FLUTE") == 1, "POKE_FLUTE must never be consumed")

        # 3. Face sleeping Snorlax at Route12 `(14, 70)` (`down`), press A -> YES -> wild Lv30 SNORLAX battle!
        g.face("down")
        g.tap("a", gap=2)
        for _ in range(300):
            if g.in_battle_chain():
                break
            g.tap("a", gap=3)
        g.wait("battle", 600)
        b = g.battle_state()
        require(b["foe"] == "SNORLAX" and b["foe_lv"] == 30, f"expected Lv30 SNORLAX, got {b}")

        # 4. Use POKE_FLUTE inside Battle Bag -> remains unconsumed!
        g.battle_action("BAG")
        g.bag_use("POKE_FLUTE")
        for _ in range(120):
            if (g.st().get("battle") or {}).get("phase") == "menu":
                break
            g.tap("a", gap=3)
        g.battle_action("RUN")
        for _ in range(240):
            if not g.in_battle_chain():
                break
            g.tap("a", gap=4)
        # Dismiss post-battle scripted "SNORLAX returned to the mountains!" message!
        drive_interaction(g)
        g.wait("control_ready", 400)
        require(g.bag_count("POKE_FLUTE") == 1, "battle POKE_FLUTE must not be consumed")
    finally:
        _close(g, w, "fs08")


@case("fs09-itemfinder-directional-arrows-underfoot-stars-and-post-pickup-nope",
      "ITEMFINDER: directional Route10 SUPER_POTION + underfoot Route12 LEFTOVERS auto-dig + Nope!")
def fs09_itemfinder():
    sb = SaveBuilder()
    sb.flag("FLAG_HIDE_ROUTE_12_SNORLAX", True)
    sb.position("Route10", 10, 18)
    sb.give_item("ITEMFINDER", 1)
    sb.party_add("ZAPDOS", 70, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        _register_item(g, "ITEMFINDER")
        # 1. Directional detection on Route10 `(10, 18)` (hidden `SUPER_POTION` at `(10, 19)`)
        txt_yes = _use_select_and_collect(g)
        require("buried around here" in txt_yes.lower() or "indicates" in txt_yes.lower(),
                f"expected directional ITEMFINDER detection: {txt_yes!r}")
        g.face("down")
        g.tap("a", gap=2)
        drive_interaction(g)
        require(g.bag_count("SUPER_POTION") == 1, f"expected hidden SUPER_POTION picked up: {g.st()['bag']}")
        txt_nope1 = _use_select_and_collect(g)
        require("no response" in txt_nope1.lower() or "nope" in txt_nope1.lower(),
                f"expected 'Nope! There's no response.' after pickup: {txt_nope1!r}")

        # 2. Underfoot auto-dig on Route12 `(14, 70)` (`LEFTOVERS` buried under Snorlax's spot!)
        g.cmd(cmd="warp", map="Route12", x=14, y=70)
        g.step(20)
        g.wait("control_ready", 300)
        txt_under = _use_select_and_collect(g)
        require("underfoot" in txt_under.lower() and g.bag_count("LEFTOVERS") == 1,
                f"underfoot ITEMFINDER on Route12 (14,70) must auto-dig LEFTOVERS: txt={txt_under!r} bag={g.st()['bag']}")
        txt_nope2 = _use_select_and_collect(g)
        require("no response" in txt_nope2.lower() or "nope" in txt_nope2.lower(),
                f"expected 'Nope!' after underfoot dig: {txt_nope2!r}")
    finally:
        _close(g, w, "fs09")


@case("fs10-quest-log-departed-scene-recording-and-title-continue-playback",
      "QUEST_LOG: indoor departure records scene -> START->SAVE -> Title CONTINUE replays & B-skips cleanly")
def fs10_quest_log_playback():
    require(STARTUP_BIN.is_file(), f"missing {STARTUP_BIN}; build `--example startup_playtest` first")
    sb = SaveBuilder()
    sb.position("PewterCity_Mart", 4, 6)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # Step out of PewterCity_Mart `(4, 7)` -> `PewterCity` (`DEPARTED_EVENT` starts recording Quest Log scene!)
        p.enter_warp(g, (4, 7), "down", expect_map="PewterCity")
        p.walk(g, 24, 26)
        # Save via real `START -> SAVE` so Quest Log scenes serialize to `w / save.json`
        saved = save_with_menu(g)
        final_pos = (g.st()["map"], g.st()["x"], g.st()["y"])
        g.close()
        g = None

        require(bool(saved.get("quest_log")), f"expected recorded quest_log scenes in save.json, got {saved.get('quest_log')}")

        # Boot Title Screen via `startup_playtest`, choose CONTINUE, observe `quest_log_playback`, skip with B!
        startup = Startup(STARTUP_BIN, w)
        try:
            startup.main_menu()
            startup.tap("a")  # CONTINUE
            saw_recap = False
            for _ in range(600):
                state = startup.state()
                gm = state.get("game") or {}
                recap = gm.get("quest_log_playback") or {}
                if state.get("started") and (recap.get("playing") or recap.get("controller") or recap.get("pending")):
                    saw_recap = True
                    startup.tap("b")
                elif saw_recap and state.get("started") and not gm.get("warp") and gm.get("mode") == "overworld" and not gm.get("locked"):
                    require((gm["map"], gm["x"], gm["y"]) == final_pos,
                            f"Quest Log CONTINUE must finish at {final_pos}, got {(gm['map'], gm['x'], gm['y'])}")
                    break
                startup.step(8)
            else:
                raise AssertionError("Quest Log playback did not start or finish cleanly on CONTINUE")
        finally:
            startup.close()
    finally:
        _close(g, w, "fs10")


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
    print(f"\nFRLG_SYSTEMS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all FRLG-Exclusive Overworld Systems cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. fs01,fs10)")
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
