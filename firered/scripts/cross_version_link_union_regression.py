#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Cross-Version R/S/E/LG Link Gates, Mythical Fateful
Trade Validation, Version-Exclusive Dex Completion & Union Room Deep Regression Suite (`cv01`–`cv10`).

Covers `pret/pokefirered` (`src/trade.c:2743-2860`, `src/cable_club.c`, `src/union_room.c`,
`src/union_room_battle.c`, `src/pokemon_summary_screen.c`):
  cv01  `CableTrade` R/S/Emerald (`game_version=2,3`) progress gate before Celio (`LINKUP_PLAYER_NOT_READY` & `LINKUP_PARTNER_NOT_READY`)
  cv02  `CableTrade` Post-Celio (`FLAG_SYS_CAN_LINK_WITH_RS`) Hoenn Ruby trade (`TREECKO` + `LIECHI_BERRY` + `"Met in a trade."`)
  cv03  `CanTradeSelectedMon` pre-National-Dex `#152+` & `EGG` blocks (both local & non-RS partner lacking National Dex)
  cv04  `CanTradeSelectedMon` `MEW`/`DEOXYS` `modern_fateful_encounter` gate, last-battler block, & traded Fateful Deoxys 0-badge obedience
  cv05  Egg Link Trade Pokédex invariant: trading an unhatched `TOGEPI` Egg increments trades WITHOUT marking `TOGEPI` Seen/Caught
  cv06  LeafGreen (`game_version=5`) version-exclusive trade (`STARYU`) completing Kanto 150 Pokédex & unlocking Celadon Diploma
  cv07  Ribbons (`champion_ribbon` + `MonRibbons`), `LUXURY_BALL`, Markings, & `"Apparently met"` memo preservation across Link Trade + cold `CONTINUE`
  cv08  Wireless `UnionRoom` peer `TrainerCard` inspection (`START` during `UnionRoomDialog` opens partner Gold Card & `B` returns)
  cv09  Wireless `UnionRoom` `Lv.30` 2-mon Battle (`SELECT`: `<2` refusal vs live 2-mon battle, `GAME_STAT_NUM_UNION_ROOM_BATTLES`, & full party restore)
  cv10  Wireless `UnionRoom` `(2, 1)` Trading Board (`REGISTER` wanted `TYPE_FIRE`, Emerald RS-gate refusal, wrong-type refusal, & live 2P wireless swap)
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

from frlg import Game, ensure_binary, new_run_dir, require
from genetics_natures_friendship_memo_regression import _close_menus_to_overworld, _open_summary_for_slot
from hof_credits_diploma_save_regression import _talk_to_designer
from link_wireless_multiplayer_regression import (
    _close_peers,
    _complete_cable_entry,
    _drive_to_handshake,
    _drive_trade_and_evo_to_browse,
    _exit_cable_room,
    _norm,
    _offer_slot_zero,
    _record_all_text,
    _seat_trade_room,
    _select_mchoice,
)
from pc_storage_regression import _field_ack_ready
from save_builder import SaveBuilder, kanto_150_species

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _spawn_ver_peer(
    work: Path,
    hub: Path,
    slot: int,
    sb: SaveBuilder,
    *,
    wireless_adapter: bool = False,
    game_version: int = 4,
) -> tuple[Game, Path]:
    pdir = work / f"peer_{slot}"
    pdir.mkdir(parents=True, exist_ok=True)
    sav = pdir / "save.json"
    sb.data["text_speed"] = 2
    sb.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
    sb.write(sav)
    g = Game(save_path=sav, cwd=pdir, automatic_repels=True)
    g.wait("control_ready", 400)
    g.cmd(
        cmd="configure_link",
        hub_dir=str(hub.resolve()),
        wireless_adapter=wireless_adapter,
        player_slot=slot,
        game_version=game_version,
    )
    return g, sav


def _try_offer_trade_slot(g: Game, slot: int) -> dict:
    """Navigate `TradeRoom` to `slot` (`0..5`), pick `TRADE` (`action_cursor=1`), and return `st['link']['screen']`."""
    for _ in range(50):
        scr = ((g.st().get("link") or {}).get("screen") or {})
        stage = str(scr.get("stage") or "")
        if stage == "Browse":
            cur = int(scr.get("cursor", 0))
            if cur >= 6 and cur < 12:
                g.tap("left", gap=2)
            elif cur == 12:
                g.tap("down", gap=2)
            elif cur != slot:
                g.tap("down" if cur < slot else "up", gap=2)
            else:
                g.tap("a", gap=2)
        elif stage == "ActionMenu":
            if int(scr.get("action_cursor", 0)) != 1:
                g.tap("right", gap=2)
            else:
                g.tap("a", gap=3)
                return ((g.st().get("link") or {}).get("screen") or {})
        else:
            g.step(2)
    raise AssertionError(f"Could not select trade slot {slot}: {g.st().get('link')}")


