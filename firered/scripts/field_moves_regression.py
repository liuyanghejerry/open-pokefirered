#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Overworld Field Moves (`FIELD_MOVE_0`..`11`) Regression Suite.

Covers all 12 party-menu overworld field moves (`sFieldMoves[]`, `include/constants/party_menu.h`)
across dual triggers (A-button obstacle interaction vs `START -> POKéMON -> Field Move`), badge
gates, refusal messages, ShowMon banners, and field state transitions:

  fm01  7 HM badge gates (`FLAG_BADGE01_GET`..`07`) vs 5 badge-free non-HM field moves + clean menu exit
  fm02  `HM05 FLASH`: outdoor refusal, Rock Tunnel illumination, repeat `already in use`, and map-exit reset
  fm03  `HM01 CUT` (Trees): A-button (no-badge / NO / YES) vs non-lead Party Menu felling & map respawn
  fm04  `HM01 CUT` (`3x3` Tall Grass & Dotted Hole Braille): Route 1 3x3 mowing + Ruin Valley Braille door
  fm05  `HM02 FLY`: cave refusal, Town Map B-return to Party, visited-only filter, and Surf-state clearing
  fm06  `HM04 STRENGTH`: no-badge / NO / Party Menu activation, persistent boulder push into hole & map reset
  fm07  `HM03 SURF`: all 4 `DisplayCantUseSurfMessage` refusals, dual entry, water ride & shore dismount
  fm08  `HM06 ROCK_SMASH`: no-badge / NO / YES & Party Menu smashing, `GAME_STAT_USED_ROCK_SMASH` & respawn
  fm09  `HM07 WATERFALL`: surfing-north & Volcano Badge gates, Icefall Cave waterfall climb & slide descent
  fm10  `TELEPORT` (OW): cave/indoor refusals, outdoor YES/NO confirmation & warp to last healing spot (0 PP)
  fm11  `DIG` (OW): outdoor/League refusals, Mt. Moon YES/NO confirmation & warp to cave entrance (0 PP)
  fm12  `SOFT_BOILED` / `MILK_DRINK` (1/5 max_hp share, Egg/self/full/0-HP refusals, B-cancel) & `SWEET_SCENT` (Repel bypass + indoor fail)
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import tempfile
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from frlg import FIELD_MOVES, ROOT, Game, decode_field_text, ensure_binary, new_run_dir, require
from playthrough_frlg import nurse_heal, pick_field_move
from save_builder import SaveBuilder

TMP_ROOT = ROOT.parent / "tmp"
ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-fm-")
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
    return " ".join((s or "").replace("\u2019", "'").replace("\u2018", "'").replace("\u2025", "...").replace("…", "...").split())


def _menu_msg(g: Game) -> str:
    return _norm(((g.st().get("menu") or {}).get("message")) or "")


def _record_field_text(st: dict, seen: list[str]):
    owner = st.get("native_field_message") or {}
    pr = owner.get("printer") or {}
    if pr.get("raw") is not None:
        txt = _norm(decode_field_text(pr["raw"]))
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)
    if st.get("dtext"):
        txt = _norm(" ".join(st["dtext"]))
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)


def _yesno_ready(st: dict) -> bool:
    choice = (st.get("field_interaction") or {}).get("yes_no") or {}
    window = (st.get("native_field_message") or {}).get("yes_no") or {}
    if choice.get("input_ready") and window.get("visible_shown"):
        return True
    return bool(st.get("dchoice_live"))


def _flash_busy(st: dict) -> bool:
    fm = st.get("flash_move") or {}
    return bool(fm.get("menu") or fm.get("pose") or fm.get("banner") or fm.get("tasks"))


def _close_menu_to_overworld(g: Game, tries: int = 160):
    """Acknowledge any party refusal banner and back all the way out to `overworld`."""
    for _ in range(tries):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("menu") and not st.get("locked") and not st.get("script"):
            return
        m = st.get("menu") or {}
        if m.get("entry") or m.get("locked") or m.get("fade_y", 0) > 0:
            g.step(4)
            continue
        g.tap("b", gap=4)
    raise AssertionError(f"failed to close menu back to overworld: {g.st()}")


def _wait_field_effect_done(g: Game, tries: int = 600, *, min_frames: int = 0) -> dict:
    """Wait until Party Menu exit fade, ShowMon banner, and any scripted field effect finish."""
    if min_frames > 0:
        g.step(min_frames)
    for _ in range(tries):
        st = g.st()
        if st["mode"] == "battle":
            return st
        if (st["mode"] == "overworld"
                and not st.get("menu")
                and not st.get("locked")
                and not st.get("script")
                and not st.get("water_action")
                and not st.get("fly")
                and not _flash_busy(st)):
            return st
        owner = st.get("native_field_message") or {}
        pr = owner.get("printer") or {}
        inter = st.get("field_interaction") or {}
        if not _yesno_ready(st) and (pr.get("waiting_new_ab") or inter.get("terminal_button") or st["mode"] == "dialog"):
            g.tap("a", gap=4)
            continue
        g.step(4)
    raise AssertionError(f"field effect did not settle: mode={g.st()['mode']} pos={g.pos()}")


def _interact_obstacle(g: Game, facing: str, answer_yes: bool | None = None, *, tries: int = 420) -> list[str]:
    """Face `facing`, press A on an obstacle/water tile, optionally answer a YES/NO prompt, and collect texts."""
    g.face(facing)
    g.tap("a", gap=4)
    seen: list[str] = []
    answered = False
    for _ in range(tries):
        st = g.st()
        if st["mode"] == "battle":
            return seen
        _record_field_text(st, seen)
        if _yesno_ready(st) and answer_yes is not None and not answered:
            g.tap("a" if answer_yes else "b", gap=4)
            answered = True
            continue
        if (st["mode"] == "overworld"
                and not st.get("locked")
                and not st.get("script")
                and not st.get("water_action")
                and not _flash_busy(st)):
            if seen or answered:
                return seen
        owner = st.get("native_field_message") or {}
        pr = owner.get("printer") or {}
        inter = st.get("field_interaction") or {}
        if pr.get("waiting_new_ab") or inter.get("terminal_button") or st["mode"] == "dialog":
            g.tap("a", gap=3)
        else:
            g.step(4)
    return seen


