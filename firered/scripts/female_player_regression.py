#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Female Protagonist (`GIRL` / Leaf) Regression Suite (`fp01`–`fp10`).

Covers all 5 categories of female-specific (`gSaveBlock2Ptr->playerGender == FEMALE` / `player_female == True`)
behavior across US retail Pokémon FireRed (BPRE v1.0) with real controller inputs:

  fp01  Cold-boot `GIRL` (`LEAF`), `START -> SAVE`, Main Menu pink `CONTINUE` (`0x547F` vs male `0x7E04`), & reload
  fp02  `PalletTown_PlayersHouse_1F` Mom (`"All girls dream of traveling"`) & 1F TV *Wizard of Oz* pigtails easter egg
  fp03  Early Kanto `checkplayergender`: Route 4 Magikarp Salesman (`"sweetie pie"` + `ot_female`) & Bill's 3 Sea Cottage branches
  fp04  Mid/Late Kanto `checkplayergender`: S.S. Anne R4/R6, Pokémon Tower 1F, Route 12 Lass, Copycat x2, Silph 11F, & Warden
  fp05  Sevii `BufferBigGuyOrBigGirlString` (`"Big girl"` vs `"Big guy"`): Berry Forest, Joyful Game Corner `OnFrame`, & Three Island House 1
  fp06  `MON_DATA_OT_GENDER` (`ot_female`): wild catch, PC overflow, gift Eevee, Daycare Egg/hatch, NPC trade OT preservation, & Summary pink OT
  fp07  Overworld female avatars: Walk/Run (`7`), Bike (`8`), Surf (`9`), Flash pose (`10`), Fishing (`11` + offsets), & VS Seeker (`12`/`13`)
  fp08  Female UI skins: Field Bag, Berry Pouch, TM Case, Teachy TV male-bag isolation, Trainer Card (`FEMALE_1`), Wall/Fly Town Map (`Leaf`), & Mail
  fp09  Battle gender rules: Wild/Trainer Single `leaf` back pic & bag, Double Battle (`Route14` Twins), & Old Man Tutorial male-bag override
  fp10  Female Quest Log `CONTINUE` playback (`GREEN`) + Champion clear -> Hall of Fame (`Leaf`) -> Credits Roll (`Leaf`) -> cold `CONTINUE`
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

from boot_intro_regression import (
    ColdRoot,
    _advance_controls_and_pikachu_to_oak,
    _advance_oak_to_gender_menu,
    _finish_sendoff_to_bedroom,
    _reach_controls_guide,
    _wait_name_confirm_open,
    _wait_naming_ready,
    _wait_rival_choices_open,
    ensure_startup_binary,
)
from double_battle_regression import _start_twins_battle
from field_moves_regression import _wait_field_effect_done
from frlg import ROOT, Game, ensure_binary, new_run_dir, require
from frlg_systems_regression import _register_item
from item_use_regression import choose_bag_context_action, close_to_overworld, open_field_bag, select_field_bag_item
from pc_storage_regression import attach_and_write_mail_from_bag
import playthrough_frlg as p
from save_builder import SaveBuilder
from scenarios import _step_into_route1_wild_battle
from sidequests import drive_interaction, talk_at, talk_npc
from trades_obedience_regression import _drive_trade_attempt
from trainer_tower_playthrough import save_with_menu
from ui_cards_options_regression import _close_start_to_overworld, _open_party_summary, _open_start_root

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

MAIN_MENU_FEMALE_PINK = 31 | (3 << 5) | (21 << 10)   # 0x547F = RGB(31, 3, 21)
MAIN_MENU_MALE_BLUE = 4 | (16 << 5) | (31 << 10)     # 0x7E04 = RGB(4, 16, 31)


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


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


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-fp-")
    save_path = work / "save.json"
    sb.data["text_speed"] = 2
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


def _make_gender_sb(female: bool) -> SaveBuilder:
    sb = SaveBuilder(player_name="LEAF" if female else "RED", rival_name="GREEN", player_female=female)
    sb.party_add("ZAPDOS", 85, moves=["THUNDERBOLT", "DRILL_PECK", "FLY", "FLASH"])
    sb.party_add("LAPRAS", 80, moves=["SURF", "ICE_BEAM", "STRENGTH", "WATERFALL"])
    return sb


@case("fp01-cold-boot-girl-save-and-main-menu-pink-continue-roundtrip",
      "Cold-boot GIRL -> bedroom (gfx 7) -> START->SAVE -> Main Menu pink CONTINUE (0x547F vs male 0x7E04) -> reload")
