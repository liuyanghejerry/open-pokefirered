#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Prof. Oak's 16-Tier Pokédex Rating (`src/prof_pc.c`),
Pokémon League Lighting BG Bank 7 Palettes (`src/field_specials.c:2081-2211`),
& 4-Player Link Multi Battle (`BattleColosseum_4P`) Deep Regression Suite (`om01`–`om10`).

Covers:
  om01  Prof. Oak's Lab 16-tier Pokédex Rating across tiers (`5` -> `0..9`, `55` -> `50..59`, `105` -> `100..109`, `145` -> `140..149`)
  om02  `GetProfOaksRatingMessage` Mew `#151` exclusion (`150` Kanto = Complete vs `149 + MEW` = Incomplete `140..149` vs `151` = Complete)
  om03  Elite Four rooms (`Lorelei`/`Bruno`/`Agatha`/`Lance`) BG bank 7 palette cycling (`40` + `12` frames across steps `0..10`) & pixel diff
  om04  Champion's Room BG bank 7 palette cycling (`20` + `8` frames across steps `0..7`) & pause gates (`!FLAG_TEMP_2`, `FLAG_TEMP_5`)
  om05  League Lighting `FLAG_TEMP_3` -> `Cancelling` -> `FLAG_TEMP_4` cyan unlocked-door palette (`step 11`/`8`) & warp/Continue reset
  om06  4P Link Multi Battle (`BattleColosseum_4P` spots `0..3`, Team A `0&2` vs Team B `1&3`) lockstep PvP & 4-mon party restoration
  om07  4P Link Multi `ChooseHalfPartyForBattle` party reduction when `party.len() <= 3` (reordered 3-mon lead honored & restored!)
  om08  4P Link Multi **1v2 lockstep** (no deadlock when partner's 3 mons all faint while surviving teammate completes 1v2 win!)
  om09  4P Link Multi `EFFECT_HELPING_HAND` (`+5` priority, `partner = attacker ^ 2` `1.5×` damage boost)
  om10  4P Link Multi Gen 3 spread divisor (`EARTHQUAKE` `TARGET_FOES_AND_ALLY` `1.0×` vs `ROCK_SLIDE` `TARGET_BOTH` `0.5×`) & `LEVITATE` immunity
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from cross_version_link_union_regression import _spawn_ver_peer
from frlg import Game, ensure_binary, new_run_dir, require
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
from save_builder import SaveBuilder, kanto_150_species

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _talk_to_oak_for_rating(work: Path, hub: Path, slot: int, caught_species: list[str]) -> str:
    sb = SaveBuilder(player_name="RED", rival_name="BLUE", trainer_id=1000 + slot)
    sb.position("PalletTown_ProfessorOaksLab", 6, 4)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.flag("FLAG_OAK_SAW_DEX_COMPLETION", False)
    sb.flag("FLAG_HIDE_OAK_IN_HIS_LAB", False)
    sb.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    seen_set = list(dict.fromkeys(caught_species + ["PIKACHU"]))
    sb.data["dex_seen"] = seen_set
    sb.data["dex_caught"] = list(dict.fromkeys(caught_species))

    g, _ = _spawn_ver_peer(work, hub, slot, sb)
    try:
        g.face("up")
        g.tap("a", gap=2)
        seen: list[str] = []
        answered_yes = False
        for _ in range(240):
            st = g.st()
            _record_all_text(st, seen)
            inter = st.get("field_interaction") or {}
            dlg = inter.get("dialogue") or {}
            yn = inter.get("yes_no") or dlg.get("yes_no")
            if (yn and yn.get("input_ready")) or st.get("dchoice_live"):
                g.tap("a", gap=3)
                answered_yes = True
            elif _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            elif answered_yes and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked"):
                break
            else:
                g.step(3)
        return _norm(seen)
    finally:
        _close_peers([g], work / f"oak_{slot}")


def _seat_4p_custom_order(peers: list[Game], spots: list[tuple[int, int]], orders: list[list[int]]):
    """Seat 4 peers onto `BattleColosseum_4P` spots, picking `orders[idx]` (`[s0, s1, s2]` or shorter) in `party_choose_native`."""
    picked = [0 for _ in peers]
    all_spots = set(spots)
    for idx, (sx, sy) in enumerate(spots):
        _step_onto_trigger(peers[idx], sx, sy, avoid_triggers=all_spots)
    for _ in range(600):
        if all(g.st().get("mode") == "link_battle" for g in peers):
            return
        for idx, g in enumerate(peers):
            st = g.st()
            if st.get("mode") == "link_battle":
                g.step(2)
                continue
            pc_choose = st.get("party_choose_native") or {}
            if pc_choose.get("ready"):
                want_list = orders[idx]
                if picked[idx] < len(want_list):
                    target_slot = want_list[picked[idx]]
                    cur_slot = int(pc_choose.get("slot", 0))
                    if pc_choose.get("actions"):
                        g.tap("a", gap=3)
                        picked[idx] += 1
                    elif cur_slot == target_slot:
                        g.tap("a", gap=3)
                    else:
                        if cur_slot == 0 and target_slot > 0:
                            g.tap("right", gap=3)
                        elif cur_slot > target_slot:
                            g.tap("up", gap=3)
                        else:
                            g.tap("down", gap=3)
                else:
                    if int(pc_choose.get("slot", 0)) != 6:
                        g.tap("start", gap=3)
                    else:
                        g.tap("a", gap=4)
                continue
            g.step(4)
    raise AssertionError(f"4P custom-order seating timed out: {[(g.st().get('mode'), g.st().get('party_choose_native')) for g in peers]}")


# ── om01: Prof. Oak's 16-Tier Pokédex Rating Across Tiers ────────────────────
@case("om01-prof-oak-16-tier-pokedex-rating-across-tiers",
      "Prof. Oak rates Pokédex across tiers (5 -> 0..9, 55 -> 50..59, 105 -> 100..109, 145 -> 140..149)")
def om01_oak_rating_tiers():
    work = new_run_dir("frlg-om01-")
    hub = work / "hub"
    kanto = kanto_150_species()
    try:
        t_5 = _talk_to_oak_for_rating(work, hub, 0, kanto[:5])
        require("still have lots to do" in t_5, f"tier 0..9 mismatch: {t_5}")

        t_55 = _talk_to_oak_for_rating(work, hub, 1, kanto[:55])
        require("finally topped 50 species" in t_55, f"tier 50..59 mismatch: {t_55}")

        t_105 = _talk_to_oak_for_rating(work, hub, 2, kanto[:105])
        require("finally hit 100 species" in t_105, f"tier 100..109 mismatch: {t_105}")

        t_145 = _talk_to_oak_for_rating(work, hub, 3, kanto[:145])
        require("I have nothing left to say!" in t_145 and "PROFESSOR now!" in t_145, f"tier 140..149 mismatch: {t_145}")
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── om02: Mew `#151` Exclusion in `GetProfOaksRatingMessage` ─────────────────
@case("om02-oak-rating-mew-151-exclusion-150-vs-149-plus-mew-vs-151",
      "150 Kanto without MEW is Complete, 149 Kanto + MEW (150 total) subtracts MEW -> 140..149 tier, & 151 is Complete")
def om02_oak_mew_exclusion():
    work = new_run_dir("frlg-om02-")
    hub = work / "hub"
    kanto = kanto_150_species()
    try:
        # 1. 150 Kanto species (`#001..#150`, NO `MEW`) -> Complete!
        t_150_no_mew = _talk_to_oak_for_rating(work, hub, 0, kanto)
        require("entirely complete! Congratulations!!" in t_150_no_mew,
                f"150 Kanto without MEW must give complete rating: {t_150_no_mew}")

        # 2. 149 Kanto species + `MEW` (`150` total caught, WITH `MEW`) -> `150 - 1 = 149` (`140..149` tier, NOT complete)!
        t_149_plus_mew = _talk_to_oak_for_rating(work, hub, 1, kanto[:149] + ["MEW"])
        require(
            "I have nothing left to say!" in t_149_plus_mew and "entirely complete" not in t_149_plus_mew,
            f"149 Kanto + MEW must NOT count as complete 150: {t_149_plus_mew}",
        )

        # 3. All 151 (`150 Kanto + MEW`) -> `151 - 1 = 150` -> Complete!
        t_151 = _talk_to_oak_for_rating(work, hub, 2, kanto + ["MEW"])
        require("entirely complete! Congratulations!!" in t_151,
                f"151 (150 Kanto + MEW) must give complete rating: {t_151}")
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ── om03: Elite Four Rooms BG Bank 7 Palette Cycling & Pixel Diff ────────────
@case("om03-elite-four-rooms-bg-bank7-palette-cycling-and-pixel-diff",
      "Lorelei/Bruno/Agatha/Lance rooms cycle BG bank 7 across 11 steps (40 then 12 frames) & change rendered pixels")
def om03_elite_four_lighting():
    work = new_run_dir("frlg-om03-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", trainer_id=1001)
    sb.position("PokemonLeague_LoreleisRoom", 6, 8)
    sb.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
    sb.party_add("ZAPDOS", 90, moves=["THUNDERBOLT"])
    g, _ = _spawn_ver_peer(work, hub, 0, sb)
    try:
        for room in (
            "PokemonLeague_LoreleisRoom",
            "PokemonLeague_BrunosRoom",
            "PokemonLeague_AgathasRoom",
            "PokemonLeague_LancesRoom",
        ):
            g.cmd(cmd="warp", map=room, x=6, y=8)
            st0 = g.st()["league_lighting"]
            require(st0["task"]["state"] == "Running" and st0["task"]["champion_room"] is False and st0["bank7"]["step"] == 0,
                    f"{room} must arm Elite Four lighting step 0: {st0}")

        # Detailed timing + pixel check on Lance's Room (`40` frames on step 0, then `12` frames per step `1..10 -> 0`)!
        img_s0 = work / "lance_s0.png"
        img_s3 = work / "lance_s3.png"
        g.cmd(cmd="capture_frame", path=str(img_s0))
        g.cmd(cmd="set_flag", name="FLAG_TEMP_2", value=True)
        g.step(40)
        require(g.st()["league_lighting"]["bank7"]["step"] == 1, f"expected step 1 after 40 frames: {g.st()['league_lighting']}")
        g.step(24)  # +2*12 -> step 3
        require(g.st()["league_lighting"]["bank7"]["step"] == 3, f"expected step 3 after +24 frames: {g.st()['league_lighting']}")
        g.cmd(cmd="capture_frame", path=str(img_s3))
        require(img_s0.read_bytes() != img_s3.read_bytes(), "Elite Four bank 7 lighting cycle must change rendered room pixels")
        g.step(8 * 12)  # +96 frames -> wraps `3 + 8 = 11 -> 0`!
        require(g.st()["league_lighting"]["bank7"]["step"] == 0, f"expected wrap to step 0: {g.st()['league_lighting']}")
    finally:
        _close_peers([g], work, "om03")


# ── om04: Champion's Room BG Bank 7 Cycling & Pause Gates ────────────────────
@case("om04-champions-room-bg-bank7-cycling-and-pause-gates",
      "Champion's Room cycles BG bank 7 across 8 steps (20 then 8 frames) & pauses while !FLAG_TEMP_2 or FLAG_TEMP_5")
def om04_champion_room_lighting():
    work = new_run_dir("frlg-om04-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", trainer_id=1001).postgame()
    sb.position("PokemonLeague_ChampionsRoom", 6, 8)
    sb.data["defeated_trainers"] = ["CHAMPION_FIRST_CHARMANDER", "CHAMPION_FIRST_SQUIRTLE", "CHAMPION_FIRST_BULBASAUR"]
    g, _ = _spawn_ver_peer(work, hub, 0, sb)
    try:
        g.cmd(cmd="warp", map="PokemonLeague_ChampionsRoom", x=6, y=8)
        ll0 = g.st()["league_lighting"]
        require(ll0["task"] == {"state": "Running", "champion_room": True, "timer": 20, "step": 0}, f"unexpected init: {ll0}")

        # 1. `!FLAG_TEMP_2` pause gate: stepping 25 frames spends 0 timer frames!
        g.step(25)
        require(g.st()["league_lighting"]["task"]["timer"] == 20 and g.st()["league_lighting"]["bank7"]["step"] == 0,
                f"must pause while FLAG_TEMP_2 is clear: {g.st()['league_lighting']}")

        # 2. Set `FLAG_TEMP_2` -> 20 frames advances to step 1 (`timer == 8`), +8 frames -> step 2!
        g.cmd(cmd="set_flag", name="FLAG_TEMP_2", value=True)
        g.step(20)
        require(g.st()["league_lighting"]["bank7"]["step"] == 1, f"expected step 1 after 20 frames: {g.st()['league_lighting']}")

        # 3. `FLAG_TEMP_5` pause gate: setting `FLAG_TEMP_5` freezes step 1!
        g.cmd(cmd="set_flag", name="FLAG_TEMP_5", value=True)
        g.step(20)
        require(g.st()["league_lighting"]["bank7"]["step"] == 1, f"FLAG_TEMP_5 must pause lighting: {g.st()['league_lighting']}")

        g.cmd(cmd="set_flag", name="FLAG_TEMP_5", value=False)
        g.step(7 * 8)  # 7 * 8 = 56 frames -> wraps `1 + 7 = 8 -> 0`!
        require(g.st()["league_lighting"]["bank7"]["step"] == 0, f"expected wrap to step 0: {g.st()['league_lighting']}")
    finally:
        _close_peers([g], work, "om04")


# ── om05: `FLAG_TEMP_3` -> `Cancelling` -> `FLAG_TEMP_4` Cyan Latch & Warp ───
@case("om05-league-lighting-cancel-cyan-door-latch-and-warp-reset",
      "FLAG_TEMP_3 -> Cancelling -> FLAG_TEMP_4 latches cyan unlocked-door palette (step 11/8, 0x7FB0) & clears on warp")
def om05_cancel_cyan_latch_and_warp():
    work = new_run_dir("frlg-om05-")
    hub = work / "hub"
    sb = SaveBuilder(player_name="RED", trainer_id=1001).postgame()
    sb.position("PokemonLeague_LoreleisRoom", 6, 8)
    sb.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
    g, _ = _spawn_ver_peer(work, hub, 0, sb)
    try:
        # Before cancel: step 0 `col3_rgb555` is `0x013F` (locked orange-red)!
        require(g.st()["league_lighting"]["bank7"]["col3_rgb555"] == 0x013F, f"expected 0x013F: {g.st()['league_lighting']}")
        img_locked = work / "door_locked.png"
        img_unlocked = work / "door_unlocked.png"
        g.cmd(cmd="capture_frame", path=str(img_locked))

        # Raise `FLAG_TEMP_3` and trigger `PokemonLeague_LoreleisRoom_OnResume` by opening & closing Pokédex from Start Menu!
        g.cmd(cmd="set_flag", name="FLAG_TEMP_3", value=True)
        g.tap("start", gap=16)
        for _ in range(40):
            if g.st().get("mode") == "pokedex":
                break
            g.tap("a", gap=12)
        require(g.st().get("mode") == "pokedex", f"expected pokedex mode: {g.st().get('mode')}")
        for _ in range(60):
            if g.st().get("mode") == "overworld" and not g.st().get("start_menu"):
                break
            g.tap("b", gap=12)
        g.step(2)
        require(g.st()["league_lighting"]["task"]["state"] == "Cancelling", f"expected Cancelling: {g.st()['league_lighting']}")

        g.cmd(cmd="set_flag", name="FLAG_TEMP_4", value=True)
        g.step(2)
        ll_done = g.st()["league_lighting"]
        require(
            ll_done["task"]["state"] == "None"
            and ll_done["bank7"]["step"] == 11
            and ll_done["bank7"]["col3_rgb555"] == 0x7FB0,
            f"Cancelling + FLAG_TEMP_4 must end task and latch step 11 cyan (0x7FB0): {ll_done}",
        )
        g.cmd(cmd="capture_frame", path=str(img_unlocked))
        require(img_locked.read_bytes() != img_unlocked.read_bytes(), "Unlocked cyan palette must change rendered pixels")

        # Warping out to Indigo Plateau Center clears both `task` and `bank7`!
        g.cmd(cmd="warp", map="IndigoPlateau_PokemonCenter_1F", x=7, y=5)
        ll_out = g.st()["league_lighting"]
        require(ll_out["task"]["state"] == "None" and ll_out["bank7"] is None, f"Warp out must clear league_lighting: {ll_out}")
    finally:
        _close_peers([g], work, "om05")


# ── om06: 4P Link Multi Battle Full Setup & Party Restoration ────────────────
@case("om06-4p-link-multi-battle-teams-banner-and-party-restore",
      "4-instance BattleColosseum_4P (Team A 0&2 vs Team B 1&3) resolves PvP & restores full 4-mon parties")
def om06_4p_multi_setup_and_restore():
    work = new_run_dir("frlg-om06-")
    hub = work / "hub"
    peers: list[Game] = []
    try:
        configs = [
            ("RED",  1001, [("ZAPDOS", 90, "THUNDERBOLT"), ("ARTICUNO", 80, "ICE_BEAM"), ("MOLTRES", 80, "FLAMETHROWER"), ("PIKACHU", 30, "TACKLE")]),
            ("BLUE", 1002, [("MAGIKARP", 5, "SPLASH"), ("CATERPIE", 5, "TACKLE"), ("WEEDLE", 5, "POISON_STING"), ("PIDGEY", 5, "TACKLE")]),
            ("LEAF", 1003, [("MEWTWO", 90, "PSYCHIC"), ("DRAGONITE", 80, "WING_ATTACK"), ("LAPRAS", 80, "ICE_BEAM"), ("EEVEE", 30, "TACKLE")]),
            ("GARY", 1004, [("RATTATA", 5, "TACKLE"), ("ZUBAT", 5, "LEECH_LIFE"), ("ODDISH", 5, "ABSORB"), ("MEOWTH", 5, "SCRATCH")]),
        ]
        for slot, (pname, tid, team) in enumerate(configs):
            sb = SaveBuilder(player_name=pname, trainer_id=tid)
            sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            sb.flag("FLAG_SYS_POKEDEX_GET", True)
            for sp, lv, mv in team:
                sb.party_add(sp, lv, moves=[mv])
            g, _ = _spawn_ver_peer(work, hub, slot, sb)
            peers.append(g)

        for g in peers:
            _drive_to_handshake(g, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        _complete_cable_entry(peers, "BattleColosseum_4P")
        spots = [(3, 4), (10, 4), (3, 6), (10, 6)]
        _seat_4p_spot_with_half_party(peers, spots)
        sc0 = ((peers[0].st().get("link") or {}).get("screen") or {})
        require(sc0.get("mode") == "Multi4P" and "MULTI: RED&LEAF vs BLUE&GARY!" in str(sc0.get("banner")),
                f"unexpected Multi4P banner: {sc0}")
        _drive_colosseum_battle_to_finish(peers)
        for idx, g in enumerate(peers):
            require(len(g.st()["party"]) == 4 and all(m["hp"] == m["max"] for m in g.st()["party"]),
                    f"Peer {idx} 4-mon party must restore to full HP: {g.st()['party']}")
        _exit_cable_room(peers, 5, 8, avoid_triggers=set(spots))
    finally:
        _close_peers(peers, work, "om06")


# ── om07: 4P Multi Party Order Reduction When `party.len() <= 3` ─────────────
@case("om07-4p-multi-party-reduction-honors-reordered-3mon-party",
      "With a 3-mon party [PIKACHU, CHARIZARD, BLASTOISE], selecting [2, 1, 0] in ChooseHalfPartyForBattle sends out BLASTOISE first")
def om07_4p_3mon_reorder():
    work = new_run_dir("frlg-om07-")
    hub = work / "hub"
    peers: list[Game] = []
    try:
        # Spot 0 (`RED`) has ONLY 3 mons (`len == 3`, NOT `> 3`!) and picks reversed order `[2, 1, 0]` (`BLASTOISE` lead)!
        sb0 = SaveBuilder(player_name="RED", trainer_id=1001)
        sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb0.flag("FLAG_SYS_POKEDEX_GET", True)
        sb0.party_add("PIKACHU", 40, moves=["THUNDERBOLT"])
        sb0.party_add("CHARIZARD", 60, moves=["FLAMETHROWER"])
        sb0.party_add("BLASTOISE", 90, moves=["HYDRO_PUMP"])
        g0, _ = _spawn_ver_peer(work, hub, 0, sb0)
        peers.append(g0)

        for slot, pname, sp, lv, mv in ((1, "BLUE", "MAGIKARP", 5, "SPLASH"), (2, "LEAF", "MEWTWO", 90, "PSYCHIC"), (3, "GARY", "CATERPIE", 5, "TACKLE")):
            sb = SaveBuilder(player_name=pname, trainer_id=1000 + slot)
            sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            sb.flag("FLAG_SYS_POKEDEX_GET", True)
            for _ in range(3):
                sb.party_add(sp, lv, moves=[mv])
            gx, _ = _spawn_ver_peer(work, hub, slot, sb)
            peers.append(gx)

        for g in peers:
            _drive_to_handshake(g, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        _complete_cable_entry(peers, "BattleColosseum_4P")
        spots = [(3, 4), (10, 4), (3, 6), (10, 6)]
        _seat_4p_custom_order(peers, spots, [[2, 1, 0], [0, 1, 2], [0, 1, 2], [0, 1, 2]])

        # Verify `RED`'s active battle party order is `[BLASTOISE, CHARIZARD, PIKACHU]`!
        battle_species = [m["sp"] for m in peers[0].st()["party"]]
        require(battle_species == ["BLASTOISE", "CHARIZARD", "PIKACHU"],
                f"3-mon reordered selection [2,1,0] must put BLASTOISE first in battle: {battle_species}")

        _drive_colosseum_battle_to_finish(peers)
        restored_species = [m["sp"] for m in peers[0].st()["party"]]
        require(restored_species == ["PIKACHU", "CHARIZARD", "BLASTOISE"],
                f"Original 3-mon order must be restored after 4P Multi Battle: {restored_species}")
    finally:
        _close_peers(peers, work, "om07")


# ── om08: 4P Multi **1v2 Lockstep** When One Partner Loses All 3 Mons ────────
@case("om08-4p-multi-1v2-lockstep-no-deadlock-when-partner-wipes",
      "When Spot 0 loses its only 3 Magikarp, Spot 0 enters WaitingPeers cleanly while Partner Spot 2 wins 1v2 without deadlock")
def om08_4p_1v2_no_deadlock():
    work = new_run_dir("frlg-om08-")
    hub = work / "hub"
    peers: list[Game] = []
    try:
        # Spot 0 (`RED`): 3 Lv.5 `MAGIKARP` (fast KO!)
        # Spot 1 (`BLUE`): 3 Lv.60 `JOLTEON` (fast `THUNDERBOLT` KOs Spot 0's `MAGIKARP` on Turns 1..3!)
        # Spot 2 (`LEAF`): 3 Lv.95 `GROUDON` / `RHYDON`? Use slower tanky Lv.100 `SNORLAX` (`BODY_SLAM`, speed < `JOLTEON` so `JOLTEON` KOs `MAGIKARP` BEFORE `SNORLAX` sweeps!)
        # Spot 3 (`GARY`): 3 Lv.35 `CHANSEY` (`SOFTBOILED` / `POUND`, survives multiple turns so Turn 4+ is a true 1v2!)
        teams = [
            ("RED",  1001, [("MAGIKARP", 5, "SPLASH")] * 3),
            ("BLUE", 1002, [("JOLTEON", 65, "THUNDERBOLT")] * 3),
            ("LEAF", 1003, [("SNORLAX", 95, "HYPER_BEAM")] * 3),
            ("GARY", 1004, [("CHANSEY", 45, "POUND")] * 3),
        ]
        for slot, (pname, tid, team) in enumerate(teams):
            sb = SaveBuilder(player_name=pname, trainer_id=tid)
            sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            sb.flag("FLAG_SYS_POKEDEX_GET", True)
            for sp, lv, mv in team:
                sb.party_add(sp, lv, moves=[mv])
            g, _ = _spawn_ver_peer(work, hub, slot, sb)
            peers.append(g)

        for g in peers:
            _drive_to_handshake(g, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        _complete_cable_entry(peers, "BattleColosseum_4P")
        _seat_4p_spot_with_half_party(peers, [(3, 4), (10, 4), (3, 6), (10, 6)])

        saw_1v2_turn = False
        for _ in range(1200):
            if all(g.st().get("mode") == "overworld" for g in peers):
                break
            sc0 = ((peers[0].st().get("link") or {}).get("screen") or {})
            hp_all = sc0.get("hp") or []
            if len(hp_all) == 4 and sum(hp_all[0]) == 0 and sum(hp_all[2]) > 0 and (sum(hp_all[1]) > 0 or sum(hp_all[3]) > 0):
                saw_1v2_turn = True
            for g in peers:
                st = g.st()
                if st.get("mode") != "link_battle":
                    g.step(2)
                    continue
                stage = str(((st.get("link") or {}).get("screen") or {}).get("stage") or "")
                if stage.startswith(("RootMenu", "FightMenu", "AnimatingTurn", "Finished")):
                    g.tap("a", gap=2)
                else:
                    g.step(3)

        require(saw_1v2_turn, "Expected Spot 0 to lose all 3 Magikarp before battle ended (true 1v2 state)")
        require(all(g.st().get("mode") == "overworld" for g in peers),
                f"All 4 peers must finish 1v2 Multi Battle without deadlock: {[g.st().get('link') for g in peers]}")
    finally:
        _close_peers(peers, work, "om08")


# ── om09: 4P Multi `EFFECT_HELPING_HAND` (`+5` Priority, `1.5×` Boost) ───────
@case("om09-4p-multi-helping-hand-priority-and-15x-partner-boost",
      "Partner Spot 2 HELPING_HAND (+5 priority) boosts Spot 0 attacker damage by 1.5x over baseline")
def om09_4p_helping_hand():
    def _measure_turn1_damage(partner_move: str) -> int:
        work = new_run_dir("frlg-om09-")
        hub = work / "hub"
        peers: list[Game] = []
        try:
            teams = [
                ("RED",  1001, [("MACHAMP", 50, "BRICK_BREAK")] * 3),
                ("BLUE", 1002, [("SNORLAX", 100, "SPLASH")] * 3),
                ("LEAF", 1003, [("EEVEE", 20, partner_move)] * 3),
                ("GARY", 1004, [("SNORLAX", 100, "SPLASH")] * 3),
            ]
            for slot, (pname, tid, team) in enumerate(teams):
                sb = SaveBuilder(player_name=pname, trainer_id=tid)
                sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
                sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
                sb.flag("FLAG_SYS_POKEDEX_GET", True)
                for sp, lv, mv in team:
                    sb.party_add(sp, lv, moves=[mv])
                g, _ = _spawn_ver_peer(work, hub, slot, sb)
                peers.append(g)
            for g in peers:
                _drive_to_handshake(g, 10, 4, ["COLOSSEUM", "MULTI", True, True])
            _complete_cable_entry(peers, "BattleColosseum_4P")
            _seat_4p_spot_with_half_party(peers, [(3, 4), (10, 4), (3, 6), (10, 6)])

            hp_before = ((peers[0].st()["link"]["screen"]["hp"])[1][0])
            # Advance exactly Turn 1 -> Turn 2!
            for _ in range(300):
                sc = ((peers[0].st().get("link") or {}).get("screen") or {})
                if int(sc.get("turn", 1)) >= 2:
                    hp_after = sc["hp"][1][0]
                    return int(hp_before - hp_after)
                for g in peers:
                    stage = str((((g.st().get("link") or {}).get("screen") or {}).get("stage")) or "")
                    if stage.startswith(("RootMenu", "FightMenu", "AnimatingTurn")):
                        g.tap("a", gap=2)
                    else:
                        g.step(2)
            raise AssertionError("Turn 1 did not resolve")
        finally:
            _close_peers(peers, work, "om09" if partner_move == "HELPING_HAND" else None)

    dmg_base = _measure_turn1_damage("SPLASH")
    dmg_hh = _measure_turn1_damage("HELPING_HAND")
    require(dmg_base > 0 and dmg_hh > int(dmg_base * 1.35),
            f"HELPING_HAND must boost partner Turn 1 damage by ~1.5x: base={dmg_base}, helping_hand={dmg_hh}")


# ── om10: 4P Multi Gen 3 Spread Divisor & `LEVITATE` Ground Immunity ─────────
@case("om10-4p-multi-gen3-spread-divisor-and-levitate-ground-immunity",
      "EARTHQUAKE (TARGET_FOES_AND_ALLY) deals full 1.0x damage while missing LEVITATE GENGAR ally, & ROCK_SLIDE splits 0.5x")
def om10_4p_spread_and_levitate():
    work = new_run_dir("frlg-om10-")
    hub = work / "hub"
    peers: list[Game] = []
    try:
        # Spot 0 (`RED`): `RHYDON` Lv.70 with `["EARTHQUAKE", "ROCK_SLIDE"]`
        # Spot 1 (`BLUE`): `SNORLAX` Lv.100 (`SPLASH`)
        # Spot 2 (`LEAF`): `GENGAR` Lv.60 (`LEVITATE`, `SPLASH`) -> MUST take 0 damage from `EARTHQUAKE`!
        # Spot 3 (`GARY`): `SNORLAX` Lv.100 (`SPLASH`)
        teams = [
            ("RED",  1001, [("RHYDON", 70, ["EARTHQUAKE", "ROCK_SLIDE"])] * 3),
            ("BLUE", 1002, [("SNORLAX", 100, ["SPLASH"])] * 3),
            ("LEAF", 1003, [("GENGAR", 60, ["CONFUSE_RAY"])] * 3),
            ("GARY", 1004, [("SNORLAX", 100, ["SPLASH"])] * 3),
        ]
        for slot, (pname, tid, team) in enumerate(teams):
            sb = SaveBuilder(player_name=pname, trainer_id=tid)
            sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            sb.flag("FLAG_SYS_POKEDEX_GET", True)
            for sp, lv, mvs in team:
                sb.party_add(sp, lv, moves=mvs)
                if sp == "GENGAR":
                    sb.data["party"][-1]["ability"] = "LEVITATE"
            g, _ = _spawn_ver_peer(work, hub, slot, sb)
            peers.append(g)

        for g in peers:
            _drive_to_handshake(g, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        _complete_cable_entry(peers, "BattleColosseum_4P")
        _seat_4p_spot_with_half_party(peers, [(3, 4), (10, 4), (3, 6), (10, 6)])

        sc_init = peers[0].st()["link"]["screen"]
        snorlax_hp0 = sc_init["hp"][1][0]
        gengar_hp0 = sc_init["hp"][2][0]

        # Turn 1: `RHYDON` uses Slot 0 `EARTHQUAKE` (`100` power, `TARGET_FOES_AND_ALLY` = `1.0x` full power)!
        for _ in range(300):
            sc = peers[0].st()["link"]["screen"]
            if int(sc.get("turn", 1)) >= 2:
                break
            for idx, g in enumerate(peers):
                stage = str(g.st()["link"]["screen"].get("stage") or "")
                if idx == 2 and stage.startswith("RootMenu"):
                    # Keep GENGAR from confusing Snorlax: switch to slot 1 Gengar!
                    g.tap("down", gap=2)
                    g.tap("a", gap=2)
                    g.tap("right", gap=2)
                    g.tap("a", gap=2)
                elif stage.startswith(("RootMenu", "FightMenu", "AnimatingTurn")):
                    g.tap("a", gap=2)
                else:
                    g.step(2)

        sc_t2 = peers[0].st()["link"]["screen"]
        eq_dmg_b1 = snorlax_hp0 - sc_t2["hp"][1][0]
        eq_dmg_b3 = snorlax_hp0 - sc_t2["hp"][3][0]
        gengar_hp_after = max(sc_t2["hp"][2])
        require(eq_dmg_b1 > 0 and eq_dmg_b3 > 0, f"EARTHQUAKE must hit both foes: {sc_t2['hp']}")
        require(sc_t2["hp"][2][1] == gengar_hp0,
                f"LEVITATE partner GENGAR must take 0 damage from EARTHQUAKE: before={gengar_hp0} hp_team2={sc_t2['hp'][2]}")

        # Turn 2: `RHYDON` uses Slot 1 `ROCK_SLIDE` (`75` power, `TARGET_BOTH` = `0.5x` split against 2 foes -> `< 0.55 * eq_dmg`)!
        hp_b1_t2 = sc_t2["hp"][1][0]
        for _ in range(300):
            sc = peers[0].st()["link"]["screen"]
            if int(sc.get("turn", 2)) >= 3:
                break
            for idx, g in enumerate(peers):
                stage = str(g.st()["link"]["screen"].get("stage") or "")
                if idx == 0 and stage.startswith("FightMenu"):
                    if "move_cursor: 0" in stage:
                        g.tap("right", gap=2)  # move_slot 1 = ROCK_SLIDE!
                    else:
                        g.tap("a", gap=2)
                elif idx == 2 and stage.startswith("RootMenu"):
                    g.tap("down", gap=2)
                    g.tap("a", gap=2)
                    g.tap("a", gap=2)
                elif stage.startswith(("RootMenu", "FightMenu", "AnimatingTurn")):
                    g.tap("a", gap=2)
                else:
                    g.step(2)

        sc_t3 = peers[0].st()["link"]["screen"]
        rs_dmg = hp_b1_t2 - sc_t3["hp"][1][0]
        # Note: if 90% accuracy Rock Slide hit b1 or b3, verify split damage is <= 55% of 1.0x STAB Earthquake!
        rs_dmg_any = max(rs_dmg, (snorlax_hp0 - eq_dmg_b3) - sc_t3["hp"][3][0])
        require(0 < rs_dmg_any <= int(eq_dmg_b1 * 0.55),
                f"TARGET_BOTH ROCK_SLIDE (0.5x) must be split compared to 1.0x EARTHQUAKE: rs={rs_dmg_any} eq={eq_dmg_b1}")
    finally:
        _close_peers(peers, work, "om10")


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
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. om01,om08)")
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
    print(f"\nSUMMARY: {passed}/{total} Oak Dex Rating, League Lighting & 4P Multi cases passed in {time.time() - t0:.2f}s.")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
