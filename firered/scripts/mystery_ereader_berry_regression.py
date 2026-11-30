#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Mystery Gift, E-Reader, Altering Cave & Enigma Berry Suite (`mg01`–`mg10`).

Covers all event, wireless/card-carrier, and special berry subsystems in US retail Pokémon FireRed (BPRE v1.0):

  mg01  Mart Questionnaire (`LINK TOGETHER WITH ALL`) unlocks `FLAG_SYS_MYSTERY_GIFT_ENABLED` & Main Menu `MYSTERY GIFT`
  mg02  Main Menu `MYSTERY GIFT`: offline `AURORATICKET` receive, `ereader_trainer` clear, Card view, & Toss `NO` vs `YES`
  mg03  Wonder News CRC16 validation, 16px D-pad scrolling, non-tossable options, & Cerulean Wonder News Berry Man
  mg04  Pokémon Center 2F Deliveryman: 30-slot full Key Items refusal, `AURORA_TICKET` delivery, repeat guard, & `MYSTIC_TICKET` replace
  mg05  Seven Island Trainer House (`Room1`): closed door without guest & corrupt-CRC `ValidateEReaderTrainer` wipe
  mg06  Seven Island E-Reader Visiting Trainer Battle (`Room2`): 3-mon selection, 0 EXP / ¥0 delta, & exact 6-mon party restore
  mg07  Six Island `Altering Cave` (`VAR_ALTERING_CAVE_WILD_SET = 0..8` + `>=9` clamp) wild species rotation
  mg08  Custom `ENIGMA_BERRY` (`SaveState.enigma_berry`): Summary `"{NAME} BERRY"` vs corrupt CRC & live battle custom HP heal
  mg09  Cerulean `House5` Berry Powder Vendor: `POWDER_JAR`, insufficient powder, 42-slot full Bag guard, & `PROTEIN`/`PP_UP` exchange
  mg10  Cerulean Berry Crush Rankings (`mode='berry'`) & Two Island Joyful Game Corner Jump/Berry-Picking boards + 4th Card Star
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from boot_intro_regression import ColdRoot, STARTUP_BIN, ensure_startup_binary
from field_moves_regression import _wait_field_effect_done
from frlg import ROOT, Game, ensure_binary, new_run_dir, require
from mystery_gift_playthrough import ENABLED, Startup, questionnaire
import playthrough_frlg as p
from save_builder import SaveBuilder, national_380_species
from sidequests import drive_interaction, talk_at, talk_npc
from trainer_tower_playthrough import save_with_menu
from ui_cards_options_regression import _close_start_to_overworld, _open_party_summary

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

# Exact BPRE `gCrc16Table` (`src/util.c`, reflected 0x8408, seed 0x1121, final bitwise NOT)
def _bpre_crc16(data: bytes) -> int:
    table = []
    for i in range(256):
        c = i
        for _ in range(8):
            c = (c >> 1) ^ 0x8408 if (c & 1) else (c >> 1)
        table.append(c & 0xFFFF)
    crc = 0x1121
    for b in data:
        high = (crc >> 8) & 0xFF
        crc ^= b
        crc = (high ^ table[crc & 0xFF]) & 0xFFFF
    return (~crc) & 0xFFFF


def _encode_gen3_ascii(text: str, length: int) -> list[int]:
    cmap = {" ": 0x00, "!": 0xAB, "?": 0xAC, ".": 0xAD, "-": 0xAE}
    for i, ch in enumerate("0123456789"):
        cmap[ch] = 0xA1 + i
    for i, ch in enumerate("ABCDEFGHIJKLMNOPQRSTUVWXYZ"):
        cmap[ch] = 0xBB + i
    for i, ch in enumerate("abcdefghijklmnopqrstuvwxyz"):
        cmap[ch] = 0xD5 + i
    out = [0xFF] * length
    for idx, ch in enumerate(text[: max(0, length - 1)]):
        out[idx] = cmap.get(ch, 0x00)
    return out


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
    work = new_run_dir("frlg-mg-")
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


@case("mg01-mart-questionnaire-unlock-and-main-menu-mystery-gift",
      "Mart Questionnaire LINK TOGETHER WITH ALL unlocks FLAG_SYS_MYSTERY_GIFT_ENABLED & Main Menu MYSTERY GIFT")
