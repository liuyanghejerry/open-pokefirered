#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Union Room Real-Time Multi-Player Chat (`src/union_room_chat.c`,
`src/union_room_chat_display.c`) & Wireless Communication Status Screen
(`src/wireless_communication_status_screen.c`) Regression Suite (`uw01`–`uw10`).

Covers:
  uw01  Center 2F `(8, 3)` `MB_CABLE_CLUB_WIRELESS_MONITOR` (`0x8D`) gates (`!FLAG_SYS_POKEDEX_GET` & `!wireless_adapter`)
  uw02  Wireless Communication Status live tally across `0..16` hub slots (`trading`, `battling`, `union_room`, `communicating` + minigames)
  uw03  Wireless Communication Status 6-frame `pal_phase` (`0..14`) wave animation & `A`/`B` exit reception dialogue
  uw04  `UnionRoomDialog` `START`/`SELECT` backward compatibility + `R` entering `UnionRoomChat` with `r_toggle_disabled == 1`
  uw05  Real-time 2P chat typing, 15-char `MESSAGE_BUFFER_NCHAR` clamp, `START` broadcast, & live peer message reception
  uw06  Multi-player 3P–4P Union Room Chat (`join` announcements, ordered multi-peer broadcast log, & member `leave`)
  uw07  `SELECT` 5-row Swap Menu (`SELECT` cycling `(cursor+1)%5`, switching `UPPER`/`lower`/`SYMBOLS`/`REGISTER`/`EXIT`) & emoji chat
  uw08  `R` last-char case toggle on pages `0..=2` & `REGISTER` page `3` (`"Input text."`, `"Register text where?"` <=10 tail, & preset append)
  uw09  `B` backspace vs `"Quit chatting?"` (default `NO`), Leader 2-step disband ending chat for members, & Leader solo auto-exit
  uw10  `changed_registered` save-on-exit prompt (`NO` discards vs `YES` persists `union_room_registered_texts` across cold `CONTINUE` & `.sav`)
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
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
from link_wireless_multiplayer_regression import _close_peers, _norm, _record_all_text
from pc_storage_regression import _field_ack_ready
from save_builder import SaveBuilder

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

KB_UPPER = [
    "ABCDE",
    "FGHIJ",
    "KLMNO",
    "PQRST",
    "UVWXY",
    "Z    ",
    "01234",
    "56789",
    ".,!? ",
    "-/&… ",
]


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _chat_scr(g: Game) -> dict:
    return ((g.st().get("link") or {}).get("screen") or {})


def _move_kb_cursor(g: Game, target_row: int, target_col: int | None = None):
    for _ in range(30):
        sc = _chat_scr(g)
        r = int(sc.get("row", 0))
        if r == target_row:
            break
        diff_down = (target_row - r) % 10
        diff_up = (r - target_row) % 10
        g.tap("down" if diff_down <= diff_up else "up", gap=2)
    if target_col is not None:
        for _ in range(20):
            sc = _chat_scr(g)
            c = int(sc.get("col", 0))
            if c == target_col:
                break
            diff_r = (target_col - c) % 5
            diff_l = (c - target_col) % 5
            g.tap("right" if diff_r <= diff_l else "left", gap=2)


def _type_upper_string(g: Game, text: str):
    """Type an uppercase/digit/space string on page 0 (`UPPER`) of `UnionRoomChat`."""
    require(_chat_scr(g).get("page") == 0, f"expected page 0 UPPER, got {_chat_scr(g)}")
    for ch in text:
        pos = None
        for r_idx, row_str in enumerate(KB_UPPER):
            c_idx = row_str.find(ch)
            if c_idx != -1:
                pos = (r_idx, c_idx)
                break
        require(pos is not None, f"char {ch!r} not on UPPER page")
        _move_kb_cursor(g, pos[0], pos[1])
        g.tap("a", gap=2)


def _start_2p_union_chat(work: Path, hub: Path, *, name0: str = "RED", name1: str = "LEAF") -> tuple[Game, Game, Path, Path]:
    sb0 = SaveBuilder(player_name=name0, trainer_id=1111)
    sb0.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("PIDGEY", 15, moves=["TACKLE"])

    sb1 = SaveBuilder(player_name=name1, trainer_id=2222)
    sb1.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("EEVEE", 25, moves=["TACKLE"])
    sb1.party_add("PIDGEY", 15, moves=["TACKLE"])

    g0, sav0 = _spawn_ver_peer(work, hub, 0, sb0, wireless_adapter=True)
    g1, sav1 = _spawn_ver_peer(work, hub, 1, sb1, wireless_adapter=True)
    _enter_union_room(g0)
    _enter_union_room(g1)
    g0.step(10)
    g1.step(10)
    _open_union_partner_dialog(g0)
    g0.tap("r", gap=3)
    for _ in range(80):
        if g0.st().get("mode") == "union_room_chat" and g1.st().get("mode") == "union_room_chat":
            break
        g0.step(2)
        g1.step(2)
    require(g0.st().get("mode") == "union_room_chat" and g1.st().get("mode") == "union_room_chat",
            f"2P UnionRoomChat did not start on both peers: g0={g0.st().get('mode')} g1={g1.st().get('mode')}")
    return g0, g1, sav0, sav1