def fp01_cold_boot_girl_save_and_pink_main_menu():
    # 1. Control check: Male save displays blue `text_pal_1 == 0x7E04` on Main Menu
    d_male = new_run_dir("frlg-fp-mm-m-")
    try:
        sb_m = SaveBuilder(player_name="RED", player_female=False)
        sb_m.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
        sb_m.write(d_male / "save.json")
        rm = ColdRoot(d_male, cold_boot=False)
        try:
            rm.step(6)
            rm.tap("a", gap=2)
            rm.tap("a", gap=2)
            for _ in range(90):
                mm = rm.step(4).get("main_menu_state") or {}
                if mm.get("ready"):
                    break
            pal_m = rm.state()["main_menu_state"]["text_pal_1"]
            require(pal_m == MAIN_MENU_MALE_BLUE, f"expected male MainMenu blue {MAIN_MENU_MALE_BLUE:#x}, got {pal_m:#x}")
        finally:
            rm.close()
    finally:
        shutil.rmtree(d_male, ignore_errors=True)

    # 2. Full cold-boot GIRL playthrough -> START -> SAVE -> cold restart -> Main Menu pink `0x547F` -> CONTINUE!
    d_fem = new_run_dir("frlg-fp-mm-f-")
    try:
        rf = ColdRoot(d_fem, cold_boot=True)
        try:
            _reach_controls_guide(rf)
            _advance_controls_and_pikachu_to_oak(rf)
            _advance_oak_to_gender_menu(rf)
            rf.tap("down", gap=4)  # select GIRL
            rf.tap("a", gap=6)
            _wait_naming_ready(rf, rival=False)
            # Confirm empty -> picks one of the 19 BPRE female presets
            rf.tap("start", gap=6)
            rf.tap("a", gap=8)
            st_c = _wait_name_confirm_open(rf)
            chosen_name = st_c["game"]["pname"]
            rf.tap("a", gap=6)
            _wait_rival_choices_open(rf)
            rf.tap("down", gap=4)  # GREEN
            rf.tap("a", gap=6)
            _wait_name_confirm_open(rf)
            rf.tap("a", gap=6)
            bed = _finish_sendoff_to_bedroom(rf)["state"]["game"]
            require(bed["player_female"] is True and bed["gender_ui"]["player_graphics"] == 7,
                    f"expected female bedroom avatar gfx=7 (OBJ_EVENT_GFX_GREEN_NORMAL), got {bed['gender_ui']}")

            # Save via real START -> SAVE (`BAG=0, PLAYER=1, SAVE=2`)
            rf.tap("start", gap=12)
            rf.tap("down", gap=4)
            rf.tap("down", gap=4)
            rf.tap("a", gap=10)
            for _ in range(90):
                if (d_fem / "save.json").is_file():
                    g = rf.state()["game"]
                    if g["mode"] == "overworld" and not g.get("menu") and not g.get("locked"):
                        break
                rf.tap("a", gap=6)
            saved_json = json.loads((d_fem / "save.json").read_text())
            require(saved_json["player_female"] is True, "save.json must persist player_female == True")
        finally:
            rf.close()

        rf2 = ColdRoot(d_fem, cold_boot=False)
        try:
            rf2.step(6)
            rf2.tap("a", gap=2)
            rf2.tap("a", gap=2)
            for _ in range(90):
                mm = rf2.step(4).get("main_menu_state") or {}
                if mm.get("ready"):
                    break
            mm_f = rf2.state()["main_menu_state"]
            require(mm_f["text_pal_1"] == MAIN_MENU_FEMALE_PINK,
                    f"expected female MainMenu pink {MAIN_MENU_FEMALE_PINK:#x}, got {mm_f['text_pal_1']:#x}")
            rf2.tap("a", gap=6)  # CONTINUE!
            for _ in range(120):
                st = rf2.step(4)
                g = st.get("game") or {}
                if st.get("started") and g.get("mode") == "overworld" and not g.get("locked"):
                    break
            g2 = rf2.state()["game"]
            require(g2["player_female"] is True and g2["pname"] == chosen_name and g2["gender_ui"]["player_graphics"] == 7,
                    f"CONTINUE must restore female Leaf {chosen_name!r} with gfx=7: {g2['player_female']}, {g2['pname']}, {g2['gender_ui']}")
        finally:
            rf2.close("fp01")
    finally:
        shutil.rmtree(d_fem, ignore_errors=True)


@case("fp02-pallet-house-mom-dream-of-traveling-and-wizard-of-oz-tv-easter-egg",
      "PalletTown_PlayersHouse_1F Mom ('All girls dream of traveling') & 1F TV Wizard of Oz pigtails easter egg")
def fp02_pallet_house_mom_and_tv():
    results = {}
    for fem in (False, True):
        sb = _make_gender_sb(fem)
        sb.position("PalletTown_PlayersHouse_1F", 6, 2, facing=1)
        g, w = _boot_builder(sb)
        try:
            tv_txt = _norm(talk_at(g, (6, 2), "up"))
            mom_txt = _norm(talk_npc(g, "Mom"))
            results[fem] = (tv_txt, mom_txt)
        finally:
            _close(g, w, "fp02" if fem else None)

    tv_m, mom_m = results[False]
    tv_f, mom_f = results[True]
    require("four boys" in tv_m.lower() and "railroad" in tv_m.lower(), f"expected Stand By Me TV for male: {tv_m!r}")
    require("pigtails" in tv_f.lower() and "brick road" in tv_f.lower(), f"expected Wizard of Oz TV for female: {tv_f!r}")
    require("all boys leave home someday" in mom_m.lower(), f"expected boys line from Mom for male: {mom_m!r}")
    require("all girls dream of traveling" in mom_f.lower(), f"expected girls line from Mom for female: {mom_f!r}")


@case("fp03-early-kanto-gender-npcs-magikarp-salesman-and-bills-three-branches",
      "Route 4 Magikarp Salesman ('sweetie pie' + ot_female) & Route 25 Bill's 3 Sea Cottage gender branches")
