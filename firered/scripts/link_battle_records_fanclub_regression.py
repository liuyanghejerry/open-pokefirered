#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Link Battle Records (`src/battle_records.c`),
`.sav` EOS Fix (`sb2[0xA98..0xAF0]`), & Saffron Trainer Fan Club Name Buffering
(`src/trainer_fan_club.c`) Regression Suite (`br01`–`br10`).

Covers:
  br01  Fresh `.sav` `sb2[0xA98 + i*16] == 0xFF` (`EOS`) & Center 2F `(12, 3)` `MB_BATTLE_RECORDS` empty `"-------"` / `"----"` display
  br02  2P Single Colosseum win records opponent `(name, trainer_id, 1-0-0)` & increments `GAME_STAT_LINK_BATTLE_WINS`
  br03  2P Double Colosseum loss & simultaneous `EXPLOSION` draw (`1-1-1` record + `LOSSES` / `DRAWS` stats)
  br04  Multi-opponent `SortLinkBattleRecords` (`wins+losses+draws` DESC, strict `>` tie preservation, & 6th-opponent slot-4 eviction)
  br05  Union Room battle & 4P Multi battle exclusion from `LinkBattleRecords`, plus Union Board trade incrementing `GAME_STAT_NUM_UNION_ROOM_BATTLES`
  br06  128 KiB `.sav` binary + JSON round-trip of 5 `LinkBattleRecord` entries across cold `CONTINUE`
  br07  `9999` ceiling on `GAME_STAT_LINK_BATTLE_WINS/LOSSES/DRAWS` and per-opponent `wins/losses/draws`
  br08  Saffron Trainer Fan Club empty-records NPC fallbacks (`Rival`, `LT. SURGE` for Rocker, `KOGA` for Beauty)
  br09  Saffron Trainer Fan Club `entries[0]` & `entries[1]` link opponent name buffering across members `0..7`
  br10  `Special_UpdateTrainerFansAfterLinkBattle` gaining fans on link win, losing fans (min 1) on link loss, & play-time decay timer
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from cross_version_link_union_regression import _enter_union_room, _open_union_partner_dialog, _spawn_ver_peer
from frlg import BIN, Game, ensure_binary, new_run_dir, require
from link_wireless_multiplayer_regression import (
    _close_peers,
    _complete_cable_entry,
    _drive_colosseum_battle_to_finish,
    _drive_to_handshake,
    _exit_cable_room,
    _norm,
    _record_all_text,
    _seat_4p_spot_with_half_party,
    _step_onto_trigger,
)
from pc_storage_regression import _field_ack_ready
from save_builder import SaveBuilder

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _set_stat(sb: SaveBuilder, name: str, value: int):
    stats = list(sb.data.get("game_stats") or [])
    stats = [pair for pair in stats if pair[0] != name]
    stats.append([name, value])
    sb.data["game_stats"] = stats


def _reuse_save_at_center_2f(saved_dict: dict, x: int = 10, y: int = 4) -> SaveBuilder:
    sb = SaveBuilder()
    d = dict(saved_dict)
    d.pop("continue_game_warp", None)
    d.pop("continue_game_warp_status", None)
    d.pop("field_objects", None)
    d.pop("object_templates", None)
    d.pop("map_view", None)
    d.pop("map_layout_id", None)
    sb.data = d
    sb.position("ViridianCity_PokemonCenter_2F", x, y)
    sb.var("VAR_CABLE_CLUB_STATE", 0)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    return sb


def _extract_active_sb2_from_sav(sav_bytes: bytes) -> bytes:
    """Return active logical sector 0 (`SaveBlock2`, 4 KiB) from a 128 KiB GBA `.sav`."""
    require(len(sav_bytes) == 131072, f"expected 128 KiB .sav, got {len(sav_bytes)}")
    best_counter = -1
    best_sec = None
    for s in range(28):
        sec = sav_bytes[s * 4096 : (s + 1) * 4096]
        sec_id = struct.unpack_from("<H", sec, 0xFF4)[0]
        sig = struct.unpack_from("<I", sec, 0xFF8)[0]
        ctr = struct.unpack_from("<I", sec, 0xFFC)[0]
        if sig == 0x08012025 and sec_id == 0 and ctr > best_counter:
            best_counter = ctr
            best_sec = sec
    require(best_sec is not None, "no valid SaveBlock2 sector found in .sav")
    return best_sec