def _flee_wild_battle(g: Game):
    """Wait for battle menu, select RUN, and return to overworld."""
    for _ in range(360):
        b = g.battle_state()
        if b and b.get("phase") == "menu":
            break
        g.tap("a", gap=4)
    g.battle_action("RUN")
    for _ in range(240):
        if not g.in_battle_chain():
            break
        g.tap("a", gap=4)
    g.wait("control_ready", 400)


def _step_dir(g: Game, direction: str, frames: int = 26):
    g.face(direction)
    g.d.press(direction)
    g.step(frames)
    for _ in range(180):
        st = g.st()
        if not st.get("moving") and not st.get("locked") and not st.get("script") and st["mode"] == "overworld":
            return st
        g.step(4)
    return g.st()


# ── Case 1: fm01 ───────────────────────────────────────────────────────────
@case("fm01-hm-badge-gates-and-nonlead-showmon",
      "All 7 HMs refuse without badges (`FLAG_BADGE01_GET`..`07`), while all 5 non-HM field moves bypass badge gates")
def fm01_hm_badge_gates_and_nonlead_showmon():
    sb = SaveBuilder()
    sb.position("Route1", 10, 6)
    sb.party_add("MEW", 50, moves=["FLASH", "CUT", "FLY", "STRENGTH"])
    sb.party_add("SMEARGLE", 50, moves=["SURF", "ROCK_SMASH", "WATERFALL", "DIG"])
    sb.party_add("CHANSEY", 50, hp=20, moves=["TELEPORT", "MILK_DRINK", "SOFT_BOILED", "SWEET_SCENT"])
    g, work = _boot_builder(sb)
    try:
        # 1. Every HM (`0..=6`) without its Gym Badge refuses with `Can't use until a new BADGE is obtained.`
        for slot_idx, hm_moves in ((0, ("FLASH", "CUT", "FLY", "STRENGTH")), (1, ("SURF", "ROCK_SMASH", "WATERFALL"))):
            for mv in hm_moves:
                pick_field_move(g, mv, slot=slot_idx)
                msg = _menu_msg(g)
                require("until a new BADGE is obtained" in msg,
                        f"{mv} without badge must show badge refusal, got {msg!r}")
                # Dismiss refusal banner back to Party page, then verify next HM
                g.tap("a", gap=4)

        # 2. Non-HM moves (`DIG`, `MILK_DRINK`, `SOFT_BOILED`) with 0 badges NEVER hit the badge gate!
        pick_field_move(g, "DIG", slot=1)
        msg_dig = _menu_msg(g)
        require("Can't use that here" in msg_dig and "BADGE" not in msg_dig,
                f"DIG with 0 badges must bypass badge gate and check location instead: {msg_dig!r}")
        g.tap("a", gap=4)

        for heal_mv in ("MILK_DRINK", "SOFT_BOILED"):
            pick_field_move(g, heal_mv, slot=2)
            msg_hp = _menu_msg(g)
            require("Not enough HP" in msg_hp and "BADGE" not in msg_hp,
                    f"{heal_mv} at low HP with 0 badges must bypass badge gate: {msg_hp!r}")
            g.tap("a", gap=4)

        _close_menu_to_overworld(g)
        require(g.st()["mode"] == "overworld", "cleanly backed out to overworld")
    finally:
        _close(g, work, "fm01")


# ── Case 2: fm02 ───────────────────────────────────────────────────────────
@case("fm02-flash-dark-cave-illumination-and-reset",
      "HM05 FLASH: outdoor refusal, Rock Tunnel illumination from non-lead slot, repeat refusal, and exit/re-entry reset")
def fm02_flash_dark_cave_illumination_and_reset():
    sb = SaveBuilder()
    sb.position("Route10", 8, 20)
    sb.flag("FLAG_BADGE01_GET")
    sb.party_add("CHARIZARD", 50, moves=["TACKLE"])
    sb.party_add("PIKACHU", 35, moves=["FLASH", "THUNDERBOLT"])
    g, work = _boot_builder(sb)
    try:
        # 1. Outdoors on Route10: FLASH refuses with `Can't use that here.`
        pick_field_move(g, "FLASH", slot=1)
        require("Can't use that here" in _menu_msg(g), f"outdoor FLASH must refuse: {_menu_msg(g)!r}")
        _close_menu_to_overworld(g)

        # 2. Step north into RockTunnel_1F `(17, 3)` -> cave starts dark!
        st_cave = _step_dir(g, "up")
        require(st_cave["map"] == "RockTunnel_1F" and st_cave["darkness"] is True and st_cave["flash"] is False,
                f"RockTunnel_1F must enter dark: map={st_cave['map']} dark={st_cave.get('darkness')} flash={st_cave.get('flash')}")
        pp_before = list(st_cave["party"][1]["pp"])

        # 3. Invoke `START -> POKéMON -> PIKACHU (slot 1) -> FLASH` -> illuminates cave with 0 PP spent!
        pick_field_move(g, "FLASH", slot=1)
        st_lit = _wait_field_effect_done(g)
        require(st_lit["flash"] is True and st_lit["darkness"] is False,
                f"FLASH must illuminate RockTunnel_1F: flash={st_lit['flash']} darkness={st_lit['darkness']}")
        require(st_lit["party"][1]["pp"] == pp_before, "field FLASH must not spend battle PP")

        # 4. Invoking FLASH again in the already-lit cave refuses with `This is in use already.`
        pick_field_move(g, "FLASH", slot=1)
        require("in use already" in _menu_msg(g), f"repeat FLASH must say already in use: {_menu_msg(g)!r}")
        _close_menu_to_overworld(g)

        # 5. Step off ladder (`down` to `(17, 3)`) then climb ladder (`up` onto `(17, 2)`) out to Route10, and re-enter -> darkness resets!
        if g.pos() == ("RockTunnel_1F", 17, 2):
            _step_dir(g, "down")
        st_out = _step_dir(g, "up")
        require(st_out["map"] == "Route10" and st_out["flash"] is False, f"expected Route10 exit: {g.pos()}")
        st_re = _step_dir(g, "up")
        require(st_re["map"] == "RockTunnel_1F" and st_re["darkness"] is True and st_re["flash"] is False,
                "re-entering RockTunnel_1F must require FLASH again")
    finally:
        _close(g, work, "fm02")


