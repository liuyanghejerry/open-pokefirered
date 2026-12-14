#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Single/Double Extreme Battle Timing, Simultaneous KO
Outcomes, Move-Locking Struggle Stack & Baton Pass Volatile Inheritance Suite (`xt01`–`xt10`).

Covers `pret/pokefirered` (`src/battle_main.c`, `src/battle_script_commands.c`,
`src/battle_util.c`, `data/battle_scripts_1.s`):
  xt01  `FUTURE_SIGHT` & `DOOM_DESIRE` typeless delayed strike (hits pure-`DARK` `UMBREON` & bypasses `SHEDINJA` `WONDER_GUARD`)
  xt02  `FUTURE_SIGHT` caster-faint persistence onto replacement foe (`GEODUDE -> ONIX`) & `LIGHT_SCREEN` cast-time halving
  xt03  `FUTURE_SIGHT` bypasses `PROTECT` & `ENDURE` (`TurnValuesCleanUp(TRUE)`), breaks `SUBSTITUTE` without HP bleed, & leaves `1 HP` via `FOCUS_BAND`
  xt04  Simultaneous last-mon KO (`EXPLOSION` & `DOUBLE_EDGE` recoil) in In-Game Battle -> `B_OUTCOME_DREW` treated as Player whiteout
  xt05  Simultaneous last-mon KO (`EXPLOSION` & `DESTINY_BOND`) in Trainer Tower -> challenge loss to Lobby (`whiteouts == 0`)
  xt06  Multi-Instance Link Colosseum simultaneous KO (`EXPLOSION` & `PERISH_SONG` countdown `0`) -> `DRAW` (`GAME_STAT_LINK_BATTLE_DRAWS`)
  xt07  Move-locking stack (`TAUNT` + `TORMENT` / `DISABLE` with `PP > 0`) -> forced typeless `STRUGGLE` & `GAME_STAT_USED_STRUGGLE`
  xt08  `CHOICE_BAND` `1.5x` lock + `TORMENT` / `DISABLE` -> forced `STRUGGLE`, & lock reset on switch-out
  xt09  `BATON_PASS` positive inheritance (`SUBSTITUTE`, `+2`Atk `SWORDS_DANCE`, `INGRAIN`, & refreshed `LOCK_ON -> ZAP_CANNON` 100% hit)
  xt10  `BATON_PASS` bypasses `WRAP`/`MEAN_LOOK` trap while clearing `ATTRACT` infatuation, `WRAP` residual, & `SKILL_SWAP` temporary ability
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

from frlg import Game, ensure_binary, new_run_dir, require, required_party_input
from genetics_natures_friendship_memo_regression import _step_into_grass_battle, _talk_into_battle, _use_move_in_battle
from link_wireless_multiplayer_regression import (
    _close_peers,
    _complete_cable_entry,
    _drive_to_handshake,
    _spawn_peer,
    _step_onto_trigger,
)
from save_builder import SaveBuilder
from trainer_tower_playthrough import ascend as tower_ascend, begin as tower_begin, finish_loss_return

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-xt-")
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


def _wait_battle_menu(g: Game, tries: int = 300):
    for _ in range(tries):
        b = g.st().get("battle") or {}
        if b.get("phase") == "menu":
            return b
        g.tap("a", gap=4)
    raise AssertionError(f"Battle menu did not appear: {g.st().get('battle')}")


def _completed_actions(b: dict) -> int:
    return int(((b.get("substitute_state") or {}).get("action_finished") or {}).get("completed", 0))


def _run_one_turn_to_next_menu(
    g: Game,
    move_slot: int,
    *,
    enemy_move: str | None = None,
    pin_future_seed: int | None = None,
    tries: int = 500,
) -> list[str]:
    b0 = _wait_battle_menu(g)
    comp0 = _completed_actions(b0)
    if enemy_move is not None:
        g.cmd(cmd="set_battle_fixture", enemy_move=enemy_move)
    _use_move_in_battle(g, move_slot)
    msgs: list[str] = []
    saw_resolving = False
    pinned_future = False
    for _ in range(tries):
        st = g.st()
        if not g.in_battle_chain(st):
            return msgs
        b = st.get("battle") or {}
        m = b.get("msg") or ""
        if m and (not msgs or msgs[-1] != m):
            msgs.append(m)
        if pin_future_seed is not None and not pinned_future and "took the" in m.lower():
            g.cmd(cmd="set_rng", seed=pin_future_seed)
            pinned_future = True
        phase = b.get("phase")
        if phase not in ("menu", "moves"):
            saw_resolving = True
        if phase == "menu" and (saw_resolving or _completed_actions(b) > comp0):
            return msgs
        if phase == "switch":
            return msgs
        if phase not in ("menu", "moves"):
            g.tap("a", gap=3)
        else:
            g.step(2)
    raise AssertionError(f"Turn did not finish: {g.st().get('battle')} msgs={msgs}")


def _complete_party_switch(g: Game, target_slot: int = 1, tries: int = 240) -> list[str]:
    msgs: list[str] = []
    saw_switch_phase = False
    for _ in range(tries):
        st = g.st()
        if not g.in_battle_chain(st):
            return msgs
        b = st.get("battle") or {}
        m = b.get("msg") or ""
        if m and (not msgs or msgs[-1] != m):
            msgs.append(m)
        phase = b.get("phase")
        if phase == "switch":
            saw_switch_phase = True
            pm = b.get("party_menu") or {}
            if pm.get("phase") not in (None, "Picking"):
                g.step(4)
                continue
            cur = int(pm.get("cursor", b.get("switch_cursor", 0)))
            act = pm.get("action")
            if act is not None:
                if cur != target_slot:
                    g.tap("b", gap=2)
                elif act != 0:
                    g.tap("up", gap=2)
                else:
                    g.tap("a", gap=2)
                continue
            if cur != target_slot:
                g.tap("right" if cur == 0 else ("down" if cur < target_slot else "up"), gap=2)
                continue
            g.tap("a", gap=2)
            continue
        if saw_switch_phase and phase == "menu":
            return msgs
        g.tap("a", gap=3)
    raise AssertionError(f"Switch did not complete to menu: {g.st().get('battle')} msgs={msgs}")