def _open_center_2f_battle_records(g: Game) -> dict:
    """Walk to `(12, 4)` facing north at `(12, 3)` (`MB_BATTLE_RECORDS = 0x8E`), press `A`,
    wait for `battle_records.screen.ready`, return `battle_records.screen`, and close with `B`."""
    if (g.st()["x"], g.st()["y"]) != (12, 4):
        g.nav_to(12, 4)
    g.face("up")
    g.tap("a", gap=2)
    scr = None
    for _ in range(120):
        st = g.st()
        br = (st.get("battle_records") or {}).get("screen") or {}
        if br.get("open") and br.get("ready"):
            scr = br
            break
        if _field_ack_ready(st) or st.get("mode") == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(2)
    require(scr is not None, f"Battle Records screen did not open/ready: {g.st().get('battle_records')}")
    g.tap("b", gap=2)
    for _ in range(80):
        st = g.st()
        if not ((st.get("battle_records") or {}).get("screen") or {}).get("open") and not st.get("script") and not st.get("locked"):
            break
        g.step(2)
    return scr


def _run_quick_2p_colosseum(
    work: Path,
    hub: Path,
    sb0: SaveBuilder,
    sb1: SaveBuilder,
    *,
    style: str = "SINGLE",
) -> tuple[dict, dict]:
    """Run one 2P Single or Double Colosseum match and return `(save0_dict, save1_dict)`."""
    if hub.exists():
        shutil.rmtree(hub, ignore_errors=True)
    hub.mkdir(parents=True, exist_ok=True)
    g0, sav0 = _spawn_ver_peer(work, hub, 0, sb0)
    g1, sav1 = _spawn_ver_peer(work, hub, 1, sb1)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["COLOSSEUM", style, True, True])
        _drive_to_handshake(g1, 10, 4, ["COLOSSEUM", style, True, True])
        _complete_cable_entry(peers, "BattleColosseum_2P")
        _step_onto_trigger(g0, 3, 5, avoid_triggers={(3, 5), (10, 5)})
        _step_onto_trigger(g1, 10, 5, avoid_triggers={(3, 5), (10, 5)})
        for _ in range(150):
            if g0.st().get("mode") == "link_battle" and g1.st().get("mode") == "link_battle":
                break
            g0.step(4)
            g1.step(4)
        _drive_colosseum_battle_to_finish(peers)
        _exit_cable_room(peers, 6, 8, avoid_triggers={(3, 5), (10, 5)})
        return json.loads(sav0.read_text()), json.loads(sav1.read_text())
    finally:
        for idx, g in enumerate(peers):
            if idx == 0 and ARTIFACTS_DIR is not None:
                try:
                    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                except Exception:
                    pass
            run_dir = getattr(g, "run_dir", None)
            try:
                g.close()
            finally:
                if run_dir:
                    shutil.rmtree(run_dir, ignore_errors=True)


def _talk_fan_club_npc_at(g: Game, px: int, py: int, face_dir: str) -> str:
    g.cmd(cmd="warp", map="SaffronCity_PokemonTrainerFanClub", x=px, y=py)
    g.step(10)
    g.face(face_dir)
    g.tap("a", gap=2)
    seen: list[str] = []
    for _ in range(120):
        st = g.st()
        _record_all_text(st, seen)
        if seen and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked") and not _field_ack_ready(st):
            break
        if _field_ack_ready(st) or st.get("mode") == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(2)
    return _norm(seen)


# ── br01: Fresh `.sav` EOS (`0xFF`) & Center 2F `(12, 3)` Empty Display ─────
@case("br01-fresh-sav-eos-and-empty-center-2f-battle-records",
      "Fresh .sav writes 0xFF (EOS) at sb2[0xA98 + i*16] & Center 2F (12, 3) MB_BATTLE_RECORDS renders empty ------- / ---- rows")
def br01_fresh_eos_and_empty_board():
    work = new_run_dir("frlg-br01-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", trainer_id=0x1111_2222)
    sb.position("ViridianCity_PokemonCenter_2F", 12, 4)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, sav_json = _spawn_ver_peer(work, hub, 0, sb)
    try:
        sav_bin = work / "fresh.sav"
        subprocess.run([str(BIN), "--load", str(sav_json), "--export-sav", str(sav_bin)], check=True, capture_output=True)
        sb2 = _extract_active_sb2_from_sav(sav_bin.read_bytes())
        for i in range(5):
            off = 0xA98 + i * 16
            require(sb2[off] == 0xFF, f"Empty LinkBattleRecord slot {i} MUST start with 0xFF (EOS), got {sb2[off]:#x}")
            require(sb2[off + 1 : off + 16] == bytes(15), f"Empty slot {i} trailing bytes must be 0x00")

        scr = _open_center_2f_battle_records(g)
        require(scr["kind"] == "link" and scr["title"] == "RED's BATTLE RESULTS", f"unexpected title: {scr}")
        require(scr["total_line"] == "TOTAL RECORD W:0    L:0    D:0   ", f"unexpected total_line: {scr['total_line']!r}")
        rows = scr["rows"]
        require(len(rows) == 5 and all(r["empty"] and r["name"] == "-------" and r["wins"] == "----" for r in rows),
                f"all 5 empty rows must render ------- / ----: {rows}")
    finally:
        _close_peers([g], work, "br01")


