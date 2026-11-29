#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Evolution, Level-Up Move Learning & Move Tutors Regression Suite (`el01`–`el10`).

Covers level-up / Rare Candy evolution `B`-button cancel vs Evolution Stone un-cancellable `force`,
`EVERSTONE` suppression, pre-National-Dex mid-evolution `"……?"` abort vs `SUN_STONE` field block,
National-Dex friendship evolution & `NINCADA` -> `NINJASK` + `SHEDINJA` split, full 4-move battle
level-up & post-evolution replacement (including HM forget refusal & `pp_ups` reset), Two Island Move
Maniac, Fuchsia Move Deleter, and Kanto/Sevii one-shot Move Tutors + Cape Brink Ultimate Tutor:

  el01  Rare Candy evolution `B`-cancel (`BULBASAUR` Lv15->16 stays `BULBASAUR`) vs Lv16->17 `IVYSAUR`
  el02  Evolution Stone `force=true` (`FIRE_STONE` ignores `B` -> `ARCANINE`) + incompatible stone refusal
  el03  `EVERSTONE` suppresses Rare Candy evolution & refuses Evolution Stone without consuming stone
  el04  Pre-National-Dex block: `GOLBAT` friendship evo stops mid-scene (`"……?"`) & `SUN_STONE` `GLOOM` blocked
  el05  National-Dex unlocked: `GOLBAT -> CROBAT` + `NINCADA -> NINJASK + SHEDINJA` (0 Poké Balls, `<6` vs `6/6` party)
  el06  Battle level-up 4-move replacement: Summary HM guard (`CUT`), `pp_ups` reset on replaced slot, and `B` give-up
  el07  Post-evolution move learning (`EVO_LEARN_MOVES`): `ABRA -> KADABRA` Lv16 learns `CONFUSION` (HM `FLASH` guarded)
  el08  Two Island Move Maniac: 0-mushroom refusal, Egg & 0-move refusals, `B`-locked mushroom choice & relearn
  el09  Fuchsia Move Deleter: Egg & 1-move refusals, `NO` cancel keeps HM, and `YES` deletes HM `SURF`
  el10  One-shot Move Tutors (`MEGA_PUNCH`, `COUNTER` across counter) cancel preserves flag + Cape Brink `BLAST_BURN`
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
from item_use_regression import close_to_overworld, open_field_bag, use_party_item
import playthrough_frlg as p
from sapphire_playthrough import scene
from save_builder import SaveBuilder
from scenarios import _step_into_route1_wild_battle
from sidequests import answer_yes_no, drive_interaction, yes_no_ready
from tutor_playthrough import deleter_select, finish_relearning, relearner_member, relearner_move, teach

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-el-")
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