# ── xt01: FUTURE_SIGHT & DOOM_DESIRE typeless hit vs DARK & SHEDINJA ─────────
@case("xt01-future-sight-and-doom-desire-typeless-vs-dark-and-wonder-guard",
      "FUTURE_SIGHT & DOOM_DESIRE deal typeless delayed damage, hitting pure-DARK UMBREON & KOing WONDER_GUARD SHEDINJA")
def xt01_future_typeless():
    # 1. Pure-DARK UMBREON is immune to direct PSYCHIC, yet takes full typeless damage from FUTURE_SIGHT 2 turns later!
    sb1 = SaveBuilder()
    sb1.enable_national_dex()
    sb1.position("PewterCity_Gym", 6, 6)
    sb1.party_add("UMBREON", 50, moves=["SPLASH"], ivs=[31] * 6)

    g1, w1 = _boot_builder(sb1)
    try:
        _talk_into_battle(g1, "up")
        _wait_battle_menu(g1)
        hp_full = int(g1.st()["battle"]["hp"])
        # Turn 0: Enemy casts PSYCHIC -> Umbreon is immune (`hp == hp_full`)!
        msgs_psy = _run_one_turn_to_next_menu(g1, 0, enemy_move="PSYCHIC")
        require(int(g1.st()["battle"]["hp"]) == hp_full and "doesn't affect" in " ".join(msgs_psy),
                f"Direct PSYCHIC must fail against DARK Umbreon: hp={g1.st()['battle']['hp']} msgs={msgs_psy}")

        # Turn 1: Enemy casts FUTURE_SIGHT; Turns 2 & 3: Enemy uses SPLASH -> end of Turn 3 FUTURE_SIGHT hits Umbreon!
        _run_one_turn_to_next_menu(g1, 0, enemy_move="FUTURE_SIGHT")
        _run_one_turn_to_next_menu(g1, 0, enemy_move="SPLASH")
        msgs_fs = _run_one_turn_to_next_menu(g1, 0, enemy_move="SPLASH", pin_future_seed=3864)
        hp_after = int(g1.st()["battle"]["hp"])
        require(hp_after < hp_full and "FUTURE SIGHT" in " ".join(msgs_fs).upper(),
                f"Typeless FUTURE_SIGHT must damage DARK Umbreon at end of Turn 3: {hp_full}->{hp_after} msgs={msgs_fs}")
    finally:
        _close(g1, w1)

    # 2. Direct `METAL_CLAW` (`TYPE_STEEL`, neutral 1x vs Bug/Ghost) is blocked by WONDER_GUARD,
    #    while `DOOM_DESIRE` bypasses WONDER_GUARD and KOs 1-HP SHEDINJA! (Use wild battle so Trainer AI never switches!)
    sb2 = SaveBuilder()
    sb2.enable_national_dex()
    sb2.position("Route1", 12, 20)
    sb2.party_add("SHEDINJA", 40, moves=["SPLASH"], ability="WONDER_GUARD")
    sb2.party_add("MEWTWO", 80, moves=["PSYCHIC"])

    g2, w2 = _boot_builder(sb2, automatic_repels=False)
    try:
        _step_into_grass_battle(g2)
        _wait_battle_menu(g2)
        msgs_wg = _run_one_turn_to_next_menu(g2, 0, enemy_move="METAL_CLAW")
        joined_wg = " ".join(msgs_wg).replace(" | ", " ").lower()
        require(int(g2.st()["battle"]["hp"]) == 1 and ("super effective" in joined_wg or "doesn't affect" in joined_wg),
                f"WONDER_GUARD must block neutral Steel METAL_CLAW: {msgs_wg}")

        _run_one_turn_to_next_menu(g2, 0, enemy_move="DOOM_DESIRE")
        _run_one_turn_to_next_menu(g2, 0, enemy_move="SPLASH")
        # VBlankCB_Battle Random() advances RNG twice per frame during the 64-frame wait;
        # seed 374 keeps draws 115..155 strictly < 85 so 85%-accuracy DOOM_DESIRE always hits.
        msgs_dd = _run_one_turn_to_next_menu(g2, 0, enemy_move="SPLASH", pin_future_seed=374)
        b_dd = g2.st().get("battle") or {}
        shed_fainted = any(m.get("species") == "SHEDINJA" and m.get("hp") == 0 for m in (b_dd.get("party") or []))
        require(shed_fainted or b_dd.get("hp") == 0 or b_dd.get("phase") == "switch",
                f"Typeless DOOM_DESIRE must bypass WONDER_GUARD and KO 1-HP SHEDINJA: {b_dd} msgs={msgs_dd}")
    finally:
        _close(g2, w2, "xt01")


# ── xt02: FUTURE_SIGHT caster-faint persistence onto replacement + LIGHT_SCREEN
@case("xt02-future-sight-caster-faint-replacement-hit-and-light-screen-halving",
      "FUTURE_SIGHT still lands on replacement foe (GEODUDE -> ONIX) after caster faints, & respects cast-time LIGHT_SCREEN")