# ── br02: 2P Single Colosseum Win Records Opponent & Updates Board ───────────
@case("br02-2p-single-colosseum-win-records-opponent-and-board",
      "2P Single Colosseum win records opponent (name, trainer_id, 1-0-0) & renders on Center 2F Battle Records")
def br02_single_win_records():
    work = new_run_dir("frlg-br02-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=0x0000_1111)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.party_add("ZAPDOS", 85, moves=["THUNDERBOLT"])

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=0xABCD_4321)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("MAGIKARP", 5, moves=["SPLASH"])

    try:
        d0, d1 = _run_quick_2p_colosseum(work, hub, sb0, sb1, style="SINGLE")
        recs0 = d0.get("link_battle_records") or []
        recs1 = d1.get("link_battle_records") or []
        require(len(recs0) == 1 and recs0[0]["name"] == "BLUE" and recs0[0]["trainer_id"] == 0x4321 and recs0[0]["wins"] == 1,
                f"Winner RED must record BLUE (tid=0x4321, 1-0-0): {recs0}")
        require(len(recs1) == 1 and recs1[0]["name"] == "RED" and recs1[0]["trainer_id"] == 0x1111 and recs1[0]["losses"] == 1,
                f"Loser BLUE must record RED (tid=0x1111, 0-1-0): {recs1}")

        # Reload RED cleanly and inspect the Center 2F `(12, 3)` Battle Records screen!
        sb_view = _reuse_save_at_center_2f(d0, 12, 4)
        g_view, _ = _spawn_ver_peer(work, hub, 2, sb_view)
        try:
            scr = _open_center_2f_battle_records(g_view)
            require("W:1" in scr["total_line"] and scr["rows"][0]["name"] == "BLUE" and scr["rows"][0]["wins"].strip() == "1",
                    f"Center 2F Battle Records must show BLUE 1-0-0: {scr}")
        finally:
            _close_peers([g_view], work, "br02")
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── br03: 2P Double Colosseum Loss & Simultaneous Explosion Draw (`1-1-1`) ───
@case("br03-2p-double-colosseum-loss-and-explosion-draw",
      "2P Double Colosseum loss & simultaneous EXPLOSION draw accumulate 1-1-1 record + WINS/LOSSES/DRAWS stats")
def br03_double_loss_and_draw():
    work = new_run_dir("frlg-br03-")
    hub = work / "hub"
    try:
        # Start RED with 1 win vs MISTY (`tid=0x2468`), then lose a 2P Double, then draw via EXPLOSION!
        sb0 = SaveBuilder(player_name="RED", trainer_id=0x0000_1111)
        sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb0.flag("FLAG_SYS_POKEDEX_GET", True)
        _set_stat(sb0, "GAME_STAT_LINK_BATTLE_WINS", 1)
        sb0.data["link_battle_records"] = [
            {"name": "MISTY", "trainer_id": 0x2468, "wins": 1, "losses": 0, "draws": 0, "language": 2}
        ]
        sb0.party_add("CATERPIE", 5, moves=["TACKLE"])
        sb0.party_add("WEEDLE", 5, moves=["POISON_STING"])

        sb1 = SaveBuilder(player_name="MISTY", trainer_id=0x0000_2468)
        sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb1.flag("FLAG_SYS_POKEDEX_GET", True)
        sb1.party_add("STARMIE", 85, moves=["SURF"])
        sb1.party_add("GYARADOS", 85, moves=["THRASH"])

        d0_after_loss, _ = _run_quick_2p_colosseum(work, hub, sb0, sb1, style="DOUBLE")
        rec_loss = d0_after_loss["link_battle_records"][0]
        require((rec_loss["wins"], rec_loss["losses"], rec_loss["draws"]) == (1, 1, 0),
                f"Expected 1-1-0 after Double loss: {rec_loss}")

        # Now run simultaneous `EXPLOSION` in Single Colosseum (`ELECTRODE` KOs self & foe -> both teams 0 alive = Draw `outcome == 3`!)
        sb0_draw = _reuse_save_at_center_2f(d0_after_loss, 10, 4)
        sb0_draw.data["party"] = []
        sb0_draw.party_add("ELECTRODE", 90, moves=["EXPLOSION"])

        sb1_draw = SaveBuilder(player_name="MISTY", trainer_id=0x0000_2468)
        sb1_draw.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb1_draw.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb1_draw.flag("FLAG_SYS_POKEDEX_GET", True)
        sb1_draw.party_add("MAGIKARP", 5, moves=["SPLASH"])

        d0_final, _ = _run_quick_2p_colosseum(work, hub, sb0_draw, sb1_draw, style="SINGLE")
        rec_final = d0_final["link_battle_records"][0]
        stats_final = dict(d0_final.get("game_stats") or [])
        require((rec_final["wins"], rec_final["losses"], rec_final["draws"]) == (1, 1, 1),
                f"Expected 1-1-1 after Explosion draw: {rec_final}")
        require(
            stats_final.get("GAME_STAT_LINK_BATTLE_WINS") == 1
            and stats_final.get("GAME_STAT_LINK_BATTLE_LOSSES") == 1
            and stats_final.get("GAME_STAT_LINK_BATTLE_DRAWS") == 1,
            f"Expected 1/1/1 link battle stats: {stats_final}",
        )
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── br04: Multi-Opponent Sorting, Tie Preservation & Slot-4 Eviction ─────────
@case("br04-multi-opponent-sorting-tie-order-and-slot4-eviction",
      "SortLinkBattleRecords sorts descending by total battles, preserves tie order, & evicts entries[4] on 6th opponent")
