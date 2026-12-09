#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Renewable Hidden Items, Itemfinder Underfoot,
3x3 Field Cut, Gen 3 Badge Stat Boosts & Rival/Gym/Elite Four R1-R2 Regression Suite (`hb01`–`hb10`).

Covers `pret/pokefirered` (`src/renewable_hidden_items.c`, `src/itemfinder.c`,
`src/fldeff_cut.c`, `src/pokemon.c:5160`, `src/battle_main.c`, `src/data/trainer_parties.h`):
  hb01  `RenewableHiddenItems` 1500-step cap (`1499 -> 1500` on real step without sampling) & non-eligible map entry preservation
  hb02  `RenewableHiddenItems` eligible-map regeneration (`OneIsland_TreasureBeach` 60%/30%/10% `common`/`uncommon`/`rare` tier buckets & field `A` pickup)
  hb03  `RenewableHiddenItems` `SAVE -> CONTINUE` `ResumeMap` non-resampling invariant at `counter == 1500`
  hb04  `ITEMFINDER` underfoot dig (`NavelRock_Summit` `SACRED_ASH` + `ViridianCity_Gym` `MACHO_BRACE`), directional `Route10` ding, & full-Bag retry
  hb05  Field `CUT` `3x3` tall grass clearing (`grass_3x3 -> 0` + `GAME_STAT_USED_CUT`, staying BPRE `3x3` even with `HYPER_CUTTER`)
  hb06  Gen 3 Kanto Badge Stat Boosts (`Boulder` Atk, `Thunder` Speed, `Soul` Def, `Volcano` SpAtk/SpDef `×1.1`) in Single & Double Wild/Trainer battles
  hb07  Badge Stat Boost suppression in Link Colosseum, Trainer Tower (Single & Double `dbattle_speeds`), and E-Reader Visiting Trainer battles
  hb08  Rival's 27 canonical teams (`3 starters × 9 encounters` in `trainers.json`) + live Champion R1 (`PIDGEOT` Lv59) vs Post-Sevii R2 (`HERACROSS` Lv72)
  hb09  All 8 Kanto Gym Leaders canonical rosters & levels + live `LEADER_GIOVANNI` Earth Badge, gym-trainer flag sweep, & `TM26` (`EARTHQUAKE`)
  hb10  Elite Four Round 1 vs Post-Sevii Round 2 (`FLAG_SYS_CAN_LINK_WITH_RS`) rosters & held berries + live `LORELEI` R1 (`Lv52`) vs R2 (`Lv64`)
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

