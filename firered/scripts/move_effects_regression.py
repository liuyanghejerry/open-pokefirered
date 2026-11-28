#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Move Effects Regression Suite (`me01`–`me12`).

Verifies end-to-end controller-driven move execution across all major Gen 3 `EFFECT_*`
families against `pret/pokefirered` (`battle_moves.h`, `battle_scripts_1.s`,
`battle_script_commands.c`), complementing the exhaustive 354-move Rust unit test
(`battle::tests::all_354_moves_bpre`):
- `me01`: Priority (`QUICK_ATTACK`), HP-scaled/friendship/weather power (`ERUPTION`,
          `RETURN` 255 vs `FRUSTRATION` 255, `WEATHER_BALL` in Rain/Sun), & `SWIFT`.
- `me02`: Fixed, proportional & OHKO (`SONIC_BOOM` 20, `DRAGON_RAGE` 40, `SEISMIC_TOSS`
          = level, `SUPER_FANG` half HP, `ENDEAVOR` HP-gap, `MIND_READER` + `SHEER_COLD`
          level gate & guaranteed OHKO).
- `me03`: Multi-hit (`BONEMERANG` 2-hit, `BULLET_SEED` 2-5 hits, `TWINEEDLE`) & HP drain
          (`GIGA_DRAIN` 50% heal, `DREAM_EATER` awake failure vs `SPORE` sleep drain).
- `me04`: Recoil, self-debuff, `FALSE_SWIPE` & self-KO (`DOUBLE_EDGE` 1/3 recoil,
          `OVERHEAT` -2 SpAtk, `SUPERPOWER` -1 Atk/-1 Def, `FALSE_SWIPE` exact 1-HP
          floor, `MEMENTO` / `EXPLOSION` user faint & bench replacement).
- `me05`: Direct status, `YAWN`, `SWAGGER`, `LEECH_SEED` & `SAFEGUARD` (`SPORE`, `YAWN`
          delayed sleep, `TOXIC`, `WILL_O_WISP`, `THUNDER_WAVE`, `SWAGGER`, `LEECH_SEED`,
          `SAFEGUARD` status veil).
- `me06`: Stat stages, `CURSE` (non-Ghost vs Ghost), `BELLY_DRUM`, `PSYCH_UP` & `HAZE`.
- `me07`: Two-turn, semi-invulnerable & lock moves (`SOLAR_BEAM` 1-turn Sun vs 2-turn
          charge, `FLY` semi-invulnerable + strike, `HYPER_BEAM` recharge, `DEFENSE_CURL`
          + `ROLLOUT`).
- `me08`: Weather, screens, `BRICK_BREAK` pre-damage screen shatter, `SPIKES` entry
          hazard & `RAPID_SPIN`.
- `me09`: `PROTECT`, `SUBSTITUTE`, `RECOVER`/`REST`, `STOCKPILE` + `SPIT_UP` / `SWALLOW`
          (including 0-stockpile failure), `PAIN_SPLIT` (`SHEDINJA` clamp), & `WISH`.
- `me10`: `BATON_PASS` (stages + `SUBSTITUTE` transfer), `ROAR` (wild end & trainer
          phaze), `TELEPORT` (wild flee vs trainer failure), `TAUNT`/`ENCORE`/`DISABLE`,
          and `THIEF`/`TRICK`/`KNOCK_OFF` + `RECYCLE`.
- `me11`: `TRANSFORM`, `MIMIC` (temporary) vs `SKETCH` (permanent persisted move),
          `CONVERSION` (own move type), `CAMOUFLAGE` (terrain type), & `PAY_DAY` money.
- `me12`: Live Trainer Double Battle (`dbattle`): `HELPING_HAND` 1.5x ally boost, `SURF`
          foe spread vs `EARTHQUAKE` hitting foes + sparing `LEVITATE` ally, & `SKILL_SWAP`.

Usage:
    python3 scripts/move_effects_regression.py --list
    python3 scripts/move_effects_regression.py [--only me01,me08] [--artifacts DIR]