def _use_bag_evo_item(
    g: Game,
    item: str,
    *,
    slot: int = 0,
    hold_b_in_evo: bool = False,
    replace_slot: int | None = None,
    try_hm_slot_first: int | None = None,
) -> dict:
    """Open Bag, use `RARE_CANDY` or an Evolution Stone on `party[slot]`, optionally holding B during
    `evo.phase == 9` or replacing a move during post-evo `EVO_LEARN_MOVES`, and return to overworld."""
    from item_use_regression import choose_bag_context_action, select_field_bag_item

    open_field_bag(g)
    select_field_bag_item(g, item)
    choose_bag_context_action(g, "USE")

    chosen_mon = False
    saw_evo = False
    saw_cancel_phase = False
    saw_hm_warn = False
    tried_hm = False
    last_msg = ""

    for _ in range(1800):
        st = g.st()
        host = st.get("native_party_bag_parent") or {}
        evo = st.get("evo")

        if evo is not None or st["mode"] == "evolution":
            saw_evo = True
            ev = evo or {}
            ph = ev.get("phase")
            lstage = ev.get("learn_stage", "None")
            if ph == 21:
                saw_cancel_phase = True
                g.tap("a", gap=2)
                continue
            if ph == 9 and hold_b_in_evo:
                g.d.press("b")
                g.step(2)
                continue
            if lstage and lstage != "None":
                menu = st.get("menu") or {}
                if lstage == "Summary" and menu.get("state") == "summary":
                    cur = int(menu.get("summary_cursor", 0))
                    if try_hm_slot_first is not None and not tried_hm:
                        if cur != try_hm_slot_first:
                            g.tap("down" if cur < try_hm_slot_first else "up", gap=2)
                        else:
                            g.tap("a", gap=1)
                            if (g.st().get("menu") or {}).get("summary_hm_warning", 0) > 0:
                                saw_hm_warn = True
                            g.step(2)
                            if (g.st().get("menu") or {}).get("summary_hm_warning", 0) > 0:
                                saw_hm_warn = True
                            tried_hm = True
                        continue
                    want = 0 if replace_slot is None else replace_slot
                    if cur != want:
                        g.tap("down" if cur < want else "up", gap=2)
                    else:
                        g.tap("a", gap=2)
                    continue
                if lstage == "DeleteChoice":
                    g.tap("a" if replace_slot is not None else "b", gap=2)
                    continue
                if lstage == "StopChoice":
                    g.tap("a", gap=2)
                    continue
                if lstage in ("Intro1", "Intro2", "Poof", "Forgot", "Skipped", "HmWarning"):
                    g.tap("a", gap=2)
                    continue
                g.step(4)
                continue
            if ev.get("waiting"):
                g.tap("a", gap=2)
            else:
                g.step(4)
            continue

        med = host.get("medicine")
        if med:
            if med.get("message"):
                last_msg = med["message"]
            stone = med.get("stone") or {}
            if stone.get("national_dex_blocked"):
                last_msg = "NATIONAL_DEX_BLOCKED"
            stage = med.get("stage")
            task = med.get("task")
            pr = med.get("printer") or {}
            candy = med.get("candy") or {}

            if stage == "Movie":
                normal = ((med.get("movie") or {}).get("normal")) or {}
                if normal.get("state") in (8, 12):
                    g.tap("a", gap=2)
                else:
                    g.step(4)
                continue

            if pr.get("waiting_new_ab"):
                g.tap("a", gap=2)
                continue

            if task == "Candy" and not med.get("printer_task"):
                ctask = candy.get("task")
                if ctask in ("Stats1", "Stats2", "TryFirst", "LearnedKey", "StopInput"):
                    g.tap("a", gap=2)
                    continue
                if ctask == "ReplaceInput":
                    yn = candy.get("yes_no") or {}
                    if yn.get("visible"):
                        if yn.get("cursor", 0) == 0:
                            g.tap("down", gap=2)
                        else:
                            g.tap("a", gap=2)
                        continue

            if stage == "Party" and task == "Choose" and host.get("ready"):
                if chosen_mon:
                    break
                cur = int(med.get("slot") or 0)
                if cur == slot:
                    g.tap("a", gap=2)
                    chosen_mon = True
                elif cur == 0 and slot > 0:
                    g.tap("right", gap=2)
                else:
                    g.tap("down" if cur < slot else "up", gap=2)
                continue

            g.step(4)
            continue

        if chosen_mon and host.get("ready") and not med:
            break
        if st["mode"] == "overworld" and not host and not st.get("menu"):
            break
        g.step(4)

    close_to_overworld(g)
    return {
        "saw_evo": saw_evo,
        "saw_cancel_phase": saw_cancel_phase,
        "saw_hm_warn": saw_hm_warn,
        "last_msg": last_msg,
    }


@case("el01-rare-candy-b-cancel-vs-retrigger-evolution",
      "Rare Candy evolution B-cancel (BULBASAUR Lv15->16 stays BULBASAUR) vs Lv16->17 evolves into IVYSAUR")