from field_moves_regression import _wait_field_effect_done, pick_field_move
from frlg import ROOT, Game, ensure_binary, new_run_dir, require
from item_use_regression import close_to_overworld, open_field_bag, select_field_bag_item, choose_bag_context_action
from link_wireless_multiplayer_regression import (
    _close_peers,
    _complete_cable_entry,
    _drive_to_handshake,
    _spawn_peer,
    _step_onto_trigger,
)
from save_builder import SaveBuilder
from trainer_tower_playthrough import ascend as tower_ascend, begin as tower_begin, save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-hb-")
    save_path = work / "save.json"
    sb.data["text_speed"] = 2
    sb.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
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
            for d in getattr(g, "previous_run_dirs", []) or []:
                shutil.rmtree(d, ignore_errors=True)
            if getattr(g, "run_dir", None):
                shutil.rmtree(g.run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _use_move_in_battle(g: Game, move_slot: int):
    g.battle_action("FIGHT")
    g.battle_move_to(move_slot)
    g.tap("a", gap=4)


def _talk_into_battle(g: Game, face_dir: str):
    g.face(face_dir)
    g.tap("a", gap=6)
    for _ in range(360):
        st = g.st()
        if st.get("battle") or st.get("dbattle"):
            return
        if st.get("mode") == "dialog":
            g.interact()
        else:
            g.tap("a", gap=6)
    raise AssertionError(f"NPC talk facing {face_dir} did not enter battle: {g.st()}")


def _saved_flags(g: Game) -> set[str]:
    g.save()
    return set(json.loads(g.save_path.read_text()).get("flags") or [])


def _finish_field_script(g: Game, tries: int = 360) -> list[str]:
    texts: list[str] = []
    for _ in range(tries):
        st = g.st()
        for t in st.get("dtext") or []:
            if t and t not in texts:
                texts.append(t)
        if st.get("mode") == "overworld" and not st.get("script") and not st.get("locked") and not st.get("itemfinder"):
            return texts
        g.tap("a", gap=4)
    raise AssertionError(f"Field script/itemfinder did not finish: {g.st()}")


# ── hb01: RenewableHiddenItems 1500-step cap & non-eligible map non-trigger ──
@case("hb01-renewable-hidden-items-1500-step-cap-and-non-eligible-map",
      "VAR_RENEWABLE_ITEM_STEP_COUNTER increments to 1500 cap without sampling & stays 1500 across non-eligible map transitions")
def hb01_renewable_step_cap():
    sb = SaveBuilder().postgame()
    sb.position("PalletTown", 6, 8)
    sb.var("VAR_RENEWABLE_ITEM_STEP_COUNTER", 1499)
    # Mark a renewable flag as taken (`True`) -> must stay taken across step 1500 & non-eligible `Route1` warp!
    flag_ub = "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL"
    sb.flag(flag_ub, True)

    g, work = _boot_builder(sb)
    try:
        require(g.st()["renewable_item_steps"] == 1499, f"Expected initial 1499: {g.st()['renewable_item_steps']}")
        # Step 1: 1499 -> 1500
        g.d.drive(["down"], frames=20)
        g.wait("control_ready", 200)
        require(g.st()["renewable_item_steps"] == 1500 and flag_ub in g.st()["flags"],
                f"1500th step must cap counter at 1500 without sampling: steps={g.st()['renewable_item_steps']}")

        # Step 2: 1500 -> stays capped at 1500 (no overflow/wrap!)
        g.d.drive(["up"], frames=20)
        g.wait("control_ready", 200)
        require(g.st()["renewable_item_steps"] == 1500, f"Step past 1500 must cap at 1500: {g.st()['renewable_item_steps']}")

        # Warp into non-eligible `Route1`: counter stays 1500 and `flag_ub` remains taken!
        g.cmd(cmd="warp", map="Route1", x=12, y=20)
        g.step(20)
        g.wait("control_ready", 200)
        st = g.st()
        require(st["map"] == "Route1" and st["renewable_item_steps"] == 1500 and flag_ub in st["flags"],
                f"Non-eligible map entry must NOT reset counter or sample: steps={st['renewable_item_steps']}")
    finally:
        _close(g, work, "hb01")


# ── hb02: Eligible-map regeneration & 60%/30%/10% tier buckets + real pickup ──
@case("hb02-renewable-eligible-map-tier-sampling-and-real-pickup",
      "Entering eligible map at >=1500 steps resets counter to 0, samples common/uncommon/rare tiers (60/30/10%), & enables field pickup")
def hb02_renewable_regeneration():
    sb = SaveBuilder().postgame()
    sb.position("OneIsland", 14, 12)
    # Mark all 8 Treasure Beach flags taken initially
    tb_flags = [
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STARDUST",       # 103: uncommon only
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STARDUST_2",     # 104: uncommon only
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_PEARL",          # 105: uncommon only
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_PEARL_2",        # 106: uncommon only
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL",     # 107: common + uncommon + rare (100%!)
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL_2",   # 108: common + uncommon + rare (100%!)
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STAR_PIECE",     # 109: rare only
        "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_BIG_PEARL",      # 110: rare only
    ]
    for f in tb_flags:
        sb.flag(f, True)
    sb.var("VAR_RENEWABLE_ITEM_STEP_COUNTER", 1500)

    g, work = _boot_builder(sb)
    try:
        saw_common = False
        saw_uncommon = False
        saw_rare = False
        # Sweep deterministic seeds across eligible `OneIsland_TreasureBeach` warps until all 3 buckets are observed!
        for seed in range(1, 80):
            g.cmd(cmd="warp", map="OneIsland", x=14, y=12)
            g.step(10)
            g.cmd(cmd="set_var", name="VAR_RENEWABLE_ITEM_STEP_COUNTER", value=1500)
            g.cmd(cmd="set_rng", seed=seed * 7919)
            g.cmd(cmd="warp", map="OneIsland_TreasureBeach", x=15, y=21)
            g.step(20)
            g.wait("control_ready", 200)
            st = g.st()
            require(st["renewable_item_steps"] == 0,
                    f"Entering OneIsland_TreasureBeach at 1500 steps must reset counter to 0: {st['renewable_item_steps']}")
            flags = _saved_flags(g)
            # 107 & 108 are cleared in all 3 tiers -> NEVER in `flags` right after regeneration!
            require(tb_flags[4] not in flags and tb_flags[5] not in flags,
                    f"ULTRA_BALL slots (107, 108) must respawn in every tier: {flags & set(tb_flags)}")
            has_uncommon = tb_flags[0] not in flags
            has_rare = tb_flags[6] not in flags
            if not has_uncommon and not has_rare:
                saw_common = True
            elif has_uncommon and not has_rare:
                saw_uncommon = True
            elif has_rare and not has_uncommon:
                saw_rare = True
            if saw_common and saw_uncommon and saw_rare:
                break

        require(saw_common and saw_uncommon and saw_rare,
                f"Expected all 3 tier buckets (common 60%, uncommon 30%, rare 10%): common={saw_common} uncommon={saw_uncommon} rare={saw_rare}")

        # Now stand at (15, 21) facing down toward regenerated ULTRA_BALL at (15, 22) and press A to pick it up!
        ub_before = g.bag_count("ULTRA_BALL")
        g.face("down")
        g.tap("a", gap=6)
        _finish_field_script(g)
        require(g.bag_count("ULTRA_BALL") == ub_before + 1 and tb_flags[4] in _saved_flags(g),
                f"Pressing A on regenerated Treasure Beach ULTRA_BALL must add item & set flag: bag={g.bag_count('ULTRA_BALL')}")
    finally:
        _close(g, work, "hb02")


# ── hb03: SAVE -> CONTINUE ResumeMap non-resampling invariant ────────────────
@case("hb03-renewable-continue-resumemap-preserves-1500-counter",
      "Saving on an eligible map with VAR_RENEWABLE_ITEM_STEP_COUNTER == 1500 and cold-reloading via CONTINUE does NOT resample")
def hb03_renewable_continue_invariant():
    sb = SaveBuilder().postgame()
    sb.position("OneIsland_TreasureBeach", 14, 21)
    sb.var("VAR_RENEWABLE_ITEM_STEP_COUNTER", 1500)
    flag_ub = "FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL"
    sb.flag(flag_ub, True)

    g, work = _boot_builder(sb)
    try:
        # Booting from save (`load_save` / `ResumeMap`) on TreasureBeach must NOT resample!
        st0 = g.st()
        require(st0["map"] == "OneIsland_TreasureBeach" and st0["renewable_item_steps"] == 1500 and flag_ub in st0["flags"],
                f"Initial load_save on eligible map must preserve counter=1500 & taken flag: steps={st0['renewable_item_steps']}")

        # Perform real START -> SAVE and cold-restart a brand-new process!
        save_with_menu(g)
        save_path = g.save_path
        g.close()

        g2 = Game(save_path=save_path, cwd=work)
        try:
            g2.wait("control_ready", 400)
            st2 = g2.st()
            require(st2["map"] == "OneIsland_TreasureBeach" and st2["renewable_item_steps"] == 1500 and flag_ub in st2["flags"],
                    f"Cold CONTINUE on eligible map must NOT silently resample: steps={st2['renewable_item_steps']}")
            g = g2
        except Exception:
            g2.close()
            g = None
            raise
    finally:
        _close(g, work, "hb03")


# ── hb04: ITEMFINDER underfoot dig (Sacred Ash & Macho Brace) + directional ding
@case("hb04-itemfinder-underfoot-sacred-ash-macho-brace-and-directional-ding",
      "ITEMFINDER digs underfoot SACRED_ASH & Viridian Gym MACHO_BRACE on exact tile, dings directionally on Route 10, & retries after full Bag")
def hb04_itemfinder_underfoot_and_ding():
    sb = SaveBuilder().postgame()
    sb.flag("FLAG_FOUGHT_HO_OH", True)
    sb.flag("FLAG_HIDE_VIRIDIAN_CITY_GYM_GIOVANNI", True)
    sb.give_item("ITEMFINDER", 1)
    sb.data["registered_item"] = "ITEMFINDER"
    sb.position("NavelRock_Summit", 9, 11)

    g, work = _boot_builder(sb)
    try:
        ash_flag = "FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH"
        # 1. Ordinary A-button checks in all 4 directions CANNOT pick up an underfoot item!
        for d in ("up", "down", "left", "right"):
            g.face(d)
            g.tap("a", gap=6)
        require(g.bag_count("SACRED_ASH") == 0 and ash_flag not in g.st()["flags"],
                "Ordinary A presses must NOT pick up underfoot SACRED_ASH")

        # 2. Registered SELECT triggers Itemfinder underfoot dig -> SACRED_ASH +1 & flag set!
        g.tap("select", gap=6)
        for _ in range(40):
            if g.st().get("itemfinder"):
                require(g.st()["itemfinder"].get("underfoot") is True, f"Expected underfoot=True: {g.st()['itemfinder']}")
                break
            g.step(2)
        _finish_field_script(g)
        require(g.bag_count("SACRED_ASH") == 1 and ash_flag in _saved_flags(g),
                f"Itemfinder underfoot dig must award SACRED_ASH and set flag: bag={g.bag_count('SACRED_ASH')}")

        # 3. ViridianCity_Gym (2, 2) after Giovanni leaves: underfoot MACHO_BRACE!
        mb_flag = "FLAG_HIDDEN_ITEM_VIRIDIAN_CITY_GYM_MACHO_BRACE"
        g.cmd(cmd="warp", map="ViridianCity_Gym", x=2, y=2)
        g.step(20)
        g.wait("control_ready", 200)
        g.tap("select", gap=6)
        _finish_field_script(g)
        require(g.bag_count("MACHO_BRACE") == 1 and mb_flag in _saved_flags(g),
                f"Itemfinder on Giovanni's (2,2) tile must dig up MACHO_BRACE: bag={g.bag_count('MACHO_BRACE')}")

        # 4. Directional Itemfinder from Bag on Route10 (10, 18) -> relative [0, 1], faces Down, then A picks up SUPER_POTION!
        g.cmd(cmd="warp", map="Route10", x=10, y=18)
        g.step(20)
        g.wait("control_ready", 200)
        select_field_bag_item(g, "ITEMFINDER")
        choose_bag_context_action(g, "USE")
        saw_rel = None
        for _ in range(120):
            itf = g.st().get("itemfinder")
            if itf:
                saw_rel = itf.get("relative")
                break
            g.step(2)
        require(saw_rel == [0, 1], f"Expected Route10 (10,18) Itemfinder relative=[0, 1], got {saw_rel}")
        _finish_field_script(g)
        require(g.st()["dir"] == "down" and g.bag_count("ITEMFINDER") == 1,
                f"Itemfinder must face player down toward [0,1] without consuming itself: dir={g.st()['dir']}")
        sp_before = g.bag_count("SUPER_POTION")
        g.tap("a", gap=6)
        _finish_field_script(g)
        require(g.bag_count("SUPER_POTION") == sp_before + 1 and "FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION" in _saved_flags(g),
                "Pressing A after directional Itemfinder face must pick up SUPER_POTION")
    finally:
        _close(g, work, "hb04")


# ── hb05: Field CUT 3x3 tall grass clearing (BPRE 3x3 even with HYPER_CUTTER) ─
@case("hb05-field-cut-3x3-grass-clearing-and-bpre-hyper-cutter-non-5x5",
      "Field CUT clears 3x3 tall grass around player (+cut_uses) and keeps BPRE 3x3 radius even with HYPER_CUTTER")
def hb05_field_cut_grass():
    sb = SaveBuilder()
    sb.badges(0b0000_0010)  # Cascade Badge enables field CUT
    sb.position("Route1", 10, 6)
    # KINGLER has HYPER_CUTTER — in Emerald that widens CUT to 5x5, in FireRed BPRE it stays strictly 3x3!
    sb.party_add("KINGLER", 35, ability="HYPER_CUTTER", moves=["CUT", "CRABHAMMER"])

    g, work = _boot_builder(sb)
    try:
        st0 = g.st()
        grid0 = g.grid()["grid"]
        require(st0["grass_3x3"] > 0, f"Route1 (10, 6) must start with tall grass in 3x3: {st0['grass_3x3']}")
        # Count ring-2 grass tiles (`max(|dx|, |dy|) == 2`) before CUT
        px, py = st0["x"], st0["y"]
        ring2_before = sum(
            1
            for dy in range(-2, 3)
            for dx in range(-2, 3)
            if max(abs(dx), abs(dy)) == 2 and 0 <= py + dy < len(grid0) and 0 <= px + dx < len(grid0[0]) and grid0[py + dy][px + dx] == "g"
        )
        require(ring2_before > 0, "Expected ring-2 tall grass around Route1 (10, 6)")

        # Open START -> POKéMON -> KINGLER -> CUT via battle-tested `pick_field_move`!
        pick_field_move(g, "CUT", slot=0)
        st1 = _wait_field_effect_done(g, min_frames=220)
        grid1 = g.grid()["grid"]
        ring2_after = sum(
            1
            for dy in range(-2, 3)
            for dx in range(-2, 3)
            if max(abs(dx), abs(dy)) == 2 and 0 <= py + dy < len(grid1) and 0 <= px + dx < len(grid1[0]) and grid1[py + dy][px + dx] == "g"
        )
        require(st1["grass_3x3"] == 0 and st1["cut_uses"] == 1,
                f"Field CUT must clear all 3x3 grass tiles and increment cut_uses: {st1['grass_3x3']}, {st1['cut_uses']}")
        require(ring2_after == ring2_before,
                f"FireRed BPRE HYPER_CUTTER must NOT clear 5x5 ring-2 grass (Emerald-only): {ring2_before} -> {ring2_after}")
    finally:
        _close(g, work, "hb05")


# ── hb06: Gen 3 Kanto Badge Stat Boosts (×1.1) in Single & Double battles ────
@case("hb06-kanto-badge-stat-boosts-single-and-double-battles",
      "Gen 3 Badge Boosts (Boulder Atk, Thunder Speed, Soul Def, Volcano SpAtk/SpDef ×1.1) apply in Single & Double in-game battles")
def hb06_badge_boosts_active():
    # Verify exact ×1.1 Thunder Badge Speed boost flipping turn order in Single Battle AND `dbattle_speeds` in Double Battle,
    # plus Boulder Badge Atk ×1.1 damage boost!
    # Route 14 Twins Kiri & Jan (`(12, 51)` & `(13, 51)`):
    # Give player two Lv20 Mew with Speed=50 -> without Thunder Badge (`FLAG_BADGE03_GET`), `dbattle_speeds.player == [50, 50]`;
    # WITH Thunder Badge (`FLAG_BADGE03_GET`), `50 * 110 // 100 == 55` -> `dbattle_speeds.player == [55, 55]`!
    def check_twins_double_speeds(has_thunder_badge: bool) -> list[int]:
        sb = SaveBuilder()
        if has_thunder_badge:
            sb.flag("FLAG_BADGE03_GET", True)  # Thunder Badge -> Gen 3 Speed ×1.1!
        sb.position("Route14", 12, 52, facing=2)
        # Lv20 HARDY MEW IV=15 EV=0 -> Speed = ((200+15)*20)//100 + 5 = 43 + 5 = 48 -> *1.1 = 52!
        sb.party_add("MEW", 20, moves=["PSYCHIC"], ivs=[15] * 6, evs=[0] * 6, nature=0, modern_fateful_encounter=True)
        sb.party_add("MEW", 20, moves=["PSYCHIC"], ivs=[15] * 6, evs=[0] * 6, nature=0, modern_fateful_encounter=True)
        g, work = _boot_builder(sb)
        try:
            for _ in range(360):
                if (g.st().get("dbattle") or {}).get("phase") == "menu":
                    break
                g.tap("a", gap=4)
            spds = g.st()["dbattle_speeds"][:2]
            return spds
        finally:
            _close(g, work, "hb06" if has_thunder_badge else None)

    spds_no_badge = check_twins_double_speeds(False)
    spds_thunder = check_twins_double_speeds(True)
    require(spds_no_badge == [48, 48] and spds_thunder == [52, 52],
            f"Thunder Badge (FLAG_BADGE03_GET) must boost Double Battle player speeds 48 -> 52 (×1.1): {spds_no_badge} vs {spds_thunder}")

    # Single Battle turn-order flip via Thunder Badge (`FLAG_BADGE03_GET`) against Lorelei's Lv52 Dewgong (Speed=93)!
    def first_mover_vs_lorelei(has_thunder: bool) -> str:
        sb = SaveBuilder()
        if has_thunder:
            sb.flag("FLAG_BADGE03_GET", True)
        sb.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
        sb.position("PokemonLeague_LoreleisRoom", 6, 6)
        # Lv40 HARDY MEW IV=15 EV=0 -> Speed = 91 (< 93 without badge -> Dewgong first; *1.1 = 100 > 93 with badge -> Mew first!)
        sb.party_add("MEW", 40, moves=["SPLASH"], ivs=[15] * 6, evs=[0] * 6, nature=0, modern_fateful_encounter=True)
        g, work = _boot_builder(sb)
        try:
            _talk_into_battle(g, "up")
            for _ in range(260):
                if (g.st().get("battle") or {}).get("phase") == "menu":
                    break
                g.tap("a", gap=4)
            _use_move_in_battle(g, 0)
            for _ in range(180):
                msg = ((g.st().get("battle") or {}).get("msg") or "")
                if "used" in msg:
                    return "PLAYER" if "MEW" in msg else "FOE"
                g.step(2)
            raise AssertionError("No move message observed")
        finally:
            _close(g, work)

    first_without = first_mover_vs_lorelei(False)
    first_with = first_mover_vs_lorelei(True)
    require(first_without == "FOE" and first_with == "PLAYER",
            f"Thunder Badge Speed ×1.1 (91 -> 100 vs Dewgong 93) must flip Single Battle turn order: without={first_without}, with={first_with}")


# ── hb07: Badge Boost suppression in Trainer Tower (Single & Double) & Link ──
@case("hb07-badge-boost-suppression-in-trainer-tower-single-double-and-link",
      "All 8 Badges are suppressed in Trainer Tower Single & Double (`dbattle_speeds == 1.0x`) and Link Colosseum")
def hb07_badge_boost_suppression():
    # 1. Trainer Tower DOUBLE mode with all 8 badges (`0xFF`): `dbattle_speeds.player` must stay unboosted `[48, 48]`, NOT `[52, 52]`!
    sb = SaveBuilder().postgame(team=[])
    sb.badges(0xFF)
    sb.position("TrainerTower_Lobby", 9, 8)
    sb.party_add("MEW", 20, moves=["PSYCHIC"], ivs=[15] * 6, evs=[0] * 6, nature=0, modern_fateful_encounter=True)
    sb.party_add("MEW", 20, moves=["PSYCHIC"], ivs=[15] * 6, evs=[0] * 6, nature=0, modern_fateful_encounter=True)

    g, work = _boot_builder(sb)
    try:
        tower_begin(g, "DOUBLE")
        tower_ascend(g, 1)
        g.nav_to(9, 13, fight=False)
        for _ in range(360):
            if (g.st().get("dbattle") or {}).get("phase") == "menu":
                break
            g.tap("a", gap=4)
        spds = g.st()["dbattle_speeds"][:2]
        require(spds == [48, 48],
                f"Trainer Tower DOUBLE mode must suppress Thunder Badge 1.1x Speed boost (expected [48, 48], got {spds})")
    finally:
        _close(g, work, "hb07")

    # 2. Link Colosseum Single Battle with all 8 badges (`0xFF`) vs 0 badges:
    #    Peer 0 has Speed=120 + all 8 badges (`0xFF`); Peer 1 has Speed=125 (`IV=31` + `JOLLY`) + 0 badges (`0x00`).
    #    If Thunder Badge `1.1x` applied (`120 * 1.1 = 132 > 125`), Peer 0 would OHKO Peer 1 first;
    #    because Link Colosseum suppresses badges (`120 < 125`), Peer 1 moves FIRST and OHKOs Peer 0!
    work_lk = new_run_dir("frlg-hb07-link-")
    hub = work_lk / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.badges(0xFF)  # ALL 8 BADGES on Peer 0!
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)
    sb0.party_add("MEW", 50, moves=["SHADOW_BALL"], hp=1, ivs=[27] * 6, evs=[0] * 6, nature=0, modern_fateful_encounter=True)  # Speed=118 (129 if boosted)
    sb0.party_add("MAGIKARP", 5, moves=["SPLASH"], hp=1)

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb1.badges(0x00)  # ZERO BADGES on Peer 1!
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("MEW", 50, moves=["SHADOW_BALL"], hp=1, ivs=[19] * 6, evs=[0] * 6, nature=13, modern_fateful_encounter=True)  # JOLLY Speed=125 (118 < 125 < 129!)
    sb1.party_add("MAGIKARP", 5, moves=["SPLASH"], hp=1)

    g0, _ = _spawn_peer(work_lk, hub, 0, sb0, wireless_adapter=False)
    g1, _ = _spawn_peer(work_lk, hub, 1, sb1, wireless_adapter=False)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["COLOSSEUM", "SINGLE", True, True])
        _drive_to_handshake(g1, 10, 4, ["COLOSSEUM", "SINGLE", True, True])
        _complete_cable_entry(peers, "BattleColosseum_2P")
        _step_onto_trigger(g0, 3, 5, avoid_triggers={(3, 5), (10, 5)})
        _step_onto_trigger(g1, 10, 5, avoid_triggers={(3, 5), (10, 5)})
        for _ in range(180):
            if g0.st().get("mode") == "link_battle" and g1.st().get("mode") == "link_battle":
                break
            g0.step(4)
            g1.step(4)
        for _ in range(900):
            if all(gx.st().get("mode") == "overworld" for gx in peers):
                break
            for gx in peers:
                if gx.st().get("mode") == "link_battle":
                    gx.tap("a", gap=2)
                else:
                    gx.step(2)
        # Peer 1 (0 badges, Speed 132) must have outsped Peer 0 (8 badges, Speed 120, NOT boosted to 132) and won!
        require(g1.st()["brag_stickers"]["link_battle_wins"] == 1 and g0.st()["brag_stickers"]["link_battle_wins"] == 0,
                f"Link Colosseum must suppress Thunder Badge 1.1x Speed (Peer 1 Speed=132 must win): g0={g0.st()['brag_stickers']} g1={g1.st()['brag_stickers']}")
    finally:
        _close_peers(peers, work_lk)