def mg01_questionnaire_and_main_menu_row():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.position("VermilionCity_Mart", 4, 5)
    g, w = _boot_builder(sb)
    try:
        # Before questionnaire: Main Menu has `menu_type == 1` (CONTINUE / NEW GAME / OPTION, no MYSTERY GIFT)
        save_with_menu(g)
        r0 = ColdRoot(w, cold_boot=False)
        try:
            r0.step(6)
            r0.tap("a", gap=2)
            r0.tap("a", gap=2)
            for _ in range(90):
                mm = r0.step(4).get("main_menu_state") or {}
                if mm.get("ready"):
                    break
            require(r0.state()["main_menu_state"]["menu_type"] == 1,
                    f"Main Menu without Mystery Gift flag must use menu_type=1: {r0.state()['main_menu_state']}")
        finally:
            r0.close()

        # Fill Questionnaire `LINK TOGETHER WITH ALL` -> sets `FLAG_SYS_MYSTERY_GIFT_ENABLED`!
        questionnaire(g)
        require(ENABLED in g.st()["flags"], f"expected {ENABLED} set after questionnaire")
        save_with_menu(g)
        g.close()
        g = None

        r1 = ColdRoot(w, cold_boot=False)
        try:
            r1.step(6)
            r1.tap("a", gap=2)
            r1.tap("a", gap=2)
            for _ in range(90):
                mm = r1.step(4).get("main_menu_state") or {}
                if mm.get("ready"):
                    break
            require(r1.state()["main_menu_state"]["menu_type"] == 2,
                    f"Main Menu with {ENABLED} must expose MYSTERY GIFT (menu_type=2): {r1.state()['main_menu_state']}")
        finally:
            r1.close("mg01")
    finally:
        _close(g, w)


@case("mg02-wonder-card-receive-view-toss-no-vs-yes-and-ereader-clear",
      "Main Menu MYSTERY GIFT: AURORATICKET receive clears ereader_trainer, Card view, & Toss NO vs YES")
def mg02_wonder_card_receive_view_and_toss():
    w = new_run_dir("frlg-mg02-")
    try:
        sb = SaveBuilder().postgame()
        sb.flag(ENABLED, True)
        sb.ereader_trainer(valid=True)
        sb.position("VermilionCity_Mart", 4, 5)
        sb.write(w / "save.json")

        st = Startup(STARTUP_BIN, w)
        try:
            st.enter_gift()
            st.receive("aurora")
            st.tap("a")  # SaveResult -> Top
            st.gift("Top")

            saved1 = json.loads((w / "save.json").read_text())
            require(all(b == 0 for b in (saved1.get("ereader_trainer") or [])),
                    "receiving a Wonder Card must zero SaveState.ereader_trainer per BPRE ClearSavedWonderCardAndRelated")
            require(saved1.get("ram_script") is not None, "AURORATICKET Wonder Card must save its RAM delivery script")

            # View Wonder Card (`Top -> A -> Card`) -> `card_window_count == 3`
            st.tap("a")
            snap_card = st.gift("Card")["mystery_gift"]["native_snapshot"]
            require(snap_card["card_window_count"] == 3, f"expected 3 Wonder Card windows: {snap_card}")

            # Card -> A -> CardOptions -> Down (`TOSS`) -> A -> DiscardConfirm -> Down (`NO`) -> A: keeps card!
            st.tap("a")
            st.gift("CardOptions")
            st.tap("down")
            st.tap("a")
            st.gift("DiscardConfirm")
            st.tap("down")  # NO
            st.tap("a")
            st.gift("CardOptions")
            st.tap("b")
            st.gift("Card")

            # Now Toss with YES + YES (`UnreceivedDiscardConfirm` since ticket not yet picked up from Deliveryman!)
            st.tap("a")
            st.gift("CardOptions")
            st.tap("down")
            st.tap("a")
            st.gift("DiscardConfirm")
            st.tap("a")  # YES #1
            st.gift("UnreceivedDiscardConfirm")
            st.tap("a")  # YES #2 -> Saving -> SaveResult
            st.gift("SaveResult")
            st.tap("a")
            st.gift("NoGift")
            st.tap("a")
            st.gift("Top")

            saved2 = json.loads((w / "save.json").read_text())
            card_id = int.from_bytes(bytes(saved2["mystery_gift"][0x1C4:0x1C6]), "little")
            require(card_id == 0, f"tossing Wonder Card must zero saved card ID: {card_id}")
        finally:
            st.close()
    finally:
        shutil.rmtree(w, ignore_errors=True)


@case("mg03-wonder-news-crc-scroll-non-tossable-and-berry-man",
      "Wonder News CRC16 validation, 16px D-pad scrolling, non-tossable options, & Cerulean Wonder News Berry Man")