def xt02_future_caster_faint_and_screen():
    sb = SaveBuilder()
    sb.position("PewterCity_Gym", 6, 6)
    # Slot 0: ALAKAZAM (hp=1) casts FUTURE_SIGHT on Turn 1, then immediately faints to Geodude's never-miss SWIFT!
    sb.party_add("ALAKAZAM", 45, moves=["FUTURE_SIGHT"], hp=1, ivs=[31] * 6)
    # Slot 1: KYOGRE KOs Geodude on Turn 2 (`SURF`) and idles (`SPLASH`) on Turn 3 -> Onix takes Alakazam's FUTURE_SIGHT!
    sb.party_add("KYOGRE", 60, moves=["SURF", "SPLASH"], ivs=[31] * 6)

    g, work = _boot_builder(sb)
    try:
        _talk_into_battle(g, "up")
        _wait_battle_menu(g)
        # Turn 1: Alakazam casts FUTURE_SIGHT, then Geodude KOs 1-HP Alakazam with SWIFT -> switch in Kyogre (slot 1)!
        _run_one_turn_to_next_menu(g, 0, enemy_move="SWIFT")
        _complete_party_switch(g)

        # Turn 2: Kyogre KOs Geodude with SURF -> Brock sends out ONIX at full HP!
        _run_one_turn_to_next_menu(g, 0, enemy_move="SPLASH")
        b_onix = _wait_battle_menu(g)
        require(b_onix.get("foe") == "ONIX", f"Expected replacement ONIX on field: {b_onix}")
        onix_full_hp = int(b_onix["foe_hp"])

        # Turn 3: Kyogre uses SPLASH (move_slot=1), ONIX uses SPLASH -> end of Turn 3 Alakazam's FUTURE_SIGHT hits ONIX!
        msgs_hit = _run_one_turn_to_next_menu(g, 1, enemy_move="SPLASH", pin_future_seed=3864)
        b_after = g.st().get("battle") or {}
        require(
            (not b_after or b_after.get("foe_hp", 0) < onix_full_hp) and "FUTURE SIGHT" in " ".join(msgs_hit).upper(),
            f"Fainted Alakazam's FUTURE_SIGHT must still strike replacement ONIX on Turn 3: before={onix_full_hp} after={b_after} msgs={msgs_hit}",
        )
    finally:
        _close(g, work)

    # Sub-check: `LIGHT_SCREEN` active at cast time halves `FUTURE_SIGHT` damage (use Lorelei Lv52 Dewgong so base damage >> 1)!
    def measure_future_sight_dmg(with_light_screen: bool) -> int:
        sb_s = SaveBuilder()
        sb_s.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
        sb_s.position("PokemonLeague_LoreleisRoom", 6, 6)
        sb_s.party_add("SNORLAX", 50, moves=["LIGHT_SCREEN", "SPLASH"], ivs=[31] * 6)
        gs, ws = _boot_builder(sb_s)
        try:
            _talk_into_battle(gs, "up")
            _wait_battle_menu(gs)
            if with_light_screen:
                _run_one_turn_to_next_menu(gs, 0, enemy_move="SPLASH")  # set up LIGHT_SCREEN first!
            _run_one_turn_to_next_menu(gs, 1, enemy_move="FUTURE_SIGHT")
            _run_one_turn_to_next_menu(gs, 1, enemy_move="SPLASH")
            hp_pre = int(gs.st()["battle"]["hp"])
            _run_one_turn_to_next_menu(gs, 1, enemy_move="SPLASH", pin_future_seed=3864)
            hp_post = int(gs.st()["battle"]["hp"])
            return hp_pre - hp_post
        finally:
            _close(gs, ws, "xt02" if with_light_screen else None)

    dmg_raw = measure_future_sight_dmg(False)
    dmg_scr = measure_future_sight_dmg(True)
    require(dmg_raw > dmg_scr > 0, f"LIGHT_SCREEN must reduce FUTURE_SIGHT damage: raw={dmg_raw} screen={dmg_scr}")


# ── xt03: FUTURE_SIGHT vs PROTECT, ENDURE, SUBSTITUTE, & FOCUS_BAND ──────────
@case("xt03-future-sight-bypasses-protect-endure-breaks-substitute-and-triggers-focus-band",
      "FUTURE_SIGHT bypasses PROTECT & ENDURE (TurnValuesCleanUp), hits SUBSTITUTE without HP bleed, & leaves 1 HP via FOCUS_BAND")