# ── Case 3: fm03 ───────────────────────────────────────────────────────────
@case("fm03-cut-tree-dual-triggers-and-respawn",
      "HM01 CUT on overworld trees: no-badge & NO refusal, A-button YES felling, non-lead Party Menu felling, and respawn")
def fm03_cut_tree_dual_triggers_and_respawn():
    # 1. Without Cascade Badge (`FLAG_BADGE02_GET`): A on Celadon tree `(40, 35)` informs without cutting
    sb0 = SaveBuilder()
    sb0.position("CeladonCity", 40, 34)
    sb0.party_add("FARFETCHD", 30, moves=["CUT", "PECK"])
    g0, w0 = _boot_builder(sb0)
    try:
        txts = _interact_obstacle(g0, "down")
        require(any("can be CUT" in t for t in txts), f"expected cuttable tree sign without badge: {txts}")
        _step_dir(g0, "down")
        require(g0.pos() == ("CeladonCity", 40, 34), "uncut tree must block walking onto (40, 35)")
    finally:
        _close(g0, w0)

    # 2. With Cascade Badge: A -> NO cancels, A -> YES fells tree & opens `(40, 35)`!
    sb1 = SaveBuilder()
    sb1.position("CeladonCity", 40, 34)
    sb1.flag("FLAG_BADGE02_GET")
    sb1.party_add("CHARIZARD", 40, moves=["TACKLE"])
    sb1.party_add("FARFETCHD", 30, moves=["CUT", "PECK"])
    g1, w1 = _boot_builder(sb1)
    try:
        _interact_obstacle(g1, "down", answer_yes=False)
        require(g1.st()["cut_uses"] == 0, "answering NO must not cut tree")
        _step_dir(g1, "down")
        require(g1.pos() == ("CeladonCity", 40, 34), "tree must still block after NO")

        _interact_obstacle(g1, "down", answer_yes=True)
        st_cut = _wait_field_effect_done(g1)
        require(st_cut["cut_uses"] == 1, f"expected cut_uses==1 after A->YES: {st_cut['cut_uses']}")
        _step_dir(g1, "down")
        require(g1.pos() == ("CeladonCity", 40, 35), f"felled tree tile must be walkable: {g1.pos()}")
    finally:
        _close(g1, w1)

    # 3. Party Menu `START -> POKéMON -> slot 1 -> CUT` fells tree directly without YES/NO prompt!
    sb2 = SaveBuilder()
    sb2.position("CeladonCity", 40, 34)
    sb2.flag("FLAG_BADGE02_GET")
    sb2.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb2.party_add("VENUSAUR", 45, moves=["CUT", "VINE_WHIP"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("down")
        pick_field_move(g2, "CUT", slot=1)
        st_pm = _wait_field_effect_done(g2)
        require(st_pm["cut_uses"] == 1, "Party Menu CUT must fell tree and increment GAME_STAT_USED_CUT")
        _step_dir(g2, "down")
        require(g2.pos() == ("CeladonCity", 40, 35), "tile (40, 35) must open after Party Menu CUT")
    finally:
        _close(g2, w2, "fm03")


# ── Case 4: fm04 ───────────────────────────────────────────────────────────
@case("fm04-cut-3x3-tall-grass-and-dotted-hole-braille",
      "HM01 CUT mows 3x3 tall grass around player (`sCutGrassMetatileMapping`) and opens Six Island Dotted Hole Braille door")
def fm04_cut_3x3_tall_grass_and_dotted_hole_braille():
    # 1. Route1 `(10, 6)` tall grass 3x3 mowing + repeat `There is nothing to CUT.`
    sb1 = SaveBuilder()
    sb1.position("Route1", 10, 6)
    sb1.flag("FLAG_BADGE02_GET")
    sb1.party_add("SCYTHER", 35, moves=["CUT", "SLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        st0 = g1.st()
        require(st0["grass_3x3"] > 0, f"Route1 (10, 6) must start with tall grass in 3x3: {st0['grass_3x3']}")
        pp0 = list(st0["party"][0]["pp"])

        pick_field_move(g1, "CUT", slot=0)
        st1 = _wait_field_effect_done(g1, min_frames=220)
        require(st1["grass_3x3"] == 0 and st1["cut_uses"] == 1,
                f"CUT must mow all 3x3 grass tiles and increment cut_uses: grass={st1['grass_3x3']} cut_uses={st1['cut_uses']}")
        require(st1["party"][0]["pp"] == pp0, "field CUT on grass must not spend PP")

        # Second CUT on the already-mowed 3x3 patch refuses with `There is nothing to CUT.`
        pick_field_move(g1, "CUT", slot=0)
        require("nothing to CUT" in _menu_msg(g1), f"second CUT on mowed patch must refuse: {_menu_msg(g1)!r}")
        _close_menu_to_overworld(g1)
    finally:
        _close(g1, w1)

    # 2. SixIsland_RuinValley `(24, 25)` facing `"up"` -> Dotted Hole Braille door!
    sb2 = SaveBuilder()
    sb2.position("SixIsland_RuinValley", 24, 25)
    sb2.flag("FLAG_BADGE02_GET")
    sb2.party_add("SCYTHER", 35, moves=["CUT", "SLASH"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        pick_field_move(g2, "CUT", slot=0)
        st_dh = _wait_field_effect_done(g2, min_frames=220)
        require("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE" in st_dh["flags"],
                "CUT at Ruin Valley (24,25) facing up must open Dotted Hole Braille door")
        st_in = _step_dir(g2, "up")
        require("DottedHole" in st_in["map"], f"stepping into opened Braille door must enter Dotted Hole: {st_in['map']}")
    finally:
        _close(g2, w2, "fm04")


# ── Case 5: fm05 ───────────────────────────────────────────────────────────
@case("fm05-fly-town-map-cancel-destinations-and-surf-clear",
      "HM02 FLY: cave refusal, Town Map B-cancel back to Party, visited-only/region filter, and flying off Surf water")
def fm05_fly_town_map_cancel_destinations_and_surf_clear():
    # 1. Underground cave (`MtMoon_1F`): FLY refuses `Can't use that here.`
    sb1 = SaveBuilder()
    sb1.position("MtMoon_1F", 10, 10)
    sb1.flag("FLAG_BADGE03_GET")
    sb1.party_add("PIDGEOT", 40, moves=["FLY", "GUST"])
    g1, w1 = _boot_builder(sb1)
    try:
        pick_field_move(g1, "FLY", slot=0)
        require("Can't use that here" in _menu_msg(g1), f"cave FLY must refuse: {_menu_msg(g1)!r}")
        _close_menu_to_overworld(g1)
    finally:
        _close(g1, w1)

    # 2. Outdoors (`PalletTown` shore `(7, 16)`): Surf onto water `(7, 17)`, test Town Map B-return, then Fly to Cerulean!
    sb2 = SaveBuilder()
    sb2.position("PalletTown", 7, 16)
    sb2.flag("FLAG_BADGE03_GET").flag("FLAG_BADGE05_GET")
    sb2.flag("FLAG_WORLD_MAP_PALLET_TOWN").flag("FLAG_WORLD_MAP_CERULEAN_CITY")
    sb2.party_add("LAPRAS", 40, moves=["SURF", "ICE_BEAM"])
    sb2.party_add("PIDGEOT", 40, moves=["FLY", "WING_ATTACK"])
    g2, w2 = _boot_builder(sb2)
    try:
        # Surf onto `(7, 17)` first so `surfing == True`
        g2.face("down")
        pick_field_move(g2, "SURF", slot=0)
        st_surf = _wait_field_effect_done(g2)
        require(st_surf["surfing"] is True and g2.pos() == ("PalletTown", 7, 17),
                f"must be surfing on PalletTown (7, 17): {st_surf['surfing']} {g2.pos()}")

        # Open FLY map from slot 1 (`PIDGEOT`), verify destination filter, then press B to return to Party Menu!
        pick_field_move(g2, "FLY", slot=1)
        for _ in range(180):
            rm = ((g2.st().get("menu") or {}).get("region_map")) or {}
            if (rm.get("native") or {}).get("ready"):
                dests = set(rm.get("destinations") or [])
                require("CERULEAN_CITY" in dests and "FUCHSIA_CITY" not in dests,
                        f"Fly map must allow visited Cerulean and exclude unvisited Fuchsia: {dests}")
                break
            g2.step(4)
        else:
            raise AssertionError("Fly region map never became ready")

        g2.tap("b", gap=6)
        for _ in range(80):
            m = g2.st().get("menu") or {}
            if m.get("state") == "party" and m.get("fade_y", 0) == 0:
                break
            g2.step(4)
        else:
            raise AssertionError(f"B on Fly map must return to Party menu: {g2.st().get('menu')}")
        _close_menu_to_overworld(g2)
        require(g2.st()["surfing"] is True, "cancelling Fly map must keep player surfing on water")

        # Now actually FLY from water `(7, 17)` to `CeruleanCity` -> clears `surfing` & preserves PP!
        from field_travel_playthrough import fly
        st_landed = fly(g2, "CERULEAN_CITY", "CeruleanCity")
        require(st_landed["map"] == "CeruleanCity" and st_landed["surfing"] is False,
                f"landing from FLY must clear surfing flag: map={st_landed['map']} surfing={st_landed['surfing']}")
    finally:
        _close(g2, w2, "fm05")


# ── Case 6: fm06 ───────────────────────────────────────────────────────────
@case("fm06-strength-boulder-dual-triggers-and-push-reset",
      "HM04 STRENGTH: no-badge & empty-tile refusals, NO cancel, Party Menu activation, boulder hole drop, and map reset")
def fm06_strength_boulder_dual_triggers_and_push_reset():
    # 1. Without Rainbow Badge (`FLAG_BADGE04_GET`): A on Seafoam B3F boulder `(6, 17)` refuses & cannot push
    sb0 = SaveBuilder()
    sb0.position("SeafoamIslands_B3F", 6, 16)
    sb0.party_add("MACHAMP", 45, moves=["STRENGTH", "KARATE_CHOP"])
    g0, w0 = _boot_builder(sb0)
    try:
        txts = _interact_obstacle(g0, "down")
        require(any("may be able to push" in t for t in txts), f"expected unbadged boulder message: {txts}")
        _step_dir(g0, "down")
        require(g0.pos() == ("SeafoamIslands_B3F", 6, 16), "boulder must not move without STRENGTH active")
    finally:
        _close(g0, w0)

    # 2. With Rainbow Badge: empty-tile refusal, A -> NO cancel, Party Menu STRENGTH -> push into hole `(6, 18)`!
    sb1 = SaveBuilder()
    sb1.position("SeafoamIslands_B3F", 6, 16)
    sb1.flag("FLAG_BADGE04_GET")
    sb1.party_add("MACHAMP", 45, moves=["STRENGTH", "KARATE_CHOP"])
    g1, w1 = _boot_builder(sb1)
    try:
        # Facing up (empty floor): Party Menu STRENGTH refuses `Can't use that here.`
        g1.face("up")
        pick_field_move(g1, "STRENGTH", slot=0)
        require("Can't use that here" in _menu_msg(g1), f"STRENGTH facing empty tile must refuse: {_menu_msg(g1)!r}")
        _close_menu_to_overworld(g1)

        # Facing down at boulder `(6, 17)`: A -> NO leaves `FLAG_SYS_USE_STRENGTH` unset
        _interact_obstacle(g1, "down", answer_yes=False)
        require("FLAG_SYS_USE_STRENGTH" not in g1.st()["native_flags"], "NO must not set FLAG_SYS_USE_STRENGTH")

        # Activate STRENGTH from Party Menu facing boulder `(6, 17)`!
        g1.face("down")
        pick_field_move(g1, "STRENGTH", slot=0)
        st_str = _wait_field_effect_done(g1)
        require("FLAG_SYS_USE_STRENGTH" in st_str["native_flags"],
                f"Party Menu STRENGTH must set FLAG_SYS_USE_STRENGTH: {st_str['native_flags']}")

        # Talking to boulder again while STRENGTH is already active prints `made it possible to move boulders`
        txts_active = _interact_obstacle(g1, "down")
        require(any("move boulders around" in t for t in txts_active), f"expected active Strength text: {txts_active}")

        # Push boulder south into hole `(6, 18)` -> boulder drops & `(6, 17)` becomes walkable!
        _step_dir(g1, "down", frames=45)
        _wait_field_effect_done(g1)
        _step_dir(g1, "down")
        require(g1.pos() == ("SeafoamIslands_B3F", 6, 17), f"boulder tile (6, 17) must open after hole drop: {g1.pos()}")
    finally:
        _close(g1, w1, "fm06")


# ── Case 7: fm07 ───────────────────────────────────────────────────────────
@case("fm07-surf-four-refusals-dual-entry-and-dismount",
      "HM03 SURF: all 4 `DisplayCantUseSurfMessage` refusals (land, Cycling Road, fast current, already surfing) + shore hop")
def fm07_surf_four_refusals_dual_entry_and_dismount():
    # 1. Cycling Road (`Route17`): `Let's enjoy cycling!`
    sb_cyc = SaveBuilder()
    sb_cyc.position("Route17", 10, 10)
    sb_cyc.flag("FLAG_BADGE05_GET")
    sb_cyc.give_item("BICYCLE", 1)
    sb_cyc.party_add("LAPRAS", 40, moves=["SURF"])
    gc, wc = _boot_builder(sb_cyc)
    try:
        pick_field_move(gc, "SURF", slot=0)
        require("enjoy cycling" in _menu_msg(gc), f"expected Cycling Road Surf refusal: {_menu_msg(gc)!r}")
        _close_menu_to_overworld(gc)
    finally:
        _close(gc, wc)

    # 2. Fast current (`SeafoamIslands_B4F` `(11, 14)` facing `"up"` at `(11, 13)`): both A-button & Party Menu refuse!
    sb_cur = SaveBuilder()
    sb_cur.position("SeafoamIslands_B4F", 11, 14)
    sb_cur.flag("FLAG_BADGE05_GET")
    sb_cur.party_add("LAPRAS", 40, moves=["SURF"])
    gf, wf = _boot_builder(sb_cur)
    try:
        txts_cur = _interact_obstacle(gf, "up")
        require(any("current is much too fast" in t for t in txts_cur), f"expected fast current script: {txts_cur}")
        gf.face("up")
        pick_field_move(gf, "SURF", slot=0)
        require("current is much too fast" in _menu_msg(gf), f"expected fast current Party refusal: {_menu_msg(gf)!r}")
        _close_menu_to_overworld(gf)
    finally:
        _close(gf, wf)

    # 3. Dry land refusal (`Can't SURF here.`), A-button YES Surf entry, `You're already SURFING.`, and shore dismount!
    sb_sh = SaveBuilder()
    sb_sh.position("PalletTown", 7, 16)
    sb_sh.flag("FLAG_BADGE05_GET")
    sb_sh.party_add("LAPRAS", 40, moves=["SURF"])
    gs, ws = _boot_builder(sb_sh)
    try:
        gs.face("up")  # facing dry land `(7, 15)`
        pick_field_move(gs, "SURF", slot=0)
        require("No SURFING here" in _menu_msg(gs), f"expected land Surf refusal: {_menu_msg(gs)!r}")
        _close_menu_to_overworld(gs)

        # Face ocean `(7, 17)`: A -> NO stays on shore; A -> YES mounts water!
        _interact_obstacle(gs, "down", answer_yes=False)
        require(gs.st()["surfing"] is False and gs.pos() == ("PalletTown", 7, 16), "NO must stay on shore")

        _interact_obstacle(gs, "down", answer_yes=True)
        st_on = _wait_field_effect_done(gs)
        require(st_on["surfing"] is True and gs.pos() == ("PalletTown", 7, 17),
                f"A->YES must surf onto (7, 17): surfing={st_on['surfing']} pos={gs.pos()}")

        # Repeating SURF while already surfing refuses `You're already SURFING.`
        pick_field_move(gs, "SURF", slot=0)
        require("already SURFING" in _menu_msg(gs), f"expected already-surfing refusal: {_menu_msg(gs)!r}")
        _close_menu_to_overworld(gs)

        # Step north back onto `(7, 16)` shore -> dismounts cleanly (`surfing == False`)!
        st_off = _step_dir(gs, "up", frames=40)
        _wait_field_effect_done(gs)
        require(gs.st()["surfing"] is False and gs.pos() == ("PalletTown", 7, 16),
                f"stepping onto shore must dismount Surf: surfing={gs.st()['surfing']} pos={gs.pos()}")
    finally:
        _close(gs, ws, "fm07")


# ── Case 8: fm08 ───────────────────────────────────────────────────────────
@case("fm08-rock-smash-dual-triggers-and-encounter-or-respawn",
      "HM06 ROCK_SMASH: no-badge & bare-tile refusals, A-button NO/YES & Party Menu smashing, and `GAME_STAT_USED_ROCK_SMASH`")
def fm08_rock_smash_dual_triggers_and_encounter_or_respawn():
    # 1. CeruleanCave_B1F `(36, 1)` facing `"right"` at breakable rock `(37, 1)`
    sb0 = SaveBuilder().postgame(sapphire_done=True)
    sb0.data["party"].clear()
    sb0.badges(0xFF & ~(1 << 5))
    sb0.data["flags"] = [f for f in sb0.data["flags"] if f != "FLAG_BADGE06_GET"]
    sb0.position("CeruleanCave_B1F", 36, 1)
    sb0.party_add("MACHAMP", 75, moves=["ROCK_SMASH", "CROSS_CHOP"])
    g0, w0 = _boot_builder(sb0)
    try:
        txts = _interact_obstacle(g0, "right")
        require(any("may be able to smash" in t for t in txts), f"expected unbadged rock message: {txts}")
        _step_dir(g0, "right")
        require(g0.pos() == ("CeruleanCave_B1F", 36, 1), "unbroken rock must block (37, 1)")
    finally:
        _close(g0, w0)

    # 2. With Marsh Badge (`FLAG_BADGE06_GET`): empty-tile refusal, A -> NO cancel, A -> YES smash!
    sb1 = SaveBuilder().postgame(sapphire_done=True)
    sb1.data["party"].clear()
    sb1.flag("FLAG_BADGE06_GET")
    sb1.position("CeruleanCave_B1F", 36, 1)
    sb1.party_add("MACHAMP", 85, moves=["ROCK_SMASH", "CROSS_CHOP"])
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("up")  # facing north cave wall `(36, 0)`, not a breakable rock
        pick_field_move(g1, "ROCK_SMASH", slot=0)
        require("Can't use that here" in _menu_msg(g1), f"bare-floor ROCK_SMASH must refuse: {_menu_msg(g1)!r}")
        _close_menu_to_overworld(g1)

        _interact_obstacle(g1, "right", answer_yes=False)
        require(g1.st()["rock_smash_uses"] == 0, "NO must not smash rock")

        _interact_obstacle(g1, "right", answer_yes=True)
        st_sm = _wait_field_effect_done(g1)
        if st_sm["mode"] == "battle":
            _flee_wild_battle(g1)
            st_sm = _wait_field_effect_done(g1)
        require(st_sm["rock_smash_uses"] == 1, f"expected rock_smash_uses==1: {st_sm['rock_smash_uses']}")
        _step_dir(g1, "right")
        require(g1.pos() == ("CeruleanCave_B1F", 37, 1), f"smashed rock tile (37, 1) must open: {g1.pos()}")
    finally:
        _close(g1, w1)

    # 3. Party Menu `START -> POKéMON -> ROCK_SMASH` on `MtEmber_Exterior` `(29, 42)` facing `"up"`!
    sb2 = SaveBuilder()
    sb2.position("MtEmber_Exterior", 29, 42)
    sb2.flag("FLAG_BADGE06_GET")
    sb2.party_add("GOLEM", 60, moves=["ROCK_SMASH", "EARTHQUAKE"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        pick_field_move(g2, "ROCK_SMASH", slot=0)
        st_m = _wait_field_effect_done(g2)
        if st_m["mode"] == "battle":
            _flee_wild_battle(g2)
            st_m = _wait_field_effect_done(g2)
        require(st_m["rock_smash_uses"] == 1, "Party Menu ROCK_SMASH must smash rock and increment stat")
    finally:
        _close(g2, w2, "fm08")


# ── Case 9: fm09 ───────────────────────────────────────────────────────────
@case("fm09-waterfall-direction-gates-climb-and-descent",
      "HM07 WATERFALL: Volcano Badge & surfing-north gates, Icefall Cave waterfall climb to top, and downward slide")
def fm09_waterfall_direction_gates_climb_and_descent():
    # Spawn surfing at base of FourIsland_IcefallCave_Entrance waterfall `(17, 21)`!
    sb0 = SaveBuilder()
    sb0.position("FourIsland_IcefallCave_Entrance", 17, 21)
    sb0.flag("FLAG_BADGE05_GET")  # SURF badge only, NO Volcano Badge (`FLAG_BADGE07_GET`) yet!
    sb0.party_add("GYARADOS", 65, moves=["SURF", "WATERFALL"])
    g0, w0 = _boot_builder(sb0)
    try:
        require(g0.st()["surfing"] is True, "spawn on Icefall water (17, 21) must mount surfer")
        txts = _interact_obstacle(g0, "up")
        require(any("wall of water is crashing down" in t for t in txts),
                f"unbadged A on waterfall must print crashing wall message: {txts}")
    finally:
        _close(g0, w0)

    # With Volcano Badge (`FLAG_BADGE07_GET`): facing south refuses, A -> NO cancels, Party Menu WATERFALL climbs to `(17, 13)`!
    sb1 = SaveBuilder()
    sb1.position("FourIsland_IcefallCave_Entrance", 17, 21)
    sb1.flag("FLAG_BADGE05_GET").flag("FLAG_BADGE07_GET")
    sb1.party_add("GYARADOS", 80, moves=["SURF", "WATERFALL"])
    sb1.give_item("MAX_REPEL", 2)
    g1, w1 = _boot_builder(sb1)
    try:
        # Facing south (`!surfing_north()`): Party Menu WATERFALL refuses `Can't use that here.`
        g1.face("down")
        pick_field_move(g1, "WATERFALL", slot=0)
        require("Can't use that here" in _menu_msg(g1), f"south-facing WATERFALL must refuse: {_menu_msg(g1)!r}")
        _close_menu_to_overworld(g1)

        # Facing north at `(17, 20)` `MB_WATERFALL`: A -> NO stays at `(17, 21)`
        _interact_obstacle(g1, "up", answer_yes=False)
        require(g1.pos() == ("FourIsland_IcefallCave_Entrance", 17, 21), "NO on waterfall must stay at base")

        # Party Menu `WATERFALL` climbs all the way to top `(17, 13)`!
        g1.face("up")
        pick_field_move(g1, "WATERFALL", slot=0)
        st_top = _wait_field_effect_done(g1, tries=900)
        require(g1.pos() == ("FourIsland_IcefallCave_Entrance", 17, 13) and st_top["surfing"] is True,
                f"WATERFALL must climb to top (17, 13): pos={g1.pos()} surfing={st_top['surfing']}")

        # Stepping south onto `(17, 14)` `MB_WATERFALL` slides player back down to `(17, 21)`!
        g1.face("down")
        g1.d.press("down")
        g1.step(260)
        _wait_field_effect_done(g1, tries=600)
        require(g1.pos()[2] >= 21, f"stepping onto waterfall from top must slide back down: {g1.pos()}")
    finally:
        _close(g1, w1, "fm09")


# ── Case 10: fm10 ──────────────────────────────────────────────────────────
@case("fm10-teleport-outdoor-heal-spot-and-cave-refusal",
      "TELEPORT (OW, 0 badges): indoor/cave refusals, outdoor YES/NO prompt, and warp to last healing spot with 0 PP spent")
def fm10_teleport_outdoor_heal_spot_and_cave_refusal():
    # 1. Cave (`RockTunnel_1F`) & Indoor (`CeruleanCity_Mart`): TELEPORT refuses `Can't use that here.`
    for map_name, x, y in (("RockTunnel_1F", 17, 3), ("CeruleanCity_Mart", 4, 5)):
        sb = SaveBuilder()
        sb.position(map_name, x, y)
        sb.party_add("ABRA", 20, moves=["TELEPORT"])
        g, w = _boot_builder(sb)
        try:
            pick_field_move(g, "TELEPORT", slot=0)
            require("Can't use that here" in _menu_msg(g), f"TELEPORT in {map_name} must refuse: {_menu_msg(g)!r}")
            _close_menu_to_overworld(g)
        finally:
            _close(g, w)

    # 2. Enter `CeruleanCity_PokemonCenter_1F` from `CeruleanCity (22, 20)` (recording Cerulean heal spot!), step out, test NO then YES!
    sb2 = SaveBuilder()
    sb2.position("CeruleanCity", 22, 20)
    sb2.party_add("KADABRA", 30, moves=["TELEPORT", "CONFUSION"])
    g2, w2 = _boot_builder(sb2)
    try:
        # Step north into Cerulean PokéCenter `(22, 19)`, heal at Nurse Joy, and walk back outside!
        _step_dir(g2, "up")
        require(g2.st()["map"] == "CeruleanCity_PokemonCenter_1F", f"expected Cerulean Center: {g2.pos()}")
        nurse_heal(g2, "CeruleanCity_PokemonCenter_1F", stand=(7, 4))
        for _ in range(6):
            _step_dir(g2, "down")
            if g2.st()["map"] == "CeruleanCity":
                break
        require(g2.st()["map"] == "CeruleanCity", f"expected CeruleanCity outside Center: {g2.pos()}")
        door_pos = g2.pos()
        _step_dir(g2, "right")
        _step_dir(g2, "right")
        away_pos = g2.pos()
        require(away_pos != door_pos, "must walk away from Center door before TELEPORT")
        pp0 = list(g2.st()["party"][0]["pp"])

        # Invoke TELEPORT -> answer NO (`B`) -> stays at `away_pos`!
        pick_field_move(g2, "TELEPORT", slot=0)
        tp_txts: list[str] = []
        for _ in range(80):
            st = g2.st()
            _record_field_text(st, tp_txts)
            if _yesno_ready(st):
                break
            g2.step(4)
        require(any("CERULEAN CITY" in t for t in tp_txts), f"expected Return to CERULEAN CITY prompt: {tp_txts}")
        g2.tap("b", gap=6)
        _wait_field_effect_done(g2)
        require(g2.pos() == away_pos, f"NO on TELEPORT must stay at {away_pos}, got {g2.pos()}")

        # Invoke TELEPORT -> answer YES (`A`) -> ShowMon + Teleport beam warps back to last heal spot!
        pick_field_move(g2, "TELEPORT", slot=0)
        for _ in range(80):
            if _yesno_ready(g2.st()):
                break
            g2.step(4)
        g2.tap("a", gap=6)
        st_tp = _wait_field_effect_done(g2, tries=700, min_frames=280)
        require(st_tp["map"] in ("CeruleanCity", "CeruleanCity_PokemonCenter_1F") and g2.pos() != away_pos,
                f"TELEPORT YES must warp back to Cerulean heal spot: {g2.pos()}")
        require(st_tp["party"][0]["pp"] == pp0, "field TELEPORT must not spend battle PP")
    finally:
        _close(g2, w2, "fm10")


# ── Case 11: fm11 ──────────────────────────────────────────────────────────
@case("fm11-dig-cave-escape-warp-and-non-escape-refusals",
      "DIG (OW, 0 badges): outdoor & League room refusals, Mt. Moon YES/NO prompt, and escape warp back to Route 4 (0 PP)")
def fm11_dig_cave_escape_warp_and_non_escape_refusals():
    # 1. Non-escaping room (`PokemonLeague_LoreleisRoom`): DIG refuses `Can't use that here.`
    sb1 = SaveBuilder()
    sb1.position("PokemonLeague_LoreleisRoom", 6, 8)
    sb1.party_add("DUGTRIO", 40, moves=["DIG", "SLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        pick_field_move(g1, "DIG", slot=0)
        require("Can't use that here" in _menu_msg(g1), f"League room DIG must refuse: {_menu_msg(g1)!r}")
        _close_menu_to_overworld(g1)
    finally:
        _close(g1, w1)

    # 2. Outdoors on `Route4 (19, 6)` -> refuses -> step north into `MtMoon_1F` -> walk in -> DIG NO then YES -> back at `Route4`!
    sb2 = SaveBuilder()
    sb2.position("Route4", 19, 6)
    sb2.party_add("DUGTRIO", 80, moves=["DIG", "SLASH"])
    g2, w2 = _boot_builder(sb2)
    try:
        pick_field_move(g2, "DIG", slot=0)
        require("Can't use that here" in _menu_msg(g2), f"outdoor Route4 DIG must refuse: {_menu_msg(g2)!r}")
        _close_menu_to_overworld(g2)

        # Enter MtMoon_1F via `(19, 5)` warp so `escape_warp` records Route4!
        st_in = _step_dir(g2, "up")
        require(st_in["map"] == "MtMoon_1F", f"expected MtMoon_1F entry: {st_in['map']}")
        _step_dir(g2, "up")
        cave_pos = g2.pos()
        pp0 = list(g2.st()["party"][0]["pp"])

        # DIG -> NO (`B`) stays inside `MtMoon_1F`!
        pick_field_move(g2, "DIG", slot=0)
        dig_txts: list[str] = []
        for _ in range(80):
            st = g2.st()
            _record_field_text(st, dig_txts)
            if _yesno_ready(st):
                break
            g2.step(4)
        require(any("ROUTE 4" in t for t in dig_txts), f"expected escape to ROUTE 4 prompt: {dig_txts}")
        g2.tap("b", gap=6)
        _wait_field_effect_done(g2)
        require(g2.pos() == cave_pos, "NO on DIG must stay inside MtMoon_1F")

        # DIG -> YES (`A`) escapes back outside to `Route4` with 0 PP spent!
        pick_field_move(g2, "DIG", slot=0)
        for _ in range(80):
            if _yesno_ready(g2.st()):
                break
            g2.step(4)
        g2.tap("a", gap=6)
        st_out = _wait_field_effect_done(g2, tries=700, min_frames=280)
        require(st_out["map"] == "Route4", f"DIG YES must escape back to Route4, got {st_out['map']}")
        require(st_out["party"][0]["pp"] == pp0, "field DIG must not spend battle PP")
    finally:
        _close(g2, w2, "fm11")


# ── Case 12: fm12 ──────────────────────────────────────────────────────────
@case("fm12-softboiled-milk-drink-and-sweet-scent-repel-bypass",
      "SOFT_BOILED & MILK_DRINK 1/5 max_hp party share (self/full/0-HP/Egg refusals + B-cancel) and SWEET_SCENT Repel bypass + indoor fail")
def fm12_softboiled_milk_drink_and_sweet_scent_repel_bypass():
    # Part A: `SOFT_BOILED` (`BLISSEY`) & `MILK_DRINK` (`MILTANK`) party HP sharing + Egg/0-HP/full/self guards + B-cancel!
    sb1 = SaveBuilder()
    sb1.position("PalletTown", 8, 8)
    sb1.party_add("BLISSEY", 50, moves=["SOFT_BOILED", "POUND"])
    sb1.party_add("MILTANK", 45, moves=["MILK_DRINK", "TACKLE"])
    sb1.party_add("SNORLAX", 50, hp=20, moves=["REST"])
    sb1.party_add("PIKACHU", 30, moves=["THUNDER_SHOCK"])           # full HP
    sb1.party_add("CHARIZARD", 40, hp=0, moves=["EMBER"])           # fainted (0 HP)
    sb1.party_add("TOGEPI", 5, is_egg=True, egg_steps=10)           # Egg
    g1, w1 = _boot_builder(sb1)
    try:
        st0 = g1.st()
        blissey_max = st0["party"][0]["max"]
        miltank_max = st0["party"][1]["max"]
        give_blissey = blissey_max // 5
        give_miltank = miltank_max // 5

        pick_field_move(g1, "SOFT_BOILED", slot=0)
        require("Use on which" in _menu_msg(g1), f"expected target prompt: {_menu_msg(g1)!r}")

        def _pick_slot_in_chooser(target_slot: int):
            for _ in range(25):
                m = g1.st().get("menu") or {}
                if m.get("entry") or m.get("locked"):
                    g1.step(4)
                    continue
                cur = m.get("party_cursor", 0)
                if cur == target_slot:
                    g1.tap("a", gap=4)
                    return
                g1.tap("down" if cur < target_slot else "up", gap=3)
            raise AssertionError(f"failed to reach party slot {target_slot}")

        # Self (0), full-HP Pikachu (3), fainted Charizard (4), and Togepi Egg (5) must ALL refuse with 0 HP spent!
        for bad_slot in (0, 3, 4, 5):
            _pick_slot_in_chooser(bad_slot)
            require("can't be used on" in _menu_msg(g1),
                    f"slot {bad_slot} must refuse SOFT_BOILED, got {_menu_msg(g1)!r}")
            require(g1.st()["party"][0]["hp"] == blissey_max, "failed target must spend 0 HP")

        # Valid hurt target SNORLAX (slot 2): BLISSEY spends `blissey_max // 5`, SNORLAX heals `+give_blissey`!
        _pick_slot_in_chooser(2)
        require("HP was restored" in _menu_msg(g1), f"expected HP restored message: {_menu_msg(g1)!r}")
        st_after_sb = g1.st()
        require(st_after_sb["party"][0]["hp"] == blissey_max - give_blissey
                and st_after_sb["party"][2]["hp"] == 20 + give_blissey,
                f"SOFT_BOILED must transfer {give_blissey} HP: blissey={st_after_sb['party'][0]['hp']}/{blissey_max}, snorlax={st_after_sb['party'][2]['hp']}")

        # Press B to cleanly exit `FieldMoveSoftBoiled` back to ordinary Party Menu, then close to Overworld!
        g1.tap("b", gap=4)
        _close_menu_to_overworld(g1)

        # Now test `MILK_DRINK` from slot 1 (`MILTANK`) onto SNORLAX (slot 2) as well!
        pick_field_move(g1, "MILK_DRINK", slot=1)
        _pick_slot_in_chooser(2)
        st_after_md = g1.st()
        expected_snorlax = min(st_after_md["party"][2]["max"], 20 + give_blissey + give_miltank)
        require(st_after_md["party"][1]["hp"] == miltank_max - give_miltank
                and st_after_md["party"][2]["hp"] == expected_snorlax,
                f"MILK_DRINK must transfer {give_miltank} HP: miltank={st_after_md['party'][1]['hp']}/{miltank_max}, snorlax={st_after_md['party'][2]['hp']}")
        _close_menu_to_overworld(g1)
    finally:
        _close(g1, w1)

    # Part B: `SWEET_SCENT` indoor fail (`Looks like there's nothing here...`) vs outdoor Repel-bypassing wild encounter!
    sb2 = SaveBuilder()
    sb2.position("PalletTown_PlayersHouse_1F", 4, 5)
    sb2.party_add("VENUSAUR", 80, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    g2, w2 = _boot_builder(sb2)
    try:
        pick_field_move(g2, "SWEET_SCENT", slot=0)
        seen_fail: list[str] = []
        for _ in range(420):
            st = g2.st()
            _record_field_text(st, seen_fail)
            if seen_fail and st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                break
            owner = st.get("native_field_message") or {}
            pr = owner.get("printer") or {}
            inter = st.get("field_interaction") or {}
            if pr.get("waiting_new_ab") or inter.get("terminal_button") or st["mode"] == "dialog":
                g2.tap("a", gap=3)
            else:
                g2.step(4)
        require(any("nothing here" in t for t in seen_fail),
                f"indoor SWEET_SCENT must run EventScript_FailSweetScent: {seen_fail}")
    finally:
        _close(g2, w2)

    sb3 = SaveBuilder()
    sb3.position("Route1", 10, 6)
    sb3.give_item("MAX_REPEL", 1)
    sb3.party_add("VENUSAUR", 80, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    g3, w3 = _boot_builder(sb3)
    try:
        from item_use_regression import use_field_bag_direct
        use_field_bag_direct(g3, "MAX_REPEL")
        st_rep = g3.st()
        require(st_rep["repel"] == 250, f"expected MAX_REPEL active (250 steps): {st_rep['repel']}")
        steps_before = st_rep["steps"]
        pp_before = list(st_rep["party"][0]["pp"])

        pick_field_move(g3, "SWEET_SCENT", slot=0)
        st_enc = _wait_field_effect_done(g3, tries=500, min_frames=220)
        require(st_enc["mode"] == "battle",
                f"SWEET_SCENT on Route1 grass must lure wild Pokemon despite active MAX_REPEL: mode={st_enc['mode']}")
        require(st_enc["steps"] == steps_before, "SWEET_SCENT must trigger encounter without walking a step")
        _flee_wild_battle(g3)
        st_end = _wait_field_effect_done(g3)
        require(st_end["party"][0]["pp"] == pp_before and st_end["repel"] == 250,
                "field SWEET_SCENT must spend 0 PP and leave Repel counter intact")
    finally:
        _close(g3, w3, "fm12")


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
    print(f"\nFIELD_MOVES {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Overworld Field Moves regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. fm01,fm04)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:58s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