def mg03_wonder_news_scroll_and_berry_man():
    w = new_run_dir("frlg-mg03-")
    try:
        sb = SaveBuilder()
        sb.flag(ENABLED, True)
        sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
        sb.position("CeruleanCity_House4", 4, 3, facing=3)

        # Build valid 876-byte `mystery_gift` bank with 10-line Wonder News + CHERI_BERRY reward (`[0x340]=1, [0x341]=1`)
        bank = [0] * 876
        for i, word in enumerate((0x0209, 0x140B, 0x1030, 0x102A)):
            bank[0x338 + 2 * i : 0x33A + 2 * i] = list(word.to_bytes(2, "little"))
        news = bytearray(444)
        news[0:2] = (1).to_bytes(2, "little")  # news id = 1
        news[2] = 0                             # sendType = 0
        news[3] = 1                             # bgType = 1
        news[4:44] = bytes(_encode_gen3_ascii("KANTO BERRY REPORT", 40))
        for row in range(10):
            news[44 + row * 40 : 44 + (row + 1) * 40] = bytes(_encode_gen3_ascii(f"NEWS LINE {row + 1} HELLO", 40))
        crc = _bpre_crc16(bytes(news))
        bank[0:4] = list(struct.pack("<I", crc))
        bank[4:0x1C0] = list(news)
        bank[0x340] = 1  # newsType=1, sent=0, count=0
        bank[0x341] = 1  # 1-based berry #1 = CHERI_BERRY
        sb.data["mystery_gift"] = bank
        sb.write(w / "save.json")

        # 1. Open `MYSTERY GIFT -> WONDER NEWS` in `Startup`, scroll Down & Up (`news_scroll_offset` 0 -> 1 -> 0)
        st = Startup(STARTUP_BIN, w)
        try:
            st.enter_gift()
            st.tap("down")  # WONDER NEWS
            st.tap("a")
            s0 = st.gift("Card")["mystery_gift"]["native_snapshot"]
            require(s0["news_scroll_offset"] == 0, f"expected initial scroll 0: {s0}")
            st.tap("down")
            st.step(16)
            s1 = st.gift("Card")["mystery_gift"]["native_snapshot"]
            require(s1["news_scroll_offset"] >= 1, f"expected Down to scroll 10-line Wonder News: {s1}")
            st.tap("up")
            st.step(16)
            s2 = st.gift("Card")["mystery_gift"]["native_snapshot"]
            require(s2["news_scroll_offset"] == 0, f"expected Up to scroll back to 0: {s2}")

            # Open Wonder News options -> verify `Down -> A` selects `CANCEL` (cannotToss = TRUE -> only RECEIVE & CANCEL!)
            st.tap("a")
            st.gift("CardOptions")
            st.tap("down")
            st.tap("a")
            st.gift("Card")
            st.tap("b")
            st.gift("Top")
        finally:
            st.close()

        # 2. Talk to `WonderNewsBerryMan` in `CeruleanCity_House4` `(5, 3)` -> awards `1x CHERI_BERRY`!
        g = Game(save_path=w / "save.json", cwd=w)
        try:
            g.wait("control_ready", 400)
            before = g.bag_count("CHERI_BERRY")
            talk_at(g, (4, 3), "right")
            require(g.bag_count("CHERI_BERRY") == before + 1,
                    f"WonderNewsBerryMan must award 1x CHERI_BERRY: {g.st()['bag']}")
        finally:
            g.close()
    finally:
        shutil.rmtree(w, ignore_errors=True)


@case("mg04-pokecenter-2f-deliveryman-full-key-pocket-aurora-and-mystic-replace",
      "Pokemon Center 2F Deliveryman: 30-slot full Key Items refusal, AURORA_TICKET delivery, repeat guard, & MYSTIC_TICKET")