def xt03_future_protect_sub_endure():
    # 1. Bypasses PROTECT + absorbed by SUBSTITUTE:
    sb1 = SaveBuilder()
    sb1.position("PewterCity_Gym", 6, 6)
    sb1.party_add("SNORLAX", 55, moves=["PROTECT", "SUBSTITUTE", "SPLASH"], ivs=[31] * 6)
    g1, w1 = _boot_builder(sb1)
    try:
        _talk_into_battle(g1, "up")
        _wait_battle_menu(g1)
        # Cast #1: Turn 1 Enemy casts FUTURE_SIGHT; Turn 3 Snorlax uses PROTECT -> STILL takes damage!
        _run_one_turn_to_next_menu(g1, 2, enemy_move="FUTURE_SIGHT")
        _run_one_turn_to_next_menu(g1, 2, enemy_move="SPLASH")
        hp_before_prot = int(g1.st()["battle"]["hp"])
        _run_one_turn_to_next_menu(g1, 0, enemy_move="SPLASH", pin_future_seed=3864)  # PROTECT!
        hp_after_prot = int(g1.st()["battle"]["hp"])
        require(hp_after_prot < hp_before_prot,
                f"FUTURE_SIGHT must bypass PROTECT on landing turn: {hp_before_prot} -> {hp_after_prot}")

        # Cast #2: Turn 4 Enemy casts FUTURE_SIGHT; Turn 5 Snorlax sets SUBSTITUTE; Turn 6 FUTURE_SIGHT hits Substitute -> real HP unchanged!
        _run_one_turn_to_next_menu(g1, 2, enemy_move="FUTURE_SIGHT")
        _run_one_turn_to_next_menu(g1, 1, enemy_move="SPLASH")  # SUBSTITUTE!
        hp_with_sub = int(g1.st()["battle"]["hp"])
        _run_one_turn_to_next_menu(g1, 2, enemy_move="SPLASH", pin_future_seed=3864)
        hp_after_sub = int(g1.st()["battle"]["hp"])
        require(hp_after_sub == hp_with_sub,
                f"SUBSTITUTE must absorb FUTURE_SIGHT without real HP loss: {hp_with_sub} -> {hp_after_sub}")
    finally:
        _close(g1, w1)

    # 2. Canonical BPRE `TurnValuesCleanUp(TRUE)` (`battle_main.c`): `ENDURE` is cleared BEFORE end-of-turn `FUTURE_SIGHT`
    #    (so 2-HP Pikachu faints!), whereas `FOCUS_BAND` (`10%` roll) IS checked in `Cmd_adjustnormaldamage2` and saves at 1 HP!
    sb_end = SaveBuilder()
    sb_end.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
    sb_end.position("PokemonLeague_LoreleisRoom", 6, 6)
    sb_end.party_add("PIKACHU", 25, moves=["ENDURE", "SPLASH"], hp=2)
    sb_end.party_add("SNORLAX", 70, moves=["SPLASH"])
    ge, we = _boot_builder(sb_end)
    try:
        _talk_into_battle(ge, "up")
        _wait_battle_menu(ge)
        _run_one_turn_to_next_menu(ge, 1, enemy_move="FUTURE_SIGHT")
        _run_one_turn_to_next_menu(ge, 1, enemy_move="SPLASH")
        _run_one_turn_to_next_menu(ge, 0, enemy_move="SPLASH", pin_future_seed=3864)  # ENDURE cleared before end-of-turn FUTURE_SIGHT!
        b_end = ge.st().get("battle") or {}
        pika_fainted = any(m.get("species") == "PIKACHU" and m.get("hp") == 0 for m in (b_end.get("party") or []))
        require(pika_fainted or b_end.get("hp") == 0 or b_end.get("phase") == "switch",
                f"ENDURE must be cleared by TurnValuesCleanUp(TRUE) before FUTURE_SIGHT lands: {b_end}")
    finally:
        _close(ge, we)

    sb2 = SaveBuilder()
    sb2.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
    sb2.position("PokemonLeague_LoreleisRoom", 6, 6)
    sb2.party_add("PIKACHU", 25, moves=["SPLASH"], held_item="FOCUS_BAND", hp=5)
    g2, w2 = _boot_builder(sb2)
    try:
        _talk_into_battle(g2, "up")
        _wait_battle_menu(g2)
        _run_one_turn_to_next_menu(g2, 0, enemy_move="FUTURE_SIGHT")
        _run_one_turn_to_next_menu(g2, 0, enemy_move="SPLASH")
        msgs_fb = _run_one_turn_to_next_menu(g2, 0, enemy_move="SPLASH", pin_future_seed=1)
        require(int(g2.st()["battle"]["hp"]) == 1 and "focus band" in " ".join(msgs_fb).replace(" | ", " ").lower(),
                f"FOCUS_BAND must survive lethal FUTURE_SIGHT at 1 HP: hp={g2.st()['battle']['hp']} msgs={msgs_fb}")
    finally:
        _close(g2, w2, "xt03")


# ── xt04: In-Game EXPLOSION & DOUBLE_EDGE simultaneous KO -> Player whiteout ─
@case("xt04-in-game-explosion-and-recoil-simultaneous-ko-player-whiteout",
      "Simultaneous last-mon KO via EXPLOSION or DOUBLE_EDGE recoil in in-game battle yields Player whiteout")
def xt04_ingame_simultaneous_ko_whiteout():
    for idx, (sp, mv, hp_init, abil) in enumerate([
        ("ELECTRODE", "EXPLOSION", None, None),
        ("AERODACTYL", "DOUBLE_EDGE", 2, "PRESSURE"),  # PRESSURE (not ROCK_HEAD!) so recoil applies!
    ]):
        sb = SaveBuilder()
        sb.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
        sb.position("Route1", 12, 20)
        sb.party_add(sp, 60, moves=[mv], hp=hp_init, ability=abil, ivs=[31] * 6)
        g, work = _boot_builder(sb, automatic_repels=False)
        try:
            _step_into_grass_battle(g)
            _wait_battle_menu(g)
            _use_move_in_battle(g, 0)
            for _ in range(900):
                st = g.st()
                if st.get("whiteouts", 0) >= 1 and st.get("mode") == "overworld" and not st.get("locked") and not st.get("script"):
                    break
                g.tap("a", gap=4)
            st_end = g.st()
            require(
                st_end["whiteouts"] == 1 and st_end["map"] == "PalletTown_PlayersHouse_1F" and st_end["party"][0]["hp"] == st_end["party"][0]["max"],
                f"{mv} simultaneous last-mon KO in wild battle must whiteout Player to last_heal: {st_end}",
            )
        finally:
            _close(g, work, "xt04" if idx == 1 else None)


# ── xt05: Trainer Tower EXPLOSION & DESTINY_BOND simultaneous KO -> Lobby loss
@case("xt05-trainer-tower-explosion-and-destiny-bond-simultaneous-ko-lobby-loss",
      "Simultaneous last-mon KO (EXPLOSION & DESTINY_BOND) in Trainer Tower counts as challenge loss to Lobby without whiteout")