def el01_b_cancel_and_retrigger():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.give_item("RARE_CANDY", 2)
    sb.party_add("BULBASAUR", 15, moves=["TACKLE", "GROWL"])
    g, w = _boot_builder(sb)
    try:
        # 1. Lv15 -> Lv16 with B held in phase 9 -> cancels evolution!
        r1 = _use_bag_evo_item(g, "RARE_CANDY", slot=0, hold_b_in_evo=True)
        st1 = g.st()
        require(r1["saw_evo"] and r1["saw_cancel_phase"], f"expected EvolutionScene + cancel phase: {r1}")
        require(st1["party"][0]["sp"] == "BULBASAUR" and st1["party"][0]["lv"] == 16,
                f"B-cancelled Bulbasaur must stay BULBASAUR at Lv16: {st1['party'][0]}")
        require(g.bag_count("RARE_CANDY") == 1, "Rare Candy must still be consumed on cancelled evolution")

        # 2. Lv16 -> Lv17 without B -> evolves into IVYSAUR!
        r2 = _use_bag_evo_item(g, "RARE_CANDY", slot=0, hold_b_in_evo=False)
        st2 = g.st()
        require(r2["saw_evo"] and not r2["saw_cancel_phase"], f"expected uninterrupted evolution: {r2}")
        require(st2["party"][0]["sp"] == "IVYSAUR" and st2["party"][0]["lv"] == 17,
                f"Bulbasaur must evolve into IVYSAUR at Lv17: {st2['party'][0]}")
        require("IVYSAUR" in _saved(g)["dex_caught"], "IVYSAUR must be registered in Pokedex")
    finally:
        _close(g, w, "el01")


@case("el02-evolution-stone-cannot-cancel-with-b",
      "Evolution Stone force=true (FIRE_STONE ignores B -> ARCANINE) + incompatible WATER_STONE refusal")
def el02_stone_force_and_incompatible():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.give_item("WATER_STONE", 1)
    sb.give_item("FIRE_STONE", 1)
    sb.party_add("GROWLITHE", 20, moves=["EMBER", "BITE"])
    g, w = _boot_builder(sb)
    try:
        # 1. Incompatible WATER_STONE -> refused without consuming
        open_field_bag(g)
        use_party_item(g, "WATER_STONE", slot=0, expect_refusal=True)
        require(g.st()["party"][0]["sp"] == "GROWLITHE" and g.bag_count("WATER_STONE") == 1,
                "incompatible WATER_STONE must not evolve GROWLITHE or consume stone")

        # 2. FIRE_STONE while pressing B during phase 9 -> force=true ignores B!
        r = _use_bag_evo_item(g, "FIRE_STONE", slot=0, hold_b_in_evo=True)
        st = g.st()
        require(r["saw_evo"] and not r["saw_cancel_phase"], "stone evolution must ignore B button")
        require(st["party"][0]["sp"] == "ARCANINE" and g.bag_count("FIRE_STONE") == 0,
                f"GROWLITHE must evolve into ARCANINE and consume FIRE_STONE: {st['party'][0]}")
    finally:
        _close(g, w, "el02")


@case("el03-everstone-suppresses-level-and-stone-evolution",
      "Holding EVERSTONE suppresses Rare Candy evolution & refuses Evolution Stone without consuming stone")