def br04_sorting_and_eviction():
    work = new_run_dir("frlg-br04-")
    hub = work / "hub"
    try:
        # Pre-seed 5 opponents: 4 with 2 battles (`BROCK`, `MISTY`, `SURGE`, `ERIKA`), 5th (`KOGA`) with 1 battle!
        sb0 = SaveBuilder(player_name="RED", trainer_id=0x0000_1111)
        sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb0.flag("FLAG_SYS_POKEDEX_GET", True)
        sb0.data["link_battle_records"] = [
            {"name": "BROCK", "trainer_id": 101, "wins": 2, "losses": 0, "draws": 0, "language": 2},
            {"name": "MISTY", "trainer_id": 102, "wins": 1, "losses": 1, "draws": 0, "language": 2},
            {"name": "SURGE", "trainer_id": 103, "wins": 0, "losses": 2, "draws": 0, "language": 2},
            {"name": "ERIKA", "trainer_id": 104, "wins": 1, "losses": 0, "draws": 1, "language": 2},
            {"name": "KOGA",  "trainer_id": 105, "wins": 1, "losses": 0, "draws": 0, "language": 2},
        ]
        sb0.party_add("ZAPDOS", 90, moves=["THUNDERBOLT"])

        # Beat 6th opponent `SABRINA` (tid=106) -> replaces `KOGA` at slot 4 (total=1), keeping 4-way tie `[BROCK, MISTY, SURGE, ERIKA]` intact!
        sb_sab = SaveBuilder(player_name="SABRINA", trainer_id=106)
        sb_sab.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb_sab.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb_sab.flag("FLAG_SYS_POKEDEX_GET", True)
        sb_sab.party_add("ABRA", 5, moves=["TELEPORT"])

        d_after_6th, _ = _run_quick_2p_colosseum(work, hub, sb0, sb_sab)
        names_6th = [r["name"] for r in d_after_6th["link_battle_records"]]
        require(names_6th == ["BROCK", "MISTY", "SURGE", "ERIKA", "SABRINA"],
                f"6th opponent SABRINA must evict slot 4 (KOGA) & preserve 2-battle tie order: {names_6th}")

        # Beat `ERIKA` (tid=104) once more -> `ERIKA` reaches 3 battles and jumps to slot 0!
        sb0_next = _reuse_save_at_center_2f(d_after_6th, 10, 4)
        sb_erika = SaveBuilder(player_name="ERIKA", trainer_id=104)
        sb_erika.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb_erika.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb_erika.flag("FLAG_SYS_POKEDEX_GET", True)
        sb_erika.party_add("ODDISH", 5, moves=["ABSORB"])

        d_after_erika, _ = _run_quick_2p_colosseum(work, hub, sb0_next, sb_erika)
        names_top = [r["name"] for r in d_after_erika["link_battle_records"]]
        require(names_top == ["ERIKA", "BROCK", "MISTY", "SURGE", "SABRINA"],
                f"ERIKA reaching 3 total battles must move to slot 0: {names_top}")
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── br05: Union Battle & 4P Multi Excluded + Union Board Trade Stat ──────────
@case("br05-union-battle-and-4p-multi-excluded-and-union-board-trade-stat",
      "Union Room battle & 4P Multi exclude LinkBattleRecords, while Union Board trade increments GAME_STAT_NUM_UNION_ROOM_BATTLES")