# ── uw01: Center 2F `(8, 3)` Wireless Monitor Gates ──────────────────────────
@case("uw01-center-2f-wireless-monitor-pokedex-and-adapter-gates",
      "Center 2F (8, 3) MB_CABLE_CLUB_WIRELESS_MONITOR shows adjustments msg without Pokédex & disconnected msg without Wireless Adapter")
def uw01_wireless_monitor_gates():
    work = new_run_dir("frlg-uw01-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", trainer_id=1001)
    sb.position("ViridianCity_PokemonCenter_2F", 8, 4)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.party_add("PIKACHU", 20, moves=["TACKLE"])
    sb.flag("FLAG_SYS_POKEDEX_GET", False)
    g, _ = _spawn_ver_peer(work, hub, 0, sb, wireless_adapter=True)
    try:
        # 1. Without `FLAG_SYS_POKEDEX_GET` -> `"It appears to be undergoing\nadjustments…"`
        g.face("up")
        g.tap("a", gap=2)
        seen1: list[str] = []
        for _ in range(40):
            st = g.st()
            _record_all_text(st, seen1)
            require(st.get("mode") != "wireless_status", "must NOT open wireless_status without Pokédex")
            if _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            elif seen1 and st.get("mode") == "overworld":
                break
            else:
                g.step(2)
        require("undergoing adjustments" in _norm(seen1), f"expected adjustments msg, got {_norm(seen1)!r}")

        # 2. Grant Pokédex, disable Wireless Adapter -> `"The Wireless Adapter is not\nconnected properly."`
        g.cmd(cmd="set_flag", name="FLAG_SYS_POKEDEX_GET", value=True)
        g.cmd(cmd="configure_link", hub_dir=str(hub.resolve()), wireless_adapter=False, player_slot=0)
        g.face("up")
        g.tap("a", gap=2)
        seen2: list[str] = []
        for _ in range(40):
            st = g.st()
            _record_all_text(st, seen2)
            require(st.get("mode") != "wireless_status", "must NOT open wireless_status without Wireless Adapter")
            if _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            elif seen2 and st.get("mode") == "overworld":
                break
            else:
                g.step(2)
        require("Wireless Adapter is not connected properly" in _norm(seen2),
                f"expected adapter disconnected msg, got {_norm(seen2)!r}")
    finally:
        _close_peers([g], work, "uw01")


# ── uw02: Wireless Communication Status Live Tally Across `0..16` Slots ──────
@case("uw02-wireless-status-live-tally-across-16-hub-slots",
      "Wireless Communication Status tallies Trade, Battle, Union Room, & Minigame peers across slots 0..15 in real time")
def uw02_wireless_status_live_tally():
    work = new_run_dir("frlg-uw02-")
    hub = work / "hub"
    hub.mkdir(parents=True, exist_ok=True)

    def _write_hub_peer(slot: int, **kwargs):
        rec = {
            "slot": slot,
            "name": f"P{slot}",
            "trainer_id": 1000 + slot,
            "female": False,
            "stars": 1,
            "wireless": True,
            "cable_service": 0,
            "wireless_group": 65535,
            "is_leader": False,
            "awaiting_linkup": False,
            "canceled": False,
            "in_seat": False,
            "seat_id": 0,
            "exit_room": False,
            "union_room": False,
            "map": "ViridianCity_PokemonCenter_2F",
            "x": 5,
            "y": 5,
            "greeting": "HI",
            "party": [],
            "trade_epoch": 0,
            "trade_offer": None,
            "trade_confirm": None,
            "trade_exit": False,
            "battle_turn": 0,
            "battle_actions": [],
            "minigame_mon_species": "",
            "minigame_ready": False,
            "minigame_aborted": False,
            "minigame_done": False,
            "minigame_jumps": 0,
            "minigame_excellents": 0,
            "minigame_berries": 0,
            "minigame_score": 0,
            "crush_berry": None,
            "crush_presses": 0,
            "seq": 1,
        }
        rec.update(kwargs)
        (hub / f"peer_{slot}.json").write_text(json.dumps(rec))

    # Populate slots across 1..15 (including slots >= 5 to verify 0..16 scan!):
    _write_hub_peer(1, wireless_group=3)                  # Trade #1
    _write_hub_peer(2, map="TradeCenter")                 # Trade #2
    _write_hub_peer(3, wireless_group=0)                  # Battle #1
    _write_hub_peer(6, map="BattleColosseum_4P")          # Battle #2 (slot 6 >= 5!)
    _write_hub_peer(7, union_room=True)                   # Union #1
    _write_hub_peer(8, union_room=True)                   # Union #2
    _write_hub_peer(9, union_room=True)                   # Union #3
    _write_hub_peer(11, wireless_group=4)                 # Jump (extra minigame #1)
    _write_hub_peer(12, wireless_group=5)                 # Berry Crush (extra minigame #2)
    _write_hub_peer(14, wireless_group=6)                 # Dodrio Pick (extra minigame #3, slot 14!)
    _write_hub_peer(15, union_room=True, canceled=True)   # Canceled -> MUST be ignored!

    sb = SaveBuilder(player_name="RED", trainer_id=1001)
    sb.position("ViridianCity_PokemonCenter_2F", 8, 4)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, _ = _spawn_ver_peer(work, hub, 0, sb, wireless_adapter=True)
    try:
        g.face("up")
        g.tap("a", gap=2)
        st = g.st()
        require(st.get("mode") == "wireless_status", f"expected wireless_status mode, got {st.get('mode')}")
        scr = (st.get("link") or {}).get("screen") or {}
        require(
            (scr.get("trading"), scr.get("battling"), scr.get("union_room"), scr.get("communicating")) == (2, 2, 3, 10),
            f"expected (2, 2, 3, 10), got {scr}",
        )

        # Dynamically add another Union Room peer at slot 13 while screen is open -> updates live!
        _write_hub_peer(13, union_room=True)
        g.step(2)
        scr2 = (g.st().get("link") or {}).get("screen") or {}
        require((scr2.get("union_room"), scr2.get("communicating")) == (4, 11),
                f"expected live update to union_room=4, communicating=11, got {scr2}")
    finally:
        _close_peers([g], work, "uw02")