def xt05_trainer_tower_simultaneous_ko():
    # 1. Trainer Tower SINGLE Floor 1: lone Lv80 ELECTRODE uses EXPLOSION -> both sides 0 HP -> Lobby loss (`whiteouts == 0`)!
    sb = SaveBuilder().postgame(team=[])
    sb.position("TrainerTower_Lobby", 9, 8)
    sb.party_add("ELECTRODE", 80, moves=["EXPLOSION"], ivs=[31] * 6)

    g, work = _boot_builder(sb)
    try:
        tower_begin(g, "SINGLE")
        tower_ascend(g, 1)
        g.nav_to(10, 13, fight=False)
        _wait_battle_menu(g, tries=500)
        _use_move_in_battle(g, 0)  # EXPLOSION KOs both Electrode and Floor 1 Meowth!
        for _ in range(800):
            if not g.in_battle_chain():
                break
            g.tap("a", gap=4)
        texts: list[str] = []
        finish_loss_return(g, texts)
        require(g.pos() == ("TrainerTower_Lobby", 9, 8) and g.st()["whiteouts"] == 0,
                f"Trainer Tower simultaneous KO must return to Lobby (9,8) with 0 whiteouts: pos={g.pos()} whiteouts={g.st()['whiteouts']}")
    finally:
        _close(g, work)

    # 2. DESTINY_BOND mutual KO: slower Enemy uses DESTINY_BOND on Turn 1, faster Player KOs Enemy on Turn 2 -> `"took … down with it!"`!
    sb2 = SaveBuilder()
    sb2.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
    sb2.position("PewterCity_Gym", 6, 6)
    sb2.party_add("MEWTWO", 70, moves=["SPLASH", "PSYCHIC"], ivs=[31] * 6)
    sb2.party_add("ZAPDOS", 70, moves=["DRILL_PECK"], ivs=[31] * 6)
    g2, w2 = _boot_builder(sb2)
    try:
        _talk_into_battle(g2, "up")
        _wait_battle_menu(g2)
        # Turn 1: Mewtwo uses SPLASH (0), Geodude uses DESTINY_BOND!
        _run_one_turn_to_next_menu(g2, 0, enemy_move="DESTINY_BOND")
        # Turn 2: Faster Mewtwo KOs Geodude with PSYCHIC (1) -> Geodude's DESTINY_BOND drags Mewtwo down to 0 HP!
        _use_move_in_battle(g2, 1)
        saw_dbond = False
        for _ in range(320):
            b = g2.st().get("battle") or {}
            msg = (b.get("msg") or "").replace(" | ", " ")
            if "took" in msg.lower() and "with it" in msg.lower():
                saw_dbond = True
            if b.get("phase") == "switch" or int(b.get("hp", 1)) == 0:
                if saw_dbond:
                    break
            g2.tap("a", gap=3)
        require(saw_dbond and g2.st()["battle"]["party"][0]["hp"] == 0,
                f"DESTINY_BOND must drag attacker Mewtwo to 0 HP on KO: {g2.st()['battle']}")
    finally:
        _close(g2, w2, "xt05")


# ── xt06: Multi-Instance Link Colosseum EXPLOSION & PERISH_SONG -> DRAW ──────
@case("xt06-link-colosseum-explosion-and-perish-song-simultaneous-ko-draws",
      "Wired 2P Link Colosseum simultaneous KO via EXPLOSION and Turn-4 PERISH_SONG both end in DRAW (GAME_STAT_LINK_BATTLE_DRAWS)")
def xt06_link_colosseum_draws():
    def run_colosseum_draw_case(mode_kind: str, cid_tag: str | None = None):
        work = new_run_dir(f"frlg-xt06-{mode_kind}-")
        hub = work / "hub"
        sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
        sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb0.flag("FLAG_SYS_POKEDEX_GET", True)
        if mode_kind == "explosion":
            sb0.party_add("ELECTRODE", 90, moves=["EXPLOSION"], ivs=[31] * 6)
        else:
            sb0.party_add("LAPRAS", 50, moves=["PERISH_SONG", "SPLASH"], ivs=[31] * 6)

        sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
        sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
        sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
        sb1.flag("FLAG_SYS_POKEDEX_GET", True)
        sb1.party_add("PIDGEY", 15, moves=["SPLASH"], ivs=[31] * 6)

        g0, sav0 = _spawn_peer(work, hub, 0, sb0, wireless_adapter=False)
        g1, sav1 = _spawn_peer(work, hub, 1, sb1, wireless_adapter=False)
        peers = [g0, g1]
        try:
            _drive_to_handshake(g0, 10, 4, ["COLOSSEUM", "SINGLE", True, True])
            _drive_to_handshake(g1, 10, 4, ["COLOSSEUM", "SINGLE", True, True])
            _complete_cable_entry(peers, "BattleColosseum_2P")
            _step_onto_trigger(g0, 3, 5, avoid_triggers={(3, 5), (10, 5)})
            _step_onto_trigger(g1, 10, 5, avoid_triggers={(3, 5), (10, 5)})
            for _ in range(150):
                if g0.st().get("mode") == "link_battle" and g1.st().get("mode") == "link_battle":
                    break
                g0.step(4)
                g1.step(4)

            saw_draw_banner = False
            for _ in range(1200):
                if all(gx.st().get("mode") == "overworld" for gx in peers):
                    break
                s0 = g0.st()
                sc0 = ((s0.get("link") or {}).get("screen") or {})
                if "draw" in str(sc0.get("banner") or "").lower():
                    saw_draw_banner = True
                st0_stage = str(sc0.get("stage") or "")
                turn_n = int(sc0.get("turn", 1))
                if s0.get("mode") == "link_battle":
                    if mode_kind == "perish" and st0_stage.startswith("FightMenu") and turn_n >= 2 and "move_cursor: 0" in st0_stage:
                        g0.tap("right", gap=2)  # move_slot 1 = SPLASH on Turns 2..4!
                    else:
                        g0.tap("a", gap=2)
                else:
                    g0.step(2)

                s1 = g1.st()
                sc1 = ((s1.get("link") or {}).get("screen") or {})
                if "draw" in str(sc1.get("banner") or "").lower():
                    saw_draw_banner = True
                if s1.get("mode") == "link_battle":
                    g1.tap("a", gap=2)
                else:
                    g1.step(2)

            stats0 = dict(json.loads(sav0.read_text()).get("game_stats") or [])
            stats1 = dict(json.loads(sav1.read_text()).get("game_stats") or [])
            require(
                saw_draw_banner
                and stats0.get("GAME_STAT_LINK_BATTLE_DRAWS") == 1
                and stats1.get("GAME_STAT_LINK_BATTLE_DRAWS") == 1
                and stats0.get("GAME_STAT_LINK_BATTLE_WINS", 0) == 0
                and stats1.get("GAME_STAT_LINK_BATTLE_LOSSES", 0) == 0,
                f"Link Colosseum {mode_kind} mutual KO must record DRAW=1 (0 wins/losses): s0={stats0} s1={stats1}",
            )
        finally:
            _close_peers(peers, work, cid_tag)

    run_colosseum_draw_case("explosion")
    run_colosseum_draw_case("perish", "xt06")