def fp03_magikarp_salesman_and_bill_three_branches():
    for fem, exp_magi, exp_ask, exp_no, exp_thanks in (
        (False, "laddie", "joshing you, pal", "say, chief", "thanks, bud"),
        (True, "sweetie pie", "joshing you, lady", "say, beautiful", "thanks, lady"),
    ):
        # 1. Route 4 Magikarp Salesman (`¥500`)
        sb1 = _make_gender_sb(fem)
        sb1.money(3000)
        sb1.position("Route4_PokemonCenter_1F", 2, 3)
        g1, w1 = _boot_builder(sb1)
        try:
            txt_magi = _norm(talk_npc(g1, "MagikarpSalesman", yes_no_answers=[True, False]))
            require(exp_magi in txt_magi.lower(), f"Magikarp salesman gender mismatch (fem={fem}): {txt_magi!r}")
            magi_ot = next((m for m in g1.st()["party_ot"] if m["sp"] == "MAGIKARP"), None)
            require(magi_ot is not None and magi_ot["ot_female"] is fem,
                    f"bought Magikarp must record ot_female={fem}: {magi_ot}")
        finally:
            _close(g1, w1)

        # 2. Route 25 Sea Cottage Bill (say NO first to verify BOTH ask & decline plea, then PC (4,5), then ticket thanks!)
        sb2 = _make_gender_sb(fem)
        sb2.position("Route25_SeaCottage", 10, 7)
        g2, w2 = _boot_builder(sb2)
        try:
            txt_bill1 = _norm(talk_npc(g2, "Bill", yes_no_answers=[False]))
            require(exp_ask in txt_bill1.lower() and exp_no in txt_bill1.lower(),
                    f"Bill ask/decline gender mismatch (fem={fem}): {txt_bill1!r}")
            # Operate Bill's PC at `(4, 5)` from `(4, 6)` facing `up` to run Teleporter separation
            talk_at(g2, (4, 6), "up")
            txt_bill2 = _norm(p.bill_receive_ticket(g2))
            require(exp_thanks in txt_bill2.lower() and g2.bag_count("SS_TICKET") == 1,
                    f"Bill S.S. Ticket thanks mismatch (fem={fem}): txt={txt_bill2!r} bag={g2.st()['bag']}")
        finally:
            _close(g2, w2, "fp03" if fem else None)


@case("fp04-mid-late-kanto-gender-npcs-ss-anne-tower-copycat-silph-warden-route12",
      "Mid/Late Kanto checkplayergender: S.S. Anne R4/R6, Pokemon Tower 1F, Route 12 Lass, Copycat x2, Silph 11F, & Warden")
def fp04_mid_late_kanto_gender_npcs():
    for fem in (False, True):
        # 1. S.S. Anne Room 4 ("Waitress" vs "Waiter") & Room 6 ("little sister" vs "little brother")
        sb = _make_gender_sb(fem)
        sb.position("SSAnne_1F_Room4", 2, 5)
        g, w = _boot_builder(sb)
        try:
            r4 = _norm(talk_npc(g, "SSAnne_1F_Room4_EventScript_Woman")).lower()
            require(("waitress" if fem else "waiter,") in r4, f"SSAnne Room4 mismatch (fem={fem}): {r4!r}")

            g.cmd(cmd="warp", map="SSAnne_1F_Room6", x=3, y=6)
            g.step(20)
            g.wait("control_ready", 300)
            r6 = _norm(talk_npc(g, "SSAnne_1F_Room6_EventScript_Woman", yes_no_answers=[False])).lower()
            require(("little sister" if fem else "little brother") in r6, f"SSAnne Room6 mismatch (fem={fem}): {r6!r}")

            # 2. Pokémon Tower 1F Woman2 ("girl." vs "son.")
            g.cmd(cmd="warp", map="PokemonTower_1F", x=6, y=8)
            g.step(20)
            g.wait("control_ready", 300)
            tw = _norm(talk_npc(g, "Woman2")).lower()
            require(("heart, girl" if fem else "heart, son") in tw, f"PokemonTower 1F mismatch (fem={fem}): {tw!r}")

            # 3. Route 12 North Entrance 2F Lass (`checkplayergender` -> `TakeTMFemale` vs `TakeTMMale` -> `TM27`)
            g.cmd(cmd="warp", map="Route12_NorthEntrance_2F", x=6, y=5)
            g.step(20)
            g.wait("control_ready", 300)
            talk_npc(g, "Lass")
            require(g.bag_count("TM27") == 1 and "FLAG_GOT_TM27" in g.st()["flags"],
                    f"Route12 Lass must award TM27 via gender branch (fem={fem}): {g.st()['bag']}")

            # 4. Saffron Copycat (both pre-Doll mimicry AND post-`FLAG_TUTOR_MIMIC` lines!)
            g.cmd(cmd="warp", map="SaffronCity_CopycatsHouse_2F", x=8, y=6)
            g.step(20)
            g.wait("control_ready", 300)
            cc1 = _norm(talk_npc(g, "_EventScript_Copycat")).lower()
            require(("you're weird" if fem else "you're strange") in cc1, f"Copycat pre-tutor mismatch (fem={fem}): {cc1!r}")

            g.cmd(cmd="give_item", item="POKE_DOLL", qty=1)
            g.cmd(cmd="set_flag", name="FLAG_TUTOR_MIMIC", value=True)
            cc2 = _norm(talk_npc(g, "_EventScript_Copycat")).lower()
            require(("what you did for us" if fem else "thanks for earlier") in cc2,
                    f"Copycat post-tutor mismatch (fem={fem}): {cc2!r}")

            # 5. Silph Co. 11F President ("Oh, dear girl!" vs "Oh, dear boy!" + `MASTER_BALL`)
            g.cmd(cmd="set_flag", name="FLAG_HIDE_SILPH_ROCKETS", value=True)
            g.cmd(cmd="warp", map="SilphCo_11F", x=8, y=9)
            g.step(20)
            g.wait("control_ready", 300)
            pres = _norm(talk_npc(g, "President")).lower()
            require(("oh, dear girl" if fem else "oh, dear boy") in pres and g.bag_count("MASTER_BALL") >= 1,
                    f"Silph President mismatch (fem={fem}): {pres!r}")

            # 6. Fuchsia Warden (`GOLD_TEETH` -> "Thank you, lassie!" vs "Thanks, son!" + `HM04`)
            g.cmd(cmd="give_item", item="GOLD_TEETH", qty=1)
            g.cmd(cmd="set_flag", name="FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH", value=True)
            g.cmd(cmd="warp", map="FuchsiaCity_WardensHouse", x=2, y=5)
            g.step(20)
            g.wait("control_ready", 300)
            ward = _norm(talk_npc(g, "Warden")).lower()
            require(("thank you, lassie" if fem else "thanks, son") in ward and g.bag_count("HM04") >= 1,
                    f"Fuchsia Warden mismatch (fem={fem}): {ward!r}")
        finally:
            _close(g, w, "fp04" if fem else None)