def mg04_deliveryman_tickets_and_full_key_pocket():
    w = new_run_dir("frlg-mg04-")
    try:
        sb = SaveBuilder().postgame()
        sb.flag(ENABLED, True)
        sb.flag("FLAG_RECEIVED_AURORA_TICKET", False)
        sb.flag("FLAG_ENABLE_SHIP_BIRTH_ISLAND", False)
        sb.flag("FLAG_RECEIVED_MYSTIC_TICKET", False)
        sb.flag("FLAG_ENABLE_SHIP_NAVEL_ROCK", False)
        sb.position("VermilionCity_PokemonCenter_1F", 7, 4)
        sb.write(w / "save.json")

        # Receive AURORATICKET via real Main Menu Mystery Gift
        st = Startup(STARTUP_BIN, w)
        try:
            st.enter_gift()
            st.receive("aurora")
        finally:
            st.close()

        # Fill KEY_ITEMS pocket to all 30 slots (`BAG_KEYITEMS_COUNT = 30`) before claiming!
        items_db = json.loads((ROOT / "assets" / "items.json").read_text())
        key_pool = [
            r["name"] for r in items_db
            if r.get("pocket") == "KEY_ITEMS" and r["name"] not in ("AURORA_TICKET", "MYSTIC_TICKET", "TM_CASE", "BERRY_POUCH")
        ]
        saved = json.loads((w / "save.json").read_text())
        cur_keys = {k for k, q in saved["bag"]["slots"] if q > 0 and any(r["name"] == k and r.get("pocket") == "KEY_ITEMS" for r in items_db)}
        for k in key_pool:
            if len(cur_keys) >= 30:
                break
            if k not in cur_keys:
                saved["bag"]["slots"].append([k, 1])
                cur_keys.add(k)
        (w / "save.json").write_text(json.dumps(saved))

        g = Game(save_path=w / "save.json", cwd=w)
        try:
            g.wait("control_ready", 400)
            p.enter_warp(g, (1, 6), "left", expect_map="VermilionCity_PokemonCenter_2F")
            p.walk(g, 2, 6)
            p.walk(g, 2, 4)
            p.walk(g, 1, 4)
            g.face("up")
            g.tap("a", gap=2)
            drive_interaction(g)
            require(g.bag_count("AURORA_TICKET") == 0 and "FLAG_RECEIVED_AURORA_TICKET" not in g.st()["flags"],
                    "full 30-slot Key Items pocket must refuse Deliveryman without burning ticket flag")
            g.close()
            g = None

            # Remove 2 filler key items so there is space for both tickets -> claim AURORA_TICKET + repeat check!
            saved2 = json.loads((w / "save.json").read_text())
            removed = 0
            new_slots = []
            for name, qty in saved2["bag"]["slots"]:
                if removed < 2 and name in key_pool and name not in ("BICYCLE",):
                    removed += 1
                    continue
                new_slots.append([name, qty])
            saved2["bag"]["slots"] = new_slots
            (w / "save.json").write_text(json.dumps(saved2))

            g = Game(save_path=w / "save.json", cwd=w)
            g.wait("control_ready", 400)
            p.enter_warp(g, (1, 6), "left", expect_map="VermilionCity_PokemonCenter_2F")
            p.walk(g, 2, 6)
            p.walk(g, 2, 4)
            p.walk(g, 1, 4)
            g.face("up")
            g.tap("a", gap=2)
            drive_interaction(g)
            require(
                g.bag_count("AURORA_TICKET") == 1
                and "FLAG_RECEIVED_AURORA_TICKET" in g.st()["flags"]
                and "FLAG_ENABLE_SHIP_BIRTH_ISLAND" in g.st()["flags"],
                f"Deliveryman must grant AURORA_TICKET & Birth Island ship flag: {g.st()['flags']}",
            )
            # Repeat talk -> no duplicate!
            g.face("up")
            g.tap("a", gap=2)
            drive_interaction(g)
            require(g.bag_count("AURORA_TICKET") == 1, "repeat Deliveryman talk must not duplicate AURORA_TICKET")

            # Walk back downstairs & save -> replace Wonder Card with `MYSTIC_TICKET` -> claim `MYSTIC_TICKET`!
            p.enter_warp(g, (1, 6), "left", expect_map="VermilionCity_PokemonCenter_1F")
            save_with_menu(g)
            g.close()
            g = None

            st2 = Startup(STARTUP_BIN, w)
            try:
                st2.enter_gift()
                st2.receive("mystic", replace=True)
            finally:
                st2.close()

            g = Game(save_path=w / "save.json", cwd=w)
            g.wait("control_ready", 400)
            p.enter_warp(g, (1, 6), "left", expect_map="VermilionCity_PokemonCenter_2F")
            p.walk(g, 2, 6)
            p.walk(g, 2, 4)
            p.walk(g, 1, 4)
            g.face("up")
            g.tap("a", gap=2)
            drive_interaction(g)
            require(
                g.bag_count("MYSTIC_TICKET") == 1
                and "FLAG_RECEIVED_MYSTIC_TICKET" in g.st()["flags"]
                and "FLAG_ENABLE_SHIP_NAVEL_ROCK" in g.st()["flags"],
                "replacing Wonder Card with MYSTIC_TICKET must deliver Mystic Ticket & Navel Rock flag",
            )
        finally:
            if g is not None:
                if ARTIFACTS_DIR is not None:
                    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                    g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / "mg04.png").resolve()))
                g.close()
    finally:
        shutil.rmtree(w, ignore_errors=True)