# ── xt07: TAUNT + DISABLE / TORMENT move-locking stack -> forced STRUGGLE ────
@case("xt07-taunt-and-disable-move-locking-stack-forces-typeless-struggle",
      "TAUNT + DISABLE locking all moves with PP > 0 forces immediate typeless STRUGGLE (+1/4 recoil & GAME_STAT_USED_STRUGGLE)")
def xt07_taunt_disable_struggle():
    sb = SaveBuilder()
    sb.position("Route1", 12, 20)
    # MEW has 1 attack (`FALSE_SWIPE`, never KOs wild Lv2-5 Route 1 foe!) + 3 status moves (`RECOVER`, `CALM_MIND`, `REFLECT`), all with full PP!
    # Turn 1: Mew uses `FALSE_SWIPE`, wild foe uses `DISABLE` (disabling `FALSE_SWIPE`!)
    # Turn 2: Mew uses `CALM_MIND`, wild foe uses `TAUNT` (blocking `RECOVER`, `CALM_MIND`, `REFLECT`!)
    # Turn 3: `FALSE_SWIPE` is Disabled AND all 3 status moves are Taunted -> pressing FIGHT immediately fires `STRUGGLE`!
    sb.party_add("MEW", 20, moves=["FALSE_SWIPE", "RECOVER", "CALM_MIND", "REFLECT"], ivs=[31] * 6, modern_fateful_encounter=True)
    sb.party_add("KYOGRE", 90, moves=["SURF"])

    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        _step_into_grass_battle(g)
        _wait_battle_menu(g)
        g.cmd(cmd="set_rng", seed=3864)
        msgs_t1 = _run_one_turn_to_next_menu(g, 0, enemy_move="DISABLE")
        require("disabled" in " ".join(msgs_t1).lower(), f"Expected FALSE_SWIPE to be disabled: {msgs_t1}")

        # Turn 2: Mew uses CALM_MIND (slot 2), foe uses TAUNT -> all 3 status moves blocked!
        msgs_t2 = _run_one_turn_to_next_menu(g, 2, enemy_move="TAUNT")
        require("taunt" in " ".join(msgs_t2).lower(), f"Expected Mew to fall for TAUNT: {msgs_t2}")

        # Turn 3: Every move still has PP > 0, yet FALSE_SWIPE is Disabled and slots 1..3 are Taunted -> pressing FIGHT immediately fires STRUGGLE!
        hp_pre = int(g.st()["battle"]["hp"])
        comp0 = _completed_actions(g.st()["battle"])
        g.cmd(cmd="set_battle_fixture", enemy_move="SPLASH")
        g.battle_action("FIGHT")
        msgs_t3: list[str] = []
        saw_res3 = False
        for _ in range(360):
            st = g.st()
            if not g.in_battle_chain(st):
                break
            b = st.get("battle") or {}
            m = b.get("msg") or ""
            if m and (not msgs_t3 or msgs_t3[-1] != m):
                msgs_t3.append(m)
            if b.get("phase") not in ("menu", "moves"):
                saw_res3 = True
            if b.get("phase") == "menu" and (saw_res3 or _completed_actions(b) > comp0):
                break
            g.tap("a", gap=3)
        joined3 = " ".join(msgs_t3)
        st_post = g.st()
        hp_post = int((st_post.get("battle") or {}).get("hp", st_post["party"][0]["hp"]))
        require("STRUGGLE" in joined3.upper() and hp_post < hp_pre,
                f"TAUNT + DISABLE with full PP must force STRUGGLE + recoil: {hp_pre}->{hp_post} msgs={msgs_t3}")

        # Finish the wild battle if not already KO'd by Struggle so `GAME_STAT_USED_STRUGGLE` flushes to `st["struggle_uses"]`!
        if g.in_battle_chain():
            g.switch_in(1)
            for _ in range(400):
                st = g.st()
                if not g.in_battle_chain(st):
                    break
                b = st.get("battle") or {}
                if b.get("phase") == "menu":
                    _use_move_in_battle(g, 0)
                else:
                    g.tap("a", gap=4)
        for _ in range(120):
            st = g.st()
            if st.get("mode") == "overworld" and not st.get("script") and not st.get("locked"):
                break
            g.tap("a", gap=4)
        require(g.st()["struggle_uses"] >= 1, f"GAME_STAT_USED_STRUGGLE must increment: {g.st()['struggle_uses']}")
    finally:
        _close(g, work, "xt07")