# ── uw03: Wireless Status 6-Frame `pal_phase` Wave & Exit Reception Text ─────
@case("uw03-wireless-status-6-frame-wave-animation-and-exit-dialogue",
      "Wireless Status advances pal_phase (0..14) every 6 frames & pressing B shows reception counter prompt")
def uw03_wireless_status_wave_and_exit():
    work = new_run_dir("frlg-uw03-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", trainer_id=1001)
    sb.position("ViridianCity_PokemonCenter_2F", 8, 4)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, _ = _spawn_ver_peer(work, hub, 0, sb, wireless_adapter=True)
    try:
        g.face("up")
        g.tap("a", gap=1)  # opens screen (`pal_phase` = 0, `pal_counter` = 0 + gap)
        sc0 = (g.st().get("link") or {}).get("screen") or {}
        p0 = int(sc0.get("pal_phase", 0))
        img0 = work / "wave0.png"
        img1 = work / "wave1.png"
        g.cmd(cmd="capture_frame", path=str(img0))

        # Step 6 frames -> `pal_phase` MUST increment by 1 (`(p0 + 1) % 14`) and change wave pixels!
        g.step(6)
        sc1 = (g.st().get("link") or {}).get("screen") or {}
        p1 = int(sc1.get("pal_phase", 0))
        require(p1 == (p0 + 1) % 14, f"expected pal_phase {(p0 + 1) % 14} after 6 frames, got {p1} (was {p0})")
        g.cmd(cmd="capture_frame", path=str(img1))
        require(img0.read_bytes() != img1.read_bytes(), "Wireless Status wave animation must change rendered pixels")

        # Step 14*6 = 84 frames -> full 14-step cycle wraps back to p1!
        g.step(84)
        sc_wrap = (g.st().get("link") or {}).get("screen") or {}
        require(int(sc_wrap.get("pal_phase", -1)) == p1, f"expected wrap back to {p1} after 14*6 frames, got {sc_wrap}")

        # Press `B` -> closes `wireless_status` and shows `"Participants are asked to step up\nto the reception counter."`
        g.tap("b", gap=2)
        seen: list[str] = []
        for _ in range(40):
            st = g.st()
            _record_all_text(st, seen)
            if _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            elif seen and st.get("mode") == "overworld":
                break
            else:
                g.step(2)
        require("Participants are asked to step up to the reception counter." in _norm(seen),
                f"expected reception counter exit text, got {_norm(seen)!r}")
    finally:
        _close_peers([g], work, "uw03")


# ── uw04: `UnionRoomDialog` Backward Compat + `R` Enters Chat (HELP Suppressed)
@case("uw04-union-dialog-compat-and-r-opens-chat-without-help-hijack",
      "UnionRoomDialog keeps START=TrainerCard working, then R opens UnionRoomChat with r_toggle_disabled=1 (no HELP overlay)")