@case("mg05-seven-island-trainer-house-locked-door-and-corrupt-crc-wipe",
      "Seven Island Trainer House (Room1): closed door without guest & corrupt-CRC ValidateEReaderTrainer wipe")
def mg05_ereader_house_locked_and_corrupt_crc():
    for corrupt in (False, True):
        sb = SaveBuilder().postgame()
        if corrupt:
            sb.ereader_trainer(valid=False)
        sb.position("SevenIsland", 11, 10)
        g, w = _boot_builder(sb)
        try:
            p.enter_warp(g, (11, 9), "up", expect_map="SevenIsland_House_Room1")
            breeze = _norm(talk_at(g, (4, 2), "up"))
            require("slight breeze" in breeze.lower(), f"expected locked box breeze text (corrupt={corrupt}): {breeze!r}")
            old_woman = _norm(talk_npc(g, "OldWoman"))
            require("when i was younger" in old_woman.lower() or "battles" in old_woman.lower(),
                    f"expected idle Old Woman text when door locked: {old_woman!r}")
            if corrupt:
                g.save()
                saved = json.loads(g.save_path.read_text())
                require(all(b == 0 for b in (saved.get("ereader_trainer") or [])),
                        "ValidateEReaderTrainer must wipe corrupt 188-byte ereader_trainer buffer")
        finally:
            _close(g, w, "mg05" if corrupt else None)


@case("mg06-seven-island-ereader-visiting-trainer-battle-zero-exp-money-and-party-restore",
      "Seven Island E-Reader Visiting Trainer Battle: 3-mon pick, 0 EXP / 0 money delta, & exact party restore")
def mg06_ereader_visiting_trainer_battle():
    sb = SaveBuilder().postgame(team=[])
    sb.money(4321)
    sb.party_add("ZAPDOS", 70, hp=120, held_item="ORAN_BERRY", moves=["THUNDERBOLT", "DRILL_PECK"])
    sb.party_add("LAPRAS", 60, hp=95, moves=["SURF", "ICE_BEAM"])
    sb.party_add("JOLTEON", 55, moves=["THUNDERBOLT", "QUICK_ATTACK"])
    sb.party_add("RATTATA", 10, hp=0, moves=["TACKLE"])
    sb.ereader_trainer(rows=((129, 5, 150), (129, 5, 150), (129, 5, 150)), valid=True)
    sb.position("SevenIsland", 11, 10)
    g, w = _boot_builder(sb)
    try:
        before_party = [(m["sp"], m["hp"], m["item"]) for m in g.st()["party"]]
        before_exp = [m["exp"] for m in g.st()["party_ot"]]

        p.enter_warp(g, (11, 9), "up", expect_map="SevenIsland_House_Room1")
        p.walk(g, 4, 3)
        g.face("up")
        g.tap("a", gap=4)

        # Drive YES challenge -> ChooseHalfPartyForBattle -> YES save -> Room2 battle -> Room1 Bravo!
        entered = 0
        fought = False
        for _ in range(2200):
            st = g.st()
            if (
                fought
                and st["map"] == "SevenIsland_House_Room1"
                and len(st.get("party") or []) == len(before_party)
                and st["mode"] == "overworld"
                and not st.get("locked")
                and not st.get("script")
            ):
                break
            pc_choose = st.get("party_choose_native") or {}
            if pc_choose.get("ready"):
                if entered < 3:
                    slot = int(pc_choose.get("slot", 0))
                    if pc_choose.get("actions"):
                        g.tap("a", gap=4)  # ENTER
                        entered += 1
                    elif slot == entered:
                        g.tap("a", gap=4)
                    else:
                        g.tap("right" if slot == 0 and entered > 0 else "down", gap=4)
                else:
                    if int(pc_choose.get("slot", 0)) != 6:
                        g.tap("start", gap=4)
                    else:
                        g.tap("a", gap=6)
                continue
            if g.in_battle_chain(st):
                fought = True
                b = st.get("battle") or {}
                if b.get("phase") == "menu":
                    g.battle_action("FIGHT")
                    g.battle_move_to(0)
                    g.tap("a", gap=2)
                elif b.get("phase") == "switch":
                    g.tap("b", gap=4)
                else:
                    g.tap("a", gap=3)
                continue
            g.tap("a", gap=3)

        require(fought, "must have fought E-Reader Visiting Trainer in Room2")
        after_party = [(m["sp"], m["hp"], m["item"]) for m in g.st()["party"]]
        after_exp = [m["exp"] for m in g.st()["party_ot"]]
        require(after_party == before_party, f"E-Reader battle must restore exact pre-battle 4-mon party: {after_party} != {before_party}")
        require(after_exp == before_exp, f"E-Reader battle must grant 0 EXP: {after_exp} != {before_exp}")
        require(g.st()["money"] == 4321, f"E-Reader battle must grant ¥0 prize money: {g.st()['money']}")
    finally:
        _close(g, w, "mg06")