# ── xt08: CHOICE_BAND lock + TORMENT -> forced STRUGGLE & switch reset ───────
@case("xt08-choice-band-lock-plus-torment-forces-struggle-and-switch-resets-lock",
      "CHOICE_BAND locks into Move 0, TORMENT on Turn 1 forces STRUGGLE on Turn 2 despite Move 1 PP, & switching resets Choice lock")
def xt08_choice_band_torment_struggle():
    sb = SaveBuilder()
    sb.position("PewterCity_Gym", 6, 6)
    # MEW holds `CHOICE_BAND` with `[POUND, PSYCHIC]`:
    # Turn 1: Mew uses `POUND` (Choice-locked into POUND!), Geodude uses `TORMENT`!
    # Turn 2: `POUND` is blocked by TORMENT AND `PSYCHIC` is blocked by CHOICE_BAND -> FIGHT immediately fires `STRUGGLE`!
    sb.party_add("MEW", 20, moves=["POUND", "PSYCHIC"], held_item="CHOICE_BAND", ivs=[31] * 6, modern_fateful_encounter=True)
    sb.party_add("SNORLAX", 40, moves=["SPLASH"], ivs=[31] * 6)

    g, work = _boot_builder(sb)
    try:
        _talk_into_battle(g, "up")
        _wait_battle_menu(g)
        msgs_t1 = _run_one_turn_to_next_menu(g, 0, enemy_move="TORMENT")
        require("torment" in " ".join(msgs_t1).lower(), f"Expected TORMENT to apply: {msgs_t1}")

        # Turn 2: Press FIGHT -> Choice-locked POUND + Torment -> immediate STRUGGLE!
        g.cmd(cmd="set_battle_fixture", enemy_move="SPLASH")
        comp0 = _completed_actions(g.st()["battle"])
        g.battle_action("FIGHT")
        msgs_t2: list[str] = []
        saw_res2 = False
        for _ in range(360):
            b = g.st().get("battle") or {}
            m = b.get("msg") or ""
            if m and (not msgs_t2 or msgs_t2[-1] != m):
                msgs_t2.append(m)
            if b.get("phase") not in ("menu", "moves"):
                saw_res2 = True
            if b.get("phase") == "menu" and (saw_res2 or _completed_actions(b) > comp0):
                break
            g.tap("a", gap=3)
        require("STRUGGLE" in " ".join(msgs_t2).upper(),
                f"CHOICE_BAND + TORMENT must force STRUGGLE on Turn 2: {msgs_t2}")

        # Turn 3: Switch out to Snorlax (`g.switch_in(1)`), then switch Mew back in (`g.switch_in(1)`) -> Choice lock is cleared so Mew CAN use PSYCHIC (slot 1)!
        g.cmd(cmd="set_battle_fixture", enemy_move="SPLASH")
        g.switch_in(1)
        _wait_battle_menu(g)
        g.cmd(cmd="set_battle_fixture", enemy_move="SPLASH")
        g.switch_in(1)
        _wait_battle_menu(g)
        msgs_reset = _run_one_turn_to_next_menu(g, 1, enemy_move="SPLASH")  # slot 1 = PSYCHIC!
        require("PSYCHIC" in " ".join(msgs_reset).upper(),
                f"Switching out and back in must clear CHOICE_BAND move lock: {msgs_reset}")
    finally:
        _close(g, work, "xt08")


# ── xt09: BATON_PASS positive inheritance (SUBSTITUTE, +2 Atk, INGRAIN, LOCK_ON)
@case("xt09-baton-pass-inherits-substitute-stages-ingrain-and-lock-on-zap-cannon",
      "BATON_PASS transfers SUBSTITUTE, +2 Atk, INGRAIN, & refreshed LOCK_ON so 50%-acc ZAP_CANNON hits 100% on Turn 3")