def br05_exclusions_and_union_stat():
    # Part A: Union Room battle + Union Room Board Trade
    work = new_run_dir("frlg-br05a-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=1111)
    sb0.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("VULPIX", 20, moves=["EMBER"])

    sb1 = SaveBuilder(player_name="LEAF", trainer_id=2222)
    sb1.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("SQUIRTLE", 10, moves=["TACKLE"])
    sb1.party_add("PIDGEY", 10, moves=["TACKLE"])

    g0, sav0 = _spawn_ver_peer(work, hub, 0, sb0, wireless_adapter=True)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, wireless_adapter=True)
    peers = [g0, g1]
    try:
        _enter_union_room(g0)
        _enter_union_room(g1)
        g0.step(10)
        g1.step(10)
        _open_union_partner_dialog(g0)
        _open_union_partner_dialog(g1)
        g0.tap("select", gap=4)
        for _ in range(120):
            if g0.st().get("mode") == "link_battle" and g1.st().get("mode") == "link_battle":
                break
            g0.step(3)
            g1.step(3)
        _drive_colosseum_battle_to_finish(peers)

        d0_mid = json.loads(sav0.read_text())
        require(not d0_mid.get("link_battle_records"),
                f"Union Room battle MUST NOT add LinkBattleRecord: {d0_mid.get('link_battle_records')}")
        stats_mid = dict(d0_mid.get("game_stats") or [])
        require(stats_mid.get("GAME_STAT_NUM_UNION_ROOM_BATTLES") == 1,
                f"Union Room battle must increment GAME_STAT_NUM_UNION_ROOM_BATTLES to 1: {stats_mid}")

        # Now execute a Union Room Board trade and verify `GAME_STAT_NUM_UNION_ROOM_BATTLES` increments to 2!
        g1.nav_to(2, 2)
        g1.face("up")
        g1.tap("a", gap=4)
        g1.tap("a", gap=3)  # REGISTER
        g1.tap("a", gap=3)  # Slot 0 SQUIRTLE
        g1.tap("a", gap=4)  # ANY type

        g0.nav_to(2, 2)
        g0.face("up")
        g0.tap("a", gap=4)
        g0.tap("down", gap=3)  # VIEW BOARD
        g0.tap("a", gap=4)
        g0.tap("a", gap=4)  # Pick LEAF's offer
        g0.tap("a", gap=4)  # Offer Slot 0 PIKACHU
        for _ in range(1600):
            s0, s1 = g0.st(), g1.st()
            done0 = (
                s0["party"][0]["sp"] == "SQUIRTLE"
                and s0.get("mode") == "overworld"
                and not s0.get("locked")
                and (s0.get("link") or {}).get("screen") is None
            )
            done1 = (
                s1["party"][0]["sp"] == "PIKACHU"
                and s1.get("mode") == "overworld"
                and not s1.get("locked")
                and (s1.get("link") or {}).get("screen") is None
            )
            if done0 and done1:
                break
            g0.tap("a", gap=4) if not done0 else g0.step(3)
            g1.tap("a", gap=4) if not done1 else g1.step(3)

        d0_post = json.loads(sav0.read_text())
        stats_post = dict(d0_post.get("game_stats") or [])
        require(stats_post.get("GAME_STAT_NUM_UNION_ROOM_BATTLES") == 2,
                f"Union Board trade must ALSO increment GAME_STAT_NUM_UNION_ROOM_BATTLES (1 -> 2): {stats_post}")
    finally:
        _close_peers(peers, work)

    # Part B: 4P Multi Battle exclusion
    work4 = new_run_dir("frlg-br05b-")
    hub4 = work4 / "hub"
    peers4: list[Game] = []
    sav4_0: Path | None = None
    try:
        for slot, (pname, sp, lv, mv) in enumerate([
            ("RED", "ZAPDOS", 90, "THUNDERBOLT"),
            ("BLUE", "MAGIKARP", 5, "SPLASH"),
            ("LEAF", "MEWTWO", 90, "PSYCHIC"),
            ("GARY", "CATERPIE", 5, "TACKLE"),
        ]):
            sb = SaveBuilder(player_name=pname, trainer_id=5000 + slot)
            sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            sb.flag("FLAG_SYS_POKEDEX_GET", True)
            for _ in range(3):
                sb.party_add(sp, lv, moves=[mv])
            g, sv = _spawn_ver_peer(work4, hub4, slot, sb)
            if slot == 0:
                sav4_0 = sv
            peers4.append(g)
        for g in peers4:
            _drive_to_handshake(g, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        _complete_cable_entry(peers4, "BattleColosseum_4P")
        _seat_4p_spot_with_half_party(peers4, [(3, 4), (10, 4), (3, 6), (10, 6)])
        _drive_colosseum_battle_to_finish(peers4)
        assert sav4_0 is not None
        d4 = json.loads(sav4_0.read_text())
        require(not d4.get("link_battle_records"),
                f"4P Multi Battle MUST NOT add LinkBattleRecord: {d4.get('link_battle_records')}")
    finally:
        _close_peers(peers4, work4, "br05")


# ── br06: `.sav` 128 KiB Binary + JSON Cold `CONTINUE` Round-Trip ────────────
@case("br06-sav-binary-and-json-5-slot-cold-continue-roundtrip",
      "128 KiB .sav binary & JSON preserve all 5 LinkBattleRecord entries + languages across cold CONTINUE")
def br06_sav_roundtrip():
    work = new_run_dir("frlg-br06-")
    entries = [
        {"name": "BLUE",    "trainer_id": 0x1111, "wins": 120, "losses": 15, "draws": 3, "language": 2},
        {"name": "MISTY",   "trainer_id": 0x2222, "wins": 80,  "losses": 10, "draws": 1, "language": 2},
        {"name": "BROCK",   "trainer_id": 0x3333, "wins": 45,  "losses": 12, "draws": 0, "language": 1},
        {"name": "ERIKA",   "trainer_id": 0x4444, "wins": 22,  "losses": 8,  "draws": 2, "language": 2},
        {"name": "SABRINA", "trainer_id": 0x5555, "wins": 10,  "losses": 4,  "draws": 1, "language": 2},
    ]
    sb = SaveBuilder(player_name="RED", trainer_id=0x9999_0001)
    sb.position("ViridianCity_PokemonCenter_2F", 12, 4)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    _set_stat(sb, "GAME_STAT_LINK_BATTLE_WINS", 277)
    _set_stat(sb, "GAME_STAT_LINK_BATTLE_LOSSES", 49)
    _set_stat(sb, "GAME_STAT_LINK_BATTLE_DRAWS", 7)
    sb.data["link_battle_records"] = entries
    sb.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])

    j_in = work / "in.json"
    sav_bin = work / "records.sav"
    sb.write(j_in)
    subprocess.run([str(BIN), "--load", str(j_in), "--export-sav", str(sav_bin)], check=True, capture_output=True)

    # Boot a cold independent process directly from the 128 KiB `.sav` binary!
    p2_dir = work / "cold_sav"
    p2_dir.mkdir(parents=True, exist_ok=True)
    g2 = Game(save_path=sav_bin, cwd=p2_dir, automatic_repels=True)
    try:
        g2.wait("control_ready", 400)
        br = g2.st().get("battle_records") or {}
        require(
            (br.get("total_wins"), br.get("total_losses"), br.get("total_draws")) == (277, 49, 7),
            f"Totals must round-trip through .sav: {br}",
        )
        got = [
            {
                "name": e["name"],
                "trainer_id": e["trainer_id"],
                "wins": e["wins"],
                "losses": e["losses"],
                "draws": e["draws"],
                "language": e["language"],
            }
            for e in (br.get("entries") or [])
        ]
        require(got == entries, f"All 5 LinkBattleRecord entries must round-trip through .sav: {got} != {entries}")
        scr = _open_center_2f_battle_records(g2)
        require(scr["rows"][0]["name"] == "BLUE" and scr["rows"][4]["name"] == "SABRINA", f"unexpected screen rows: {scr['rows']}")
    finally:
        _close_peers([g2], work, "br06")