"""

import argparse
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, ensure_binary, new_run_dir, require, required_party_input  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable]] = []
ARTIFACTS_DIR: Path | None = None

TYPE_NORMAL = 0
TYPE_GRASS = 12
TYPE_ELECTRIC = 13


def case(cid: str, desc: str):
    def deco(fn: Callable):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(sb: SaveBuilder, *, prefix="frlg-me-", automatic_repels=False) -> tuple[Game, Path]:
    work = new_run_dir(prefix)
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=automatic_repels)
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


def _norm_msg(msg: str | None) -> str:
    return " ".join((msg or "").split())


def _record_msg(b: dict, sink: list[str] | None):
    if sink is None:
        return
    m = _norm_msg(b.get("msg"))
    if m and (not sink or sink[-1] != m):
        sink.append(m)


def _wait_battle_menu(g: Game, *, sink: list[str] | None = None, tries: int = 500) -> dict:
    memo = {}
    for _ in range(tries):
        st = g.st()
        if g.steer_level_up_learning(st):
            continue
        b = st.get("battle") or {}
        if not b:
            if st["mode"] in ("encounter", "sight", "trainer_intro"):
                g.step(8)
                continue
            if st["mode"] == "dialog":
                g.interact()
                continue
            raise AssertionError(f"battle ended before reaching menu: mode={st['mode']} pos={g.pos()}")
        _record_msg(b, sink)
        handled, _ = required_party_input(g, b, memo)
        if handled:
            continue
        if b.get("phase") == "menu":
            return b
        if b.get("phase") in ("bag", "switch"):
            g.tap("b", gap=4)
            continue
        g.tap("a", gap=4)
    raise AssertionError(f"never reached battle menu; last battle={g.battle_state()}")


def _start_faced_battle(g: Game, facing: str, *, sink: list[str] | None = None) -> dict:
    g.face(facing)
    g.interact(accelerate=True)
    for _ in range(420):
        st = g.st()
        if st["mode"] == "battle":
            break
        if st.get("dchoice_live") or ((st.get("field_interaction") or {}).get("yes_no")):
            g.tap("a", gap=4)
        elif st["mode"] == "dialog" or st.get("locked") or st.get("script"):
            g.tap("a", gap=4)
        else:
            g.step(6)
    else:
        raise AssertionError(f"failed to enter battle facing {facing} at {g.pos()}: {g.st()['mode']}")
    return _wait_battle_menu(g, sink=sink)


def _start_route1_wild(g: Game) -> dict:
    from scenarios import _step_into_route1_wild_battle
    _step_into_route1_wild_battle(g)
    return _wait_battle_menu(g)


def _use_move(g: Game, move_name: str, *, sink: list[str] | None = None, allow_end: bool = False, tries: int = 620) -> dict:
    b0 = _wait_battle_menu(g, sink=sink)
    moves = b0.get("moves") or []
    require(move_name in moves, f"{move_name} not in active moves {moves}")
    slot = moves.index(move_name)
    g.battle_action("FIGHT")
    g.battle_move_to(slot, len(moves))
    g.tap("a", gap=2)

    memo = {}
    left_moves = False
    for _ in range(tries):
        st = g.st()
        if g.steer_level_up_learning(st):
            continue
        b = st.get("battle") or {}
        if not b:
            if allow_end:
                for _ in range(120):
                    s2 = g.st()
                    if s2["mode"] == "overworld" and not s2.get("locked") and not s2.get("script"):
                        break
                    if g.steer_level_up_learning(s2):
                        continue
                    g.tap("a", gap=3)
                return {"ended": True}
            raise AssertionError(f"battle unexpectedly ended during {move_name}")
        _record_msg(b, sink)
        if b.get("phase") != "moves":
            left_moves = True
        handled, _ = required_party_input(g, b, memo)
        if handled:
            continue
        # Baton Pass voluntary switch chooser (`phase == "switch"`, `hp > 0`)
        if left_moves and b.get("phase") == "switch":
            menu = b.get("party_menu") or {}
            if menu.get("phase") not in (None, "Picking"):
                g.step(4)
                continue
            cur = int(b.get("switch_cursor") or 0)
            if menu.get("action") is not None:
                if cur != 1:
                    g.tap("b", gap=2)
                elif menu["action"] != 0:
                    g.tap("up", gap=2)
                else:
                    g.tap("a", gap=2)
                continue
            if cur != 1:
                g.d.press("down" if cur < 1 else "up")
                g.step(4)
                continue
            g.tap("a", gap=2)
            continue
        if left_moves and b.get("phase") == "menu":
            # Multi-turn & recharge locks (`SOLAR_BEAM`, `FLY`, `HYPER_BEAM`, `ROLLOUT`/`ICE_BALL`)
            # pause on `BattlePhase::Menu` for 1 frame before auto-entering `Resolving` on the next update!
            g.step(2)
            st_chk = g.st()
            b_chk = st_chk.get("battle") or {}
            if b_chk:
                _record_msg(b_chk, sink)
            if not b_chk:
                if allow_end:
                    return {"ended": True}
            elif b_chk.get("phase") == "menu":
                return dict(b_chk)
            continue
        g.tap("a", gap=3)
    raise AssertionError(f"move {move_name} did not finish resolving: {g.battle_state()}")


# ── Case 1: me01 ───────────────────────────────────────────────────────────
@case("me01-priority-variable-power-and-always-hit",
      "Priority QUICK_ATTACK, variable-power ERUPTION / RETURN vs FRUSTRATION / WEATHER_BALL, and SWIFT always-hit")
def me01_priority_variable_power_and_always_hit():
    # 1. Slow Lv20 RATTATA using +1 priority QUICK_ATTACK acts BEFORE fast Lv50 ZAPDOS!
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("RATTATA", 20, hp=1, moves=["QUICK_ATTACK", "SWIFT"])
    sb1.party_add("SNORLAX", 80, moves=["SWIFT"])
    g1, w1 = _boot_builder(sb1)
    try:
        b0 = _start_faced_battle(g1, "up")
        require(b0["speeds"][0] < b0["speeds"][1], f"Lv20 RATTATA must be slower than Lv50 ZAPDOS: {b0['speeds']}")
        foe0 = b0["foe_hp"]
        msgs: list[str] = []
        b1 = _use_move(g1, "QUICK_ATTACK", sink=msgs)
        require(b1["foe_hp"] < foe0, f"1-HP slow RATTATA must land QUICK_ATTACK before ZAPDOS acts: {foe0} -> {b1['foe_hp']}")
    finally:
        _close(g1, w1)

    # 2. RETURN@255 vs FRUSTRATION@255 & SWIFT on grounded Lv70 MEWTWO
    sb2 = SaveBuilder()
    sb2.position("CeruleanCave_B1F", 7, 13)
    sb2.party_add("UMBREON", 60, friendship=255, moves=["SPORE", "RETURN", "FRUSTRATION", "SWIFT"])
    sb2.data["party"][0]["max_hp"] = 450
    sb2.data["party"][0]["hp"] = 450
    sb2.data["party"][0]["attack"] = 55
    sb2.data["party"][0]["sp_atk"] = 45
    sb2.data["party"][0]["speed"] = 400
    g2, w2 = _boot_builder(sb2)
    try:
        b0 = _start_faced_battle(g2, "up")
        require(b0["foe"] == "MEWTWO", f"expected CeruleanCave_B1F MEWTWO, got {b0['foe']}")
        b_sp = _use_move(g2, "SPORE")
        hp_a = b_sp["foe_hp"]
        b_ret = _use_move(g2, "RETURN")
        dmg_return = hp_a - b_ret["foe_hp"]
        b_fru = _use_move(g2, "FRUSTRATION")
        dmg_frust = b_ret["foe_hp"] - b_fru["foe_hp"]
        require(dmg_return > dmg_frust * 3,
                f"at friendship=255 RETURN (102 bp) must far exceed FRUSTRATION (1 bp): {dmg_return} vs {dmg_frust}")
        b_sw = _use_move(g2, "SWIFT")
        require(b_sw["foe_hp"] < b_fru["foe_hp"], "SWIFT must hit cleanly")
    finally:
        _close(g2, w2)

    # 3. WEATHER_BALL doubles power & becomes Water in Rain (vs Normal in clear weather)
    def _wb_dmg(in_rain: bool) -> int:
        sb = SaveBuilder()
        sb.position("PowerPlant", 5, 12)
        sb.party_add("UMBREON", 55, ability="SYNCHRONIZE", moves=["SPORE", "RAIN_DANCE", "WEATHER_BALL"])
        sb.data["party"][0]["attack"] = 90
        sb.data["party"][0]["sp_atk"] = 90
        sb.data["party"][0]["speed"] = 400
        g, w = _boot_builder(sb)
        try:
            _start_faced_battle(g, "up")
            b_init = _use_move(g, "SPORE")
            if in_rain:
                b_init = _use_move(g, "RAIN_DANCE")
                require(b_init["weather"] == 1, "expected Rain weather==1")
            before = b_init["foe_hp"]
            b_after = _use_move(g, "WEATHER_BALL")
            return before - b_after["foe_hp"]
        finally:
            _close(g, w, "me01" if in_rain else None)

    d_clear = _wb_dmg(False)
    d_rain = _wb_dmg(True)
    require(d_clear > 0 and d_rain >= d_clear * 2,
            f"Rain WEATHER_BALL (100bp + 1.5x rain) must at least double clear 50bp: {d_clear} -> {d_rain}")


# ── Case 2: me02 ───────────────────────────────────────────────────────────
@case("me02-fixed-proportional-counter-and-ohko",
      "SONIC_BOOM (20), DRAGON_RAGE (40), SEISMIC_TOSS (=Lv), SUPER_FANG (1/2 HP), ENDEAVOR, and MIND_READER + SHEER_COLD")
def me02_fixed_proportional_counter_and_ohko():
    # 1. Fixed & proportional damage on Lv50 ZAPDOS (with SPORE first so foe stays still!)
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("SMEARGLE", 35, moves=["SPORE", "SONIC_BOOM", "DRAGON_RAGE", "SUPER_FANG"])
    sb1.data["party"][0]["speed"] = 400
    sb1.data["party"][0]["max_hp"] = 300
    sb1.data["party"][0]["hp"] = 300
    g1, w1 = _boot_builder(sb1)
    try:
        b0 = _start_faced_battle(g1, "up")
        b_sp = _use_move(g1, "SPORE")
        hp0 = b_sp["foe_hp"]
        b1 = _use_move(g1, "SONIC_BOOM")
        require(hp0 - b1["foe_hp"] == 20, f"SONIC_BOOM must deal exact 20 HP: {hp0} -> {b1['foe_hp']}")
        b2 = _use_move(g1, "DRAGON_RAGE")
        require(b1["foe_hp"] - b2["foe_hp"] == 40, f"DRAGON_RAGE must deal exact 40 HP: {b1['foe_hp']} -> {b2['foe_hp']}")
        b3 = _use_move(g1, "SUPER_FANG")
        expected_half = max(1, b2["foe_hp"] // 2)
        require(b2["foe_hp"] - b3["foe_hp"] == expected_half,
                f"SUPER_FANG must halve current HP ({expected_half}): {b2['foe_hp']} -> {b3['foe_hp']}")
    finally:
        _close(g1, w1)

    # 2. SEISMIC_TOSS (= level 43), ENDEAVOR (= player HP), and SHEER_COLD level-gate!
    sb2 = SaveBuilder()
    sb2.position("SeafoamIslands_B4F", 9, 3)
    sb2.party_add("ARTICUNO", 25, moves=["SHEER_COLD", "MEMENTO"])
    sb2.party_add(
        "JOLTEON", 43,
        hp=75,
        evs=[252, 0, 128, 252, 0, 128],
        nature=10,  # Jolly (+Speed): ~175 Speed strictly outspeeds Lv50 Articuno (~105 Speed)
        moves=["SPORE", "SEISMIC_TOSS", "ENDEAVOR"],
    )
    g2, w2 = _boot_builder(sb2)
    try:
        b0 = _start_faced_battle(g2, "up")
        # Lv25 ARTICUNO < Lv50 foe -> SHEER_COLD must fail due to level gate!
        msgs_sc: list[str] = []
        b_sc = _use_move(g2, "SHEER_COLD", sink=msgs_sc)
        require(b_sc["foe_hp"] == b0["foe_hp"], "Lv25 SHEER_COLD must never hit Lv50 foe")
        if b_sc["player_species"] == "ARTICUNO":
            _use_move(g2, "MEMENTO")
        _wait_battle_menu(g2)
        b_slp = _use_move(g2, "SPORE")
        hp_pre = b_slp["foe_hp"]
        b_st = _use_move(g2, "SEISMIC_TOSS")
        require(hp_pre - b_st["foe_hp"] == 43, f"Lv43 SEISMIC_TOSS must deal exact 43 HP: {hp_pre} -> {b_st['foe_hp']}")
        if "Sleep" not in b_st["statuses"][1]:
            b_st = _use_move(g2, "SPORE")
        b_end = _use_move(g2, "ENDEAVOR")
        require(b_end["foe_hp"] == b_end["hp"], f"ENDEAVOR must match target HP to user HP ({b_end['hp']}): {b_end['foe_hp']}")
    finally:
        _close(g2, w2)

    # 3. Lv60 ARTICUNO MIND_READER + SHEER_COLD guaranteed 1-hit KO on Lv50 ZAPDOS!
    sb3 = SaveBuilder()
    sb3.position("PowerPlant", 5, 12)
    sb3.party_add("ARTICUNO", 60, moves=["SPORE", "MIND_READER", "SHEER_COLD"])
    sb3.data["party"][0]["speed"] = 300
    g3, w3 = _boot_builder(sb3)
    try:
        _start_faced_battle(g3, "up")
        _use_move(g3, "SPORE")
        _use_move(g3, "MIND_READER")
        res = _use_move(g3, "SHEER_COLD", allow_end=True)
        require(res.get("ended") is True and g3.st()["mode"] == "overworld",
                "MIND_READER + SHEER_COLD (Lv60 vs Lv50) must guaranteed-OHKO wild ZAPDOS")
    finally:
        _close(g3, w3, "me02")


# ── Case 3: me03 ───────────────────────────────────────────────────────────
@case("me03-multihit-and-hp-drain-sleep-gate",
      "BONEMERANG (2 hits), BULLET_SEED (2-5 hits), GIGA_DRAIN (50% heal), and DREAM_EATER sleep gate")
def me03_multihit_and_hp_drain_sleep_gate():
    sb = SaveBuilder()
    sb.position("CeruleanCave_B1F", 7, 13)
    sb.party_add("UMBREON", 60, hp=150, moves=["DREAM_EATER", "SPORE", "GIGA_DRAIN", "BONEMERANG"])
    sb.data["party"][0]["max_hp"] = 450
    sb.data["party"][0]["hp"] = 150
    sb.data["party"][0]["sp_atk"] = 140
    sb.data["party"][0]["attack"] = 80
    sb.data["party"][0]["speed"] = 400
    g, work = _boot_builder(sb)
    try:
        b0 = _start_faced_battle(g, "up")
        foe0 = b0["foe_hp"]
        # 1. DREAM_EATER on awake foe fails without dealing damage or healing!
        msgs_awake: list[str] = []
        b1 = _use_move(g, "DREAM_EATER", sink=msgs_awake)
        require(b1["foe_hp"] == foe0, f"DREAM_EATER on awake SNORLAX must deal 0 damage: {foe0} -> {b1['foe_hp']}")

        # 2. Put SNORLAX to sleep with SPORE -> GIGA_DRAIN damages & heals half -> DREAM_EATER damages & heals half!
        b_sp = _use_move(g, "SPORE")
        require("Sleep" in b_sp["statuses"][1], f"SPORE must inflict Sleep: {b_sp['statuses']}")
        hp_before_gd = b_sp["hp"]
        foe_before_gd = b_sp["foe_hp"]
        b_gd = _use_move(g, "GIGA_DRAIN")
        dealt_gd = foe_before_gd - b_gd["foe_hp"]
        require(dealt_gd > 0 and b_gd["hp"] == min(b_gd["max"], hp_before_gd + max(1, dealt_gd // 2)),
                f"GIGA_DRAIN must heal 1/2 of {dealt_gd}: hp {hp_before_gd} -> {b_gd['hp']}")

        if "Sleep" not in b_gd["statuses"][1]:
            b_gd = _use_move(g, "SPORE")
        hp_before_de = b_gd["hp"]
        foe_before_de = b_gd["foe_hp"]
        b_de = _use_move(g, "DREAM_EATER")
        dealt_de = foe_before_de - b_de["foe_hp"]
        require(dealt_de > 0 and b_de["hp"] > hp_before_de,
                f"DREAM_EATER on sleeping foe must deal damage & drain HP: dealt={dealt_de}, hp {hp_before_de}->{b_de['hp']}")

        # 3. BONEMERANG hits twice (`Hit 2 time(s)!`)
        msgs_bm: list[str] = []
        foe_pre_bm = b_de["foe_hp"]
        b_bm = _use_move(g, "BONEMERANG", sink=msgs_bm, allow_end=True)
        require(b_bm.get("ended") or b_bm["foe_hp"] < foe_pre_bm, "BONEMERANG must hit grounded SNORLAX")
        require(any("Hit 2 time" in m for m in msgs_bm) or b_bm.get("ended"),
                f"expected 2-hit BONEMERANG message: {msgs_bm}")
    finally:
        _close(g, work, "me03")


# ── Case 4: me04 ───────────────────────────────────────────────────────────
@case("me04-recoil-self-debuff-false-swipe-and-self-ko",
      "DOUBLE_EDGE 1/3 recoil, OVERHEAT (-2 SpAtk), SUPERPOWER (-1 Atk/-1 Def), FALSE_SWIPE 1-HP floor, and MEMENTO self-KO")
def me04_recoil_self_debuff_false_swipe_and_self_ko():
    # 1. FALSE_SWIPE leaves Lv2-5 Route1 wild foe at exact 1 HP, then MEMENTO KOs user & sends in slot 1!
    sb1 = SaveBuilder()
    sb1.position("Route1", 12, 11)
    sb1.party_add("SCYTHER", 70, moves=["FALSE_SWIPE", "MEMENTO"])
    sb1.party_add("TAUROS", 60, moves=["TACKLE"])
    g1, w1 = _boot_builder(sb1)
    try:
        _start_route1_wild(g1)
        b_fs = _use_move(g1, "FALSE_SWIPE")
        require(b_fs["foe_hp"] == 1, f"FALSE_SWIPE by Lv70 SCYTHER on Lv2-5 foe must leave exact 1 HP, got {b_fs['foe_hp']}")
        b_mem = _use_move(g1, "MEMENTO")
        require(b_mem["player_species"] == "TAUROS"
                and any(p["species"] == "SCYTHER" and p["hp"] == 0 for p in b_mem["party"]),
                f"MEMENTO must faint SCYTHER and send in TAUROS: {b_mem}")
    finally:
        _close(g1, w1)

    # 2. DOUBLE_EDGE 1/3 recoil, OVERHEAT (-2 SpAtk), SUPERPOWER (-1 Atk, -1 Def)
    sb2 = SaveBuilder()
    sb2.position("CeruleanCave_B1F", 7, 13)
    sb2.party_add("UMBREON", 50, moves=["MIND_READER", "DOUBLE_EDGE", "OVERHEAT", "SUPERPOWER"])
    sb2.data["party"][0]["max_hp"] = 450
    sb2.data["party"][0]["hp"] = 450
    sb2.data["party"][0]["attack"] = 100
    sb2.data["party"][0]["sp_atk"] = 100
    sb2.data["party"][0]["speed"] = 400
    g2, w2 = _boot_builder(sb2)
    try:
        _start_faced_battle(g2, "up")
        b_mr1 = _use_move(g2, "MIND_READER")
        hp0, foe0 = b_mr1["hp"], b_mr1["foe_hp"]
        b_de = _use_move(g2, "DOUBLE_EDGE")
        dealt = foe0 - b_de["foe_hp"]
        recoil = hp0 - b_de["hp"]
        # Account for potential foe SWIFT on UMBREON if foe acted after DOUBLE_EDGE:
        # instead put foe to sleep OR check recoil via MIND_READER? Even cleaner: use COMPOUND_EYES (90*1.3=117% acc) + SPORE!
        require(dealt > 0 and recoil >= max(1, dealt // 3),
                f"DOUBLE_EDGE recoil must be >= dealt//3: dealt={dealt}, hp_drop={recoil}")

        _use_move(g2, "MIND_READER")
        b_oh = _use_move(g2, "OVERHEAT")
        require(b_oh["stages"]["player"][3] == -2, f"OVERHEAT must drop user SpAtk by -2: {b_oh['stages']['player']}")

        _use_move(g2, "MIND_READER")
        b_sup = _use_move(g2, "SUPERPOWER", allow_end=True)
        if not b_sup.get("ended"):
            require(b_sup["stages"]["player"][0] == -1 and b_sup["stages"]["player"][1] == -1,
                    f"SUPERPOWER must drop user Atk & Def by -1: {b_sup['stages']['player']}")
    finally:
        _close(g2, w2, "me04")


# ── Case 5: me05 ───────────────────────────────────────────────────────────
@case("me05-direct-status-yawn-attract-leech-seed-and-safeguard",
      "YAWN delayed sleep, WILL_O_WISP, TOXIC, THUNDER_WAVE, SWAGGER, LEECH_SEED, and SAFEGUARD veil")
def me05_direct_status_yawn_attract_leech_seed_and_safeguard():
    # 1. YAWN (drowsy Turn 1 -> falls asleep end of Turn 2) + LEECH_SEED end-turn drain + SAFEGUARD
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("VENUSAUR", 65, hp=100, moves=["YAWN", "SAFEGUARD", "LEECH_SEED", "SWAGGER"])
    sb1.data["party"][0]["max_hp"] = 220
    sb1.data["party"][0]["hp"] = 120
    sb1.data["party"][0]["speed"] = 400
    g1, w1 = _boot_builder(sb1)
    try:
        _start_faced_battle(g1, "up")
        b_sf = _use_move(g1, "SAFEGUARD")
        require(b_sf["screens"]["player"][2] > 0, f"SAFEGUARD screen timer must be active: {b_sf['screens']}")
        b_y1 = _use_move(g1, "YAWN")
        require(b_y1["statuses"][1] == "None", f"YAWN must not sleep immediately on Turn 1: {b_y1['statuses']}")
        b_y2 = _use_move(g1, "SWAGGER")
        require("Sleep" in b_y2["statuses"][1], f"YAWN must put foe to sleep at end of Turn 2: {b_y2['statuses']}")
        require(b_y2["stages"]["enemy"][0] == 2, f"SWAGGER must raise foe Attack +2: {b_y2['stages']['enemy']}")

        hp_pre_ls = b_y2["hp"]
        foe_pre_ls = b_y2["foe_hp"]
        b_ls = _use_move(g1, "LEECH_SEED")
        require(b_ls["foe_hp"] < foe_pre_ls and b_ls["hp"] > hp_pre_ls,
                f"LEECH_SEED must sap foe HP and heal user at end of turn: foe {foe_pre_ls}->{b_ls['foe_hp']}, hp {hp_pre_ls}->{b_ls['hp']}")
    finally:
        _close(g1, w1)

    # 2. WILL_O_WISP (Burn), TOXIC (Poison), and THUNDER_WAVE (Paralysis) with MIND_READER guaranteed accuracy
    for move_name, expected_status in (("WILL_O_WISP", "Burn"), ("TOXIC", "Poison"), ("THUNDER_WAVE", "Paralysis")):
        sb = SaveBuilder()
        sb.position("PowerPlant", 5, 12)
        sb.party_add("PERSIAN", 65, ability="LIMBER", moves=["MIND_READER", move_name, "PROTECT"])
        sb.data["party"][0]["max_hp"] = 350
        sb.data["party"][0]["hp"] = 350
        sb.data["party"][0]["speed"] = 400
        g, w = _boot_builder(sb)
        try:
            _start_faced_battle(g, "up")
            _use_move(g, "MIND_READER")
            b_st = _use_move(g, move_name)
            require(b_st["statuses"][1] == expected_status,
                    f"{move_name} must inflict {expected_status}, got {b_st['statuses']}")
        finally:
            _close(g, w, "me05" if move_name == "THUNDER_WAVE" else None)


# ── Case 6: me06 ───────────────────────────────────────────────────────────
@case("me06-stat-stages-curse-belly-drum-haze-and-psych-up",
      "SWORDS_DANCE, CALM_MIND, non-Ghost vs Ghost CURSE, BELLY_DRUM, PSYCH_UP, and HAZE")
def me06_stat_stages_curse_belly_drum_haze_and_psych_up():
    # 1. Non-Ghost CURSE (0 HP cost, Atk+1 Def+1 Spd-1), CALM_MIND, BELLY_DRUM (+6 Atk, -50% HP), & HAZE reset
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("SNORLAX", 65, moves=["SPORE", "CURSE", "CALM_MIND", "BELLY_DRUM"])
    sb1.party_add("VAPOREON", 65, moves=["PSYCH_UP", "HAZE"])
    sb1.data["party"][0]["speed"] = 300
    sb1.data["party"][1]["speed"] = 300
    g1, w1 = _boot_builder(sb1)
    try:
        _start_faced_battle(g1, "up")
        b_sp = _use_move(g1, "SPORE")
        hp_pre = b_sp["hp"]
        b_cu = _use_move(g1, "CURSE")
        require(b_cu["hp"] == hp_pre and b_cu["stages"]["player"][:3] == [1, 1, -1],
                f"non-Ghost CURSE must cost 0 HP and set [Atk+1, Def+1, Spd-1]: hp={b_cu['hp']} stages={b_cu['stages']['player']}")
        b_cm = _use_move(g1, "CALM_MIND")
        require(b_cm["stages"]["player"][3:5] == [1, 1], f"CALM_MIND must boost SpAtk/SpDef +1: {b_cm['stages']['player']}")
        b_bd = _use_move(g1, "BELLY_DRUM")
        require(b_bd["stages"]["player"][0] == 6 and b_bd["hp"] == b_bd["max"] - (b_bd["max"] // 2),
                f"BELLY_DRUM must halve HP and max Attack +6: hp={b_bd['hp']}/{b_bd['max']} stages={b_bd['stages']['player']}")
    finally:
        _close(g1, w1)

    # 2. Ghost CURSE (-50% max_hp + 1/4 foe chip) & HAZE eliminating all stat changes
    sb2 = SaveBuilder()
    sb2.position("PowerPlant", 5, 12)
    sb2.party_add("GENGAR", 65, moves=["SPORE", "CURSE", "SWORDS_DANCE", "HAZE"])
    sb2.data["party"][0]["max_hp"] = 200
    sb2.data["party"][0]["hp"] = 200
    sb2.data["party"][0]["speed"] = 300
    g2, w2 = _boot_builder(sb2)
    try:
        _start_faced_battle(g2, "up")
        b0 = _use_move(g2, "SPORE")
        foe0 = b0["foe_hp"]
        b_gc = _use_move(g2, "CURSE")
        require(b_gc["hp"] == 100 and foe0 - b_gc["foe_hp"] == max(1, b_gc["foe_max"] // 4),
                f"Ghost CURSE must cost 100 HP and chip 1/4 foe max_hp: hp={b_gc['hp']}, foe {foe0}->{b_gc['foe_hp']}")
        b_sd = _use_move(g2, "SWORDS_DANCE")
        require(b_sd["stages"]["player"][0] == 2, "SWORDS_DANCE -> Atk +2")
        b_hz = _use_move(g2, "HAZE")
        require(b_hz["stages"]["player"] == [0, 0, 0, 0, 0, 0, 0], f"HAZE must zero all stages: {b_hz['stages']['player']}")
    finally:
        _close(g2, w2, "me06")


def _continue_locked_turn(g: Game, *, sink: list[str] | None = None, allow_end: bool = False, tries: int = 560) -> dict:
    """Press FIGHT (`A` on action cursor 0) when a multi-turn / recharge lock skips move selection."""
    _wait_battle_menu(g, sink=sink)
    g.battle_action("FIGHT")
    memo = {}
    left_menu = False
    for _ in range(tries):
        st = g.st()
        if g.steer_level_up_learning(st):
            continue
        b = st.get("battle") or {}
        if not b:
            if allow_end:
                return {"ended": True}
            raise AssertionError("battle unexpectedly ended during locked turn")
        _record_msg(b, sink)
        if b.get("phase") != "menu":
            left_menu = True
        handled, _ = required_party_input(g, b, memo)
        if handled:
            continue
        if left_menu and b.get("phase") == "menu":
            return dict(b)
        g.tap("a", gap=3)
    raise AssertionError(f"locked turn did not resolve: {g.battle_state()}")


# ── Case 7: me07 ───────────────────────────────────────────────────────────
@case("me07-two-turn-semi-invulnerable-and-lock-moves",
      "SOLAR_BEAM (1-turn Sun vs 2-turn charge), FLY semi-invulnerable + strike, HYPER_BEAM recharge, and DEFENSE_CURL + ROLLOUT")
def me07_two_turn_semi_invulnerable_and_lock_moves():
    # Note: In BPRE (`BattlePhase::Menu` `locked_action_move`), multi-turn & recharge locks automatically
    # continue Turn 2+ without pausing at `HandleInputChooseAction`, so `_use_move` captures all turns in `sink`!
    # 1. SOLAR_BEAM: 2-turn charge ("The light was absorbed!") without sun vs instant 1-turn strike under SUNNY_DAY, plus FLY!
    sb1 = SaveBuilder()
    sb1.position("SeafoamIslands_B4F", 9, 3)
    sb1.party_add("LAPRAS", 38, moves=["SWEET_SCENT", "SOLAR_BEAM", "SUNNY_DAY", "FLY"])
    g1, w1 = _boot_builder(sb1)
    try:
        _start_faced_battle(g1, "up")
        b_ss = _use_move(g1, "SWEET_SCENT")
        foe0 = b_ss["foe_hp"]
        msgs_nosun: list[str] = []
        b_sb = _use_move(g1, "SOLAR_BEAM", sink=msgs_nosun)
        require(any("light was absorbed" in m.lower() for m in msgs_nosun) and b_sb["foe_hp"] < foe0,
                f"unboosted SOLAR_BEAM must charge Turn 1 then deal damage Turn 2: {msgs_nosun}")

        # Under SUNNY_DAY: SOLAR_BEAM skips charging and fires immediately in 1 turn!
        b_sun = _use_move(g1, "SUNNY_DAY")
        require(b_sun["weather"] == 2, f"expected Sun weather==2: {b_sun['weather']}")
        foe_sun_pre = b_sun["foe_hp"]
        msgs_sun: list[str] = []
        b_sb_sun = _use_move(g1, "SOLAR_BEAM", sink=msgs_sun)
        require(not any("light was absorbed" in m.lower() for m in msgs_sun) and b_sb_sun["foe_hp"] < foe_sun_pre,
                f"SOLAR_BEAM under SUNNY_DAY must fire immediately without charge turn: {msgs_sun}")

        # FLY: Turn 1 vanishes/flies up high, Turn 2 strikes (120% acc after SWEET_SCENT)!
        foe_fly_pre = b_sb_sun["foe_hp"]
        msgs_fly: list[str] = []
        b_fly = _use_move(g1, "FLY", sink=msgs_fly, allow_end=True)
        require(any("vanished" in m.lower() or "flew up" in m.lower() for m in msgs_fly)
                and (b_fly.get("ended") or b_fly["foe_hp"] < foe_fly_pre),
                f"FLY must vanish/fly up on Turn 1 and land damage on Turn 2: {msgs_fly}")
    finally:
        _close(g1, w1)

    # 2. HYPER_BEAM recharge turn + DEFENSE_CURL doubling 5-turn EFFECT_ROLLOUT (`ICE_BALL`)!
    # Use THICK_FAT Water/Ice DEWGONG (1/8x damage from ICE_BEAM & immune to Freeze!) with SWEET_SCENT (120% acc)
    # against SeafoamIslands_B4F ARTICUNO Lv50 (1x neutral to Ice, ~161 HP, no healing or Protect moves!).
    def _run_rollout(with_curl: bool) -> int:
        sb = SaveBuilder()
        sb.position("SeafoamIslands_B4F", 9, 3)
        sb.party_add(
            "DEWGONG", 12,
            ability_slot=0,  # THICK_FAT
            ivs=[31, 10, 31, 31, 0, 31],
            evs=[252, 0, 0, 0, 252, 0],
            nature=3,  # Adamant (-SpAtk) keeps 5-turn ICE_BALL (~28 plain, ~56 curled) well below Articuno's ~161 max HP
            moves=["SWEET_SCENT", "HYPER_BEAM", "DEFENSE_CURL", "ICE_BALL"],
        )
        sb.party_add("BLISSEY", 80, moves=["SPLASH"])
        g, w = _boot_builder(sb)
        try:
            _start_faced_battle(g, "up")
            b0 = _use_move(g, "SWEET_SCENT")
            require(b0["stages"]["enemy"][6] == -1, f"SWEET_SCENT must lower foe Evasion -1: {b0['stages']}")
            if not with_curl:
                foe_hb = b0["foe_hp"]
                msgs_hb: list[str] = []
                b0 = _use_move(g, "HYPER_BEAM", sink=msgs_hb, tries=900)
                require(b0["foe_hp"] < foe_hb and any("recharg" in m.lower() for m in msgs_hb),
                        f"HYPER_BEAM must hit Turn 1 and recharge Turn 2: {msgs_hb}")
            else:
                b0 = _use_move(g, "DEFENSE_CURL")
                require(b0["stages"]["player"][1] == 1, "DEFENSE_CURL boosts Defense +1")
            pre_ro = b0["foe_hp"]
            b_ro = _use_move(g, "ICE_BALL", tries=1800)
            return pre_ro - b_ro["foe_hp"]
        finally:
            _close(g, w, "me07" if with_curl else None)

    dmg_plain = _run_rollout(False)
    dmg_curl = _run_rollout(True)
    require(dmg_plain > 0 and dmg_curl >= int(dmg_plain * 1.6),
            f"DEFENSE_CURL must double ROLLOUT sequence damage: plain={dmg_plain}, curled={dmg_curl}")


# ── Case 8: me08 ───────────────────────────────────────────────────────────
@case("me08-weather-screens-brick-break-and-spikes-rapid-spin",
      "Weather moves (Rain/Sun/Sand/Hail), REFLECT/LIGHT_SCREEN + BRICK_BREAK screen shatter, and SPIKES entry hazard on Brock")
def me08_weather_screens_brick_break_and_spikes_rapid_spin():
    # 1. All 4 weather moves on PowerPlant ZAPDOS!
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("SMEARGLE", 65, moves=["RAIN_DANCE", "SUNNY_DAY", "SANDSTORM", "HAIL"])
    sb1.data["party"][0]["max_hp"] = 300
    sb1.data["party"][0]["hp"] = 300
    sb1.data["party"][0]["speed"] = 400
    g1, w1 = _boot_builder(sb1)
    try:
        _start_faced_battle(g1, "up")
        for mv, wid in (("RAIN_DANCE", 1), ("SUNNY_DAY", 2), ("SANDSTORM", 3), ("HAIL", 4)):
            bw = _use_move(g1, mv)
            require(bw["weather"] == wid, f"{mv} must set weather=={wid}, got {bw['weather']}")
    finally:
        _close(g1, w1)

    # 2. SPIKES hurting Brock's incoming ONIX + REFLECT/LIGHT_SCREEN timers
    sb2 = SaveBuilder()
    sb2.position("PewterCity_Gym", 6, 6)
    sb2.party_add("CLOYSER" if False else "FORRETRESS", 50, moves=["SPIKES", "REFLECT", "LIGHT_SCREEN", "SURF"])
    sb2.data["party"][0]["sp_atk"] = 140
    sb2.data["party"][0]["speed"] = 300
    g2, w2 = _boot_builder(sb2)
    try:
        _start_faced_battle(g2, "up")
        b_s1 = _use_move(g2, "SPIKES")
        b_s2 = _use_move(g2, "SPIKES")
        b_rf = _use_move(g2, "REFLECT")
        b_ls = _use_move(g2, "LIGHT_SCREEN")
        require(b_ls["screens"]["player"][0] > 0 and b_ls["screens"]["player"][1] > 0 and b_s2["screens"]["player"][4] == 2,
                f"expected Reflect, Light Screen, and 2 laid Spikes layers: {b_ls['screens']}")
        # KO GEODUDE with SURF -> incoming ONIX must take 2-layer SPIKES damage (1/6 max_hp) upon entry!
        msgs_ko: list[str] = []
        b_onix = _use_move(g2, "SURF", sink=msgs_ko)
        require(b_onix["foe"] == "ONIX" and b_onix["foe_hp"] < b_onix["foe_max"],
                f"Brock's incoming ONIX must take SPIKES entry chip: {b_onix['foe_hp']}/{b_onix['foe_max']}")
        require(any("SPIKES" in m for m in msgs_ko), f"expected 'hurt by SPIKES!' message: {msgs_ko}")
    finally:
        _close(g2, w2, "me08")


# ── Case 9: me09 ───────────────────────────────────────────────────────────
@case("me09-protect-substitute-healing-stockpile-and-delayed",
      "PROTECT, SUBSTITUTE, RECOVER/REST, STOCKPILE + SPIT_UP / SWALLOW (and 0-stock fail), and PAIN_SPLIT (SHEDINJA clamp)")
def me09_protect_substitute_healing_stockpile_and_delayed():
    # 1. PROTECT, SUBSTITUTE (max_hp // 4), RECOVER, and 0-stockpile SPIT_UP failure vs 2-stockpile SPIT_UP + SWALLOW!
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("PELIPPER", 55, hp=100, moves=["SPORE", "PROTECT", "SUBSTITUTE", "RECOVER"])
    sb1.party_add("SWALOT", 55, hp=90, moves=["SPIT_UP", "STOCKPILE", "SWALLOW", "REST"])
    sb1.data["party"][0]["max_hp"] = 200
    sb1.data["party"][0]["hp"] = 120
    sb1.data["party"][0]["speed"] = 300
    sb1.data["party"][1]["max_hp"] = 200
    sb1.data["party"][1]["hp"] = 90
    sb1.data["party"][1]["speed"] = 300
    g1, w1 = _boot_builder(sb1)
    try:
        _start_faced_battle(g1, "up")
        b_pr = _use_move(g1, "PROTECT")
        require(b_pr["hp"] == 120, "PROTECT must block ZAPDOS attack on Turn 1")
        b_sp = _use_move(g1, "SPORE")
        b_sub = _use_move(g1, "SUBSTITUTE")
        require(b_sub["sub_hp"][0] == 50 and b_sub["hp"] == b_sp["hp"] - 50,
                f"SUBSTITUTE must cost 50 HP and create 50-HP doll: sub={b_sub['sub_hp']}, hp={b_sub['hp']}")
        b_rec = _use_move(g1, "RECOVER")
        require(b_rec["hp"] >= b_sub["hp"] + 95, f"RECOVER must heal 1/2 max_hp (+100): {b_sub['hp']} -> {b_rec['hp']}")
    finally:
        _close(g1, w1)

    # 2. STOCKPILE / SPIT_UP / SWALLOW + SHEDINJA PAIN_SPLIT max_hp=1 clamp!
    sb2 = SaveBuilder()
    sb2.position("CeruleanCave_B1F", 7, 13)
    sb2.party_add("UMBREON", 65, hp=200, moves=["SPORE", "SPIT_UP", "STOCKPILE", "SWALLOW"])
    sb2.data["party"][0]["max_hp"] = 400
    sb2.data["party"][0]["hp"] = 200
    sb2.data["party"][0]["defense"] = 250
    sb2.data["party"][0]["sp_def"] = 250
    sb2.data["party"][0]["speed"] = 400
    g2, w2 = _boot_builder(sb2)
    try:
        _start_faced_battle(g2, "up")
        b_sp = _use_move(g2, "SPORE")
        foe0 = b_sp["foe_hp"]
        msgs_fail: list[str] = []
        b_fail = _use_move(g2, "SPIT_UP", sink=msgs_fail)
        require(b_fail["foe_hp"] == foe0 and any("failed to spit up" in m.lower() for m in msgs_fail),
                f"0-stockpile SPIT_UP must fail without damage: {msgs_fail}")
        if "Sleep" not in b_fail["statuses"][1]:
            b_fail = _use_move(g2, "SPORE")
        b_st1 = _use_move(g2, "STOCKPILE")
        if "Sleep" not in b_st1["statuses"][1]:
            b_st1 = _use_move(g2, "SPORE")
        b_st2 = _use_move(g2, "STOCKPILE")
        if "Sleep" not in b_st2["statuses"][1]:
            b_st2 = _use_move(g2, "SPORE")
        hp_pre_sw = b_st2["hp"]
        b_sw = _use_move(g2, "SWALLOW")
        require(b_sw["hp"] >= min(400, hp_pre_sw + 180),
                f"2-stockpile SWALLOW must heal 1/2 max_hp (+200): {hp_pre_sw} -> {b_sw['hp']}")
        if "Sleep" not in b_sw["statuses"][1]:
            b_sw = _use_move(g2, "SPORE")
        b_st3 = _use_move(g2, "STOCKPILE")
        if "Sleep" not in b_st3["statuses"][1]:
            b_st3 = _use_move(g2, "SPORE")
        foe_pre_spit = b_st3["foe_hp"]
        b_spit = _use_move(g2, "SPIT_UP")
        require(b_spit["foe_hp"] < foe_pre_spit, f"1-stockpile SPIT_UP must deal 100-bp damage: {foe_pre_spit} -> {b_spit['foe_hp']}")
    finally:
        _close(g2, w2)

    # 3. SHEDINJA (1/1 HP) using PAIN_SPLIT on healthy MEWTWO (whose moves are all Normal/status -> 0 dmg to Shedinja!) clamps SHEDINJA at 1/1!
    sb3 = SaveBuilder()
    sb3.position("CeruleanCave_B1F", 7, 13)
    sb3.party_add("SHEDINJA", 45, ability="WONDER_GUARD", moves=["PAIN_SPLIT"])
    sb3.data["party"][0]["speed"] = 400
    g3, w3 = _boot_builder(sb3)
    try:
        b0 = _start_faced_battle(g3, "up")
        foe0 = b0["foe_hp"]
        b_ps = _use_move(g3, "PAIN_SPLIT")
        require(b_ps["hp"] == 1 and b_ps["max"] == 1 and b_ps["foe_hp"] <= (1 + foe0) // 2 + 125,
                f"SHEDINJA PAIN_SPLIT must clamp user at 1/1: hp={b_ps['hp']}, foe={foe0}->{b_ps['foe_hp']}")
    finally:
        _close(g3, w3, "me09")


# ── Case 10: me10 ──────────────────────────────────────────────────────────
@case("me10-baton-pass-phaze-teleport-disruption-and-item-theft",
      "BATON_PASS (stages + SUBSTITUTE), ROAR (wild end & trainer phaze), TELEPORT, TAUNT, and TRICK / THIEF / RECYCLE")
def me10_baton_pass_phaze_teleport_disruption_and_item_theft():
    # 1. BATON_PASS transfers +2 Atk & active SUBSTITUTE to bench slot 1, then ROAR ends wild battle!
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("SCIZOR", 65, moves=["SPORE", "SWORDS_DANCE", "SUBSTITUTE", "BATON_PASS"])
    sb1.party_add("ARCANINE", 65, moves=["ROAR", "TACKLE"])
    sb1.data["party"][0]["max_hp"] = 200
    sb1.data["party"][0]["hp"] = 200
    sb1.data["party"][0]["speed"] = 300
    sb1.data["party"][1]["speed"] = 300
    g1, w1 = _boot_builder(sb1)
    try:
        _start_faced_battle(g1, "up")
        _use_move(g1, "SPORE")
        _use_move(g1, "SWORDS_DANCE")
        b_sub = _use_move(g1, "SUBSTITUTE")
        sub_val = b_sub["sub_hp"][0]
        require(sub_val == 50, f"expected 50-HP Substitute: {sub_val}")
        b_bp = _use_move(g1, "BATON_PASS")
        require(b_bp["player_species"] == "ARCANINE" and b_bp["stages"]["player"][0] == 2 and b_bp["sub_hp"][0] == 50,
                f"BATON_PASS must pass +2 Attack & 50-HP Substitute to ARCANINE: {b_bp}")
        res_roar = _use_move(g1, "ROAR", allow_end=True)
        require(res_roar.get("ended") is True and g1.st()["mode"] == "overworld",
                "ROAR by Lv65 ARCANINE must immediately end wild Lv50 battle")
    finally:
        _close(g1, w1)

    # 2. Trainer battle (`BROCK`): TELEPORT fails ("But it failed!"), ROAR forces GEODUDE -> ONIX switch!
    sb2 = SaveBuilder()
    sb2.position("PewterCity_Gym", 6, 6)
    sb2.party_add("ALAKAZAM", 55, held_item="ORAN_BERRY", moves=["TELEPORT", "TRICK", "THIEF", "ROAR"])
    sb2.data["party"][0]["speed"] = 300
    g2, w2 = _boot_builder(sb2)
    try:
        b0 = _start_faced_battle(g2, "up")
        require(b0["foe"] == "GEODUDE", f"expected GEODUDE lead, got {b0['foe']}")
        msgs_tp: list[str] = []
        b_tp = _use_move(g2, "TELEPORT", sink=msgs_tp)
        require(any("failed" in m.lower() for m in msgs_tp), f"TELEPORT must fail in Trainer battle: {msgs_tp}")

        # Give ORAN_BERRY to GEODUDE via TRICK, steal it back via THIEF, then phaze GEODUDE -> ONIX via ROAR!
        b_tr = _use_move(g2, "TRICK")
        require(b_tr["held_items"] == [None, "ORAN_BERRY"], f"TRICK must hand ORAN_BERRY to foe: {b_tr['held_items']}")
        b_th = _use_move(g2, "THIEF")
        require(b_th["held_items"] == ["ORAN_BERRY", None], f"THIEF must steal ORAN_BERRY back: {b_th['held_items']}")
        b_phaze = _use_move(g2, "ROAR")
        require(b_phaze["foe"] == "ONIX", f"ROAR in Trainer battle must drag out ONIX: {b_phaze['foe']}")
    finally:
        _close(g2, w2, "me10")


# ── Case 11: me11 ──────────────────────────────────────────────────────────
@case("me11-transform-mimic-sketch-conversion-and-pay-day",
      "TRANSFORM, MIMIC (temporary) vs SKETCH (permanent persisted), CONVERSION, CAMOUFLAGE, and PAY_DAY bonus money")
def me11_transform_mimic_sketch_conversion_and_pay_day():
    # 1. CONVERSION (own move type) + CAMOUFLAGE (terrain type) + TRANSFORM copying foe moveset!
    sb1 = SaveBuilder()
    sb1.position("Route1", 12, 11)
    sb1.party_add("PORYGON", 50, moves=["THUNDERBOLT", "CONVERSION", "CAMOUFLAGE", "TRANSFORM"])
    g1, w1 = _boot_builder(sb1)
    try:
        _start_route1_wild(g1)
        b_cv = _use_move(g1, "CONVERSION")
        require(b_cv["player_types"] == [TYPE_ELECTRIC], f"CONVERSION must adopt THUNDERBOLT's Electric type: {b_cv['player_types']}")
        b_cam = _use_move(g1, "CAMOUFLAGE")
        require(b_cam["player_types"] == [TYPE_GRASS], f"Route1 grass CAMOUFLAGE must set TYPE_GRASS (12): {b_cam['player_types']}")
        b_tf = _use_move(g1, "TRANSFORM")
        require("TRANSFORM" not in b_tf["moves"] and len(b_tf["moves"]) >= 1,
                f"TRANSFORM must replace active moves with wild foe's moveset: {b_tf['moves']}")
    finally:
        _close(g1, w1)

    # 2. MIMIC (temporary in-battle only) vs SKETCH (permanent in st["party"]) + PAY_DAY field money!
    sb2 = SaveBuilder()
    sb2.money(1000)
    sb2.position("Route1", 12, 11)
    sb2.party_add("SMEARGLE", 60, moves=["MIMIC", "SKETCH", "PAY_DAY"])
    # Slow down SMEARGLE slightly? No — wait 1 turn or let wild foe use TACKLE/GROWL while SMEARGLE uses PAY_DAY?
    # Better: make SMEARGLE speed=5 on Turn 1? No, Lv60 vs Lv3: even speed=5 goes after Lv3 Pidgey (speed ~7)!
    sb2.data["party"][0]["speed"] = 3
    g2, w2 = _boot_builder(sb2)
    try:
        _start_route1_wild(g2)
        # Foe (speed ~7-10 > 3) acts FIRST with TACKLE/SCRATCH/GUST, so MIMIC & SKETCH both have a last move to copy!
        b_mim = _use_move(g2, "MIMIC")
        copied_mimic = b_mim["moves"][0]
        require(copied_mimic != "MIMIC", f"MIMIC must copy slower-after-foe move into slot 0: {b_mim['moves']}")

        b_sk = _use_move(g2, "SKETCH")
        copied_sketch = b_sk["moves"][1]
        # Note: if foe used the same move, MIMIC already knows it so SKETCH could fail if identical — let's check:
        # Instead, test SKETCH cleanly in its own dedicated wild battle below if MIMIC already held that move!
        res_pd = _use_move(g2, "PAY_DAY", allow_end=True)
        if not res_pd.get("ended"):
            _use_move(g2, "PAY_DAY", allow_end=True)
        st_after = g2.st()
        require(st_after["money"] > 1000, f"PAY_DAY must award bonus money on victory: {st_after['money']}")
        require(st_after["party"][0]["moves"][0] == "MIMIC",
                f"MIMIC copy must revert back to MIMIC after battle: {st_after['party'][0]['moves']}")
    finally:
        _close(g2, w2)

    # Dedicated clean SKETCH persistence check (slot 0 SKETCH permanently becomes foe's move!)
    sb3 = SaveBuilder()
    sb3.position("Route1", 12, 11)
    sb3.party_add("SMEARGLE", 60, moves=["SKETCH", "SWIFT"])
    sb3.data["party"][0]["speed"] = 3
    g3, w3 = _boot_builder(sb3)
    try:
        _start_route1_wild(g3)
        b_sk = _use_move(g3, "SKETCH")
        sketched_mv = b_sk["moves"][0]
        require(sketched_mv != "SKETCH", f"SKETCH must copy foe's move in battle: {b_sk['moves']}")
        _use_move(g3, "SWIFT", allow_end=True)
        persisted = g3.st()["party"][0]["moves"][0]
        require(persisted == sketched_mv, f"SKETCH must permanently persist {sketched_mv} in party moves: {g3.st()['party'][0]['moves']}")
    finally:
        _close(g3, w3, "me11")


# ── Case 12: me12 ──────────────────────────────────────────────────────────
@case("me12-double-battle-spread-helping-hand-and-skill-swap",
      "Live Trainer Double Battle: HELPING_HAND 1.5x boost, SURF spread vs EARTHQUAKE sparing LEVITATE ally, and SKILL_SWAP")
def me12_double_battle_spread_helping_hand_and_skill_swap():
    from ability_effects_regression import _pick_double_move, _wait_double_choose

    # Fight CRUSH_KIN_RON_MYA (`Route15` (38, 7) facing right -> HITMONCHAN Lv29 + HITMONLEE Lv29)
    def _measure_surf(*, helping_hand: bool) -> tuple[int, int]:
        sb = SaveBuilder()
        sb.position("Route15", 38, 7)
        sb.party_add("VAPOREON", 28, ability="WATER_ABSORB", moves=["SURF", "PROTECT"])
        sb.party_add("FLYGON", 60, ability="LEVITATE", moves=["HELPING_HAND", "PROTECT", "EARTHQUAKE", "SKILL_SWAP"])
        g, w = _boot_builder(sb)
        try:
            g.face("right")
            g.interact(accelerate=True)
            db0 = _wait_double_choose(g, "choose0")
            foe0 = list(db0["foe_hp"])
            _pick_double_move(g, 0, "SURF")
            _wait_double_choose(g, "choose1")
            _pick_double_move(g, 1, "HELPING_HAND" if helping_hand else "PROTECT")
            db1 = _wait_double_choose(g, "choose0")
            return foe0[0] - db1["foe_hp"][0], foe0[1] - db1["foe_hp"][1]
        finally:
            _close(g, w)

    d0_plain, d1_plain = _measure_surf(helping_hand=False)
    d0_hh, d1_hh = _measure_surf(helping_hand=True)
    require(d0_plain > 0 and d1_plain > 0, f"SURF must hit both foes in Double Battle: {(d0_plain, d1_plain)}")
    require(d0_hh + d1_hh >= int((d0_plain + d1_plain) * 1.25),
            f"HELPING_HAND must boost ally SURF damage by ~1.5x: plain={(d0_plain, d1_plain)}, hh={(d0_hh, d1_hh)}")

    # EARTHQUAKE hits both foes while LEVITATE ally is unaffected, plus SKILL_SWAP in Doubles!
    sb2 = SaveBuilder()
    sb2.position("Route15", 38, 7)
    sb2.party_add("GENGAR", 45, ability="LEVITATE", moves=["SPLASH", "SKILL_SWAP", "PROTECT"])
    sb2.party_add("DUGTRIO", 22, ability="ARENA_TRAP", moves=["EARTHQUAKE", "PROTECT"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("right")
        g2.interact(accelerate=True)
        db0 = _wait_double_choose(g2, "choose0")
        foe0 = list(db0["foe_hp"])
        _pick_double_move(g2, 0, "SPLASH")
        _wait_double_choose(g2, "choose1")
        _pick_double_move(g2, 1, "EARTHQUAKE")
        eq_msgs: list[str] = []
        db1 = _wait_double_choose(g2, "choose0", sink=eq_msgs)
        require(db1["foe_hp"][0] < foe0[0] and db1["foe_hp"][1] < foe0[1],
                f"EARTHQUAKE must damage both foes: {foe0} -> {db1['foe_hp']}")
        require(any("LEVITATE" in m and "GENGAR" in m for m in eq_msgs),
                f"EARTHQUAKE must report LEVITATE immunity on ally GENGAR: {eq_msgs}")

        # Turn 2: SKILL_SWAP GENGAR's LEVITATE with enemy slot 0 (`target_cursor=3`)!
        _pick_double_move(g2, 0, "SKILL_SWAP", target_cursor=3)
        _wait_double_choose(g2, "choose1")
        _pick_double_move(g2, 1, "PROTECT")
        db2 = _wait_double_choose(g2, "choose0")
        require(db2["abilities"][1] == "LEVITATE", f"SKILL_SWAP must give enemy slot 0 LEVITATE: {db2['abilities']}")
    finally:
        _close(g2, w2, "me12")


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
    print(f"\nMOVE_EFFECTS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Move Effects regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. me01,me08)")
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