def el03_everstone():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.give_item("RARE_CANDY", 1)
    sb.give_item("THUNDER_STONE", 1)
    sb.party_add("BULBASAUR", 15, held_item="EVERSTONE", moves=["TACKLE", "GROWL"])
    sb.party_add("PIKACHU", 20, held_item="EVERSTONE", moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        r_candy = _use_bag_evo_item(g, "RARE_CANDY", slot=0)
        require(not r_candy["saw_evo"] and g.st()["party"][0]["sp"] == "BULBASAUR" and g.st()["party"][0]["lv"] == 16,
                f"EVERSTONE must prevent EvolutionScene on Rare Candy level-up: {r_candy}, {g.st()['party'][0]}")

        open_field_bag(g)
        use_party_item(g, "THUNDER_STONE", slot=1, expect_refusal=True)
        require(g.st()["party"][1]["sp"] == "PIKACHU" and g.bag_count("THUNDER_STONE") == 1,
                "THUNDER_STONE on EVERSTONE-holding PIKACHU must refuse and preserve stone")
    finally:
        _close(g, w, "el03")


@case("el04-pre-national-dex-evolution-stop-and-sun-stone-block",
      "Pre-National-Dex block: GOLBAT friendship evo stops mid-scene ('……?') & SUN_STONE GLOOM blocked before scene")
def el04_pre_national_dex_blocks():
    # Kanto-only save (`national_dex` NOT enabled!)
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.give_item("RARE_CANDY", 1)
    sb.give_item("SUN_STONE", 1)
    sb.give_item("LEAF_STONE", 1)
    sb.party_add("GOLBAT", 25, friendship=250, moves=["WING_ATTACK", "BITE"])
    sb.party_add("GLOOM", 25, moves=["ACID", "ABSORB"])
    g, w = _boot_builder(sb)
    try:
        # 1. GOLBAT -> CROBAT (#169 > 151) starts EvolutionScene and aborts at phase 9 -> phase 21 ("……?")!
        r_gol = _use_bag_evo_item(g, "RARE_CANDY", slot=0, hold_b_in_evo=False)
        st1 = g.st()
        require(r_gol["saw_evo"] and r_gol["saw_cancel_phase"],
                f"GOLBAT pre-National-Dex evo must start EvolutionScene then abort at phase 21: {r_gol}")
        require(st1["party"][0]["sp"] == "GOLBAT" and st1["party"][0]["lv"] == 26,
                f"GOLBAT must stay GOLBAT at Lv26 without National Dex: {st1['party'][0]}")

        # 2. GLOOM + SUN_STONE -> BELLOSSOM (#182 > 151) blocked BEFORE EvolutionScene without consuming SUN_STONE!
        r_sun = _use_bag_evo_item(g, "SUN_STONE", slot=1)
        require(not r_sun["saw_evo"] and g.st()["party"][1]["sp"] == "GLOOM" and g.bag_count("SUN_STONE") == 1,
                f"SUN_STONE on GLOOM before National Dex must block without EvolutionScene or stone loss: {r_sun}")

        # 3. GLOOM + LEAF_STONE -> VILEPLUME (#45 <= 151) succeeds even without National Dex!
        r_leaf = _use_bag_evo_item(g, "LEAF_STONE", slot=1)
        require(r_leaf["saw_evo"] and g.st()["party"][1]["sp"] == "VILEPLUME" and g.bag_count("LEAF_STONE") == 0,
                "LEAF_STONE -> VILEPLUME (Kanto #45) must succeed without National Dex")
    finally:
        _close(g, w, "el04")


@case("el05-national-dex-friendship-evolution-and-nincada-shedinja-split",
      "National-Dex unlocked: GOLBAT->CROBAT + NINCADA->NINJASK+SHEDINJA (0 Poke Balls, <6 vs 6/6 party)")
def el05_national_dex_and_shedinja():
    # Sub-run 1: National Dex enabled, 0 POKE_BALL in Bag, 2-mon party -> GOLBAT->CROBAT & NINCADA->NINJASK+SHEDINJA!
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.position("PalletTown", 6, 8)
    sb1.give_item("RARE_CANDY", 2)
    sb1.party_add("GOLBAT", 25, friendship=250, moves=["WING_ATTACK", "BITE"])
    sb1.party_add("NINCADA", 19, moves=["SCRATCH", "HARDEN"])
    g1, w1 = _boot_builder(sb1)
    try:
        require(g1.bag_count("POKE_BALL") == 0, "verify 0 POKE_BALL in Bag (Gen 3 BPRE does not require Poke Ball)")
        _use_bag_evo_item(g1, "RARE_CANDY", slot=0)
        require(g1.st()["party"][0]["sp"] == "CROBAT" and g1.st()["party"][0]["lv"] == 26,
                f"GOLBAT must evolve into CROBAT with National Dex: {g1.st()['party'][0]}")

        _use_bag_evo_item(g1, "RARE_CANDY", slot=1)
        pty = g1.st()["party"]
        require(len(pty) == 3 and pty[1]["sp"] == "NINJASK" and pty[2]["sp"] == "SHEDINJA",
                f"NINCADA Lv20 with free party slot must split into NINJASK + SHEDINJA: {pty}")
        require(pty[2]["lv"] == 20 and pty[2]["max"] == 1 and pty[2]["hp"] == 1,
                f"SHEDINJA must be Lv20 with 1/1 HP: {pty[2]}")
        require("SHEDINJA" in _saved(g1)["dex_caught"], "SHEDINJA must be registered in Pokedex")
    finally:
        _close(g1, w1)

    # Sub-run 2: Full 6-mon party -> NINCADA evolves into NINJASK without spawning SHEDINJA
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("PalletTown", 6, 8)
    sb2.give_item("RARE_CANDY", 1)
    sb2.party_add("NINCADA", 19, moves=["SCRATCH", "HARDEN"])
    for _ in range(5):
        sb2.party_add("PIDGEY", 5, moves=["TACKLE"])
    g2, w2 = _boot_builder(sb2)
    try:
        _use_bag_evo_item(g2, "RARE_CANDY", slot=0)
        pty2 = g2.st()["party"]
        require(len(pty2) == 6 and pty2[0]["sp"] == "NINJASK" and not any(m["sp"] == "SHEDINJA" for m in pty2),
                f"full 6-mon party must evolve NINJASK without overflowing SHEDINJA: {pty2}")
    finally:
        _close(g2, w2, "el05")


@case("el06-battle-level-up-four-moves-hm-guard-replace-and-give-up",
      "Battle level-up 4-move replacement: Summary HM guard (CUT), pp_ups reset on replaced slot, and B give-up")
def el06_battle_level_up_learn():
    # Sub-run 1: CHARMANDER Lv6 (Medium-Slow Lv7 threshold is 236 -> 235 is 1 EXP below Lv7 EMBER!)
    sb1 = SaveBuilder()
    sb1.position("Route1", 12, 11)
    sb1.party_add("CHARMANDER", 6, moves=["CUT", "SCRATCH", "GROWL", "LEER"], pp_ups=[0, 2, 0, 0])
    sb1.data["party"][0]["exp"] = 235
    g1, w1 = _boot_builder(sb1)
    try:
        _step_into_route1_wild_battle(g1, map_name="Route1")
        tried_hm = False
        saw_hm_warning = False
        replaced_slot1 = False
        for _ in range(1800):
            st = g1.st()
            if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                break
            menu = st.get("menu") or {}
            if menu.get("state") == "summary" and (menu.get("move_select") or {}).get("purpose") == "Learn":
                sel = menu.get("summary_selection_task") or {}
                if sel.get("input_ready"):
                    cur = int(menu.get("summary_cursor", 0))
                    if not tried_hm:
                        if cur != 0:
                            g1.tap("up", gap=2)
                        else:
                            g1.tap("a", gap=1)
                            if (g1.st().get("menu") or {}).get("summary_hm_warning", 0) > 0:
                                saw_hm_warning = True
                            g1.step(2)
                            if (g1.st().get("menu") or {}).get("summary_hm_warning", 0) > 0:
                                saw_hm_warning = True
                            tried_hm = True
                        continue
                    if not replaced_slot1:
                        if cur != 1:
                            g1.tap("down" if cur < 1 else "up", gap=2)
                        else:
                            g1.tap("a", gap=2)
                            replaced_slot1 = True
                        continue
                g1.step(4)
                continue
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                g1.battle_menu_to(0)
                g1.tap("a", gap=2)
            elif b.get("phase") == "moves":
                g1.battle_move_to(0, len(b.get("moves") or ["CUT"]))
                g1.tap("a", gap=2)
            else:
                g1.tap("a", gap=3)
        st_end = g1.st()
        require(saw_hm_warning, "selecting HM CUT during battle level-up Summary must trigger summary_hm_warning")
        require(st_end["party"][0]["moves"] == ["CUT", "EMBER", "GROWL", "LEER"],
                f"expected EMBER to replace slot 1 SCRATCH: {st_end['party'][0]['moves']}")
        require(st_end["party"][0]["pp_ups"] == [0, 0, 0, 0],
                f"replacing slot 1 must reset pp_ups[1] from 2 to 0: {st_end['party'][0]['pp_ups']}")
    finally:
        _close(g1, w1)

    # Sub-run 2: Give up learning (`B` on DeleteChoice -> `A` on StopChoice YES) preserves original 4 moves
    sb2 = SaveBuilder()
    sb2.position("Route1", 12, 11)
    sb2.party_add("CHARMANDER", 6, moves=["CUT", "SCRATCH", "GROWL", "LEER"])
    sb2.data["party"][0]["exp"] = 235
    g2, w2 = _boot_builder(sb2)
    try:
        _step_into_route1_wild_battle(g2, map_name="Route1")
        for _ in range(1800):
            st = g2.st()
            if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                break
            menu2 = st.get("menu") or {}
            if menu2.get("state") == "summary":
                if (menu2.get("summary_selection_task") or {}).get("input_ready"):
                    g2.tap("b", gap=2)  # Cancel in Summary -> Stop learning?
                else:
                    g2.step(4)
                continue
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                g2.battle_menu_to(0)
                g2.tap("a", gap=2)
            elif b.get("phase") == "moves":
                g2.battle_move_to(0, 4)
                g2.tap("a", gap=2)
            else:
                # During post-Summary "Stop learning EMBER?" (YES default), A confirms skipping!
                g2.tap("a", gap=3)
        require(g2.st()["party"][0]["moves"] == ["CUT", "SCRATCH", "GROWL", "LEER"],
                f"giving up level-up move must preserve all 4 original moves: {g2.st()['party'][0]['moves']}")
    finally:
        _close(g2, w2, "el06")


@case("el07-post-evolution-move-learning-kadabra-confusion",
      "Post-evolution move learning (EVO_LEARN_MOVES): ABRA -> KADABRA Lv16 learns CONFUSION (HM FLASH guarded)")
def el07_post_evolution_learn():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.give_item("RARE_CANDY", 1)
    sb.party_add("ABRA", 15, moves=["FLASH", "TELEPORT", "THUNDER_WAVE", "REFLECT"])
    g, w = _boot_builder(sb)
    try:
        r = _use_bag_evo_item(g, "RARE_CANDY", slot=0, replace_slot=1, try_hm_slot_first=0)
        st = g.st()
        require(r["saw_evo"] and r["saw_hm_warn"],
                f"post-evo Summary must guard HM FLASH (slot 0) with summary_hm_warning: {r}")
        require(st["party"][0]["sp"] == "KADABRA" and st["party"][0]["lv"] == 16,
                f"ABRA must evolve into KADABRA Lv16: {st['party'][0]}")
        require(st["party"][0]["moves"] == ["FLASH", "CONFUSION", "THUNDER_WAVE", "REFLECT"],
                f"KADABRA must learn CONFUSION over slot 1 TELEPORT: {st['party'][0]['moves']}")
    finally:
        _close(g, w, "el07")


@case("el08-two-island-move-maniac-mushrooms-egg-guard-and-relearn",
      "Two Island Move Maniac: 0-mushroom refusal, Egg & 0-move refusals, B-locked mushroom choice & relearn")
def el08_move_maniac():
    # 1. 0 mushrooms -> refuses
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.position("TwoIsland_House", 7, 6)
    sb1.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "SLASH", "DRAGON_RAGE", "FLY"])
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("up")
        g1.tap("a", gap=2)
        txt0 = drive_interaction(g1)
        require("mushroom" in txt0.lower(), f"Move Maniac without mushrooms must ask for mushrooms: {txt0!r}")
    finally:
        _close(g1, w1)

    # 2. Carrying both `2 TINY_MUSHROOM` and `1 BIG_MUSHROOM`: Egg & 0-move MAGIKARP refused, CHARIZARD relearns EMBER!
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("TwoIsland_House", 7, 6)
    sb2.give_item("TINY_MUSHROOM", 2)
    sb2.give_item("BIG_MUSHROOM", 1)
    sb2.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "SLASH", "DRAGON_RAGE", "FLY"])
    sb2.party_add("MAGIKARP", 5, moves=["SPLASH"])
    sb2.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    g2, w2 = _boot_builder(sb2)
    try:
        # Talk to Move Maniac, say YES; in looped Relearner Picker, try Egg (slot 2) & 0-move MAGIKARP (slot 1)
        # (each refuses and re-opens Picker!), then select slot 0 CHARIZARD!
        g2.face("up")
        g2.tap("a", gap=2)
        scene(g2, [], [], stop_when=yes_no_ready)
        answer_yes_no(g2, True)
        for bad_slot in (2, 1):
            for _ in range(300):
                host = g2.st().get("party_choose_native")
                if host and host.get("ready") and host.get("task") == "Picker":
                    cur = host["slot"]
                    if cur != bad_slot:
                        g2.tap("down" if cur < bad_slot else "up", gap=2)
                    else:
                        g2.tap("a", gap=2)
                        break
                else:
                    g2.tap("a", gap=2)
            # Wait for refusal dialogue to close Picker (`party_choose_native is None`) before next loop!
            for _ in range(200):
                if g2.st().get("party_choose_native") is None:
                    break
                g2.step(4)
            # Advance refusal message until Picker re-opens!
            for _ in range(300):
                host = g2.st().get("party_choose_native")
                if host and host.get("ready") and host.get("task") == "Picker":
                    break
                g2.tap("a", gap=2)
        require(g2.bag_count("TINY_MUSHROOM") == 2 and g2.bag_count("BIG_MUSHROOM") == 1, "mushrooms untouched on Egg/0-move refusals")
        relearner_member(g2, "CHARIZARD")
        relearner_move(g2, "EMBER")
        finish_relearning(g2, "CHARIZARD", "EMBER", forget=1, payment="TINY_MUSHROOM")
        require(g2.st()["party"][0]["moves"] == ["FLAMETHROWER", "EMBER", "DRAGON_RAGE", "FLY"],
                f"CHARIZARD must relearn EMBER in slot 1: {g2.st()['party'][0]['moves']}")
        require(g2.bag_count("TINY_MUSHROOM") == 0 and g2.bag_count("BIG_MUSHROOM") == 1,
                "only 2 TINY_MUSHROOM must be spent")
    finally:
        _close(g2, w2, "el08")