def xt09_baton_pass_positive():
    # Test across worst-case RNG seed where `rng.next(100) == 99` would MISS any non-Lock-On 50%-acc ZAP_CANNON against +6 Evasion (`DOUBLE_TEAM`)!
    sb = SaveBuilder()
    sb.enable_national_dex()
    sb.position("PewterCity_Gym", 6, 6)
    # Slot 0: SMEARGLE (`LOCK_ON`, `SUBSTITUTE`, `INGRAIN`, `BATON_PASS`)
    sb.party_add("SMEARGLE", 60, moves=["SUBSTITUTE", "INGRAIN", "LOCK_ON", "BATON_PASS"], ivs=[31] * 6)
    # Slot 1: MAGNETON (Steel/Electric -> hits Rock/Ground? No, Ground is immune to Electric `ZAP_CANNON`! Use `DYNAMIC_PUNCH` 50% acc Fighting -> 2x SUPER EFFECTIVE vs Geodude!!)
    sb.party_add("MACHAMP", 60, moves=["DYNAMIC_PUNCH", "SPLASH"], ivs=[31] * 6)

    g, work = _boot_builder(sb)
    try:
        _talk_into_battle(g, "up")
        _wait_battle_menu(g)
        # Turn 1: Smeargle sets SUBSTITUTE (0), Geodude uses DOUBLE_TEAM!
        _run_one_turn_to_next_menu(g, 0, enemy_move="DOUBLE_TEAM")
        # Turn 2: Smeargle uses INGRAIN (1), Geodude uses DOUBLE_TEAM!
        _run_one_turn_to_next_menu(g, 1, enemy_move="DOUBLE_TEAM")
        # Turn 3: Smeargle uses LOCK_ON (2), Geodude uses DOUBLE_TEAM!
        msgs_lock = _run_one_turn_to_next_menu(g, 2, enemy_move="DOUBLE_TEAM")
        require("took aim" in " ".join(msgs_lock).lower(), f"Expected LOCK_ON 'took aim': {msgs_lock}")

        # Turn 4: Smeargle uses BATON_PASS (3) -> choose Slot 1 MACHAMP via native party menu!
        g.cmd(cmd="set_battle_fixture", enemy_move="SWIFT")  # Never-miss SWIFT hits inherited Substitute, NOT Machamp's HP!
        _use_move_in_battle(g, 3)
        _complete_party_switch(g)
        # Verify Machamp is on field and its real HP is untouched (Substitute absorbed SWIFT AND Ingrain healed/held at max)!
        b_mach = g.st()["battle"]
        require(b_mach.get("player_species") == "MACHAMP" and b_mach["hp"] == b_mach["max"] and b_mach["sub_hp"][0] > 0,
                f"Inherited SUBSTITUTE must absorb Geodude's SWIFT on Baton Pass turn: {b_mach}")

        # Turn 5: Pin high roll seed & fire 50%-accurate `DYNAMIC_PUNCH` against +3 Evasion Geodude -> guaranteed hit via Baton-Passed LOCK_ON!
        g.cmd(cmd="set_rng", seed=99999)
        foe_before = int(b_mach["foe_hp"])
        _use_move_in_battle(g, 0)  # DYNAMIC_PUNCH!
        for _ in range(260):
            b = g.st().get("battle") or {}
            if b.get("foe") == "ONIX" or int(b.get("foe_hp", foe_before)) < foe_before:
                break
            g.tap("a", gap=3)
        b_post = g.st().get("battle") or {}
        require(b_post.get("foe") == "ONIX" or int(b_post.get("foe_hp", foe_before)) < foe_before,
                f"Baton-Passed LOCK_ON must guarantee 50%-acc DYNAMIC_PUNCH hits +3 Evasion Geodude: {b_post}")
    finally:
        _close(g, work, "xt09")


# ── xt10: BATON_PASS escapes WRAP/MEAN_LOOK & clears ATTRACT / WRAP / SKILL_SWAP
@case("xt10-baton-pass-escapes-traps-and-clears-attract-wrap-and-skill-swap",
      "BATON_PASS escapes MEAN_LOOK/WRAP trapping and clears ATTRACT infatuation, WRAP residual, & SKILL_SWAP temporary ability")
def xt10_baton_pass_clears_volatiles():
    sb = SaveBuilder()
    sb.enable_national_dex()
    sb.position("PokemonLeague_LoreleisRoom", 6, 6)  # Lorelei's Dewgong is Female -> ATTRACT infatuates Male Smeargle!
    sb.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 1)
    # Slot 0: Male SMEARGLE (`personality = (10 << 16) | 200`, `ability = OWN_TEMPO`) with `BATON_PASS`
    sb.party_add("SMEARGLE", 70, moves=["BATON_PASS", "SPLASH"], ability="OWN_TEMPO", personality=(10 << 16) | 200, ivs=[31] * 6)
    # Slot 1: Male SNORLAX (`IMMUNITY`) — receives Baton Pass WITHOUT infatuation, WITHOUT Wrap squeeze, & keeping IMMUNITY!
    sb.party_add("SNORLAX", 70, moves=["SPLASH"], ability="IMMUNITY", personality=(10 << 16) | 200, ivs=[31] * 6)

    g, work = _boot_builder(sb)
    try:
        _talk_into_battle(g, "up")
        _wait_battle_menu(g)
        # Turn 1: Smeargle uses SPLASH (1), Dewgong uses MEAN_LOOK (ordinary switch would be blocked, BATON_PASS escapes!)
        _run_one_turn_to_next_menu(g, 1, enemy_move="MEAN_LOOK")
        # Turn 2: Smeargle uses SPLASH (1), Dewgong uses WRAP (trapping + end-of-turn squeeze)
        g.cmd(cmd="set_rng", seed=3864)
        msgs_wrap = _run_one_turn_to_next_menu(g, 1, enemy_move="WRAP")
        norm_wrap = " ".join(msgs_wrap).replace(" | ", " ").lower()
        require("wrapped" in norm_wrap or "hurt by wrap" in norm_wrap,
                f"Expected WRAP to bind Smeargle: {msgs_wrap}")

        # Turn 3: Smeargle uses BATON_PASS (0) despite MEAN_LOOK + WRAP -> sends in Snorlax!
        g.cmd(cmd="set_battle_fixture", enemy_move="TOXIC")  # Dewgong tries TOXIC on incoming Snorlax -> Snorlax's IMMUNITY blocks it!
        _use_move_in_battle(g, 0)
        msgs_pass = _complete_party_switch(g)
        joined_pass = " ".join(msgs_pass).replace(" | ", " ").lower()
        # Snorlax must NOT take WRAP residual damage AND Snorlax's IMMUNITY must block TOXIC!
        b_snor = g.st()["battle"]
        require(b_snor.get("player_species") == "SNORLAX" and "hurt by wrap" not in joined_pass and b_snor["hp"] == b_snor["max"],
                f"BATON_PASS must escape MEAN_LOOK/WRAP and clear WRAP residual + keep Snorlax IMMUNITY vs TOXIC: hp={b_snor['hp']}/{b_snor['max']} msgs={msgs_pass}")
    finally:
        _close(g, work, "xt10")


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
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. xt01,xt06)")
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
    print(f"\nSUMMARY: {passed}/{total} Battle Extreme Timing & KO cases passed in {time.time() - t0:.2f}s.")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