# ── br07: `9999` Cap on Stats & Per-Opponent Counts ──────────────────────────
@case("br07-9999-cap-on-link-battle-stats-and-per-opponent-counts",
      "Winning at 9999 caps both GAME_STAT_LINK_BATTLE_WINS and opponent wins at 9999 without overflow")
def br07_9999_caps():
    work = new_run_dir("frlg-br07-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=0x0000_1111)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    _set_stat(sb0, "GAME_STAT_LINK_BATTLE_WINS", 9999)
    sb0.data["link_battle_records"] = [
        {"name": "BLUE", "trainer_id": 0x2222, "wins": 9999, "losses": 0, "draws": 0, "language": 2}
    ]
    sb0.party_add("ZAPDOS", 90, moves=["THUNDERBOLT"])

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=0x0000_2222)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("MAGIKARP", 5, moves=["SPLASH"])

    try:
        d0, _ = _run_quick_2p_colosseum(work, hub, sb0, sb1)
        stats0 = dict(d0.get("game_stats") or [])
        rec0 = d0["link_battle_records"][0]
        require(stats0.get("GAME_STAT_LINK_BATTLE_WINS") == 9999 and rec0["wins"] == 9999,
                f"Both GAME_STAT_LINK_BATTLE_WINS and per-opponent wins must stay capped at 9999: stats={stats0} rec={rec0}")
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── br08: Saffron Trainer Fan Club Empty-Records NPC Fallbacks ───────────────
@case("br08-saffron-fan-club-empty-records-npc-fallbacks",
      "With empty link_battle_records, Fan Club non-fan members buffer Rival, LT. SURGE (Rocker), and KOGA (Beauty)")