def uw04_dialog_compat_and_r_chat():
    work = new_run_dir("frlg-uw04-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=1111)
    sb0.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("PIDGEY", 15, moves=["TACKLE"])

    sb1 = SaveBuilder(player_name="LEAF", trainer_id=2222)
    sb1.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("EEVEE", 25, moves=["TACKLE"])
    sb1.party_add("PIDGEY", 15, moves=["TACKLE"])

    g0, _ = _spawn_ver_peer(work, hub, 0, sb0, wireless_adapter=True)
    g1, _ = _spawn_ver_peer(work, hub, 1, sb1, wireless_adapter=True)
    peers = [g0, g1]
    try:
        _enter_union_room(g0)
        _enter_union_room(g1)
        g0.step(10)
        g1.step(10)

        # 1. `START` in `UnionRoomDialog` still opens partner's `TrainerCard`!
        _open_union_partner_dialog(g0)
        g0.tap("start", gap=4)
        require(g0.st().get("trainer_card_back") is not None or g0.st().get("mode") == "trainer_card",
                f"START in UnionRoomDialog must open TrainerCard: {g0.st().get('mode')}")
        for _ in range(30):
            if g0.st().get("mode") == "overworld":
                break
            g0.tap("b", gap=3)

        # 2. Re-open `UnionRoomDialog` and press `R` (with default `button_mode == 0` HELP!) -> opens `union_room_chat`, NOT HELP!
        _open_union_partner_dialog(g0)
        g0.tap("r", gap=4)
        for _ in range(60):
            if g0.st().get("mode") == "union_room_chat" and g1.st().get("mode") == "union_room_chat":
                break
            g0.step(2)
            g1.step(2)
        require(g0.st().get("mode") == "union_room_chat" and g1.st().get("mode") == "union_room_chat",
                f"R in UnionRoomDialog must open union_room_chat on both peers: g0={g0.st().get('mode')} g1={g1.st().get('mode')}")
        g0.step(2)
        g1.step(2)
        sc0, sc1 = _chat_scr(g0), _chat_scr(g1)
        require(sc0.get("is_leader") is True and sc1.get("is_leader") is False, f"Leader/Member roles wrong: {sc0} / {sc1}")
        require("LEAF joined the chat." in (sc0.get("messages") or []), f"Leader must see join announcement: {sc0.get('messages')}")
    finally:
        _close_peers(peers, work, "uw04")


# ── uw05: Real-Time 2P Chat Typing, 15-Char Clamp & `START` Broadcast ────────
@case("uw05-2p-realtime-chat-15char-clamp-start-broadcast-and-clear",
      "Typing clamps buffer at 15 chars, START broadcasts 'NAME: BUFFER' & clears buffer, and peer receives message live")
def uw05_2p_broadcast_and_clamp():
    work = new_run_dir("frlg-uw05-")
    hub = work / "hub"
    g0, g1, _, _ = _start_2p_union_chat(work, hub)
    peers = [g0, g1]
    try:
        # Type 17 'A's at (0,0) -> clamped to 15!
        for _ in range(17):
            g0.tap("a", gap=2)
        require(_chat_scr(g0).get("buffer") == "A" * 15 and _chat_scr(g0).get("buffer_len") == 15,
                f"buffer must clamp at 15 chars: {_chat_scr(g0)}")
        # Clear via 15 `B` backspaces (without triggering `AskQuit`!), then type `"HI LEAF"` and press `START`!
        for _ in range(15):
            g0.tap("b", gap=2)
        require(_chat_scr(g0).get("buffer") == "" and _chat_scr(g0).get("stage") == "Typing",
                f"15 backspaces must empty buffer and remain in Typing: {_chat_scr(g0)}")

        _type_upper_string(g0, "HI LEAF")
        require(_chat_scr(g0).get("buffer") == "HI LEAF", f"expected 'HI LEAF', got {_chat_scr(g0)}")
        g0.tap("start", gap=3)
        require(_chat_scr(g0).get("buffer") == "", f"START must clear buffer after sending: {_chat_scr(g0)}")
        g1.step(4)
        require("RED: HI LEAF" in (_chat_scr(g1).get("messages") or []),
                f"Partner LEAF must receive 'RED: HI LEAF' in real time: {_chat_scr(g1).get('messages')}")

        # Partner replies `"YO RED"`!
        _type_upper_string(g1, "YO RED")
        g1.tap("start", gap=3)
        g0.step(4)
        require("LEAF: YO RED" in (_chat_scr(g0).get("messages") or []),
                f"Leader RED must receive 'LEAF: YO RED': {_chat_scr(g0).get('messages')}")
    finally:
        _close_peers(peers, work, "uw05")


# ── uw06: Multi-Player 3P–4P Union Room Chat (`join`, Broadcasts & `leave`) ──
@case("uw06-multiplayer-4p-union-chat-join-ordering-and-member-leave",
      "3rd & 4th Union Room peers join active chat room, broadcast ordered multi-peer messages, & announce member leave")
def uw06_multiplayer_4p_chat():
    work = new_run_dir("frlg-uw06-")
    hub = work / "hub"
    g0, g1, _, _ = _start_2p_union_chat(work, hub, name0="RED", name1="BLUE")
    peers = [g0, g1]
    try:
        # Spawn 3rd (`LEAF`) and 4th (`GARY`) wireless peers into `UnionRoom` and have them join chat via `R`!
        for slot, pname in ((2, "LEAF"), (3, "GARY")):
            sb = SaveBuilder(player_name=pname, trainer_id=3000 + slot)
            sb.position("ViridianCity_PokemonCenter_2F", 6, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            sb.flag("FLAG_SYS_POKEDEX_GET", True)
            sb.party_add("PIKACHU", 20, moves=["TACKLE"])
            sb.party_add("PIDGEY", 15, moves=["TACKLE"])
            gx, _ = _spawn_ver_peer(work, hub, slot, sb, wireless_adapter=True)
            peers.append(gx)
            _enter_union_room(gx)
            gx.step(10)
            _open_union_partner_dialog(gx)
            gx.tap("r", gap=4)
            require(gx.st().get("mode") == "union_room_chat", f"{pname} must join active UnionRoomChat: {gx.st().get('mode')}")

        for gx in peers:
            gx.step(4)
        require(len(_chat_scr(g0).get("active_members") or []) == 4,
                f"All 4 peers must be active members: {_chat_scr(g0)}")
        msgs0 = _chat_scr(g0).get("messages") or []
        require("LEAF joined the chat." in msgs0 and "GARY joined the chat." in msgs0,
                f"3rd & 4th join announcements missing: {msgs0}")

        # `LEAF` (`peers[2]`) and `GARY` (`peers[3]`) each send a message; all 4 peers observe identical order!
        _type_upper_string(peers[2], "GG")
        peers[2].tap("start", gap=3)
        _type_upper_string(peers[3], "WP")
        peers[3].tap("start", gap=3)
        for gx in peers:
            gx.step(4)
        for gx in peers:
            m = _chat_scr(gx).get("messages") or []
            require("LEAF: GG" in m and "GARY: WP" in m and m.index("LEAF: GG") < m.index("GARY: WP"),
                    f"Peer chat log out of order: {m}")

        # Member `GARY` (`peers[3]`) quits (`B` -> `AskQuit` cursor=1 -> `Up` cursor=0 YES -> `A`); remaining 3 stay in chat and see `"GARY left the chat."`!
        peers[3].tap("b", gap=2)
        require(_chat_scr(peers[3]).get("stage") == "AskQuit" and _chat_scr(peers[3]).get("prompt_cursor") == 1,
                f"AskQuit must default to NO (1): {_chat_scr(peers[3])}")
        peers[3].tap("up", gap=2)
        peers[3].tap("a", gap=3)
        require(peers[3].st().get("mode") == "overworld", f"Member GARY must exit to UnionRoom overworld: {peers[3].st().get('mode')}")
        for gx in peers[:3]:
            gx.step(4)
            require(gx.st().get("mode") == "union_room_chat" and "GARY left the chat." in (_chat_scr(gx).get("messages") or []),
                    f"Remaining 3 peers must stay in chat and see 'GARY left the chat.': {_chat_scr(gx)}")
    finally:
        _close_peers(peers, work, "uw06")


# ── uw07: `SELECT` 5-Row Swap Menu (`SELECT` Cycle) & Emoji Typing ───────────
@case("uw07-select-swap-menu-cycling-pages-and-emoji-broadcast",
      "SELECT opens 5-row SwapMenu, SELECT inside menu cycles (cursor+1)%5, switches lower/SYMBOLS/EXIT, & broadcasts emojis")
def uw07_swap_menu_and_emojis():
    work = new_run_dir("frlg-uw07-")
    hub = work / "hub"
    g0, g1, _, _ = _start_2p_union_chat(work, hub)
    peers = [g0, g1]
    try:
        # Open Swap Menu via `SELECT` (starts at `cursor == 0` `UPPER`), press `SELECT` to cycle `0 -> 1 -> 2` (`SYMBOLS`)!
        g0.tap("select", gap=2)
        require(_chat_scr(g0).get("stage") == "SwapMenu" and _chat_scr(g0).get("prompt_cursor") == 0,
                f"expected SwapMenu cursor=0: {_chat_scr(g0)}")
        g0.tap("select", gap=2)
        require(_chat_scr(g0).get("prompt_cursor") == 1, "SELECT must cycle SwapMenu cursor 0 -> 1")
        g0.tap("select", gap=2)
        require(_chat_scr(g0).get("prompt_cursor") == 2, "SELECT must cycle SwapMenu cursor 1 -> 2 (SYMBOLS)")
        g0.tap("a", gap=2)
        require(_chat_scr(g0).get("stage") == "Typing" and _chat_scr(g0).get("page") == 2 and _chat_scr(g0).get("page_name") == "SYMBOLS",
                f"expected SYMBOLS page 2: {_chat_scr(g0)}")

        # Type emoji `(0, 0)` (`😏`) and `(2, 3)` (`⚡`), then switch to `lower` (`page=1`) and type `'a'`!
        _move_kb_cursor(g0, 0, 0)
        g0.tap("a", gap=2)
        _move_kb_cursor(g0, 2, 3)
        g0.tap("a", gap=2)
        g0.tap("select", gap=2)  # cursor starts at 2 (`SYMBOLS`)
        g0.tap("up", gap=2)      # cursor -> 1 (`lower`)
        g0.tap("a", gap=2)
        require(_chat_scr(g0).get("page") == 1 and _chat_scr(g0).get("page_name") == "lower", f"expected lower page: {_chat_scr(g0)}")
        _move_kb_cursor(g0, 0, 0)
        g0.tap("a", gap=2)
        require(_chat_scr(g0).get("buffer") == "😏⚡a", f"expected '😏⚡a', got {_chat_scr(g0)}")
        g0.tap("start", gap=3)
        g1.step(4)
        require("RED: 😏⚡a" in (_chat_scr(g1).get("messages") or []),
                f"Emoji + lowercase chat must broadcast intact: {_chat_scr(g1).get('messages')}")

        # Verify `EXIT` (row 4 in SwapMenu) opens `AskQuit` (`Quit chatting?`, cursor=1 `NO`)!
        g0.tap("select", gap=2)  # cursor=1
        for _ in range(3):
            g0.tap("select", gap=2)  # 1 -> 2 -> 3 -> 4 (`EXIT`)
        require(_chat_scr(g0).get("prompt_cursor") == 4, f"expected cursor=4 EXIT: {_chat_scr(g0)}")
        g0.tap("a", gap=2)
        require(_chat_scr(g0).get("stage") == "AskQuit" and _chat_scr(g0).get("prompt_cursor") == 1,
                f"SwapMenu EXIT must open AskQuit (cursor=1 NO): {_chat_scr(g0)}")
    finally:
        _close_peers(peers, work, "uw07")


# ── uw08: `R` Case Toggle & `REGISTER` Page (`Input text.` / Tail `<=10`) ────
@case("uw08-r-case-toggle-and-register-page-input-notice-and-10char-tail",
      "R toggles case of last char on pages 0..2, shows 'Input text.' on empty REGISTER, & registers last <=10 chars")
def uw08_r_case_and_register():
    work = new_run_dir("frlg-uw08-")
    hub = work / "hub"
    g0, g1, _, _ = _start_2p_union_chat(work, hub)
    peers = [g0, g1]
    try:
        # 1. On page 0 (`UPPER`), type `"AB"`, press `R` -> toggles ONLY last char to `"Ab"`, press `R` again -> `"AB"`!
        _type_upper_string(g0, "AB")
        require(_chat_scr(g0).get("buffer") == "AB", f"got {_chat_scr(g0)}")
        g0.tap("r", gap=2)
        require(_chat_scr(g0).get("buffer") == "Ab" and g0.st().get("mode") == "union_room_chat",
                f"R must toggle last char to 'Ab' without opening HELP: {_chat_scr(g0)}")
        g0.tap("r", gap=2)
        require(_chat_scr(g0).get("buffer") == "AB", f"second R must toggle back to 'AB': {_chat_scr(g0)}")

        # Clear buffer (`B` twice), switch to `REGISTER` (`page=3`), press `R` with empty buffer -> `"Input text."`!
        g0.tap("b", gap=2)
        g0.tap("b", gap=2)
        g0.tap("select", gap=2)
        for _ in range(3):
            g0.tap("down", gap=2)  # cursor -> 3 (`REGISTER`)
        g0.tap("a", gap=2)
        require(_chat_scr(g0).get("page") == 3, f"expected REGISTER page 3: {_chat_scr(g0)}")
        g0.tap("r", gap=2)
        require(_chat_scr(g0).get("stage") == "InputTextNotice" and _chat_scr(g0).get("prompt_text") == "Input text.",
                f"empty buffer R on REGISTER must show 'Input text.': {_chat_scr(g0)}")
        g0.tap("a", gap=2)
        require(_chat_scr(g0).get("stage") == "Typing", "A dismisses InputTextNotice")

        # 2. Switch to `UPPER`, type 12 chars `"XX0123456789"`, switch back to `REGISTER`, press `R` -> `"Register text where?"`, overwrite row 2 with tail 10 chars `"0123456789"`!
        g0.tap("select", gap=2)
        g0.tap("up", gap=2)
        g0.tap("up", gap=2)
        g0.tap("up", gap=2)  # cursor -> 0 (`UPPER`)
        g0.tap("a", gap=2)
        _type_upper_string(g0, "XX0123456789")
        require(_chat_scr(g0).get("buffer") == "XX0123456789", f"got {_chat_scr(g0)}")

        g0.tap("select", gap=2)
        for _ in range(3):
            g0.tap("down", gap=2)
        g0.tap("a", gap=2)
        g0.tap("r", gap=2)
        require(_chat_scr(g0).get("stage") == "RegisterWhere", f"expected RegisterWhere: {_chat_scr(g0)}")
        for _ in range(15):
            if _chat_scr(g0).get("prompt_cursor") == 2:
                break
            g0.tap("down", gap=2)
        g0.tap("a", gap=2)
        sc_reg = _chat_scr(g0)
        require(sc_reg.get("changed_registered") is True and sc_reg["registered_texts"][2] == "0123456789",
                f"row 2 must be overwritten with tail 10 chars '0123456789': {sc_reg}")

        # Clear buffer to 8 chars (`"XX012345"`), press `A` on row 2 (`"0123456789"`) -> appends preset + space clamped to 15 chars (`"XX0123450123456"`)!
        for _ in range(4):
            g0.tap("b", gap=2)
        g0.tap("a", gap=2)
        require(_chat_scr(g0).get("buffer") == "XX0123450123456" and _chat_scr(g0).get("buffer_len") == 15,
                f"REGISTER A must append preset+' ' clamped to 15 chars: {_chat_scr(g0)}")
    finally:
        _close_peers(peers, work, "uw08")


# ── uw09: Leader 2-Step Disband vs Member Leave Triggering Leader Auto-Exit ──
@case("uw09-leader-disband-ends-chat-for-members-and-solo-leader-auto-exits",
      "Leader ConfirmLeaderLeave disbands chat for members; if last member leaves first, Leader shows 'Exiting the chat‥' & exits")
def uw09_disband_and_solo_leader_exit():
    # Part A: Leader disbands -> Member sees `"The LEADER, RED, has\nleft, ending the chat."` and exits!
    work_a = new_run_dir("frlg-uw09a-")
    hub_a = work_a / "hub"
    g0, g1, _, _ = _start_2p_union_chat(work_a, hub_a, name0="RED", name1="LEAF")
    try:
        # `NO` on `AskQuit` returns to `Typing`!
        g0.tap("b", gap=2)
        require(_chat_scr(g0).get("stage") == "AskQuit" and _chat_scr(g0).get("prompt_cursor") == 1, f"{_chat_scr(g0)}")
        g0.tap("a", gap=2)  # NO
        require(_chat_scr(g0).get("stage") == "Typing", "NO on AskQuit must return to Typing")

        # Now `YES` on `AskQuit` -> `ConfirmLeaderLeave` (default `NO` = 1) -> `YES` disbands!
        g0.tap("b", gap=2)
        g0.tap("up", gap=2)
        g0.tap("a", gap=2)
        require(
            _chat_scr(g0).get("stage") == "ConfirmLeaderLeave"
            and _chat_scr(g0).get("prompt_cursor") == 1
            and "LEADER leaves" in str(_chat_scr(g0).get("prompt_text")),
            f"expected ConfirmLeaderLeave default NO: {_chat_scr(g0)}",
        )
        g0.tap("up", gap=2)  # YES
        g0.tap("a", gap=3)
        require(g0.st().get("mode") == "overworld", f"Leader must exit to overworld: {g0.st().get('mode')}")

        g1.step(2)
        sc1 = _chat_scr(g1)
        require(sc1.get("stage") == "ExitingNotice" and "The LEADER, RED, has\nleft, ending the chat." == sc1.get("prompt_text"),
                f"Member must see exact Leader disband notice: {sc1}")
        g1.tap("a", gap=3)
        require(g1.st().get("mode") == "overworld", f"Member must exit after Leader disband notice: {g1.st().get('mode')}")
    finally:
        _close_peers([g0, g1], work_a)

    # Part B: Only remote member leaves -> Leader left alone (`<2` members) shows `"Exiting the chat‥"` and exits!
    work_b = new_run_dir("frlg-uw09b-")
    hub_b = work_b / "hub"
    g0b, g1b, _, _ = _start_2p_union_chat(work_b, hub_b, name0="RED", name1="LEAF")
    try:
        g1b.tap("b", gap=2)
        g1b.tap("up", gap=2)
        g1b.tap("a", gap=3)  # LEAF leaves!
        require(g1b.st().get("mode") == "overworld", "Member LEAF exited")

        g0b.step(2)
        sc0b = _chat_scr(g0b)
        require(sc0b.get("stage") == "ExitingNotice" and sc0b.get("prompt_text") == "Exiting the chat‥",
                f"Solo Leader must show 'Exiting the chat‥': {sc0b}")
        g0b.tap("a", gap=3)
        require(g0b.st().get("mode") == "overworld", "Solo Leader exited cleanly")
    finally:
        _close_peers([g0b, g1b], work_b, "uw09")


# ── uw10: `changed_registered` Save Prompt (`NO` Discards vs `YES` Persists) ─
@case("uw10-changed-registered-save-prompt-no-discards-and-yes-persists-sav",
      "SavePrompt defaults to NO (discarding unsaved preset) & YES saves union_room_registered_texts across cold CONTINUE & .sav")
def uw10_save_registered_texts():
    work = new_run_dir("frlg-uw10-")
    hub = work / "hub"
    g0, g1, sav0, _ = _start_2p_union_chat(work, hub)
    peers = [g0, g1]
    try:
        # 1. Register `"GG EZ"` into row 0 on Member `g1`, then quit & pick default `NO` on `SavePrompt` -> NOT saved to disk!
        _type_upper_string(g1, "GG EZ")
        g1.tap("select", gap=2)
        for _ in range(3):
            g1.tap("down", gap=2)
        g1.tap("a", gap=2)  # page 3 REGISTER
        g1.tap("r", gap=2)  # RegisterWhere
        for _ in range(15):
            if _chat_scr(g1).get("prompt_cursor") == 0:
                break
            g1.tap("down", gap=2)
        g1.tap("a", gap=2)
        for _ in range(5):
            g1.tap("b", gap=2)  # clear 5-char buffer
        g1.tap("b", gap=2)      # AskQuit
        g1.tap("up", gap=2)
        g1.tap("a", gap=2)      # YES leave -> enters `SavePrompt` (default `cursor == 1` `NO`!)
        require(
            _chat_scr(g1).get("stage") == "SavePrompt"
            and _chat_scr(g1).get("prompt_cursor") == 1
            and "The registered text has been changed." in str(_chat_scr(g1).get("prompt_text")),
            f"expected SavePrompt default NO: {_chat_scr(g1)}",
        )
        g1.tap("a", gap=3)  # Confirm `NO`!
        require(g1.st().get("mode") == "overworld", "g1 exited after SavePrompt NO")
        require(g1.st()["union_room_registered_texts"][0] != "GG EZ",
                f"SavePrompt NO must discard modified registered_texts: {g1.st()['union_room_registered_texts']}")

        # 2. Meanwhile `g0` saw solo `ExitingNotice`; register `"HELLO!"` on `g0` first? Wait: `g0` is already in `ExitingNotice`!
        # Let's dismiss `g0`'s `ExitingNotice`, re-open chat via `"EnterUnionRoomChat"` or `g1` dialog, register `"WIN 99"`, and pick `YES` on `SavePrompt`!
        g0.step(2)
        g0.tap("a", gap=3)
        require(g0.st().get("mode") == "overworld", "g0 exited solo chat")

        _open_union_partner_dialog(g0)
        g0.tap("r", gap=4)
        for _ in range(60):
            if g0.st().get("mode") == "union_room_chat" and g1.st().get("mode") == "union_room_chat":
                break
            g0.step(2)
            g1.step(2)
        _type_upper_string(g0, "WIN 99")
        g0.tap("select", gap=2)
        for _ in range(3):
            g0.tap("down", gap=2)
        g0.tap("a", gap=2)
        g0.tap("r", gap=2)
        for _ in range(15):
            if _chat_scr(g0).get("prompt_cursor") == 0:
                break
            g0.tap("down", gap=2)
        g0.tap("a", gap=2)  # Registered `"WIN 99"` at row 0!
        for _ in range(6):
            g0.tap("b", gap=2)
        g0.tap("b", gap=2)   # AskQuit
        g0.tap("up", gap=2)
        g0.tap("a", gap=2)   # ConfirmLeaderLeave
        g0.tap("up", gap=2)
        g0.tap("a", gap=2)   # SavePrompt (`cursor == 1` NO)
        require(_chat_scr(g0).get("stage") == "SavePrompt", f"expected SavePrompt on Leader: {_chat_scr(g0)}")
        g0.tap("up", gap=2)  # cursor -> 0 (`YES`)
        g0.tap("a", gap=4)   # Saves with `SE_SAVE`!
        require(g0.st().get("mode") == "overworld", "g0 exited after SavePrompt YES")
        require(g0.st()["union_room_registered_texts"][0] == "WIN 99", f"in-RAM registered_texts not updated: {g0.st()['union_room_registered_texts']}")

        saved_json = json.loads(sav0.read_text())
        require((saved_json.get("union_room_registered_texts") or [None])[0] == "WIN 99",
                f"SavePrompt YES must persist union_room_registered_texts to save.json: {saved_json.get('union_room_registered_texts')}")

        sav_bin = work / "reg.sav"
        subprocess.run([str(BIN), "--load", str(sav0), "--export-sav", str(sav_bin)], check=True, capture_output=True)
    finally:
        _close_peers(peers, work / "peers_tmp")

    # Cold boot from 128 KiB `.sav` and verify `"WIN 99"` persisted!
    cold_dir = work / "cold"
    cold_dir.mkdir(parents=True, exist_ok=True)
    g_cold = Game(save_path=sav_bin, cwd=cold_dir, automatic_repels=True)
    try:
        g_cold.wait("control_ready", 400)
        require(g_cold.st()["union_room_registered_texts"][0] == "WIN 99",
                f"128 KiB .sav cold CONTINUE must restore 'WIN 99': {g_cold.st()['union_room_registered_texts']}")
    finally:
        _close_peers([g_cold], work, "uw10")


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
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. uw01,uw08)")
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
    print(f"\nSUMMARY: {passed}/{total} Union Room Chat & Wireless Status cases passed in {time.time() - t0:.2f}s.")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