@case("el09-fuchsia-move-deleter-hm-forget-and-single-move-egg-guards",
      "Fuchsia Move Deleter: Egg & 1-move refusals, NO cancel keeps HM, and YES deletes HM SURF")
def el09_move_deleter():
    sb = SaveBuilder()
    sb.position("FuchsiaCity_House3", 4, 5)
    sb.party_add("LAPRAS", 30, moves=["SURF", "ICE_BEAM"])
    sb.party_add("MAGIKARP", 10, moves=["SPLASH"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    g, w = _boot_builder(sb)
    try:
        # 1. Egg (slot 2) -> refused
        g.face("up")
        g.tap("a", gap=2)
        txt_egg = drive_interaction(g, yes_no_answers=(True,), party_slot=2)
        require("egg" in txt_egg.lower(), f"Move Deleter must refuse Egg: {txt_egg!r}")

        # 2. 1-move MAGIKARP (slot 1) -> refused ("only knows one move")
        g.face("up")
        g.tap("a", gap=2)
        txt_one = drive_interaction(g, yes_no_answers=(True,), party_slot=1)
        require("one move" in txt_one.lower(), f"Move Deleter must refuse 1-move mon: {txt_one!r}")
        require(g.st()["party"][1]["moves"] == ["SPLASH"], "MAGIKARP must keep SPLASH")

        # 3. LAPRAS (slot 0) select HM SURF -> decline final YES/NO (`False`) -> SURF preserved
        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=yes_no_ready)
        answer_yes_no(g, True)
        deleter_select(g, "LAPRAS", "SURF")
        answer_yes_no(g, False)
        scene(g, [], [])
        require(g.st()["party"][0]["moves"] == ["SURF", "ICE_BEAM"], "declining Deleter must preserve SURF")

        # 4. LAPRAS select HM SURF -> confirm `True` -> SURF deleted!
        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=yes_no_ready)
        answer_yes_no(g, True)
        deleter_select(g, "LAPRAS", "SURF")
        answer_yes_no(g, True)
        scene(g, [], [])
        require(g.st()["party"][0]["moves"] == ["ICE_BEAM"],
                f"Move Deleter must forget HM SURF and shift ICE_BEAM to slot 0: {g.st()['party'][0]['moves']}")
    finally:
        _close(g, w, "el09")