def br08_fan_club_empty_fallbacks():
    work = new_run_dir("frlg-br08-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", rival_name="GARY", trainer_id=0x1111_2222).postgame()
    sb.position("SaffronCity_PokemonTrainerFanClub", 7, 14)
    # Scene 2, 3 initial fans (bits 8..10 = 0x0780) -> members 4 (Rocker), 5 (Woman), 6 (Beauty) sit at far table!
    sb.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
    sb.var("VAR_FANCLUB_FAN_COUNTER", 0x0780)
    for f in (
        "FLAG_HIDE_FANCLUB_OLD_LADY",
        "FLAG_HIDE_FANCLUB_BOY",
        "FLAG_HIDE_FANCLUB_LITTLE_BOY",
        "FLAG_HIDE_FANCLUB_LINK_TELLER",
    ):
        sb.flag(f, False)
    g, _ = _spawn_ver_peer(work, hub, 0, sb)
    try:
        # Member 5 (Woman at `(10, 3)`) -> Rival `"GARY"`
        txt_woman = _talk_fan_club_npc_at(g, 10, 4, "up")
        require("GARY" in txt_woman, f"Woman (member 5) must fall back to rival GARY: {txt_woman}")

        # Member 4 (Rocker at `(4, 6)`) -> `"LT. SURGE"`
        txt_rocker = _talk_fan_club_npc_at(g, 4, 7, "up")
        require("LT. SURGE" in txt_rocker, f"Rocker (member 4) must fall back to LT. SURGE: {txt_rocker}")

        # Member 6 (Beauty at `(7, 5)`) -> `"KOGA"`
        txt_beauty = _talk_fan_club_npc_at(g, 7, 6, "up")
        require("KOGA" in txt_beauty, f"Beauty (member 6) must fall back to KOGA: {txt_beauty}")
    finally:
        _close_peers([g], work, "br08")


# ── br09: Saffron Fan Club `entries[0]` & `entries[1]` Name Buffering ────────
@case("br09-saffron-fan-club-link-opponent-entries0-and-entries1-buffering",
      "Fan Club CrushGirl & Rocker buffer link_battle_records[0] (CYNTHIA) & Woman & Beauty buffer link_battle_records[1] (STEVEN)")
def br09_fan_club_link_names():
    work = new_run_dir("frlg-br09-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", rival_name="GARY", trainer_id=0x1111_2222).postgame()
    sb.position("SaffronCity_PokemonTrainerFanClub", 7, 14)
    # Set Gentleman (2) & LittleGirl (3) as the 2 fans (`0x0C80`), so CrushGirl (0, `(5,2)`),
    # Rocker (4, `(4,6)`), Woman (5, `(10,3)`), and Beauty (6, `(7,5)`) are ALL non-fans at the far table!
    sb.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
    sb.var("VAR_FANCLUB_FAN_COUNTER", 0x0C80)
    sb.data["link_battle_records"] = [
        {"name": "CYNTHIA", "trainer_id": 0x7777, "wins": 5, "losses": 0, "draws": 0, "language": 2},
        {"name": "STEVEN",  "trainer_id": 0x8888, "wins": 3, "losses": 1, "draws": 0, "language": 2},
    ]
    g, _ = _spawn_ver_peer(work, hub, 0, sb)
    try:
        # Member 0 (CrushGirl at `(5, 2)`) reads `entries[0]` -> `"CYNTHIA"` (replacing Rival `"GARY"`)!
        txt_crush = _talk_fan_club_npc_at(g, 5, 3, "up")
        require("CYNTHIA" in txt_crush and "GARY" not in txt_crush,
                f"CrushGirl (member 0) must buffer entries[0] CYNTHIA: {txt_crush}")

        # Member 4 (Rocker at `(4, 6)`) reads `entries[0]` -> `"CYNTHIA"` (replacing `"LT. SURGE"`)!
        txt_rocker = _talk_fan_club_npc_at(g, 4, 7, "up")
        require("CYNTHIA" in txt_rocker and "LT. SURGE" not in txt_rocker,
                f"Rocker (member 4) must buffer entries[0] CYNTHIA: {txt_rocker}")

        # Member 5 (Woman at `(10, 3)`) reads `entries[1]` -> `"STEVEN"`!
        txt_woman = _talk_fan_club_npc_at(g, 10, 4, "up")
        require("STEVEN" in txt_woman and "GARY" not in txt_woman,
                f"Woman (member 5) must buffer entries[1] STEVEN: {txt_woman}")

        # Member 6 (Beauty at `(7, 5)`) reads `entries[1]` -> `"STEVEN"` (replacing `"KOGA"`)!
        txt_beauty = _talk_fan_club_npc_at(g, 7, 6, "up")
        require("STEVEN" in txt_beauty and "KOGA" not in txt_beauty,
                f"Beauty (member 6) must buffer entries[1] STEVEN: {txt_beauty}")
    finally:
        _close_peers([g], work, "br09")