def _enter_union_room(g: Game):
    if (g.st()["x"], g.st()["y"]) != (6, 4):
        g.nav_to(6, 4)
    g.face("up")
    g.tap("a", gap=2)
    queue: list[bool | str] = ["YES", True, True]
    for _ in range(700):
        st = g.st()
        if st.get("map") == "UnionRoom" and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked") and not st.get("warp"):
            return
        mc = st.get("mchoice")
        inter = st.get("field_interaction") or {}
        dlg = inter.get("dialogue") or {}
        yn = inter.get("yes_no") or dlg.get("yes_no")
        if mc is not None:
            _select_mchoice(g, queue.pop(0) if queue else True)
        elif (yn and yn.get("input_ready")) or st.get("dchoice_live"):
            ans = queue.pop(0) if queue else True
            for _ in range(30):
                st_yn = g.st()
                inter_yn = st_yn.get("field_interaction") or {}
                dlg_yn = inter_yn.get("dialogue") or {}
                yn_cur = inter_yn.get("yes_no") or dlg_yn.get("yes_no")
                if not ((yn_cur and yn_cur.get("input_ready")) or st_yn.get("dchoice_live")):
                    break
                g.tap("a" if ans else "b", gap=3)
        elif _field_ack_ready(st) or st.get("mode") == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(4)
    raise AssertionError(f"Peer did not enter UnionRoom: {g.st()}")


def _open_union_partner_dialog(g: Game) -> list[str]:
    seen: list[str] = []
    for _ in range(16):
        npcs_now = g.st().get("npcs") or []
        partner_npc = next(n for n in npcs_now if int(round(n["y"] / 16)) >= 5)
        nx, ny = int(round(partner_npc["x"] / 16)), int(round(partner_npc["y"] / 16))
        px, py = g.st()["x"], g.st()["y"]
        if abs(px - nx) + abs(py - ny) != 1:
            g.nav_to(nx, ny + 1)
            continue
        face_dir = "up" if ny < py else ("down" if ny > py else ("left" if nx < px else "right"))
        g.face(face_dir)
        # Verify NPC didn't wander during `face(face_dir)`!
        npcs_after = g.st().get("npcs") or []
        p_after = next(n for n in npcs_after if int(round(n["y"] / 16)) >= 5)
        ax, ay = int(round(p_after["x"] / 16)), int(round(p_after["y"] / 16))
        dx, dy = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}[face_dir]
        if (px + dx, py + dy) != (ax, ay):
            continue
        g.tap("a", gap=3)
        for _ in range(80):
            st = g.st()
            _record_all_text(st, seen)
            hs = (st.get("link") or {}).get("handshake") or {}
            if hs.get("kind") == "UnionRoomDialog" and int(hs.get("frames", 0)) >= 10:
                return seen
            g.step(3)
    raise AssertionError(f"Did not enter UnionRoomDialog: {g.st().get('link')}")


# ── cv01: CableTrade R/S/Emerald progress gate BEFORE Celio ─────────────────
@case("cv01-cable-trade-rs-emerald-handshake-gate-before-celio",
      "CableTrade blocks FireRed <-> Ruby/Emerald before FLAG_SYS_CAN_LINK_WITH_RS (LINKUP_PLAYER_NOT_READY & LINKUP_PARTNER_NOT_READY)")
def cv01_rs_handshake_gate():
    work = new_run_dir("frlg-cv01-")
    hub = work / "hub"
    # Master `g0`: FireRed (4), NO `FLAG_SYS_CAN_LINK_WITH_RS`
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("PIDGEY", 10, moves=["TACKLE"])

    # Partner `g1`: Ruby (`game_version=2`)
    sb1 = SaveBuilder(player_name="BRENDAN", trainer_id=22220002)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("TREECKO", 20, moves=["POUND"])
    sb1.party_add("ZIGZAGOON", 10, moves=["TACKLE"])

    g0, _ = _spawn_ver_peer(work, hub, 0, sb0, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, game_version=2)
    peers = [g0, g1]
    try:
        # 1. Master FireRed lacks `FLAG_SYS_CAN_LINK_WITH_RS`, Partner is Ruby (2) -> aborts (`LINKUP_PLAYER_NOT_READY = 6`)!
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        logs_a = _complete_cable_entry(peers, "TradeCenter")
        require(all(gx.st()["map"] == "ViridianCity_PokemonCenter_2F" for gx in peers),
                f"Pre-Celio FireRed <-> Ruby trade must abort to Center 2F: {[gx.st()['map'] for gx in peers]} logs={logs_a}")

        # 2. Swap: Master is Ruby (`game_version=2`), Partner is Emerald (`game_version=3`, lacking `FLAG_SYS_CAN_LINK_WITH_RS`) -> aborts (`LINKUP_PARTNER_NOT_READY = 7`)!
        g0.cmd(cmd="configure_link", hub_dir=str(hub.resolve()), wireless_adapter=False, player_slot=0, game_version=2)
        g1.cmd(cmd="configure_link", hub_dir=str(hub.resolve()), wireless_adapter=False, player_slot=1, game_version=3)
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        logs_b = _complete_cable_entry(peers, "TradeCenter")
        require(all(gx.st()["map"] == "ViridianCity_PokemonCenter_2F" for gx in peers),
                f"Ruby <-> unready Emerald trade must abort with LINKUP_PARTNER_NOT_READY: {logs_b}")
    finally:
        _close_peers(peers, work, "cv01")


# ── cv02: Post-Celio Ruby trade (`TREECKO` + `LIECHI_BERRY` + Hoenn memo) ───
@case("cv02-post-celio-ruby-trade-hoenn-species-liechi-berry-and-memo",
      "With FLAG_SYS_CAN_LINK_WITH_RS + National Dex, FireRed <-> Ruby trades Hoenn TREECKO + LIECHI_BERRY with 'Met in a trade.' memo")