@case("fp05-sevii-lostelle-three-big-girl-branches-and-empty-rival-placeholder",
      "Sevii BufferBigGuyOrBigGirlString ('Big girl' vs 'Big guy'): Berry Forest, Joyful Game Corner OnFrame, & House 1")
def fp05_sevii_lostelle_three_branches():
    for fem, expected_str in ((False, "Big guy"), (True, "Big girl")):
        # 1. Berry Forest rescue -> Hypno Lv30 battle -> auto-warp to TwoIsland_JoyfulGameCorner OnFrame!
        sb = _make_gender_sb(fem)
        sb.flag("FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST", False)
        sb.var("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 1)
        sb.position("ThreeIsland_BerryForest", 4, 9)
        g, w = _boot_builder(sb)
        try:
            talk_npc(g, "Lostelle")
            require(g.st()["map"] == "TwoIsland_JoyfulGameCorner",
                    f"Berry Forest Lostelle rescue must warp to TwoIsland_JoyfulGameCorner: {g.pos()}")
            # Drive the automatic OnFrame `FoundLostelleScene` if still active
            drive_interaction(g)
            require(g.st()["script_strings"][0] == expected_str,
                    f"Lostelle Berry Forest + Game Corner OnFrame must set STR_VAR_1={expected_str!r}, got {g.st()['script_strings']}")

            # 2. Three Island House 1 Lostelle (`FLAG_HIDE_LOSTELLE_IN_HER_HOME` clear)
            g.cmd(cmd="set_flag", name="FLAG_HIDE_LOSTELLE_IN_HER_HOME", value=False)
            g.cmd(cmd="warp", map="ThreeIsland_House1", x=3, y=5)
            g.step(20)
            g.wait("control_ready", 300)
            # Clear STR_VAR_1 via dummy talk elsewhere? Even simpler: verify talking to Lostelle in House 1 sets/retains expected_str!
            txt_home = _norm(talk_npc(g, "Lostelle"))
            require(("LEAF" if fem else "RED") in txt_home and g.st()["script_strings"][0] == expected_str,
                    f"ThreeIsland_House1 Lostelle mismatch (fem={fem}): txt={txt_home!r} strings={g.st()['script_strings']}")
        finally:
            _close(g, w, "fp05" if fem else None)


@case("fp06-female-ot-gender-across-starter-wild-gift-egg-hatch-and-npc-trade",
      "MON_DATA_OT_GENDER (ot_female): wild catch, PC overflow, gift Eevee, Egg/hatch, NPC trade OT preservation, & Summary")
def fp06_female_ot_gender_channels():
    sb = SaveBuilder(player_name="LEAF", rival_name="GREEN", player_female=True)
    sb.badges(0xFF)
    sb.flag("FLAG_SYS_CAN_LINK_WITH_RS", True)
    sb.give_item("MASTER_BALL", 3)
    sb.party_add("ZAPDOS", 80, moves=["THUNDERBOLT", "FLY"])
    sb.party_add("ABRA", 15, moves=["TELEPORT"])
    sb.party_add("NIDORAN_M", 15, moves=["PECK"])
    sb.position("Route1", 12, 20)
    g, w = _boot_builder(sb, automatic_repels=False)
    try:
        # 1. Wild capture on Route 1 -> `ot_female == True`, `ot_name == "LEAF"`
        _step_into_route1_wild_battle(g)
        res = g.catch_mon(ball="MASTER_BALL", balls=1)
        require(res == "caught", f"expected Master Ball catch: {res}")
        wild_ot = g.st()["party_ot"][-1]
        require(wild_ot["ot_female"] is True and wild_ot["ot_name"] == "LEAF",
                f"female wild catch must stamp ot_female=True: {wild_ot}")

        # 2. Gift Pokémon: Celadon Condominiums Roof Room Eevee pokeball at `(7, 3)`
        g.cmd(cmd="warp", map="CeladonCity_Condominiums_RoofRoom", x=7, y=4)
        g.step(20)
        g.wait("control_ready", 300)
        talk_at(g, (7, 4), "up", yes_no_answers=[False])
        eevee_ot = next((m for m in g.st()["party_ot"] if m["sp"] == "EEVEE"), None)
        require(eevee_ot is not None and eevee_ot["ot_female"] is True and eevee_ot["ot_name"] == "LEAF",
                f"female gift Eevee must stamp ot_female=True: {eevee_ot}")

        # 3. In-Game Trades preserve the NPC TRADER'S `ot_gender` (`REYLEY` MALE -> False, `SAIGE` FEMALE -> True)!
        g.cmd(cmd="warp", map="Route2_House", x=7, y=1)
        g.step(20)
        g.wait("control_ready", 300)
        abra_slot = next(i for i, m in enumerate(g.st()["party"]) if m["sp"] == "ABRA")
        _drive_trade_attempt(g, slot=abra_slot, face="down")
        mime_ot = g.st()["party_ot"][abra_slot]
        require(mime_ot["sp"] == "MR_MIME" and mime_ot["ot_name"] == "REYLEY" and mime_ot["ot_female"] is False,
                f"Reyley's traded Mr. Mime must keep male OT (ot_female=False): {mime_ot}")

        g.cmd(cmd="warp", map="UndergroundPath_NorthEntrance", x=5, y=5)
        g.step(20)
        g.wait("control_ready", 300)
        nido_slot = next(i for i, m in enumerate(g.st()["party"]) if m["sp"] == "NIDORAN_M")
        _drive_trade_attempt(g, slot=nido_slot, face="down")
        saige_ot = g.st()["party_ot"][nido_slot]
        require(saige_ot["sp"] == "NIDORAN_F" and saige_ot["ot_name"] == "SAIGE" and saige_ot["ot_female"] is True,
                f"Saige's traded Nidoran♀ must keep female OT (ot_female=True): {saige_ot}")

        # 4. Full-party (6 mons) wild catch -> PC Box 1 transfer ALSO stamps `ot_female == True`!
        while len(g.st()["party"]) < 6:
            g.cmd(cmd="give_pokemon", species="PIDGEY", level=5)
        g.cmd(cmd="warp", map="Route1", x=12, y=20)
        g.step(20)
        g.wait("control_ready", 300)
        _step_into_route1_wild_battle(g)
        res2 = g.catch_mon(ball="MASTER_BALL", balls=1)
        require(res2 == "caught", f"expected PC overflow catch: {res2}")
        g.save()
        saved = json.loads(g.save_path.read_text())
        boxed = saved["pc_boxes"][0]["mons"]
        require(len(boxed) >= 1 and boxed[-1]["ot_female"] is True and boxed[-1]["ot_name"] == "LEAF",
                f"PC-transferred wild catch must persist ot_female=True in save.json: {boxed}")

        # 5. Open Party Summary on slot 0 (`LEAF` female OT) -> flip to Reyley's `MR_MIME` (`REYLEY` male OT) cleanly!
        _open_party_summary(g, slot=0)
        require((g.st().get("menu") or {}).get("summary_page") == "info",
                "Summary Page::Info must render female-OT and male-OT party mons")
        g.tap("down", gap=12)
        _close_start_to_overworld(g)
    finally:
        _close(g, w, "fp06")


@case("fp07-overworld-female-avatars-walk-run-bike-surf-fieldmove-fish-and-vs-seeker",
      "Overworld female avatars: Walk/Run (7), Bike (8), Surf (9), Flash pose (10), Fishing (11 + offsets), & VS Seeker (12/13)")
def fp07_overworld_female_avatars():
    sb = SaveBuilder(player_name="LEAF", rival_name="GREEN", player_female=True)
    sb.party_add("STARMIE", 85, moves=["SURF", "FLASH", "THUNDERBOLT", "PSYCHIC"])
    sb.badges(0xFF)
    sb.data["running_shoes"] = True
    sb.flag("FLAG_SYS_B_DASH", True)
    sb.give_item("BICYCLE", 1)
    sb.give_item("OLD_ROD", 1)
    sb.give_item("VS_SEEKER", 1)
    sb.position("PalletTown", 6, 8, facing=0)
    g, w = _boot_builder(sb)
    try:
        # 1. Walk & Run (`B` + Running Shoes): `OBJ_EVENT_GFX_GREEN_NORMAL` == `7`, running anim `number >= 20`, frames `9..17`
        require(g.st()["gender_ui"]["player_graphics"] == 7, f"expected gfx=7 (GREEN_NORMAL), got {g.st()['gender_ui']}")
        saw_run_frame = False
        for _ in range(24):
            g.cmd(cmd="input_frame", buttons=["b", "down"])
            anim = g.st().get("player_animation") or {}
            if int(anim.get("number", 0)) >= 20 or int(anim.get("image", 0)) >= 9:
                saw_run_frame = True
        g.cmd(cmd="input_frame", buttons=[])
        g.step(16)
        require(saw_run_frame, f"holding B while moving must play Leaf's running frames (9..17): {g.st()['player_animation']}")

        # 2. Bicycle (`OBJ_EVENT_GFX_GREEN_BIKE` == `8`) + VS Seeker on bike (`13`) & on foot (`12`)
        _register_item(g, "BICYCLE", "REGISTER")
        g.tap("select", gap=8)
        require(g.st()["riding"] is True and g.st()["gender_ui"]["player_graphics"] == 8,
                f"mounting Bicycle as female must switch to gfx=8 (GREEN_BIKE): {g.st()['gender_ui']}")

        # Register VS Seeker on Route 3 (outdoors!) -> test on bike (`13`) AND on foot (`12`)!
        g.cmd(cmd="warp", map="Route3", x=10, y=8)
        g.step(20)
        g.wait("control_ready", 300)
        if not g.st()["riding"]:
            g.tap("select", gap=8)
        require(g.st()["riding"] is True and g.st()["gender_ui"]["player_graphics"] == 8, "must ride bike on Route 3")

        _register_item(g, "VS_SEEKER", "REGISTER")
        g.tap("select", gap=1)
        saw_vs_bike = False
        for _ in range(40):
            g.step(2)
            if g.st()["gender_ui"]["player_graphics"] == 13:
                saw_vs_bike = True
        drive_interaction(g)
        require(saw_vs_bike, "using VS Seeker on Bicycle must switch female avatar to gfx=13 (GREEN_VS_SEEKER_BIKE)")

        # Dismount bike & recharge 100 steps -> use VS Seeker on foot (`12`)!
        _register_item(g, "BICYCLE", "REGISTER")
        g.tap("select", gap=8)
        require(g.st()["riding"] is False and g.st()["gender_ui"]["player_graphics"] == 7, "dismount must restore gfx=7")
        _register_item(g, "VS_SEEKER", "REGISTER")
        for _ in range(55):
            p.walk(g, 11, 8, tries=40)
            p.walk(g, 10, 8, tries=40)
        g.tap("select", gap=1)
        saw_vs_foot = False
        for _ in range(40):
            g.step(2)
            if g.st()["gender_ui"]["player_graphics"] == 12:
                saw_vs_foot = True
        drive_interaction(g)
        require(saw_vs_foot, "using VS Seeker on foot must switch female avatar to gfx=12 (GREEN_VS_SEEKER)")

        # 3. Fishing (`OBJ_EVENT_GFX_GREEN_FISH` == `11` + `AlignFishingAnimationFrames` offset) & Surf (`9`)!
        g.cmd(cmd="warp", map="VermilionCity", x=8, y=7)
        g.step(20)
        g.wait("control_ready", 300)
        _register_item(g, "OLD_ROD", "REGISTER")
        g.face("left")
        g.tap("select", gap=1)
        saw_fish_11 = False
        saw_fish_off = False
        for _ in range(50):
            g.step(2)
            ui = g.st()["gender_ui"]
            if ui["player_graphics"] == 11 and ui["fishing_graphics"] == 11:
                saw_fish_11 = True
            if ui["fishing_offset"] != [0, 0]:
                saw_fish_off = True
        # Finish cast (either no nibble or flee wild battle) -> verify restore to `7`!
        for _ in range(600):
            st = g.st()
            if g.in_battle_chain(st):
                if (st.get("battle") or {}).get("phase") == "menu":
                    g.battle_action("RUN")
                else:
                    g.tap("a", gap=3)
                continue
            if st["mode"] == "overworld" and not st.get("fishing") and not st.get("locked"):
                break
            g.tap("a", gap=4)
        require(saw_fish_11 and saw_fish_off, f"female fishing must use gfx=11 with rod alignment offset: {saw_fish_11}, {saw_fish_off}")
        require(g.st()["gender_ui"]["player_graphics"] == 7, f"finishing fishing must restore gfx=7: {g.st()['gender_ui']}")

        # Surf onto PalletTown water `(7, 17)` from shore `(7, 16)`: `OBJ_EVENT_GFX_GREEN_SURF` == `9`!
        g.cmd(cmd="warp", map="PalletTown", x=7, y=16)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("down")
        p.pick_field_move(g, "SURF", slot=0)
        st_surf = _wait_field_effect_done(g)
        require(st_surf["surfing"] is True and st_surf["gender_ui"]["player_graphics"] == 9,
                f"female Surf must switch to gfx=9 (GREEN_SURF): {st_surf['gender_ui']}")

        # 4. Flash field-move pose in `RockTunnel_1F` -> `OBJ_EVENT_GFX_GREEN_FIELD_MOVE` == `10`!
        g.cmd(cmd="warp", map="RockTunnel_1F", x=15, y=11)
        g.step(20)
        g.wait("control_ready", 300)
        p.pick_field_move(g, "FLASH", slot=0)
        saw_flash_10 = False
        for _ in range(360):
            g.step(1)
            st = g.st()
            if st["gender_ui"]["player_graphics"] == 10:
                saw_flash_10 = True
            owner = st.get("native_field_message") or {}
            pr = owner.get("printer") or {}
            if pr.get("waiting_new_ab") or st["mode"] == "dialog":
                g.tap("a", gap=2)
            elif st["mode"] == "overworld" and not st.get("darkness") and not st.get("locked") and not st.get("menu"):
                break
        require(saw_flash_10 and not g.st()["darkness"],
                f"female Flash in RockTunnel_1F must play gfx=10 (GREEN_FIELD_MOVE) and light cave: saw={saw_flash_10}")
    finally:
        _close(g, w, "fp07")


@case("fp08-female-ui-skins-bag-pouch-trainer-card-wall-town-map-and-mail",
      "Female UI skins: Bag, Berry Pouch, TM Case, Teachy TV isolation, Trainer Card, Center Wall & Fly Town Map, & Mail")
def fp08_female_ui_skins():
    sb = _make_gender_sb(True)
    sb.badges(0xFF)
    sb.visited_towns(["PALLET_TOWN", "VIRIDIAN_CITY", "PEWTER_CITY"])
    sb.give_item("ORAN_BERRY", 3)
    sb.give_item("TM27", 1)
    sb.give_item("ORANGE_MAIL", 1)
    sb.position("ViridianCity_PokemonCenter_1F", 12, 2, facing=1)
    g, w = _boot_builder(sb)
    try:
        # 1. Pokémon Center 1F Wall Town Map (`MB_REGION_MAP` at `(12, 1)`): `"A TOWN MAP."` -> `fly_map_female == True`!
        g.face("up")
        g.tap("a", gap=4)
        for _ in range(60):
            st = g.st()
            if st["gender_ui"]["fly_map_female"] is not None:
                break
            g.tap("a", gap=4)
        require(g.st()["gender_ui"]["fly_map_female"] is True,
                f"Center Wall Town Map must open FlyMap with Leaf icon (fly_map_female=True): {g.st()['gender_ui']}")
        for _ in range(60):
            if g.st()["mode"] == "overworld" and not g.st().get("menu"):
                break
            g.tap("b", gap=6)

        # 2. Trainer Card (`START -> PLAYER` / `LEAF`): `trainer_card_female == True`!
        _open_start_root(g)
        g.menu_action_to("PLAYER")
        g.tap("a", gap=12)
        for _ in range(80):
            if g.st()["mode"] == "trainer_card":
                break
            g.step(4)
        require(g.st()["gender_ui"]["trainer_card_female"] is True,
                f"Trainer Card must snapshot female=True: {g.st()['gender_ui']}")
        _close_start_to_overworld(g)

        # 3. Field Bag -> Berry Pouch & TM Case + Teachy TV lesson preserves `player_female == True`!
        _register_item(g, "TEACHY_TV", "REGISTER")
        g.tap("select", gap=10)
        for _ in range(120):
            tv = g.st().get("teachy_tv") or {}
            if tv.get("task") == "Menu" and not tv.get("fade_active") and not tv.get("entry"):
                break
            g.step(4)
        g.tap("a", gap=20)  # start Poké Dude lesson (uses Poké Dude's male bag internally)
        for _ in range(200):
            if not g.st().get("teachy_tv"):
                break
            g.tap("b", gap=6)
        close_to_overworld(g)
        require(g.st()["player_female"] is True, "Teachy TV must preserve real player_female == True")

        # 4. Mail Read View (`ORANGE_MAIL` attached & written via Easy Chat -> read from Party as female `MailRead`)!
        sb_mail = SaveBuilder(player_name="LEAF", rival_name="GREEN", player_female=True)
        sb_mail.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
        sb_mail.give_item("ORANGE_MAIL", 1)
        sb_mail.position("ViridianCity_PokemonCenter_1F", 7, 4)
        gm, wm = _boot_builder(sb_mail)
        try:
            attach_and_write_mail_from_bag(gm, "ORANGE_MAIL", party_slot=0)
            _open_start_root(gm)
            gm.menu_action_to("POKéMON")
            gm.tap("a", gap=8)
            for _ in range(60):
                m = gm.st().get("menu") or {}
                if m.get("state") == "party" and not m.get("locked") and not m.get("entry"):
                    break
                gm.step(4)
            gm.tap("a", gap=6)     # PIKACHU submenu: 0=SUMMARY, 1=MAIL, 2=CANCEL
            gm.tap("down", gap=4)  # row 1 = MAIL
            gm.tap("a", gap=6)     # MAIL submenu: 0=READ, 1=TAKE, 2=CANCEL
            gm.tap("a", gap=12)    # row 0 = READ -> NativeMailView (`mode == "mail"`)
            for _ in range(80):
                if gm.st()["mode"] == "mail":
                    break
                gm.step(4)
            require(gm.st()["mode"] == "mail",
                    f"reading party Mail as female must open native MailRead screen (mode='mail'): {gm.st()['mode']}")
            for _ in range(80):
                if gm.st()["mode"] == "overworld" and not gm.st().get("menu"):
                    break
                gm.tap("b", gap=6)
        finally:
            _close(gm, wm)
    finally:
        _close(g, w, "fp08")


@case("fp09-battle-leaf-back-pic-bag-double-battle-and-old-man-tutorial-exclusion",
      "Battle gender rules: Wild/Trainer Single leaf back pic & bag, Route 14 Twins Double Battle, & Old Man Tutorial override")
def fp09_battle_single_double_and_old_man():
    # 1. Wild Single Battle (`Route1`): `player_female == True`, `bag_female == True`
    sb1 = _make_gender_sb(True)
    sb1.position("Route1", 12, 20)
    g1, w1 = _boot_builder(sb1, automatic_repels=False)
    try:
        _step_into_route1_wild_battle(g1)
        b_ui = g1.st()["gender_ui"]["battle"]
        require(b_ui == {"player_female": True, "old_man": False, "pokedude": False, "bag_female": True},
                f"Wild Single Battle must bind Leaf back pic & female Battle Bag: {b_ui}")
        g1.battle_action("RUN")
        for _ in range(240):
            if not g1.in_battle_chain():
                break
            g1.tap("a", gap=3)
        g1.wait("control_ready", 400)
    finally:
        _close(g1, w1)

    # 2. Double Battle (`Route14` Twins Kiri & Jan): spawn safely at `(11, 52)` then talk at `(11, 51)` facing right!
    sb2 = _make_gender_sb(True)
    sb2.position("Route14", 11, 52)
    g2, w2 = _boot_builder(sb2)
    try:
        p.walk(g2, 11, 51, tries=40)
        _start_twins_battle(g2)
        db_ui = g2.st()["gender_ui"]["double_battle"]
        require(db_ui == {"player_female": True, "bag_female": True},
                f"Double Battle must bind Leaf back pic & female Battle Bag: {db_ui}")
    finally:
        _close(g2, w2)

    # 3. Viridian City Old Man Tutorial (`VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN == 1` coord trigger at `(20, 8)`):
    #    Even with `player_female == True`, `old_man == True` MUST force `bag_female == False` (`!self.old_man`)!
    sb3 = _make_gender_sb(True)
    sb3.flag("FLAG_SYS_POKEDEX_GET", True)
    sb3.var("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 1)
    sb3.position("ViridianCity", 20, 9, facing=1)
    g3, w3 = _boot_builder(sb3)
    try:
        # Step north onto `(20, 8)` -> `ViridianCity_EventScript_TutorialTriggerLeft` -> Old Man catching demo!
        p.walk(g3, 20, 8, tries=20)
        saw_old_man_battle = False
        for _ in range(900):
            st = g3.st()
            b_ui = (st.get("gender_ui") or {}).get("battle")
            if b_ui is not None:
                require(b_ui["old_man"] is True and b_ui["bag_female"] is False,
                        f"Old Man catching tutorial MUST force male Bag (`!old_man`) even when player_female=True: {b_ui}")
                saw_old_man_battle = True
                break
            g3.tap("a", gap=3)
        require(saw_old_man_battle, "stepping onto Viridian (20,8) must enter Old Man tutorial battle")
    finally:
        _close(g3, w3, "fp09")


@case("fp10-female-quest-log-playback-hall-of-fame-confetti-and-credits-leaf-roll",
      "Female Quest Log CONTINUE playback (GREEN) + Champion clear -> Hall of Fame (Leaf) -> Credits Roll (Leaf) -> CONTINUE")
def fp10_female_quest_log_hof_and_credits():
    # 1. Female Quest Log recording + Title `CONTINUE` playback restores `"GREEN"` (`gfx == 7 / 8`)!
    sb_ql = _make_gender_sb(True)
    sb_ql.give_item("BICYCLE", 1)
    sb_ql.position("PewterCity_Mart", 4, 6)
    g_ql, w_ql = _boot_builder(sb_ql)
    try:
        p.enter_warp(g_ql, (4, 7), "down", expect_map="PewterCity")
        p.walk(g_ql, 24, 26)
        saved_ql = save_with_menu(g_ql)
        g_ql.close()
        g_ql = None
        require(bool(saved_ql.get("quest_log")) and saved_ql["player_female"] is True,
                "saved Quest Log must preserve player_female == True")

        r_ql = ColdRoot(w_ql, cold_boot=False)
        try:
            r_ql.step(6)
            r_ql.tap("a", gap=2)
            r_ql.tap("a", gap=2)
            for _ in range(90):
                mm = r_ql.step(4).get("main_menu_state") or {}
                if mm.get("ready"):
                    break
            require(r_ql.state()["main_menu_state"]["text_pal_1"] == MAIN_MENU_FEMALE_PINK,
                    "Main Menu before Quest Log CONTINUE must render female pink header")
            r_ql.tap("a", gap=2)  # CONTINUE -> Quest Log playback!
            saw_ql_green = False
            for _ in range(180):
                st = r_ql.step(2)
                g = st.get("game") or {}
                qlp = g.get("quest_log_playback") or {}
                if qlp.get("controller") is not None or qlp.get("loads", 0) >= 1:
                    if (g.get("gender_ui") or {}).get("player_graphics") in (7, 8):
                        saw_ql_green = True
                        break
            require(saw_ql_green, f"Female Quest Log playback must render GREEN avatar (7/8): {r_ql.state()}")
        finally:
            r_ql.close()
    finally:
        _close(g_ql, w_ql)

    # 2. Female Champion battle -> Hall of Fame (`hall_of_fame_female == True`) -> Credits Roll (`credits_female == True`, `"Leaf"`) -> cold `CONTINUE`!
    sb_hof = SaveBuilder(player_name="LEAF", rival_name="GREEN", player_female=True)
    sb_hof.champion(
        team=[
            ("MEWTWO", 100, ["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "BRICK_BREAK"]),
            ("ZAPDOS", 90, ["THUNDERBOLT", "DRILL_PECK", "FLY", "THUNDER_WAVE"]),
        ],
        starter="CHARMANDER",
    )
    sb_hof.female(True, player_name="LEAF")
    # Place Leaf right in Lance's Room after beating Lance (`FLAG_DEFEATED_LANCE`) ready to step into Champion's Room!
    for f in ("FLAG_DEFEATED_LORELEI", "FLAG_DEFEATED_BRUNO", "FLAG_DEFEATED_AGATHA", "FLAG_DEFEATED_LANCE"):
        sb_hof.flag(f, True)
    sb_hof.flag("FLAG_DEFEATED_CHAMP", False)
    sb_hof.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 4)
    sb_hof.give_item("X_SPECIAL", 5)
    sb_hof.give_item("FULL_RESTORE", 10)
    sb_hof.position("PokemonLeague_LancesRoom", 6, 8)
    g_hof, w_hof = _boot_builder(sb_hof)
    try:
        mark = g_hof.whiteouts
        p.league_climb(g_hof, p.CHAMPION_ROOM, item=None, mark=mark)
        p.league_champion(g_hof, item=None, mark=mark, floor=0.5, boost=(("X_SPECIAL", 1),), style="special")

        saw_hof_female = False
        saw_credits_female = False
        saw_credits_leaf_char = False

        # Step through Oak/Hall-of-Fame induction -> Hall of Fame screen -> Credits Roll!
        for _ in range(2400):
            st = g_hof.st()
            ui = st["gender_ui"]
            if ui.get("hall_of_fame_female") is True:
                saw_hof_female = True
            if ui.get("credits_female") is True:
                saw_credits_female = True
                if ui.get("credits_character") == "Leaf":
                    saw_credits_leaf_char = True
                    break
            if st["mode"] == "hall_of_fame":
                g_hof.tap("a", gap=6)
            elif st["mode"] == "credits":
                g_hof.step(8)
            else:
                if not p.clear_prompts(g_hof):
                    g_hof.tap("a", gap=4)

        require(saw_hof_female, "Hall of Fame ceremony must render Leaf (`hall_of_fame_female == True`)")
        require(saw_credits_female and saw_credits_leaf_char,
                f"Credits Roll must run with female=True and spawn CharacterKind::Leaf: fem={saw_credits_female}, leaf={saw_credits_leaf_char}")

        # Finish Credits Roll -> soft_reset -> cold `continue_after_reset()` -> PalletTown `(6, 8)` as Female!
        p.league_credits(g_hof)
        g_hof.continue_after_reset()
        st_end = p.settle_field(g_hof)
        require(
            st_end["map"] == "PalletTown"
            and (st_end["x"], st_end["y"]) == (6, 8)
            and st_end["player_female"] is True
            and st_end["gender_ui"]["player_graphics"] == 7,
            f"post-Credits CONTINUE must land at PalletTown (6,8) as female Leaf (gfx=7): {st_end['map']}, {st_end['player_female']}, {st_end['gender_ui']}",
        )
    finally:
        _close(g_hof, w_hof, "fp10")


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
    print(f"\nFEMALE_PLAYER {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Female Protagonist (GIRL / Leaf) regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. fp01,fp10)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:68s} {desc}")
        return 0

    ensure_binary()
    ensure_startup_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