@case("el10-one-shot-move-tutors-cancel-preserves-flag-and-cape-brink-ultimate",
      "One-shot Move Tutors (MEGA_PUNCH, COUNTER across counter) cancel preserves flag + Cape Brink BLAST_BURN")
def el10_move_tutors_and_cape_brink():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route4", 47, 4)
    sb.party_add("CHARIZARD", 50, friendship=100, moves=["FLAMETHROWER", "FLY", "SLASH", "DRAGON_RAGE"])
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT", "QUICK_ATTACK"])
    g, w = _boot_builder(sb)
    try:
        # 1. Decline Route 4 MEGA_PUNCH tutor (`NO`) -> `FLAG_TUTOR_MEGA_PUNCH` stays unset!
        g.face("up")
        g.tap("a", gap=2)
        drive_interaction(g, yes_no_answers=(False,))
        require("FLAG_TUTOR_MEGA_PUNCH" not in g.st()["flags"],
                "declining one-shot Move Tutor must NOT set FLAG_TUTOR_MEGA_PUNCH")

        # 2. Teach MEGA_PUNCH to PIKACHU -> sets FLAG_TUTOR_MEGA_PUNCH; repeat talk says already taught!
        teach(g, "PIKACHU", "MEGA_PUNCH", forget=0, flag="FLAG_TUTOR_MEGA_PUNCH", direction="up")
        require("MEGA_PUNCH" in g.st()["party"][1]["moves"], "PIKACHU must learn MEGA_PUNCH")
        g.face("up")
        g.tap("a", gap=2)
        txt_repeat = drive_interaction(g)
        require(len(txt_repeat) > 0 and not g.st().get("field_tutor_native"),
                "spent one-shot Move Tutor must not reopen party chooser")

        # 3. Celadon Dept. Store 3F `COUNTER` tutor across counter `(10, 7)` facing `down`
        g.cmd(cmd="warp", map="CeladonCity_DepartmentStore_3F", x=10, y=7)
        g.step(20)
        g.wait("control_ready", 300)
        teach(g, "PIKACHU", "COUNTER", forget=0, flag="FLAG_TUTOR_COUNTER", direction="down")
        require("COUNTER" in g.st()["party"][1]["moves"] and "FLAG_TUTOR_COUNTER" in g.st()["flags"],
                "PIKACHU must learn COUNTER across Celadon Dept Store counter")

        # 4. Cape Brink Starter Tutor: friendship 100 CHARIZARD refused!
        g.cmd(cmd="warp", map="TwoIsland_CapeBrink_House", x=4, y=5)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("up")
        g.tap("a", gap=2)
        txt_low = drive_interaction(g)
        require("mistaken" in txt_low.lower() and "BLAST_BURN" not in g.st()["party"][0]["moves"],
                f"Cape Brink tutor must refuse starter below 255 friendship: {txt_low!r}")
    finally:
        _close(g, w)

    # 5. Cape Brink Starter Tutor with friendship=255 CHARIZARD -> teaches BLAST_BURN!
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("TwoIsland_CapeBrink_House", 4, 5)
    sb2.party_add("CHARIZARD", 50, friendship=255, moves=["FLAMETHROWER", "FLY", "SLASH", "DRAGON_RAGE"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        g2.tap("a", gap=2)
        for _ in range(2400):
            st = g2.st()
            host = st.get("field_tutor_native")
            if "BLAST_BURN" in st["party"][0]["moves"] and not host and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if host:
                if g2._native_tutor_step(st, 0):
                    continue
                menu = st.get("menu") or {}
                if menu.get("entry") or menu.get("locked"):
                    g2.step(4)
                elif menu.get("state") == "summary":
                    g2.menu_cursor_to("summary_cursor", 2)
                    g2.step(4)
                    g2.tap("a", gap=2)
                    g2.step(10)
                else:
                    g2.step(4)
                continue
            if st["mode"] == "dialog" or yes_no_ready(st):
                g2.tap("a", gap=2)
            else:
                g2.step(4)
        require("BLAST_BURN" in g2.st()["party"][0]["moves"],
                f"255-friendship CHARIZARD must learn BLAST_BURN at Cape Brink: {g2.st()['party'][0]['moves']}")
    finally:
        _close(g2, w2, "el10")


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
    print(f"\nEVOLUTION_LEARN {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Evolution & Move Learning regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. el01,el04)")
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