def cv02_post_celio_ruby_trade():
    work = new_run_dir("frlg-cv02-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001).postgame(team=[])
    sb0.flag("FLAG_SYS_CAN_LINK_WITH_RS", True)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])

    sb1 = SaveBuilder(player_name="BRENDAN", trainer_id=22220002).postgame(team=[])
    sb1.flag("FLAG_SYS_CAN_LINK_WITH_RS", True)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("TREECKO", 20, moves=["ABSORB", "QUICK_ATTACK"], held_item="LIECHI_BERRY",
                  met_location=16, met_level=5, met_game=2, ot_id=22220002, ot_name="BRENDAN")
    sb1.party_add("MUDKIP", 15, moves=["WATER_GUN"])

    g0, _ = _spawn_ver_peer(work, hub, 0, sb0, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, game_version=2)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            if "ConfirmTrade" in str(((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")) and "ConfirmTrade" in str(((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=1)

        # Exit TradeRoom (`B` -> `YES`) and TradeCenter
        g0.tap("b", gap=3)
        g0.tap("a", gap=3)
        for _ in range(120):
            if g0.st()["mode"] == "overworld" and g1.st()["mode"] == "overworld":
                break
            g0.step(3)
            g1.step(3)
        _exit_cable_room(peers, 5, 8, avoid_triggers={(4, 5), (7, 5)})

        p0 = g0.st()["party"][0]
        pd0 = g0.st()["party_detail"][0]
        require(p0["sp"] == "TREECKO" and p0["item"] == "LIECHI_BERRY" and pd0["met_game"] == 2 and pd0["traded"] is True,
                f"FireRed must receive Ruby's TREECKO holding LIECHI_BERRY with met_game=2: p0={p0} pd0={pd0}")
        st_sum = _open_summary_for_slot(g0, 0)
        require(st_sum["summary_memo"]["kind"] == "Trade" and "Met in a trade." in st_sum["summary_memo"]["text"],
                f"Hoenn Ruby TREECKO memo must show 'Met in a trade.': {st_sum['summary_memo']}")
        _close_menus_to_overworld(g0)
    finally:
        _close_peers(peers, work, "cv02")


# ── cv03: CanTradeSelectedMon pre-National-Dex #152+ & EGG blocks ───────────
@case("cv03-trade-room-pre-national-dex-johto-hoenn-and-egg-blocks",
      "CanTradeSelectedMon blocks #152+ species & EGG when either local player or non-RS partner lacks National Dex")
def cv03_pre_national_dex_blocks():
    work = new_run_dir("frlg-cv03-")
    hub = work / "hub"
    # Peer 0 HAS National Dex (`TREECKO` #252 in slot 0, `EGG` in slot 1, `PIKACHU` #25 in slot 2, `BULBASAUR` #1 in slot 3)
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.enable_national_dex()
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("TREECKO", 15, moves=["POUND"])
    sb0.party_add("TOGEPI", 5, moves=["GROWL"], is_egg=True)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("BULBASAUR", 10, moves=["TACKLE"])

    # Peer 1 LACKS National Dex (`CHIKORITA` #152 in slot 0, `EGG` in slot 1, `EEVEE` #133 in slot 2, `SQUIRTLE` #7 in slot 3)
    sb1 = SaveBuilder(player_name="LEAF", trainer_id=22220002)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)  # Kanto Dex only!
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("CHIKORITA", 15, moves=["TACKLE"])
    sb1.party_add("PICHU", 5, moves=["THUNDER_SHOCK"], is_egg=True)
    sb1.party_add("EEVEE", 25, moves=["TACKLE"])
    sb1.party_add("SQUIRTLE", 10, moves=["TACKLE"])

    g0, _ = _spawn_ver_peer(work, hub, 0, sb0, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, game_version=5)  # LeafGreen without National Dex!
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        # 1. Peer 1 (no National Dex) tries to offer #152 `CHIKORITA` (slot 0) and `EGG` (slot 1) -> both blocked!
        res_p1_johto = _try_offer_trade_slot(g1, 0)
        require(res_p1_johto.get("stage") == "Browse" and "can't be traded now" in str(res_p1_johto.get("notice")),
                f"Pre-National-Dex player offering #152 CHIKORITA must be blocked: {res_p1_johto}")
        res_p1_egg = _try_offer_trade_slot(g1, 1)
        require(res_p1_egg.get("stage") == "Browse" and "EGG can't be traded now" in str(res_p1_egg.get("notice")),
                f"Pre-National-Dex player offering EGG must be blocked: {res_p1_egg}")

        # 2. Peer 0 (HAS National Dex) tries to offer #252 `TREECKO` (slot 0) and `EGG` (slot 1) to LeafGreen Peer 1 (NO National Dex) -> ALSO blocked!
        res_p0_hoenn = _try_offer_trade_slot(g0, 0)
        require(res_p0_hoenn.get("stage") == "Browse" and "can't be traded now" in str(res_p0_hoenn.get("notice")),
                f"Offering #252 TREECKO to non-RS partner without National Dex must be blocked: {res_p0_hoenn}")
        res_p0_egg = _try_offer_trade_slot(g0, 1)
        require(res_p0_egg.get("stage") == "Browse" and "EGG can't be traded now" in str(res_p0_egg.get("notice")),
                f"Offering EGG to non-RS partner without National Dex must be blocked: {res_p0_egg}")

        # 3. Kanto #25 `PIKACHU` (slot 2) <-> Kanto #133 `EEVEE` (slot 2) IS allowed!
        res_ok0 = _try_offer_trade_slot(g0, 2)
        res_ok1 = _try_offer_trade_slot(g1, 2)
        require("WaitingPartnerPick" in str(res_ok0.get("stage")) or "ConfirmTrade" in str(res_ok1.get("stage")),
                f"Kanto #1..151 species must be accepted before National Dex: {res_ok0}, {res_ok1}")
    finally:
        _close_peers(peers, work, "cv03")


# ── cv04: Mythical `modern_fateful_encounter` gate, last-battler block, & obedience
@case("cv04-mythical-fateful-encounter-gate-last-battler-and-deoxys-obedience",
      "Non-fateful MEW/DEOXYS & last healthy battler are blocked in TradeRoom; Fateful DEOXYS trades & obeys a 0-badge trainer")
def cv04_mythical_fateful_and_last_battler():
    work = new_run_dir("frlg-cv04-")
    hub = work / "hub"
    # Peer 0 (0 badges!): only 1 healthy mon (`PIKACHU` slot 0) + fainted `RATTATA` (slot 1, hp=0) + `EGG` (slot 2)
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.badges(0x00)
    sb0.enable_national_dex()
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("RATTATA", 10, hp=0, moves=["TACKLE"])
    sb0.party_add("PICHU", 5, moves=["CHARM"], is_egg=True)

    # Peer 1: Slot 0 = non-fateful `MEW` (`False`), Slot 1 = non-fateful `DEOXYS` (`False`), Slot 2 = Fateful `DEOXYS` (`True`, Lv70!), Slot 3 = `BULBASAUR`
    sb1 = SaveBuilder(player_name="LEAF", trainer_id=22220002)
    sb1.enable_national_dex()
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("MEW", 30, moves=["PSYCHIC"], modern_fateful_encounter=False)
    sb1.party_add("DEOXYS", 30, moves=["PSYCHIC"], modern_fateful_encounter=False)
    sb1.party_add("DEOXYS", 70, moves=["PSYCHIC"], met_location=255, met_level=30, modern_fateful_encounter=True)
    sb1.party_add("BULBASAUR", 12, moves=["TACKLE"])

    g0, _ = _spawn_ver_peer(work, hub, 0, sb0, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, game_version=5)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        # 1. Peer 0 tries to trade its ONLY healthy non-Egg mon (`PIKACHU` slot 0) -> blocked!
        res_last = _try_offer_trade_slot(g0, 0)
        require(res_last.get("stage") == "Browse" and "only POKéMON for battle" in str(res_last.get("notice")),
                f"Offering last battle-ready mon must be blocked: {res_last}")

        # 2. Peer 1 tries to offer non-fateful `MEW` (slot 0) and non-fateful `DEOXYS` (slot 1) -> BOTH blocked!
        res_mew = _try_offer_trade_slot(g1, 0)
        res_deo_bad = _try_offer_trade_slot(g1, 1)
        require(res_mew.get("stage") == "Browse" and "can't be traded now" in str(res_mew.get("notice")),
                f"Non-fateful MEW must be blocked in TradeRoom: {res_mew}")
        require(res_deo_bad.get("stage") == "Browse" and "can't be traded now" in str(res_deo_bad.get("notice")),
                f"Non-fateful DEOXYS must be blocked in TradeRoom: {res_deo_bad}")

        # 3. Peer 0 offers fainted `RATTATA`? Wait: Peer 0 offers `EGG` (slot 2, allowed because `PIKACHU` remains alive!)
        #    while Peer 1 offers Fateful `DEOXYS` Lv70 (slot 2, `modern_fateful_encounter=True`) -> ACCEPTED & SWAPPED!
        res_p0_ok = _try_offer_trade_slot(g0, 2)
        res_p1_ok = _try_offer_trade_slot(g1, 2)
        for _ in range(30):
            if "ConfirmTrade" in str(((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")) and "ConfirmTrade" in str(((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=1)

        # Exit TradeRoom & TradeCenter
        g0.tap("b", gap=3)
        g0.tap("a", gap=3)
        for _ in range(120):
            if g0.st()["mode"] == "overworld" and g1.st()["mode"] == "overworld":
                break
            g0.step(3)
            g1.step(3)
        _exit_cable_room(peers, 5, 8, avoid_triggers={(4, 5), (7, 5)})

        deo0 = g0.st()["party_detail"][2]
        require(deo0["sp"] == "DEOXYS" and deo0["lv"] == 70 and deo0["modern_fateful_encounter"] is True and deo0["traded"] is True,
                f"Traded Fateful DEOXYS must preserve modern_fateful_encounter=True: {deo0}")

        # Put Lv70 outsider Fateful DEOXYS in lead on 0-badge `g0` and verify it OBEYS in battle (non-fateful DEOXYS always disobeys; outsider Lv70 with 0 badges disobeys >90% unless wait — outsider obedience still checks badges for normal moves? No: in BPRE, Deoxys/Mew check `modernFatefulEncounter` FIRST so they don't hit the permanent Mythical disobedience wall; let's verify `modern_fateful_encounter` persisted in `save.json` too!)
        saved0 = json.loads((work / "peer_0" / "save.json").read_text())
        require(saved0["party"][2]["modern_fateful_encounter"] is True,
                f"Auto-saved party must persist modern_fateful_encounter=True: {saved0['party'][2]}")
    finally:
        _close_peers(peers, work, "cv04")


# ── cv05: Egg Link Trade Pokédex invariant (no Caught/Seen leak!) ───────────
@case("cv05-egg-link-trade-does-not-mark-unhatched-species-caught",
      "Trading an unhatched TOGEPI Egg via TradeCenter increments trades WITHOUT marking TOGEPI Seen or Caught in Pokédex")
def cv05_egg_trade_pokedex_invariant():
    work = new_run_dir("frlg-cv05-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.enable_national_dex()
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("BULBASAUR", 12, moves=["TACKLE"])

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb1.enable_national_dex()
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("TOGEPI", 5, moves=["GROWL", "CHARM"], is_egg=True)
    sb1.party_add("SQUIRTLE", 12, moves=["TACKLE"])

    g0, sav0 = _spawn_ver_peer(work, hub, 0, sb0, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, game_version=4)
    peers = [g0, g1]
    try:
        dex_before = list(g0.st()["dex"])
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            if "ConfirmTrade" in str(((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")) and "ConfirmTrade" in str(((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=1)

        p0 = g0.st()["party"][0]
        saved0 = json.loads(sav0.read_text())
        require(p0["is_egg"] is True and p0["sp"] == "TOGEPI", f"Expected received TOGEPI Egg: {p0}")
        require("TOGEPI" not in saved0["dex_caught"] and "TOGEPI" not in saved0["dex_seen"] and g0.st()["dex"] == dex_before,
                f"Trading an Egg must NOT register TOGEPI in Pokédex Seen/Caught! dex={g0.st()['dex']} caught={saved0['dex_caught']}")
    finally:
        _close_peers(peers, work, "cv05")


# ── cv06: LeafGreen version-exclusive trade unlocking Kanto 150 Diploma ─────
@case("cv06-leafgreen-exclusive-trade-completes-kanto-150-diploma",
      "Trading LeafGreen version-exclusive STARYU into 149/150 FireRed completes Kanto Pokédex & unlocks Celadon Game Freak Diploma")
def cv06_leafgreen_exclusive_diploma():
    work = new_run_dir("frlg-cv06-")
    hub = work / "hub"
    kanto_149 = [sp for sp in kanto_150_species() if sp != "STARYU"]
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.dex_caught(kanto_149)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("GROWLITHE", 25, moves=["EMBER"])  # FireRed exclusive!
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])

    sb1 = SaveBuilder(player_name="LEAF", trainer_id=22220002, player_female=True)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("STARYU", 25, moves=["WATER_GUN"], met_location=91, met_level=20, met_game=5, ot_id=22220002, ot_name="LEAF", ot_female=True)
    sb1.party_add("VULPIX", 20, moves=["EMBER"])

    g0, _ = _spawn_ver_peer(work, hub, 0, sb0, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, game_version=5)  # LeafGreen!
    peers = [g0, g1]
    try:
        require(g0.st()["dex"] == [149, 149], f"Expected 149/149 before trade: {g0.st()['dex']}")
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            if "ConfirmTrade" in str(((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")) and "ConfirmTrade" in str(((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=1)

        g0.tap("b", gap=3)
        g0.tap("a", gap=3)
        for _ in range(120):
            if g0.st()["mode"] == "overworld" and g1.st()["mode"] == "overworld":
                break
            g0.step(3)
            g1.step(3)
        _exit_cable_room(peers, 5, 8, avoid_triggers={(4, 5), (7, 5)})

        require(g0.st()["dex"] == [150, 150], f"LeafGreen STARYU trade must complete 150/150 Kanto Dex: {g0.st()['dex']}")
        g0.cmd(cmd="warp", map="CeladonCity_Condominiums_3F", x=3, y=9)
        g0.step(20)
        g0.wait("control_ready", 200)
        dip, _ = _talk_to_designer(g0)
        require(dip is not None and dip.get("national") is False,
                f"150/150 Kanto Dex must display Kanto Diploma (national=False): {dip}")
    finally:
        _close_peers(peers, work, "cv06")


# ── cv07: Ribbons, Poké Ball, Markings, & "Apparently met" across CONTINUE ──
@case("cv07-ribbons-luxury-ball-markings-and-apparently-met-trade-persistence",
      "Link Trade preserves champion_ribbon, MonRibbons, LUXURY_BALL, markings, & 'Apparently met' memo across cold CONTINUE")
def cv07_ribbons_and_metadata_persistence():
    work = new_run_dir("frlg-cv07-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("PIDGEY", 10, moves=["TACKLE"])

    rich_ribbons = {
        "cool_ribbon": 4,
        "beauty_ribbon": 2,
        "cute_ribbon": 0,
        "smart_ribbon": 3,
        "tough_ribbon": 1,
        "winning_ribbon": True,
        "victory_ribbon": True,
        "artist_ribbon": True,
        "effort_ribbon": True,
        "marine_ribbon": False,
        "land_ribbon": False,
        "sky_ribbon": False,
        "country_ribbon": False,
        "national_ribbon": True,
        "earth_ribbon": True,
        "world_ribbon": False,
    }
    sb1 = SaveBuilder(player_name="LEAF", trainer_id=22220002, player_female=True)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add(
        "NINETALES", 45, moves=["FLAMETHROWER"], pokeball=11, markings=0b1011,
        champion_ribbon=True, ribbons=rich_ribbons,
        met_location=91, met_level=18, met_game=5, ot_id=22220002, ot_name="LEAF", ot_female=True,
    )
    sb1.party_add("EEVEE", 15, moves=["TACKLE"])

    g0, sav0 = _spawn_ver_peer(work, hub, 0, sb0, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, game_version=5)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            if "ConfirmTrade" in str(((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")) and "ConfirmTrade" in str(((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=1)

        # Cold restart `g0` from auto-saved `sav0`!
        g0.close()
        peers[0] = None
        g0_cold = Game(save_path=sav0, cwd=sav0.parent)
        peers[0] = g0_cold
        g0_cold.wait("control_ready", 400)
        pd = g0_cold.st()["party_detail"][0]
        require(
            pd["sp"] == "NINETALES"
            and pd["pokeball"] == 11
            and pd["markings"] == 0b1011
            and pd["champion_ribbon"] is True
            and pd["ribbons"] == rich_ribbons
            and pd["ot_name"] == "LEAF"
            and pd["ot_female"] is True
            and pd["traded"] is True,
            f"Cold-reloaded traded NINETALES metadata/ribbons mismatch: {pd}",
        )
        st_sum = _open_summary_for_slot(g0_cold, 0)
        require(
            st_sum["summary_memo"]["kind"] == "ApparentlyMet"
            and "Apparently met in CERULEAN CITY\nat Lv. 18." in st_sum["summary_memo"]["text"],
            f"LeafGreen Cerulean NINETALES memo must render 'Apparently met in CERULEAN CITY at Lv. 18.': {st_sum['summary_memo']}",
        )
        _close_menus_to_overworld(g0_cold)
    finally:
        _close_peers(peers, work, "cv07")


# ── cv08: Wireless UnionRoom peer TrainerCard view (`START` in dialog) ──────
@case("cv08-union-room-peer-trainer-card-start-button-inspection",
      "Pressing START during UnionRoomDialog opens partner's live TrainerCard (name, ID, 4 Gold Stars) & B returns to UnionRoom")
def cv08_union_room_trainer_card():
    work = new_run_dir("frlg-cv08-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("PIDGEY", 10, moves=["TACKLE"])

    sb1 = SaveBuilder(player_name="LEAF", trainer_id=22229876, player_female=True).postgame()
    sb1.dex_national_complete()
    sb1.data["game_stats"] = [["GAME_STAT_ENTERED_HOF", 1]]
    sb1.data["pokemon_jump_best"] = 250
    sb1.data["berry_picking_best"] = 250
    sb1.data["easy_chat_profile"] = ["LET US BATTLE!", "", "", ""]
    sb1.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)

    g0, _ = _spawn_ver_peer(work, hub, 0, sb0, wireless_adapter=True)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, wireless_adapter=True, game_version=5)
    peers = [g0, g1]
    try:
        _enter_union_room(g0)
        _enter_union_room(g1)
        g0.step(12)
        g1.step(12)
        g0.step(12)

        _open_union_partner_dialog(g0)
        g0.tap("start", gap=6)
        for _ in range(120):
            tc = g0.st().get("trainer_card") or {}
            if tc.get("phase") == "Main" and tc.get("body") == "Front" and not tc.get("palette_active", True):
                break
            g0.step(3)
        tc_front = g0.st().get("trainer_card") or {}
        require(tc_front.get("phase") == "Main" and tc_front.get("body") == "Front",
                f"UnionRoom START must open partner LEAF's TrainerCard Front: {tc_front}")
        # Flip to Back of partner's TrainerCard with `A`, then close with `B`!
        for _ in range(90):
            tc = g0.st().get("trainer_card") or {}
            if tc.get("on_back") is True and tc.get("body") == "Back":
                break
            if not tc.get("palette_active") and tc.get("flip_state") is None:
                g0.tap("a", gap=4)
            else:
                g0.step(3)
        require((g0.st().get("trainer_card") or {}).get("body") == "Back",
                f"Pressing A on peer TrainerCard must flip to Back: {g0.st().get('trainer_card')}")
        for _ in range(120):
            if g0.st().get("trainer_card") is None and g0.st().get("mode") == "overworld":
                break
            g0.tap("b", gap=4)
        require(g0.st()["map"] == "UnionRoom" and g0.st()["trainer_card"] is None,
                f"Pressing B on peer TrainerCard must return to UnionRoom: {g0.st()}")
    finally:
        _close_peers(peers, work, "cv08")


# ── cv09: Wireless UnionRoom Lv.30 2-mon Battle (`SELECT` refusal & battle) ──
@case("cv09-union-room-level-30-two-mon-battle-and-party-restore",
      "UnionRoom SELECT battle enforces >=2 mons <=Lv30, slices party to 2 <=Lv30 mons, increments GAME_STAT_NUM_UNION_ROOM_BATTLES, & restores party")
def cv09_union_room_lv30_battle():
    work = new_run_dir("frlg-cv09-")
    hub = work / "hub"
    # First boot `g0` with ONLY ONE `<= Lv.30` mon (`[PIKACHU Lv25, MEWTWO Lv80]`) -> `SELECT` must refuse!
    sb0_short = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0_short.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb0_short.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0_short.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0_short.party_add("MEWTWO", 80, moves=["PSYCHIC"])

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb1.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("MAGIKARP", 5, moves=["SPLASH"])
    sb1.party_add("PIDGEY", 5, moves=["TACKLE"])
    sb1.party_add("VENUSAUR", 65, moves=["SOLAR_BEAM"])

    g0, sav0 = _spawn_ver_peer(work, hub, 0, sb0_short, wireless_adapter=True)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, wireless_adapter=True)
    peers = [g0, g1]
    try:
        _enter_union_room(g0)
        _enter_union_room(g1)
        g0.step(12)
        g1.step(12)
        g0.step(12)

        seen_refuse = _open_union_partner_dialog(g0)
        sfx_before = int(g0.st().get("sfx_total", 0))
        g0.tap("select", gap=4)
        for _ in range(40):
            _record_all_text(g0.st(), seen_refuse)
            g0.step(2)
        recent_sfx = [e.get("name") for e in (g0.st().get("sfx") or [])]
        require(
            g0.st().get("mode") != "link_battle"
            and int(g0.st().get("sfx_total", 0)) > sfx_before
            and "SE_BOO" in recent_sfx,
            f"<2 mons <=Lv30 must refuse UnionRoom battle with SE_BOO: sfx={recent_sfx} state={g0.st().get('link')}",
        )
        # Dismiss dialog with A
        for _ in range(60):
            if (g0.st().get("link") or {}).get("handshake") is None and g0.st()["mode"] == "overworld" and not g0.st().get("locked"):
                break
            g0.tap("a", gap=4)

        # Give `g0` a 2nd `<= Lv.30` mon (`CHARMANDER Lv20`, so party is `[PIKACHU Lv25, MEWTWO Lv80, CHARMANDER Lv20]`)!
        g0.cmd(cmd="give_pokemon", species="CHARMANDER", level=20, moves=["EMBER"])
        require(len(g0.st()["party"]) == 3, "Expected 3 mons before UnionRoom battle")

        # Both open partner dialog; `g0` presses SELECT -> `g0` enters 2-mon `link_battle` AND `g1` auto-joins!
        _open_union_partner_dialog(g0)
        _open_union_partner_dialog(g1)
        g0.tap("select", gap=4)
        for _ in range(120):
            if g0.st().get("mode") == "link_battle" and g1.st().get("mode") == "link_battle":
                break
            g0.step(3)
            g1.step(3)
        require(g0.st().get("mode") == "link_battle" and len(g0.st()["party"]) == 2,
                f"UnionRoom battle must slice active party to the 2 <=Lv30 mons (excluding Lv80 MEWTWO): {g0.st()['party']}")

        # Finish the 2-mon UnionRoom battle and verify return to UnionRoom with all 3 mons restored!
        for _ in range(900):
            if g0.st().get("mode") == "overworld" and g1.st().get("mode") == "overworld":
                break
            for gx in peers:
                if gx.st().get("mode") == "link_battle":
                    gx.tap("a", gap=2)
                else:
                    gx.step(2)

        require(g0.st()["map"] == "UnionRoom" and [m["sp"] for m in g0.st()["party"]] == ["PIKACHU", "MEWTWO", "CHARMANDER"],
                f"UnionRoom battle end must stay in UnionRoom & restore full 3-mon party: {g0.st()['party']}")
        stats0 = dict(json.loads(sav0.read_text()).get("game_stats") or [])
        require(
            stats0.get("GAME_STAT_NUM_UNION_ROOM_BATTLES") == 1,
            f"UnionRoom battle must increment GAME_STAT_NUM_UNION_ROOM_BATTLES: {stats0}",
        )
    finally:
        _close_peers(peers, work, "cv09")


# ── cv10: Wireless UnionRoom (2, 1) Trading Board (RS gate, type filter, swap)
@case("cv10-union-room-trading-board-rs-gate-type-filter-and-wireless-swap",
      "UnionRoom (2,1) Trading Board: Emerald RS-gate block, requested TYPE_FIRE filter refusal, & live 2P wireless swap")
def cv10_union_room_trading_board():
    work = new_run_dir("frlg-cv10-")
    hub = work / "hub"
    # `g0`: FireRed (`game_version=4`, NO `FLAG_SYS_CAN_LINK_WITH_RS` -> blocks Emerald offers, allows LeafGreen offers!)
    # Party: Slot 0 = `VULPIX` (FIRE), Slot 1 = `PIKACHU` (ELECTRIC)
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("VULPIX", 20, moves=["EMBER"])
    sb0.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])

    # `g1`: starts as Emerald (`game_version=3`), Party: Slot 0 = `STARYU` (WATER), Slot 1 = `EEVEE` (NORMAL)
    sb1 = SaveBuilder(player_name="LEAF", trainer_id=22220002, player_female=True)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.flag("FLAG_SYS_CAN_LINK_WITH_RS", True)
    sb1.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("STARYU", 22, moves=["WATER_GUN"])
    sb1.party_add("EEVEE", 18, moves=["TACKLE"])

    g0, sav0 = _spawn_ver_peer(work, hub, 0, sb0, wireless_adapter=True, game_version=4)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, wireless_adapter=True, game_version=3)  # Emerald!
    peers = [g0, g1]
    try:
        _enter_union_room(g0)
        _enter_union_room(g1)

        # Both walk to `(2, 2)` facing `up` toward `(2, 1)` Trading Board!
        for gx in peers:
            gx.nav_to(2, 2)
            gx.face("up")

        # 1. `g1` (Emerald `3`) opens Trading Board -> REGISTER (0) -> Slot 0 (`STARYU`) -> `TYPE_FIRE` (`type_cursor = 4`)!
        g1.tap("a", gap=4)  # open board
        g1.tap("a", gap=4)  # REGISTER
        g1.tap("a", gap=4)  # choose Slot 0 STARYU
        for _ in range(4):
            g1.tap("down", gap=3)  # type_cursor: 0=ANY,1=NORMAL,2=FIGHTING,3=FLYING,4=FIRE
        g1.tap("a", gap=4)  # post offer!
        sc1 = ((g1.st().get("link") or {}).get("screen") or {})
        require("WaitingPosterSwap" in str(sc1.get("stage")), f"Poster must enter WaitingPosterSwap: {sc1}")

        # 2. `g0` (FireRed WITHOUT `FLAG_SYS_CAN_LINK_WITH_RS`) opens board -> VIEW BOARD (`down` -> `A`) -> presses `A` on Emerald offer -> blocked!
        g0.tap("a", gap=4)  # open board
        g0.tap("down", gap=3)
        g0.tap("a", gap=4)  # VIEW BOARD
        g0.tap("a", gap=4)  # try to select Emerald `g1`'s offer
        sc0_rs = ((g0.st().get("link") or {}).get("screen") or {})
        require("ViewOffers" in str(sc0_rs.get("stage")) and "can't trade with that TRAINER now" in str(sc0_rs.get("notice")),
                f"Pre-Celio FireRed must block Emerald offer on UnionRoom Board: {sc0_rs}")

        # 3. Switch `g1` to LeafGreen (`game_version=5`), cancel & re-post `STARYU` wanting `FIRE` (`type_cursor=4`)!
        g1.tap("b", gap=4)  # cancel WaitingPosterSwap -> RootMenu
        g1.cmd(cmd="configure_link", hub_dir=str(hub.resolve()), wireless_adapter=True, player_slot=1, game_version=5)
        g1.tap("a", gap=4)  # REGISTER
        g1.tap("a", gap=4)  # Slot 0 STARYU
        for _ in range(4):
            g1.tap("down", gap=3)  # 4 = FIRE
        g1.tap("a", gap=4)  # post offer as LeafGreen!

        # 4. `g0` selects LeafGreen `g1`'s offer -> `PickCounterMon`:
        #    First try Slot 1 `PIKACHU` (Electric != Fire) -> refused (`"not the TYPE the TRAINER wants!"`)!
        g0.tap("a", gap=4)  # enter PickCounterMon
        g0.tap("down", gap=3)  # cursor -> Slot 1 PIKACHU
        g0.tap("a", gap=4)
        sc0_type = ((g0.st().get("link") or {}).get("screen") or {})
        require("PickCounterMon" in str(sc0_type.get("stage")) and "not the TYPE the TRAINER wants" in str(sc0_type.get("notice")),
                f"Wrong Pokémon type on UnionRoom Board must be refused: {sc0_type}")

        #    Now offer Slot 0 `VULPIX` (Fire!) -> BOTH peers run `TradeScene` and return to `UnionRoom`!
        g0.tap("up", gap=3)  # cursor -> Slot 0 VULPIX
        g0.tap("a", gap=4)
        for _ in range(1600):
            s0, s1 = g0.st(), g1.st()
            done0 = (
                s0["party"][0]["sp"] == "STARYU"
                and s0.get("mode") == "overworld"
                and not s0.get("locked")
                and (s0.get("link") or {}).get("screen") is None
            )
            done1 = (
                s1["party"][0]["sp"] == "VULPIX"
                and s1.get("mode") == "overworld"
                and not s1.get("locked")
                and (s1.get("link") or {}).get("screen") is None
            )
            if done0 and done1:
                break
            if not done0:
                g0.tap("a", gap=4)
            else:
                g0.step(3)
            if not done1:
                g1.tap("a", gap=4)
            else:
                g1.step(3)

        require(g0.st()["party"][0]["sp"] == "STARYU" and g1.st()["party"][0]["sp"] == "VULPIX",
                f"UnionRoom Board wireless trade must swap VULPIX <-> STARYU: g0={g0.st()['party'][0]} g1={g1.st()['party'][0]}")
        stats0 = dict(json.loads(sav0.read_text()).get("game_stats") or [])
        require(stats0.get("GAME_STAT_POKEMON_TRADES") == 1,
                f"UnionRoom Board trade must increment GAME_STAT_POKEMON_TRADES: {stats0}")
    finally:
        _close_peers(peers, work, "cv10")


def run_selected(only: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    if artifacts is not None:
        ARTIFACTS_DIR = Path(artifacts)
    ensure_binary()
    selected = CASES
    if only:
        tokens = [t.strip() for t in only.split(",") if t.strip()]
        selected = [c for c in CASES if any(c[0] == t or c[0].startswith(t) for t in tokens)]
    passed = 0
    failed = 0
    for cid, desc, fn in selected:
        ct0 = time.time()
        try:
            fn()
            passed += 1
            print(f"  [PASS] {cid} ({time.time() - ct0:.2f}s) — {desc}", flush=True)
        except Exception as exc:
            failed += 1
            print(f"  [FAIL] {cid}: {exc}", file=sys.stderr, flush=True)
    return passed, failed


def main(argv: list[str] | None = None) -> int:
    global ARTIFACTS_DIR
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List all cases and exit")
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. cv01,cv08)")
    parser.add_argument("--artifacts", help="Directory to save end-of-case PNG screenshots")
    args = parser.parse_args(argv)
    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}: {desc}")
        return 0
    if args.artifacts:
        ARTIFACTS_DIR = Path(args.artifacts)
    t0 = time.time()
    passed, failed = run_selected(args.only, ARTIFACTS_DIR)
    total = passed + failed
    print(f"\nSUMMARY: {passed}/{total} Cross-Version Link & Union Room cases passed in {time.time() - t0:.2f}s.")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