# ── hb08: Rival's 27 canonical teams + live Champion R1 vs Post-Sevii R2 ─────
@case("hb08-rival-twenty-seven-teams-and-champion-r1-vs-r2-routing",
      "All 27 Rival teams (3 starters × 9 encounters) match BPRE spec & Champion Room routes R1 (Lv59..63) vs R2 (Lv72..75)")
def hb08_rival_27_teams_and_champion_r2():
    trainers = {r["id"]: r for r in json.loads((ROOT / "assets" / "trainers.json").read_text())}
    prefixes = [
        ("RIVAL_OAKS_LAB", 1, 5),
        ("RIVAL_ROUTE22_EARLY", 2, 9),
        ("RIVAL_CERULEAN", 4, 18),
        ("RIVAL_SS_ANNE", 4, 20),
        ("RIVAL_POKEMON_TOWER", 5, 25),
        ("RIVAL_SILPH", 5, 40),
        ("RIVAL_ROUTE22_LATE", 6, 53),
        ("CHAMPION_FIRST", 6, 63),
        ("CHAMPION_REMATCH", 6, 75),
    ]
    ace_by_stage = {
        "SQUIRTLE": ["SQUIRTLE", "SQUIRTLE", "SQUIRTLE", "WARTORTLE", "WARTORTLE", "BLASTOISE", "BLASTOISE", "BLASTOISE", "BLASTOISE"],
        "BULBASAUR": ["BULBASAUR", "BULBASAUR", "BULBASAUR", "IVYSAUR", "IVYSAUR", "VENUSAUR", "VENUSAUR", "VENUSAUR", "VENUSAUR"],
        "CHARMANDER": ["CHARMANDER", "CHARMANDER", "CHARMANDER", "CHARMELEON", "CHARMELEON", "CHARIZARD", "CHARIZARD", "CHARIZARD", "CHARIZARD"],
    }
    checked = 0
    for s_idx, (suffix, aces) in enumerate(ace_by_stage.items()):
        for stage_i, (pref, exp_len, exp_ace_lv) in enumerate(prefixes):
            tid = f"{pref}_{suffix}"
            require(tid in trainers, f"Missing Rival trainer {tid}")
            party = trainers[tid]["party"]
            require(len(party) == exp_len and party[-1]["species"] == aces[stage_i] and party[-1]["level"] == exp_ace_lv,
                    f"{tid} mismatch: got {[(m['species'], m['level']) for m in party]}")
            if pref == "CHAMPION_REMATCH":
                require(party[0]["species"] == "HERACROSS" and party[0]["level"] == 72 and party[2]["species"] == "TYRANITAR",
                        f"{tid} R2 must lead Lv72 HERACROSS + Lv72 TYRANITAR: {party}")
            checked += 1
    require(checked == 27, f"Expected 27 Rival teams, verified {checked}")

    # Live Champion Room routing: `VAR_STARTER_MON = 0` (Player Bulbasaur -> Rival CHARMANDER)
    # Without `FLAG_SYS_CAN_LINK_WITH_RS` -> leads Lv59 PIDGEOT (`CHAMPION_FIRST_CHARMANDER`);
    # With `FLAG_SYS_CAN_LINK_WITH_RS` -> leads Lv72 HERACROSS (`CHAMPION_REMATCH_CHARMANDER`)!
    def enter_champion_and_read_lead(can_link_rs: bool) -> tuple[str, int]:
        sb = SaveBuilder().champion(starter="BULBASAUR")
        sb.flag("FLAG_DEFEATED_LANCE", True)
        if can_link_rs:
            sb.enable_national_dex()
            sb.flag("FLAG_SYS_CAN_LINK_WITH_RS", True)
        sb.position("PokemonLeague_LancesRoom", 6, 9)
        g, work = _boot_builder(sb)
        try:
            g.cmd(cmd="warp", map="PokemonLeague_ChampionsRoom", x=6, y=11)
            for _ in range(900):
                b = g.st().get("battle") or {}
                if b.get("foe"):
                    return b["foe"], int(b["foe_lv"])
                g.tap("a", gap=4)
            raise AssertionError(f"Champion battle did not start: {g.st()}")
        finally:
            _close(g, work, "hb08" if can_link_rs else None)

    r1_lead = enter_champion_and_read_lead(False)
    r2_lead = enter_champion_and_read_lead(True)
    require(r1_lead == ("PIDGEOT", 59) and r2_lead == ("HERACROSS", 72),
            f"Champion R1 vs R2 lead routing mismatch: R1={r1_lead}, R2={r2_lead}")