@case("mg07-six-island-altering-cave-nine-table-rotation-and-clamp",
      "Six Island Altering Cave (VAR_ALTERING_CAVE_WILD_SET = 0..8 + >=9 clamp) wild species rotation")
def mg07_altering_cave_rotation():
    expected = (
        (0, "ZUBAT"),
        (1, "MAREEP"),
        (3, "HOUNDOUR"),
        (8, "SMEARGLE"),
        (9, "ZUBAT"),  # >= 9 clamps back to table 0 (ZUBAT)
    )
    sb = SaveBuilder().postgame(team=[])
    sb.party_add("VENUSAUR", 70, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    sb.position("SixIsland_AlteringCave", 18, 20)
    g, w = _boot_builder(sb, automatic_repels=False)
    try:
        for set_id, want_species in expected:
            g.cmd(cmd="set_var", name="VAR_ALTERING_CAVE_WILD_SET", value=set_id)
            p.pick_field_move(g, "SWEET_SCENT", slot=0)
            st = _wait_field_effect_done(g, tries=500, min_frames=220)
            require(g.in_battle_chain(st), f"SWEET_SCENT in Altering Cave must trigger battle for set {set_id}")
            g.wait("battle", 600)
            foe = g.battle_state()["foe"]
            require(foe == want_species, f"Altering Cave set {set_id} must spawn {want_species}, got {foe}")
            g.battle_action("RUN")
            for _ in range(240):
                if not g.in_battle_chain():
                    break
                g.tap("a", gap=3)
            g.wait("control_ready", 400)
    finally:
        _close(g, w, "mg07")


@case("mg08-enigma-berry-crc-summary-bag-display-and-live-battle-hold-effects",
      "Custom ENIGMA_BERRY: Summary '{NAME} BERRY' vs corrupt CRC & live battle custom 45-HP pinch heal")
def mg08_enigma_berry_display_and_battle():
    # 1. Valid custom ENIGMA_BERRY ("NUTPEA", hold_effect=1 Restore HP, hold_effect_param=45)
    sb1 = SaveBuilder()
    sb1.enigma_berry("NUTPEA", hold_effect=1, hold_effect_param=45, valid=True)
    sb1.party_add("SNORLAX", 50, hp=60, held_item="ENIGMA_BERRY", moves=["SPLASH", "TACKLE"])
    sb1.position("Route1", 12, 20)
    g1, w1 = _boot_builder(sb1, automatic_repels=False)
    try:
        max_hp = g1.st()["party"][0]["max"]
        require(60 * 2 <= max_hp, f"60 HP must be <= 50% of Snorlax max_hp ({max_hp})")
        _open_party_summary(g1, slot=0)
        require(g1.st()["summary_item"] == "NUTPEA BERRY",
                f"Summary must display custom 'NUTPEA BERRY', got {g1.st()['summary_item']!r}")
        _close_start_to_overworld(g1)

        # Trigger wild battle -> end of turn 1 (SPLASH) consumes NUTPEA BERRY for +45 HP (60 -> ~105, minus <=5 Pidgey scratch -> >= 98 HP, whereas Oran +10 would be <= 70!)
        from scenarios import _step_into_route1_wild_battle
        _step_into_route1_wild_battle(g1)
        g1.battle_action("FIGHT")
        for _ in range(90):
            if (g1.battle_state() or {}).get("phase") == "moves":
                break
            g1.tap("a", gap=2)
        g1.tap("a", gap=4)  # SPLASH
        for _ in range(240):
            if (g1.battle_state() or {}).get("phase") == "menu":
                break
            g1.tap("a", gap=3)
        hp_after = g1.battle_state()["hp"]
        require(hp_after >= 95, f"NUTPEA BERRY (param=45) must heal +45 HP from 60, got {hp_after}")
        g1.battle_action("RUN")
        for _ in range(240):
            if not g1.in_battle_chain():
                break
            g1.tap("a", gap=3)
        g1.wait("control_ready", 400)
        require(g1.st()["party"][0]["item"] is None, "consumed NUTPEA BERRY must clear held_item")
    finally:
        _close(g1, w1)

    # 2. Corrupt-CRC ENIGMA_BERRY falls back to `"ENIGMA BERRY"` in Summary!
    sb2 = SaveBuilder()
    sb2.enigma_berry("NUTPEA", hold_effect=1, hold_effect_param=45, valid=False)
    sb2.party_add("SNORLAX", 50, hp=60, held_item="ENIGMA_BERRY", moves=["SPLASH"])
    sb2.position("PalletTown", 6, 8)
    g2, w2 = _boot_builder(sb2)
    try:
        _open_party_summary(g2, slot=0)
        require(g2.st()["summary_item"] == "ENIGMA BERRY",
                f"corrupt-CRC EnigmaBerry must fall back to 'ENIGMA BERRY', got {g2.st()['summary_item']!r}")
        _close_start_to_overworld(g2)
    finally:
        _close(g2, w2, "mg08")


@case("mg09-cerulean-berry-powder-jar-insufficient-full-bag-and-exchange",
      "Cerulean House5 Berry Powder Vendor: POWDER_JAR, insufficient powder, 42-slot full Bag guard, & PROTEIN/PP_UP")
def mg09_berry_powder_vendor():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_GOT_BERRY_POUCH", True)
    sb.give_item("ORAN_BERRY", 1)
    sb.data["berry_powder"] = 500
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.position("CeruleanCity_House5", 7, 5, facing=1)
    g, w = _boot_builder(sb)
    try:
        # 1. First talk -> YES -> awards `POWDER_JAR` (`FLAG_GOT_POWDER_JAR`)
        talk_at(g, (7, 5), "up", yes_no_answers=[True])
        require(g.bag_count("POWDER_JAR") == 1 and "FLAG_GOT_POWDER_JAR" in g.st()["flags"],
                f"BerryPowderMan must award POWDER_JAR: {g.st()['bag']}")

        def _open_powder_list():
            g.face("up")
            g.tap("a", gap=2)
            for _ in range(180):
                inter = g.st().get("field_interaction") or {}
                if inter.get("overlay") == "list_menu":
                    return
                g.tap("a", gap=3)
            raise AssertionError(f"Berry Powder list_menu never opened: {g.st()}")

        # 2. Insufficient powder (`500 < 1000` for row 4 `PROTEIN`): deducts 0 powder!
        _open_powder_list()
        for _ in range(4):
            g.tap("down", gap=3)
        g.tap("a", gap=4)  # PROTEIN (1000) -> YES
        for _ in range(90):
            inter = g.st().get("field_interaction") or {}
            if inter.get("overlay") == "list_menu":
                break
            g.tap("a", gap=3)
        g.tap("b", gap=4)
        drive_interaction(g)
        require(g.st()["berry_powder"] == 500 and g.bag_count("PROTEIN") == 0,
                f"insufficient powder must deduct 0: powder={g.st()['berry_powder']}")

        # 3. Full 42-slot ITEMS pocket guard + valid `PROTEIN` (1000) & `PP_UP` (3000) exchange!
        g.save()
        saved = json.loads(g.save_path.read_text())
        saved["berry_powder"] = 4200
        items_db = json.loads((ROOT / "assets" / "items.json").read_text())
        item_pool = [
            r["name"] for r in items_db
            if r.get("pocket") == "ITEMS" and r["name"] not in ("PROTEIN", "PP_UP")
        ]
        saved["bag"]["slots"] = [[k, 1] for k in item_pool[:42]] + [["BERRY_POUCH", 1], ["POWDER_JAR", 1]]
        g.close()
        (w / "save.json").write_text(json.dumps(saved))
        g = Game(save_path=w / "save.json", cwd=w)
        g.wait("control_ready", 400)

        _open_powder_list()
        for _ in range(4):
            g.tap("down", gap=3)
        g.tap("a", gap=4)
        drive_interaction(g, yes_no_answers=[True])
        require(g.st()["berry_powder"] == 4200 and g.bag_count("PROTEIN") == 0,
                f"full 42-slot ITEMS pocket must not deduct berry_powder: {g.st()['berry_powder']}")

        # Free 2 slots, then exchange `PROTEIN` (row 4, -1000) + `PP_UP` (row 10, -3000) -> `berry_powder == 200`!
        g.save()
        saved2 = json.loads(g.save_path.read_text())
        saved2["bag"]["slots"] = saved2["bag"]["slots"][2:]
        g.close()
        (w / "save.json").write_text(json.dumps(saved2))
        g = Game(save_path=w / "save.json", cwd=w)
        g.wait("control_ready", 400)

        _open_powder_list()
        for _ in range(4):
            g.tap("down", gap=3)
        g.tap("a", gap=4)  # PROTEIN (1000) -> YES -> trade more? YES -> row 10 PP_UP (3000) -> YES -> trade more? NO!
        drive_interaction(g, yes_no_answers=[True, False])
        require(g.st()["berry_powder"] == 3200 and g.bag_count("PROTEIN") == 1,
                f"PROTEIN exchange failed: powder={g.st()['berry_powder']} bag={g.bag_count('PROTEIN')}")

        _open_powder_list()
        for _ in range(10):
            g.tap("down", gap=3)
        g.tap("a", gap=4)  # PP_UP (3000)
        drive_interaction(g, yes_no_answers=[True, False])
        require(g.st()["berry_powder"] == 200 and g.bag_count("PP_UP") == 1,
                f"PP_UP exchange failed: powder={g.st()['berry_powder']} bag={g.bag_count('PP_UP')}")
    finally:
        _close(g, w, "mg09")


@case("mg10-berry-crush-rankings-and-joyful-game-corner-record-boards",
      "Cerulean Berry Crush Rankings & Two Island Joyful Game Corner Jump/Berry-Picking boards + 4th Trainer Card Star")
def mg10_rankings_boards_and_fourth_star():
    sb = SaveBuilder().postgame()
    sb.dex_national_complete()
    sb.data["game_stats"] = [
        ["GAME_STAT_ENTERED_HOF", 1],
        ["GAME_STAT_FIRST_HOF_PLAY_TIME", (12 << 16) | (34 << 8) | 56],
    ]
    sb.data["berry_pressing_speeds"] = [2560, 3072, 3584, 4096]
    sb.data["pokemon_jump_best"] = 230
    sb.data["berry_picking_best"] = 240
    sb.data["game_corner_scores"] = {
        "jump_score": 15000,
        "excellents_in_row": 25,
        "picking_score": 28000,
        "berries_in_row": 42,
    }
    sb.var("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 4)
    sb.position("CeruleanCity_House5", 3, 2, facing=1)
    g, w = _boot_builder(sb)
    try:
        require(g.st()["trainer_card_stars"] == 4,
                f"HoF + 380 National Dex + Jump>=200 + BerryPick>=200 must award all 4 Trainer Card stars: {g.st()['trainer_card_stars']}")

        # 1. Cerulean Berry Crush Rankings sign at `(3, 1)` -> `mode == "berry"`
        g.face("up")
        g.tap("a", gap=4)
        for _ in range(60):
            if g.st()["mode"] == "berry":
                break
            g.tap("a", gap=4)
        require(g.st()["mode"] == "berry", f"expected Berry Crush rankings screen (mode='berry'), got {g.st()['mode']}")
        for _ in range(60):
            if g.st()["mode"] == "overworld" and not g.st().get("locked"):
                break
            g.tap("b", gap=4)

        # 2. Two Island Joyful Game Corner Pokémon Jump `(1, 1)` & Dodrio Berry-Picking `(0, 1)` boards!
        g.cmd(cmd="warp", map="TwoIsland_JoyfulGameCorner", x=1, y=2)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("up")
        g.tap("a", gap=4)
        saw_jump = False
        for _ in range(60):
            ov = (g.st().get("field_interaction") or {}).get("overlay")
            if ov == "pokemon_jump_records":
                saw_jump = True
                break
            g.step(2)
        require(saw_jump, f"expected pokemon_jump_records overlay: {g.st().get('field_interaction')}")
        for _ in range(80):
            st_j = g.st()
            if not (st_j.get("field_interaction") or {}).get("overlay") and not st_j.get("script") and not st_j.get("locked"):
                break
            g.tap("b", gap=4)

        p.walk(g, 0, 2, tries=20)
        g.face("up")
        g.tap("a", gap=4)
        saw_berry = False
        for _ in range(60):
            ov = (g.st().get("field_interaction") or {}).get("overlay")
            if ov == "dodrio_berry_picking_records":
                saw_berry = True
                break
            g.step(2)
        require(saw_berry, f"expected dodrio_berry_picking_records overlay: {g.st().get('field_interaction')}")
        for _ in range(80):
            st_b = g.st()
            if not (st_b.get("field_interaction") or {}).get("overlay") and not st_b.get("script") and not st_b.get("locked"):
                break
            g.tap("b", gap=4)
    finally:
        _close(g, w, "mg10")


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
    print(f"\nMYSTERY_EREADER_BERRY {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Mystery Gift, E-Reader & Enigma Berry cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. mg01,mg10)")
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