# ── br10: `Special_UpdateTrainerFansAfterLinkBattle` Gain / Lose / Min-1 ─────
@case("br10-update-trainer-fans-after-link-battle-gain-lose-and-min1-floor",
      "Special_UpdateTrainerFansAfterLinkBattle gains a fan on link win (3 -> 4) & loses fans on link loss down to floor of 1")
def br10_fan_club_after_link_battle():
    work = new_run_dir("frlg-br10-")
    hub = work / "hub"
    try:
        # RED starts at scene=2 with 3 initial fans (`0x0780`); BLUE starts at scene=2 with 2 fans (`0x0380`)!
        sb0 = SaveBuilder(player_name="RED", trainer_id=1001).postgame(team=[])
        sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb0.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
        sb0.var("VAR_FANCLUB_FAN_COUNTER", 0x0780)  # 3 fans
        sb0.party_add("ZAPDOS", 90, moves=["THUNDERBOLT"])

        sb1 = SaveBuilder(player_name="BLUE", trainer_id=2002).postgame(team=[])
        sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb1.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
        sb1.var("VAR_FANCLUB_FAN_COUNTER", 0x0380)  # 2 fans
        sb1.party_add("MAGIKARP", 5, moves=["SPLASH"])

        # Match 1: RED wins (`3 -> 4` fans), BLUE loses (`2 -> 1` fan)!
        d0_m1, d1_m1 = _run_quick_2p_colosseum(work, hub, sb0, sb1)
        fc0_m1 = dict(d0_m1.get("vars") or []).get("VAR_FANCLUB_FAN_COUNTER", 0)
        fc1_m1 = dict(d1_m1.get("vars") or []).get("VAR_FANCLUB_FAN_COUNTER", 0)
        require(bin(fc0_m1 >> 8).count("1") == 4, f"Winner RED must gain a 4th fan: {fc0_m1:#06x}")
        require(bin(fc1_m1 >> 8).count("1") == 1, f"Loser BLUE must drop from 2 to 1 fan: {fc1_m1:#06x}")

        # Match 2: BLUE loses again with only 1 fan -> last fan is NEVER lost (`num_fans == 1`)!
        sb0_m2 = SaveBuilder(player_name="RED", trainer_id=1001).postgame(team=[])
        sb0_m2.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb0_m2.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb0_m2.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
        sb0_m2.var("VAR_FANCLUB_FAN_COUNTER", fc0_m1)
        sb0_m2.party_add("ZAPDOS", 90, moves=["THUNDERBOLT"])

        sb1_m2 = SaveBuilder(player_name="BLUE", trainer_id=2002).postgame(team=[])
        sb1_m2.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb1_m2.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb1_m2.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
        sb1_m2.var("VAR_FANCLUB_FAN_COUNTER", fc1_m1)
        sb1_m2.party_add("MAGIKARP", 5, moves=["SPLASH"])
        d0_m2, d1_m2 = _run_quick_2p_colosseum(work, hub, sb0_m2, sb1_m2)
        fc0_m2 = dict(d0_m2.get("vars") or []).get("VAR_FANCLUB_FAN_COUNTER", 0)
        fc1_m2 = dict(d1_m2.get("vars") or []).get("VAR_FANCLUB_FAN_COUNTER", 0)
        require(bin(fc0_m2 >> 8).count("1") == 5, f"Winner RED must gain a 5th fan: {fc0_m2:#06x}")
        require(bin(fc1_m2 >> 8).count("1") == 1, f"Loser BLUE must retain minimum 1 fan: {fc1_m2:#06x}")
    finally:
        shutil.rmtree(work, ignore_errors=True)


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
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. br01,br09)")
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
    print(f"\nSUMMARY: {passed}/{total} Link Battle Records & Fan Club cases passed in {time.time() - t0:.2f}s.")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