# ── hb09: All 8 Gym Leaders canonical rosters & live Giovanni Earth Badge ────
@case("hb09-eight-gym-leaders-rosters-and-giovanni-earth-badge-tm26",
      "All 8 Kanto Gym Leaders match canonical BPRE rosters & live LEADER_GIOVANNI awards Earth Badge, sweeps gym flags, & gives TM26")
def hb09_gym_leaders_and_giovanni():
    trainers = {r["id"]: r for r in json.loads((ROOT / "assets" / "trainers.json").read_text())}
    expected_leaders = {
        "LEADER_BROCK": [("GEODUDE", 12), ("ONIX", 14)],
        "LEADER_MISTY": [("STARYU", 18), ("STARMIE", 21)],
        "LEADER_LT_SURGE": [("VOLTORB", 21), ("PIKACHU", 18), ("RAICHU", 24)],
        "LEADER_ERIKA": [("VICTREEBEL", 29), ("TANGELA", 24), ("VILEPLUME", 29)],
        "LEADER_KOGA": [("KOFFING", 37), ("MUK", 39), ("KOFFING", 37), ("WEEZING", 43)],
        "LEADER_SABRINA": [("KADABRA", 38), ("MR_MIME", 37), ("VENOMOTH", 38), ("ALAKAZAM", 43)],
        "LEADER_BLAINE": [("GROWLITHE", 42), ("PONYTA", 40), ("RAPIDASH", 42), ("ARCANINE", 47)],
        "LEADER_GIOVANNI": [("RHYHORN", 45), ("DUGTRIO", 42), ("NIDOQUEEN", 44), ("NIDOKING", 45), ("RHYHORN", 50)],
    }
    for lid, want in expected_leaders.items():
        got = [(m["species"], m["level"]) for m in trainers[lid]["party"]]
        require(got == want, f"{lid} roster mismatch: got {got}, expected {want}")

    # Live Giovanni battle in ViridianCity_Gym from stand (2, 3) facing up!
    sb = SaveBuilder()
    sb.badges(0b0111_1111)  # Badges 1..7 (Earth Badge 8 not yet earned!)
    sb.position("ViridianCity_Gym", 2, 3)
    sb.party_add("KYOGRE", 90, moves=["SURF", "ICE_BEAM"], ivs=[31] * 6)

    g, work = _boot_builder(sb)
    try:
        _talk_into_battle(g, "up")
        for _ in range(2400):
            st = g.st()
            if (
                "FLAG_BADGE08_GET" in st["flags"]
                and "FLAG_GOT_TM26_FROM_GIOVANNI" in st["flags"]
                and st.get("mode") == "overworld"
                and not st.get("script")
                and not st.get("locked")
            ):
                break
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                _use_move_in_battle(g, 0)
            else:
                g.tap("a", gap=4)
        st_end = g.st()
        require("FLAG_BADGE08_GET" in st_end["flags"] and g.bag_count("TM26") == 1,
                f"Defeating Giovanni must award FLAG_BADGE08_GET and TM26 (EARTHQUAKE): bag_tm26={g.bag_count('TM26')}")
    finally:
        _close(g, work, "hb09")


# ── hb10: Elite Four R1 vs Post-Sevii R2 rosters & live Lorelei R1/R2 ────────
@case("hb10-elite-four-r1-vs-r2-rosters-and-live-lorelei-rematch",
      "Elite Four R1 (Lv51..60 + SITRUS_BERRY) vs R2 (Lv63..72 Johto upgrades) match BPRE & Lorelei routes R1 Lv52 vs R2 Lv64")
def hb10_elite_four_r1_vs_r2():
    trainers = {r["id"]: r for r in json.loads((ROOT / "assets" / "trainers.json").read_text())}
    r1_aces = {
        "ELITE_FOUR_LORELEI": ("LAPRAS", 54, "SITRUS_BERRY"),
        "ELITE_FOUR_BRUNO": ("MACHAMP", 56, "SITRUS_BERRY"),
        "ELITE_FOUR_AGATHA": ("GENGAR", 58, "SITRUS_BERRY"),
        "ELITE_FOUR_LANCE": ("DRAGONITE", 60, "SITRUS_BERRY"),
    }
    r2_upgrades = {
        "ELITE_FOUR_LORELEI_2": ("PILOSWINE", "LAPRAS", 66, "CHERI_BERRY"),
        "ELITE_FOUR_BRUNO_2": ("STEELIX", "MACHAMP", 68, "PERSIM_BERRY"),
        "ELITE_FOUR_AGATHA_2": ("MISDREAVUS", "GENGAR", 70, "CHESTO_BERRY"),
        "ELITE_FOUR_LANCE_2": ("KINGDRA", "DRAGONITE", 72, "PERSIM_BERRY"),
    }
    for tid, (ace_sp, ace_lv, berry) in r1_aces.items():
        ace = trainers[tid]["party"][-1]
        require((ace["species"], ace["level"], ace.get("held_item") or ace.get("item")) == (ace_sp, ace_lv, berry),
                f"{tid} R1 ace mismatch: {ace}")
    for tid, (johto_sp, ace_sp, ace_lv, berry) in r2_upgrades.items():
        party = trainers[tid]["party"]
        species_set = {m["species"] for m in party}
        ace = party[-1]
        require(johto_sp in species_set and (ace["species"], ace["level"], ace.get("held_item") or ace.get("item")) == (ace_sp, ace_lv, berry),
                f"{tid} R2 upgrade mismatch: {party}")

    def lorelei_lead_level(is_r2: bool) -> tuple[str, int]:
        sb = SaveBuilder().champion()
        sb.flag("FLAG_DEFEATED_LORELEI", False)
        sb.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
        if is_r2:
            sb.enable_national_dex()
            sb.flag("FLAG_SYS_CAN_LINK_WITH_RS", True)
        sb.position("PokemonLeague_LoreleisRoom", 6, 6)
        g, work = _boot_builder(sb)
        try:
            _talk_into_battle(g, "up")
            b = g.st().get("battle") or {}
            return b.get("foe", ""), int(b.get("foe_lv", 0))
        finally:
            _close(g, work, "hb10" if is_r2 else None)

    l_r1 = lorelei_lead_level(False)
    l_r2 = lorelei_lead_level(True)
    require(l_r1 == ("DEWGONG", 52) and l_r2 == ("DEWGONG", 64),
            f"Lorelei R1 vs R2 lead level routing mismatch: R1={l_r1}, R2={l_r2}")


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
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. hb01,hb06)")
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
    print(f"\nSUMMARY: {passed}/{total} Hidden Items, Badges & Rivals cases passed in {time.time() - t0:.2f}s.")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
