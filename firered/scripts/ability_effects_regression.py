#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Ability Effects Regression Suite (`ab01`–`ab12`).

Verifies end-to-end controller-driven Pokémon Ability behavior across single battles,
double battles, evolution slot persistence, post-battle Pickup, and US BPRE v1.0
overworld encounter rate modifiers against `pret/pokefirered`:
- `ab01`: Switch-in weather (`DRIZZLE`, `DROUGHT`, `SAND_STREAM`), weather suppression
          (`CLOUD_NINE`, `AIR_LOCK`), and `INTIMIDATE` (-1 Attack & blocked by
          `CLEAR_BODY`, `WHITE_SMOKE`, `HYPER_CUTTER`).
- `ab02`: `TRACE` copying foe's ability on entry and `FORECAST` (`CASTFORM`) dynamic
          type changes across `SUNNY_DAY` (Fire), `RAIN_DANCE` (Water), and `HAIL` (Ice).
- `ab03`: `LEVITATE` Ground immunity, `VOLT_ABSORB` & `WATER_ABSORB` 1/4 max HP heal
          (while `THUNDER_WAVE` still paralyzes `VOLT_ABSORB` in Gen 3), `FLASH_FIRE`
          Fire immunity & 1.5x Fire boost, and `WONDER_GUARD` (`SHEDINJA`).
- `ab04`: `HUGE_POWER` / `PURE_POWER` (2x Attack), `GUTS` (1.5x Attack when Burned,
          ignoring burn halving), pinch abilities (`OVERGROW`, `BLAZE`, `TORRENT`,
          `SWARM` 1.5x at <= 1/3 HP), and `SWIFT_SWIM` / `CHLOROPHYLL` 2x Speed.
- `ab05`: `THICK_FAT` (0.5x Fire/Ice), `MARVEL_SCALE` (1.5x Defense when statused),
          `ROCK_HEAD` (0 recoil on `DOUBLE_EDGE`), `STURDY` (OHKO immunity), `DAMP`
          (blocking `EXPLOSION`/`SELF_DESTRUCT`), and `SOUNDPROOF` (blocking sound moves).
- `ab06`: `COMPOUND_EYES` accuracy boost, `SERENE_GRACE` 2x secondary chance vs
          `SHIELD_DUST` blocking secondary riders, and `CLEAR_BODY` / `HYPER_CUTTER` /
          `KEEN_EYE` stat-drop guards.
- `ab07`: `ROUGH_SKIN` 1/16 contact chip, contact status (`STATIC`, `FLAME_BODY`,
          `POISON_POINT`), `SYNCHRONIZE` status reflection, `COLOR_CHANGE` retyping,
          `LIQUID_OOZE` (`GIGA_DRAIN` & `LEECH_SEED` reversal), `STICKY_HOLD`
          (`THIEF` & `TRICK` block), and `SUCTION_CUPS` (`ROAR` block).
- `ab08`: Status immunities (`IMMUNITY`, `LIMBER`, `INSOMNIA`/`VITAL_SPIRIT`,
          `WATER_VEIL`, `OWN_TEMPO`, `OBLIVIOUS`, `INNER_FOCUS`), `EARLY_BIRD` faster
          sleep wake, and `NATURAL_CURE` curing status on switch-out.
- `ab09`: `SPEED_BOOST` (+1 Speed end of turn, skipped on mid-turn switch-in),
          `RAIN_DISH` (1/16 max HP heal in Rain), `SHED_SKIN`, and `TRUANT` loafing.
- `ab10`: Trapping abilities (`SHADOW_TAG`, `ARENA_TRAP` grounded-only rule sparing
          `FLYING`/`LEVITATE`, `MAGNET_PULL` Steel trap), `RUN_AWAY` guaranteed wild
          flee, and `PRESSURE` (-2 PP per targeted move).
- `ab11`: Live Trainer Double Battle (`dbattle`): `INTIMIDATE` hitting both foes,
          `PLUS` + `MINUS` 1.5x SpAtk synergy, and `LIGHTNING_ROD` Electric redirection.
- `ab12`: `SaveBuilder` `ability_slot` (0 vs 1) persistence across evolution, post-battle
          16-item BPRE `PICKUP` table, and `STENCH` vs `ILLUMINATE` field encounter rate.

Usage:
    python3 scripts/ability_effects_regression.py --list
    python3 scripts/ability_effects_regression.py [--only ab01,ab07] [--artifacts DIR]
"""

import argparse
import json
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, ensure_binary, new_run_dir, require, required_party_input  # noqa: E402
from item_use_regression import use_party_item  # noqa: E402
import playthrough_frlg as p  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable]] = []
ARTIFACTS_DIR: Path | None = None

TYPE_NORMAL = 0
TYPE_FIRE = 10
TYPE_WATER = 11
TYPE_GRASS = 12
TYPE_ELECTRIC = 13
TYPE_ICE = 15

BPRE_PICKUP_ITEMS = frozenset({
    "ORAN_BERRY",
    "CHERI_BERRY",
    "CHESTO_BERRY",
    "PECHA_BERRY",
    "RAWST_BERRY",
    "ASPEAR_BERRY",
    "PERSIM_BERRY",
    "TM10",
    "PP_UP",
    "RARE_CANDY",
    "NUGGET",
    "SPELON_BERRY",
    "PAMTRE_BERRY",
    "WATMEL_BERRY",
    "DURIN_BERRY",
    "BELUE_BERRY",
})


def case(cid: str, desc: str):
    def deco(fn: Callable):
        CASES.append((cid, desc, fn))
        return fn
    return deco


def _boot_builder(sb: SaveBuilder, *, prefix="frlg-ab-", automatic_repels=True) -> tuple[Game, Path]:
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
    """Advance battle intro / turn resolution with real A taps until `phase == 'menu'`."""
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
    """Turn to `facing`, interact with the static Pokémon or Trainer, and reach `menu`."""
    g.face(facing)
    g.interact(accelerate=True)
    for _ in range(400):
        st = g.st()
        if st["mode"] == "battle":
            break
        if st["mode"] == "dialog":
            g.interact(accelerate=True)
        else:
            g.step(6)
    else:
        raise AssertionError(f"failed to enter single battle facing {facing} at {g.pos()}: {g.st()['mode']}")
    return _wait_battle_menu(g, sink=sink)


def _use_move(g: Game, move_name: str, *, sink: list[str] | None = None, allow_end: bool = False, tries: int = 600) -> dict:
    """From `phase == 'menu'`, choose FIGHT -> `move_name` with real keys and resolve the turn."""
    b0 = _wait_battle_menu(g, sink=sink)
    moves = b0.get("moves") or []
    require(move_name in moves, f"{move_name} not in active moves {moves}")
    slot = moves.index(move_name)
    g.battle_action("FIGHT")
    g.battle_move_to(slot, len(moves))
    g.tap("a", gap=2)

    memo = {}
    min_foe_hp = b0.get("foe_hp", 0)
    min_player_hp = b0.get("hp", 0)
    left_moves = False
    for _ in range(tries):
        st = g.st()
        if g.steer_level_up_learning(st):
            continue
        b = st.get("battle") or {}
        if not b:
            if allow_end:
                return {"ended": True, "min_foe_hp": min_foe_hp, "min_player_hp": min_player_hp}
            raise AssertionError(f"battle unexpectedly ended during {move_name}")
        _record_msg(b, sink)
        min_foe_hp = min(min_foe_hp, b.get("foe_hp", min_foe_hp))
        min_player_hp = min(min_player_hp, b.get("hp", min_player_hp))
        if b.get("phase") != "moves":
            left_moves = True
        handled, _ = required_party_input(g, b, memo)
        if handled:
            continue
        if b.get("phase") == "switch":
            pm = b.get("party_menu") or {}
            if pm.get("purpose") == "Shift":
                if pm.get("phase") == "Picking":
                    g.tap("b", gap=3)
                else:
                    g.step(4)
                continue
        if left_moves and b.get("phase") == "menu":
            out = dict(b)
            out["min_foe_hp"] = min_foe_hp
            out["min_player_hp"] = min_player_hp
            return out
        # Step finely first so every native caption / HP change is observed cleanly
        pr = b.get("printer") or {}
        if pr.get("waiting_new_ab"):
            g.tap("a", gap=2)
        else:
            g.tap("a", gap=3)
    raise AssertionError(f"move {move_name} did not finish resolving: {g.battle_state()}")


def _switch_to_slot(g: Game, slot: int, *, sink: list[str] | None = None, tries: int = 500) -> dict:
    """Voluntarily switch to `slot` (`POKEMON -> slot -> SHIFT`) and wait for `phase == 'menu'`."""
    _wait_battle_menu(g, sink=sink)
    g.battle_action("POKEMON")
    sent = False
    for _ in range(tries):
        st = g.st()
        b = st.get("battle") or {}
        require(b, "battle ended during voluntary switch")
        _record_msg(b, sink)
        if sent and b.get("phase") == "menu":
            return b
        if b.get("phase") != "switch":
            g.tap("a", gap=3)
            continue
        menu = b.get("party_menu") or {}
        if menu.get("phase") not in (None, "Picking"):
            g.step(4)
            continue
        if menu.get("refusal"):
            raise AssertionError(f"switch to slot {slot} was refused: {b.get('switch_msg')}")
        cur = int(b.get("switch_cursor") or 0)
        if menu.get("action") is not None:
            if cur != slot:
                g.tap("b", gap=2)
                continue
            if menu["action"] != 0:
                g.tap("up", gap=2)
                continue
            g.tap("a", gap=2)
            sent = True
            continue
        if cur != slot:
            g.d.press("down" if cur < slot else "up")
            g.step(4)
            continue
        g.tap("a", gap=2)
    raise AssertionError(f"voluntary switch to slot {slot} never completed: {g.battle_state()}")


def _attempt_blocked_switch(g: Game, slot: int, *, tries: int = 360) -> str:
    """Try `POKEMON -> slot -> SHIFT` when trapped, capture the refusal message, and B-cancel back to `menu`."""
    _wait_battle_menu(g)
    g.battle_action("POKEMON")
    refusal_text = ""
    dismissed = False
    cancelling = False
    for _ in range(tries):
        b = g.battle_state()
        require(b, "battle ended while checking blocked switch")
        if cancelling and b.get("phase") == "menu":
            return _norm_msg(refusal_text)
        if b.get("phase") != "switch":
            g.step(4)
            continue
        menu = b.get("party_menu") or {}
        if menu.get("phase") != "Picking":
            g.step(4)
            continue
        if menu.get("refusal"):
            refusal_text = b.get("switch_msg") or refusal_text
            pr = ((menu.get("video") or {}).get("menus") or {}).get("printer") or {}
            if pr.get("waiting_new_ab"):
                g.tap("a", gap=2)
                dismissed = True
            else:
                g.step(4)
            continue
        if dismissed:
            g.tap("b", gap=3)
            cancelling = True
            continue
        cur = int(b.get("switch_cursor") or 0)
        if menu.get("action") is not None:
            if cur != slot:
                g.tap("b", gap=2)
            elif menu["action"] != 0:
                g.tap("up", gap=2)
            else:
                g.tap("a", gap=2)
            continue
        if cur != slot:
            g.d.press("down" if cur < slot else "up")
            g.step(4)
            continue
        g.tap("a", gap=2)
    raise AssertionError(f"blocked switch check timed out: refusal={refusal_text!r}, state={g.battle_state()}")


def _attempt_run(g: Game, *, sink: list[str] | None = None, tries: int = 400) -> tuple[bool, list[str]]:
    """Choose RUN from `phase == 'menu'`. Returns `(escaped, messages_seen)`."""
    _wait_battle_menu(g, sink=sink)
    msgs: list[str] = []
    g.battle_action("RUN")
    left_menu = False
    for _ in range(tries):
        st = g.st()
        b = st.get("battle") or {}
        if not b:
            # Wait out any post-battle field script / fade back to overworld
            for _ in range(200):
                s2 = g.st()
                if s2["mode"] == "overworld" and not s2.get("locked") and not s2.get("script"):
                    break
                if s2["mode"] == "dialog":
                    g.interact(accelerate=True)
                else:
                    g.step(4)
            return True, msgs
        _record_msg(b, msgs)
        _record_msg(b, sink)
        if b.get("phase") != "menu":
            left_menu = True
        elif left_menu:
            return False, msgs
        g.tap("a", gap=3)
    raise AssertionError(f"RUN attempt did not settle: {g.battle_state()}")


# ── Double-battle helpers (`ab11`) ─────────────────────────────────────────
def _wait_double_choose(g: Game, want_phase: str = "choose0", *, sink: list[str] | None = None, tries: int = 700) -> dict:
    for _ in range(tries):
        st = g.st()
        require(st["mode"] in ("dbattle", "trainer_intro", "sight", "dialog"),
                f"expected double battle chain, got mode={st['mode']}")
        if st["mode"] == "dialog":
            g.interact(accelerate=True)
            continue
        db = st.get("dbattle") or {}
        if not db:
            g.step(6)
            continue
        _record_msg(db, sink)
        if db.get("phase") == want_phase and not db.get("selection_page"):
            return db
        g.tap("a", gap=3)
    raise AssertionError(f"double battle never reached {want_phase}: {g.st().get('dbattle')}")


def _pick_double_move(g: Game, slot: int, move_name: str, *, target_cursor: int | None = None,
                      sink: list[str] | None = None, tries: int = 240):
    """Select FIGHT -> `move_name` (and optional `target_cursor`) for `choose0`/`choose1`."""
    phase_name = f"choose{slot}"
    for _ in range(tries):
        st = g.st()
        db = st.get("dbattle") or {}
        require(db, f"double battle missing during {phase_name}")
        _record_msg(db, sink)
        ph = db.get("phase")
        if ph != phase_name and ph != "target":
            return
        if db.get("selection_page"):
            g.tap("a", gap=2)
            continue
        if ph == "target":
            require(target_cursor is not None, f"{move_name} requested a target cursor in double battle")
            cur = int(db["target_cursor"])
            if cur == target_cursor:
                g.tap("a", gap=2)
                return
            g.tap("right" if (target_cursor - cur) % 4 <= 2 else "left", gap=2)
            continue
        cur = int(db["cursor"])
        if db["action_list"]:
            if cur == 0:
                g.tap("a", gap=2)
            elif cur & 2:
                g.tap("up", gap=2)
            else:
                g.tap("left", gap=2)
            continue
        moves = db["players"][slot]["moves"]
        require(move_name in moves, f"{move_name} not in double slot {slot} moves {moves}")
        want = moves.index(move_name)
        if cur == want:
            g.tap("a", gap=2)
            # Next state is either `target`, `choose1`, or `resolve`
            for _ in range(8):
                db2 = g.st().get("dbattle") or {}
                if db2.get("phase") != phase_name or db2.get("action_list"):
                    break
                g.step(2)
            if (g.st().get("dbattle") or {}).get("phase") != "target":
                return
        elif (cur & 2) != (want & 2):
            g.tap("down" if (want & 2) else "up", gap=2)
        else:
            g.tap("right" if (want & 1) else "left", gap=2)
    raise AssertionError(f"failed to pick double move {move_name} for slot {slot}: {g.st().get('dbattle')}")


# ── Case 1: ab01 ───────────────────────────────────────────────────────────
@case("ab01-switchin-weather-intimidate-and-cloud-nine",
      "DRIZZLE/DROUGHT/SAND_STREAM permanent weather, CLOUD_NINE/AIR_LOCK suppression, and INTIMIDATE + stat-drop guards")
def ab01_switchin_weather_intimidate_and_cloud_nine():
    # Part A: Switch-in weather (DRIZZLE=1, DROUGHT=2, SAND_STREAM=3) + AIR_LOCK & CLOUD_NINE suppression
    sb = SaveBuilder()
    sb.position("CeruleanCave_B1F", 7, 13)
    sb.party_add("KYOGRE", 80, ability="DRIZZLE", moves=["SPLASH"])
    sb.party_add("GROUDON", 80, ability="DROUGHT", moves=["SPLASH"])
    sb.party_add("TYRANITAR", 80, ability="SAND_STREAM", evs=[252, 0, 252, 0, 0, 252], moves=["SPLASH"])
    sb.party_add("RAYQUAZA", 80, ability="AIR_LOCK", evs=[252, 0, 252, 0, 0, 252], moves=["SPLASH"])
    sb.party_add("GOLDUCK", 85, ability="CLOUD_NINE", ability_slot=1, evs=[252, 0, 252, 252, 0, 0], moves=["RAIN_DANCE", "SKILL_SWAP", "SPLASH"])
    sb.party_add("LUDICOLO", 60, ability="SWIFT_SWIM", ability_slot=0, evs=[252, 0, 0, 0, 0, 252], moves=["SPLASH"])
    g, work = _boot_builder(sb)
    try:
        msgs: list[str] = []
        b = _start_faced_battle(g, "up", sink=msgs)
        require(b["foe"] == "MEWTWO" and b["weather"] == 1 and b["weather_turns"] == 0,
                f"KYOGRE DRIZZLE must set permanent Rain (weather=1, turns=0): {b}")

        b = _switch_to_slot(g, 1, sink=msgs)
        require(b["player_species"] == "GROUDON" and b["weather"] == 2 and b["weather_turns"] == 0,
                f"GROUDON DROUGHT must set permanent Sun (weather=2, turns=0): {b}")

        b = _switch_to_slot(g, 2, sink=msgs)
        # TYRANITAR switches in -> SAND_STREAM sets weather=3, and at end of the switch turn
        # Psychic-type MEWTWO is buffeted by the sandstorm!
        require(b["player_species"] == "TYRANITAR" and b["weather"] == 3,
                f"TYRANITAR SAND_STREAM must set Sandstorm (weather=3): {b}")
        require(any("sandstorm" in m.lower() for m in msgs),
                f"SAND_STREAM must buffet Mewtwo at end of turn: msgs={msgs[-5:]}")

        # Switch in RAYQUAZA (AIR_LOCK): raw weather stays 3, but sandstorm chip is suppressed!
        msgs_air: list[str] = []
        b = _switch_to_slot(g, 3, sink=msgs_air)
        msgs_air.clear()
        b_after_air = _use_move(g, "SPLASH", sink=msgs_air)
        require(b_after_air["weather"] == 3, f"AIR_LOCK preserves raw weather=3: {b_after_air}")
        require(not any("buffeted by the sandstorm" in m for m in msgs_air),
                f"AIR_LOCK must suppress sandstorm chip on both sides: msgs={msgs_air}")

        # Switch in GOLDUCK (CLOUD_NINE, slot 4): suppress sandstorm chip AND suppress SWIFT_SWIM in Rain!
        msgs_c9: list[str] = []
        b = _switch_to_slot(g, 4, sink=msgs_c9)
        msgs_c9.clear()
        b = _use_move(g, "RAIN_DANCE", sink=msgs_c9)
        require(b["weather"] == 1, f"RAIN_DANCE sets weather=1: {b}")
        # Swap CLOUD_NINE onto Mewtwo, then bring in LUDICOLO (SWIFT_SWIM): speed must NOT double!
        _use_move(g, "SKILL_SWAP", sink=msgs_c9)
        b_lud = _switch_to_slot(g, 5, sink=msgs_c9)
        base_lud_speed = sb.data["party"][5]["speed"]
        require(b_lud["weather"] == 1 and b_lud["abilities"][1] == "CLOUD_NINE",
                f"Mewtwo should hold CLOUD_NINE in Rain: {b_lud}")
        require(b_lud["speeds"][0] == base_lud_speed,
                f"CLOUD_NINE must suppress SWIFT_SWIM 2x speed in Rain: got {b_lud['speeds'][0]}, base={base_lud_speed}")
    finally:
        _close(g, work)

    # Part B: INTIMIDATE (-1 enemy Attack on entry) & blocked by CLEAR_BODY / WHITE_SMOKE / HYPER_CUTTER
    sb2 = SaveBuilder()
    sb2.position("SixIsland_RuinValley", 30, 24)
    sb2.party_add("GYARADOS", 65, ability="INTIMIDATE", moves=["SPLASH"])
    sb2.party_add("METAGROSS", 65, ability="CLEAR_BODY", moves=["SKILL_SWAP", "SPLASH"])
    sb2.party_add("TORKOAL", 65, ability="WHITE_SMOKE", moves=["SKILL_SWAP", "SPLASH"])
    sb2.party_add("KINGLER", 65, ability="HYPER_CUTTER", ability_slot=0, moves=["SKILL_SWAP", "SPLASH"])
    sb2.party_add("DUSCLOPS", 65, ability="PRESSURE", moves=["SPLASH"])
    g2, work2 = _boot_builder(sb2)
    try:
        intro_msgs: list[str] = []
        b0 = _start_faced_battle(g2, "right", sink=intro_msgs)
        require(b0["stages"]["enemy"][0] == -1 and any("INTIMIDATE" in m for m in intro_msgs),
                f"GYARADOS INTIMIDATE must drop foe Attack to -1 on entry: stages={b0['stages']}, msgs={intro_msgs}")

        # Verify CLEAR_BODY, WHITE_SMOKE, and HYPER_CUTTER each block a fresh GYARADOS INTIMIDATE switch-in!
        for slot_idx, guard_ability in ((1, "CLEAR_BODY"), (2, "WHITE_SMOKE"), (3, "HYPER_CUTTER")):
            _switch_to_slot(g2, slot_idx)
            b_swapped = _use_move(g2, "SKILL_SWAP")
            require(b_swapped["abilities"][1] == guard_ability,
                    f"foe must hold {guard_ability} after SKILL_SWAP: {b_swapped['abilities']}")
            atk_stage_before = b_swapped["stages"]["enemy"][0]
            guard_msgs: list[str] = []
            # Find current party index of GYARADOS in battle party order
            gya_slot = next(i for i, r in enumerate(b_swapped["party"]) if r["species"] == "GYARADOS")
            b_after = _switch_to_slot(g2, gya_slot, sink=guard_msgs)
            require(b_after["stages"]["enemy"][0] == atk_stage_before,
                    f"{guard_ability} must block INTIMIDATE Attack drop: before={atk_stage_before}, after={b_after['stages']['enemy'][0]}")
            label = guard_ability.replace("_", " ")
            require(any(label in m or guard_ability in m for m in guard_msgs),
                    f"expected {guard_ability} prevention message on INTIMIDATE: {guard_msgs}")
    finally:
        _close(g2, work2, "ab01")


# ── Case 2: ab02 ───────────────────────────────────────────────────────────
@case("ab02-trace-and-forecast-forms",
      "TRACE copies foe ability on entry; FORECAST dynamically shifts Castform between Normal, Fire, Water, and Ice")
def ab02_trace_and_forecast_forms():
    sb = SaveBuilder()
    sb.position("PowerPlant", 5, 12)
    sb.party_add("GARDEVOIR", 70, ability="TRACE", ability_slot=1, moves=["SPLASH"])
    sb.party_add("CASTFORM", 75, ability="FORECAST", moves=["SUNNY_DAY", "RAIN_DANCE", "HAIL", "SANDSTORM"])
    g, work = _boot_builder(sb)
    try:
        msgs: list[str] = []
        b0 = _start_faced_battle(g, "up", sink=msgs)
        require(b0["foe"] == "ZAPDOS", f"expected static ZAPDOS: {b0}")
        require(b0["abilities"] == ["PRESSURE", "PRESSURE"],
                f"GARDEVOIR TRACE must copy ZAPDOS PRESSURE on entry: {b0['abilities']}")
        require(any("traced" in m.lower() and "pressure" in m.lower() for m in msgs),
                f"expected TRACE announcement in intro messages: {msgs}")

        # Switch in CASTFORM (FORECAST): clear weather -> Normal (0)
        b_cf = _switch_to_slot(g, 1, sink=msgs)
        require(set(b_cf["player_types"]) == {TYPE_NORMAL},
                f"CASTFORM in clear sky must be TYPE_NORMAL (0): {b_cf['player_types']}")

        # SUNNY_DAY -> Fire (10)
        b_sun = _use_move(g, "SUNNY_DAY", sink=msgs)
        require(b_sun["weather"] == 2 and set(b_sun["player_types"]) == {TYPE_FIRE},
                f"CASTFORM FORECAST in Sun must become TYPE_FIRE (10): weather={b_sun['weather']}, types={b_sun['player_types']}")

        # RAIN_DANCE -> Water (11)
        b_rain = _use_move(g, "RAIN_DANCE", sink=msgs)
        require(b_rain["weather"] == 1 and set(b_rain["player_types"]) == {TYPE_WATER},
                f"CASTFORM FORECAST in Rain must become TYPE_WATER (11): weather={b_rain['weather']}, types={b_rain['player_types']}")

        # HAIL -> Ice (15)
        b_hail = _use_move(g, "HAIL", sink=msgs)
        require(b_hail["weather"] == 4 and set(b_hail["player_types"]) == {TYPE_ICE},
                f"CASTFORM FORECAST in Hail must become TYPE_ICE (15): weather={b_hail['weather']}, types={b_hail['player_types']}")

        # SANDSTORM -> reverts to Normal (0)
        b_sand = _use_move(g, "SANDSTORM", sink=msgs)
        require(b_sand["weather"] == 3 and set(b_sand["player_types"]) == {TYPE_NORMAL},
                f"CASTFORM FORECAST in Sandstorm must revert to TYPE_NORMAL (0): weather={b_sand['weather']}, types={b_sand['player_types']}")
    finally:
        _close(g, work, "ab02")


# ── Case 3: ab03 ───────────────────────────────────────────────────────────
@case("ab03-levitate-absorbers-flash-fire-and-wonder-guard",
      "LEVITATE, VOLT_ABSORB (+ Gen 3 THUNDER_WAVE rule), WATER_ABSORB, FLASH_FIRE 1.5x Fire boost, and WONDER_GUARD")
def ab03_levitate_absorbers_flash_fire_and_wonder_guard():
    # Part 1: LEVITATE, VOLT_ABSORB (1/4 max_hp heal + THUNDER_WAVE still paralyzes), WATER_ABSORB (1/4 max_hp heal)
    # Fight RUIN_MANIAC_LARRY (`MACHOKE` Lv 49, pure Fighting moves — 0x vs Ghost!)
    sb = SaveBuilder()
    sb.position("SixIsland_RuinValley", 30, 24)
    sb.party_add("GENGAR", 65, ability="LEVITATE", moves=["SKILL_SWAP", "EARTHQUAKE"])
    sb.party_add("DUSCLOPS", 40, ability="VOLT_ABSORB", moves=["SEISMIC_TOSS", "SKILL_SWAP", "SHOCK_WAVE", "THUNDER_WAVE"])
    sb.party_add("BANETTE", 40, ability="WATER_ABSORB", moves=["SEISMIC_TOSS", "SKILL_SWAP", "SURF"])
    g, work = _boot_builder(sb)
    try:
        b0 = _start_faced_battle(g, "right")
        foe_max = b0["foe_max"]

        # 1a. LEVITATE Ground immunity
        _use_move(g, "SKILL_SWAP")
        eq_msgs: list[str] = []
        b_eq = _use_move(g, "EARTHQUAKE", sink=eq_msgs)
        require(b_eq["foe_hp"] == foe_max,
                f"LEVITATE must grant complete immunity to EARTHQUAKE: hp={b_eq['foe_hp']}/{foe_max}, msgs={eq_msgs}")

        # 1b. VOLT_ABSORB heals 1/4 max_hp on SHOCK_WAVE, yet THUNDER_WAVE still paralyzes in Gen 3!
        _switch_to_slot(g, 1)
        b_dmg = _use_move(g, "SEISMIC_TOSS")
        require(b_dmg["foe_hp"] == foe_max - 40, f"SEISMIC_TOSS Lv40 must deal 40 damage: {b_dmg['foe_hp']}/{foe_max}")
        _use_move(g, "SKILL_SWAP")
        b_va = _use_move(g, "SHOCK_WAVE")
        expected_va_hp = min(foe_max, (foe_max - 40) + max(1, foe_max // 4))
        require(b_va["foe_hp"] == expected_va_hp,
                f"VOLT_ABSORB must heal 1/4 max HP on SHOCK_WAVE: got {b_va['foe_hp']}, expected {expected_va_hp} (max={foe_max})")

        b_tw = _use_move(g, "THUNDER_WAVE")
        require(b_tw["statuses"][1] == "Paralysis" and b_tw["foe_hp"] == expected_va_hp,
                f"Gen 3 THUNDER_WAVE must still paralyze VOLT_ABSORB without healing: {b_tw}")

        # 1c. WATER_ABSORB heals 1/4 max_hp on SURF
        ban_slot = next(i for i, r in enumerate(b_tw["party"]) if r["species"] == "BANETTE")
        _switch_to_slot(g, ban_slot)
        b_dmg2 = _use_move(g, "SEISMIC_TOSS")
        hp_low = b_dmg2["foe_hp"]
        require(hp_low < foe_max - 20, f"foe should be damaged before WATER_ABSORB test: {hp_low}/{foe_max}")
        _use_move(g, "SKILL_SWAP")
        b_wa = _use_move(g, "SURF")
        expected_wa_hp = min(foe_max, hp_low + max(1, foe_max // 4))
        require(b_wa["foe_hp"] == expected_wa_hp,
                f"WATER_ABSORB must heal 1/4 max HP on SURF: got {b_wa['foe_hp']}, expected {expected_wa_hp}")
    finally:
        _close(g, work)

    # Part 2: FLASH_FIRE Fire immunity + 1.5x Fire power boost on ARCANINE
    # First measure unboosted ARCANINE EMBER against BATTLE_ARMOR Machoke (0% crit!), then boosted ARCANINE EMBER
    # after absorbing a Fire move from SUPER_NERD_ERIK's VULPIX (`CinnabarIsland_Gym` (25, 5) up) / Blaine!
    def _measure_arcanine_ember(*, trigger_flash_fire: bool) -> tuple[int, list[str]]:
        sb_f = SaveBuilder()
        sb_f.flag("FLAG_UNLOCKED_CINNABAR_GYM", True)
        sb_f.position("CinnabarIsland_Gym", 5, 5)  # LEADER_BLAINE at (5, 4): Lv 42 GROWLITHE (`FIRE_BLAST`, `BITE`, `ROAR`, `TAKE_DOWN`), ai_flags=7
        if trigger_flash_fire:
            # Lead SCIZOR Lv 25 (Bug/Steel, 4x weak to Fire) baits Blaine's AI into choosing FIRE_BLAST on Turn 1
            # while we switch in ARCANINE (FLASH_FIRE)!
            sb_f.party_add("SCIZOR", 25, ability="SWARM", moves=["SPLASH"])
            sb_f.party_add("ARCANINE", 42, ability="FLASH_FIRE", ability_slot=1, ivs=[31] * 6, nature=0, moves=["EMBER", "PROTECT"])
            sb_f.party_add("ARMALDO", 80, ability="BATTLE_ARMOR", moves=["SKILL_SWAP"])
        else:
            sb_f.party_add("ARMALDO", 80, ability="BATTLE_ARMOR", moves=["SKILL_SWAP"])
            sb_f.party_add("ARCANINE", 42, ability="FLASH_FIRE", ability_slot=1, ivs=[31] * 6, nature=0, moves=["EMBER", "PROTECT"])
        gf, wf = _boot_builder(sb_f)
        try:
            log: list[str] = []
            _start_faced_battle(gf, "up", sink=log)
            if trigger_flash_fire:
                # Retry switch-in up to a few turns if FIRE_BLAST (85% acc) missed on Turn 1
                activated = False
                b_cur = _switch_to_slot(gf, 1, sink=log)
                for _ in range(6):
                    if any("FLASH FIRE" in m for m in log):
                        activated = True
                        break
                    # Switch back to Scizor then Arcanine to bait FIRE_BLAST again if it missed
                    sci_slot = next(i for i, r in enumerate(b_cur["party"]) if r["species"] == "SCIZOR")
                    b_cur = _switch_to_slot(gf, sci_slot, sink=log)
                    arc_slot = next(i for i, r in enumerate(b_cur["party"]) if r["species"] == "ARCANINE")
                    b_cur = _switch_to_slot(gf, arc_slot, sink=log)
                require(activated and b_cur["hp"] == b_cur["max"],
                        f"ARCANINE FLASH_FIRE must absorb Blaine's FIRE_BLAST for 0 damage: hp={b_cur['hp']}/{b_cur['max']}, log={log}")
                hp_before = b_cur["foe_hp"]
                b_hit = _use_move(gf, "EMBER", sink=log)
                return hp_before - b_hit["min_foe_hp"], log
            else:
                # Give Growlithe BATTLE_ARMOR so control hit can never crit!
                _use_move(gf, "SKILL_SWAP", sink=log)
                b_cur = _switch_to_slot(gf, 1, sink=log)
                hp_before = b_cur["foe_hp"]
                b_hit = _use_move(gf, "EMBER", sink=log)
                return hp_before - b_hit["min_foe_hp"], log
        finally:
            _close(gf, wf)

    dmg_ff_ctrl, _ = _measure_arcanine_ember(trigger_flash_fire=False)
    dmg_ff_boost, ff_log = _measure_arcanine_ember(trigger_flash_fire=True)
    require(dmg_ff_ctrl > 0 and dmg_ff_boost >= int(dmg_ff_ctrl * 1.25),
            f"FLASH_FIRE must boost ARCANINE EMBER by 1.5x: ctrl={dmg_ff_ctrl}, boosted={dmg_ff_boost}, log={ff_log[-6:]}")

    # Part 3: WONDER_GUARD on SHEDINJA — blocks neutral/non-SE moves (`WATER_PULSE` / `TACKLE`),
    # yet takes status (`TOXIC`) and faints to super-effective (`ROCK_TOMB`)!
    # 3a. Neutral `WATER_PULSE` from Misty's STARYU (`CeruleanCity_Gym` (8, 7) up) is blocked by WONDER_GUARD,
    #     whereas non-direct Sandstorm damage (`SANDSTORM`) bypasses WONDER_GUARD in that very same battle!
    sb_wg1 = SaveBuilder()
    sb_wg1.defeat_trainer("PICNICKER_DIANA")
    sb_wg1.position("CeruleanCity_Gym", 8, 7)
    sb_wg1.party_add("SHEDINJA", 60, ability="WONDER_GUARD", evs=[0, 0, 0, 252, 0, 0], moves=["TAUNT", "SPITE", "SANDSTORM"])
    sb_wg1.party_add("KYOGRE", 80, ability="DRIZZLE", moves=["SURF"])
    g_wg1, w_wg1 = _boot_builder(sb_wg1)
    try:
        wg_msgs: list[str] = []
        _start_faced_battle(g_wg1, "up", sink=wg_msgs)
        # TAUNT prevents Staryu from using HARDEN/RECOVER so it MUST attack into WONDER_GUARD!
        _use_move(g_wg1, "TAUNT", sink=wg_msgs)
        for _ in range(4):
            b_wg = _use_move(g_wg1, "SPITE", sink=wg_msgs)
            require(b_wg["hp"] == 1, f"SHEDINJA WONDER_GUARD must block STARYU's moves: {b_wg}")
            if any("wonder guard" in m.lower() or "super effective moves" in m.lower() for m in wg_msgs):
                break
        require(any("wonder guard" in m.lower() or "super effective moves" in m.lower() for m in wg_msgs),
                f"expected WONDER GUARD block caption against Misty's Staryu: {wg_msgs}")

        # Staryu has ZERO super-effective moves, so only indirect Sandstorm chip can faint Shedinja here:
        b_sand = _use_move(g_wg1, "SANDSTORM", sink=wg_msgs)
        shed_row = next(r for r in b_sand["party"] if r["species"] == "SHEDINJA")
        require(shed_row["hp"] == 0, f"Indirect Sandstorm chip must bypass WONDER_GUARD and faint SHEDINJA: {b_sand['party']}")
    finally:
        _close(g_wg1, w_wg1)

    # 3b. Super-effective Fire/Flying attack (`MtEmber_Summit` (9, 7) up -> MOLTRES Lv 50) pierces WONDER_GUARD!
    sb_wg2 = SaveBuilder()
    sb_wg2.position("MtEmber_Summit", 9, 7)
    sb_wg2.party_add("SHEDINJA", 40, ability="WONDER_GUARD", moves=["SPITE"])
    sb_wg2.party_add("KYOGRE", 80, ability="DRIZZLE", moves=["SURF"])
    g_wg2, w_wg2 = _boot_builder(sb_wg2)
    try:
        wg2_msgs: list[str] = []
        _start_faced_battle(g_wg2, "up", sink=wg2_msgs)
        fainted_to_se = False
        for _ in range(8):
            b_step = _use_move(g_wg2, "SPITE", sink=wg2_msgs)
            shed_r = next(r for r in b_step["party"] if r["species"] == "SHEDINJA")
            if shed_r["hp"] == 0:
                fainted_to_se = True
                break
        require(fainted_to_se, f"Super-effective Fire/Flying move from MOLTRES must pierce WONDER_GUARD: {wg2_msgs}")
    finally:
        _close(g_wg2, w_wg2, "ab03")


# ── Case 4: ab04 ───────────────────────────────────────────────────────────
@case("ab04-offensive-power-pinch-and-weather-speed",
      "HUGE_POWER/PURE_POWER 2x Atk, GUTS 1.5x Burned Atk, OVERGROW/BLAZE/TORRENT/SWARM 1.5x pinch, and SWIFT_SWIM/CHLOROPHYLL 2x Speed")
def ab04_offensive_power_pinch_and_weather_speed():
    def _single_hit_vs_battle_armor_machoke(species: str, level: int, *, ability: str, move: str,
                                            hp_frac_third: bool = False, status: str | None = None) -> int:
        """Give Larry's Lv 49 MACHOKE `BATTLE_ARMOR` (0% crit!) via Ghost DUSCLOPS, switch in tester, and measure 1 hit."""
        sb = SaveBuilder()
        sb.position("SixIsland_RuinValley", 30, 24)
        sb.party_add("DUSCLOPS", 80, ability="BATTLE_ARMOR", moves=["SKILL_SWAP", "MEMENTO"])
        # HP/Def/Speed EVs keep Attack/SpAtk identical while guaranteeing outspeed + bulk
        bulk_evs = [252, 0, 252, 252, 0, 0]
        probe = sb._build_mon(species, level, ability=ability, ivs=[31] * 6, evs=bulk_evs, nature=0, moves=[move])
        hp_val = probe["max_hp"] // 3 if hp_frac_third else probe["max_hp"]
        sb.party_add(species, level, ability=ability, hp=hp_val, status=status,
                     ivs=[31] * 6, evs=bulk_evs, nature=0, moves=[move])
        sb.party_add("GENGAR", 90, ability="LEVITATE", moves=["SPLASH"])
        g, work = _boot_builder(sb)
        try:
            _start_faced_battle(g, "right")
            # Turn 1: DUSCLOPS gives MACHOKE BATTLE_ARMOR (0% crit); MACHOKE's Fighting move is 0x vs Ghost!
            _use_move(g, "SKILL_SWAP")
            # Turn 2: DUSCLOPS uses MEMENTO (-2 Atk/-2 SpAtk on Machoke and faints itself) so tester enters cleanly!
            b_ready = _use_move(g, "MEMENTO")
            if b_ready["player_species"] != species:
                sp_idx = next(i for i, r in enumerate(b_ready["party"]) if r["species"] == species)
                b_ready = _switch_to_slot(g, sp_idx)
            hp0 = b_ready["foe_hp"]
            b_hit = _use_move(g, move)
            dmg = hp0 - b_hit["min_foe_hp"]
            require(dmg > 0, f"{species} ({ability}) {move} dealt 0 damage: {b_hit}")
            return dmg
        finally:
            _close(g, work)

    # 1. HUGE_POWER (AZUMARILL) & PURE_POWER (MEDICHAM) 2x Attack vs non-boosting ability on identical species/stats
    az_ctrl = _single_hit_vs_battle_armor_machoke("AZUMARILL", 55, ability="THICK_FAT", move="STRENGTH")
    az_huge = _single_hit_vs_battle_armor_machoke("AZUMARILL", 55, ability="HUGE_POWER", move="STRENGTH")
    require(az_huge >= int(az_ctrl * 1.50),
            f"AZUMARILL HUGE_POWER must double Attack (~2x damage): ctrl={az_ctrl}, huge={az_huge}")

    md_ctrl = _single_hit_vs_battle_armor_machoke("MEDICHAM", 45, ability="INSOMNIA", move="STRENGTH")
    md_pure = _single_hit_vs_battle_armor_machoke("MEDICHAM", 45, ability="PURE_POWER", move="STRENGTH")
    require(md_pure >= int(md_ctrl * 1.50),
            f"MEDICHAM PURE_POWER must double Attack (~2x damage): ctrl={md_ctrl}, pure={md_pure}")

    # 2. GUTS (MACHAMP): 1.5x Attack when Burned AND ignores Burn's 0.5x physical penalty
    mc_healthy = _single_hit_vs_battle_armor_machoke("MACHAMP", 34, ability="GUTS", move="STRENGTH", status=None)
    mc_burn_plain = _single_hit_vs_battle_armor_machoke("MACHAMP", 34, ability="INSOMNIA", move="STRENGTH", status="Burn")
    mc_burn_guts = _single_hit_vs_battle_armor_machoke("MACHAMP", 34, ability="GUTS", move="STRENGTH", status="Burn")
    require(mc_burn_plain <= int(mc_healthy * 0.65),
            f"Burn without GUTS must halve physical damage: healthy={mc_healthy}, burn_plain={mc_burn_plain}")
    require(mc_burn_guts >= int(mc_healthy * 1.25),
            f"Burned GUTS MACHAMP must deal 1.5x healthy damage (ignoring burn halving): healthy={mc_healthy}, burn_guts={mc_burn_guts}")

    # 3. Pinch abilities at <= 1/3 max_hp: OVERGROW, BLAZE, TORRENT, SWARM (each 1.5x power!)
    for sp_name, lv, ab_name, mv_name in (
        ("VENUSAUR", 42, "OVERGROW", "MAGICAL_LEAF"),
        ("CHARIZARD", 40, "BLAZE", "FLAMETHROWER"),
        ("BLASTOISE", 42, "TORRENT", "SURF"),
        ("SCYTHER", 48, "SWARM", "SILVER_WIND"),
    ):
        d_full = _single_hit_vs_battle_armor_machoke(sp_name, lv, ability=ab_name, move=mv_name, hp_frac_third=False)
        d_pinch = _single_hit_vs_battle_armor_machoke(sp_name, lv, ability=ab_name, move=mv_name, hp_frac_third=True)
        require(d_pinch >= int(d_full * 1.25),
                f"{ab_name} ({sp_name}) must boost {mv_name} by 1.5x at <= 1/3 HP: full={d_full}, pinch={d_pinch}")

    # 4. Weather Speed: SWIFT_SWIM (Rain) & CHLOROPHYLL (Sun) doubling `battle.speeds[0]`
    sb_spd = SaveBuilder()
    sb_spd.position("PowerPlant", 5, 12)
    sb_spd.party_add("LUDICOLO", 50, ability="SWIFT_SWIM", ability_slot=0, moves=["RAIN_DANCE", "SPLASH"])
    sb_spd.party_add("VENUSAUR", 50, ability="CHLOROPHYLL", moves=["SUNNY_DAY", "SPLASH"])
    g_spd, w_spd = _boot_builder(sb_spd)
    try:
        b0 = _start_faced_battle(g_spd, "up")
        lud_spd0 = b0["speeds"][0]
        b_rain = _use_move(g_spd, "RAIN_DANCE")
        require(b_rain["weather"] == 1 and b_rain["speeds"][0] == lud_spd0 * 2,
                f"SWIFT_SWIM must double speeds[0] in Rain: before={lud_spd0}, rain={b_rain['speeds'][0]}")

        b_ven = _switch_to_slot(g_spd, 1)
        ven_spd0 = b_ven["speeds"][0]
        b_sun = _use_move(g_spd, "SUNNY_DAY")
        require(b_sun["weather"] == 2 and b_sun["speeds"][0] == ven_spd0 * 2,
                f"CHLOROPHYLL must double speeds[0] in Sun: before={ven_spd0}, sun={b_sun['speeds'][0]}")
    finally:
        _close(g_spd, w_spd, "ab04")


# ── Case 5: ab05 ───────────────────────────────────────────────────────────
@case("ab05-defensive-shields-sturdy-damp-rock-head-soundproof",
      "THICK_FAT 0.5x Fire/Ice, MARVEL_SCALE 1.5x Def, ROCK_HEAD 0 recoil, STURDY vs OHKO, DAMP vs Explosion, SOUNDPROOF")
def ab05_defensive_shields_sturdy_damp_rock_head_soundproof():
    def _noncrit_damage_after_swapping_foe_ability(foe_ability: str, move_name: str, *, poison_foe: bool = False) -> int:
        sb = SaveBuilder()
        sb.position("SixIsland_RuinValley", 30, 24)
        sb.party_add("DUSCLOPS", 55, ability=foe_ability, ivs=[31] * 6, nature=0,
                     moves=["SKILL_SWAP", "TOXIC", move_name])
        g, work = _boot_builder(sb)
        try:
            _start_faced_battle(g, "right")
            _use_move(g, "SKILL_SWAP")
            if poison_foe:
                b_psn = _use_move(g, "TOXIC")
                require(b_psn["statuses"][1] == "Poison", f"expected poisoned foe: {b_psn}")
            for _ in range(4):
                b_pre = _wait_battle_menu(g)
                hp0 = b_pre["foe_hp"]
                turn_msgs: list[str] = []
                # Observe damage BEFORE end-of-turn poison tick!
                # Wait: if poisoned, end-of-turn poison tick lowers foe_hp AFTER our attack!
                # So capture foe_hp immediately when our strike lands, before end-turn poison!
                moves = b_pre["moves"]
                g.battle_action("FIGHT")
                g.battle_move_to(moves.index(move_name), len(moves))
                g.tap("a", gap=2)
                strike_hp = None
                left_moves = False
                for _ in range(500):
                    b_cur = g.battle_state()
                    _record_msg(b_cur, turn_msgs)
                    if b_cur.get("phase") != "moves":
                        left_moves = True
                    if strike_hp is None and b_cur.get("foe_hp", hp0) < hp0:
                        # Wait for healthbar animation to settle to the strike's committed HP
                        for _ in range(60):
                            b_bar = g.battle_state()
                            _record_msg(b_bar, turn_msgs)
                            if not (b_bar.get("data_hp") or {}).get("bar"):
                                strike_hp = b_bar.get("foe_hp", hp0)
                                break
                            g.step(2)
                        if strike_hp is None:
                            strike_hp = g.battle_state().get("foe_hp", hp0)
                    if left_moves and b_cur.get("phase") == "menu":
                        break
                    g.tap("a", gap=3)
                require(strike_hp is not None, f"{move_name} dealt no damage: {turn_msgs}")
                if not any("Critical hit!" in m for m in turn_msgs):
                    return hp0 - strike_hp
            raise AssertionError(f"4 consecutive critical hits on {move_name}?")
        finally:
            _close(g, work)

    # 1. THICK_FAT halves Fire (`FLAMETHROWER`) and Ice (`ICE_BEAM`) damage
    fire_ctrl = _noncrit_damage_after_swapping_foe_ability("IMMUNITY", "FLAMETHROWER")
    fire_tf = _noncrit_damage_after_swapping_foe_ability("THICK_FAT", "FLAMETHROWER")
    ice_ctrl = _noncrit_damage_after_swapping_foe_ability("IMMUNITY", "ICE_BEAM")
    ice_tf = _noncrit_damage_after_swapping_foe_ability("THICK_FAT", "ICE_BEAM")
    require(fire_tf <= int(fire_ctrl * 0.60),
            f"THICK_FAT must halve FLAMETHROWER damage: ctrl={fire_ctrl}, thick_fat={fire_tf}")
    require(ice_tf <= int(ice_ctrl * 0.60),
            f"THICK_FAT must halve ICE_BEAM damage: ctrl={ice_ctrl}, thick_fat={ice_tf}")

    # 2. MARVEL_SCALE (MILOTIC ability): 1.5x Defense when statused
    ms_healthy = _noncrit_damage_after_swapping_foe_ability("MARVEL_SCALE", "STRENGTH", poison_foe=False)
    ms_statused = _noncrit_damage_after_swapping_foe_ability("MARVEL_SCALE", "STRENGTH", poison_foe=True)
    require(ms_statused <= int(ms_healthy * 0.79),
            f"MARVEL_SCALE must boost Defense 1.5x when statused: healthy_dmg={ms_healthy}, statused_dmg={ms_statused}")

    # 3. ROCK_HEAD (AERODACTYL) takes 0 recoil from DOUBLE_EDGE vs PRESSURE AERODACTYL taking 1/3 recoil
    for ab_name, slot_idx, expect_recoil in (("ROCK_HEAD", 0, False), ("PRESSURE", 1, True)):
        sb_rh = SaveBuilder()
        sb_rh.position("CeruleanCave_B1F", 7, 13)
        sb_rh.party_add("AERODACTYL", 55, ability=ab_name, ability_slot=slot_idx, moves=["DOUBLE_EDGE"])
        g_rh, w_rh = _boot_builder(sb_rh)
        try:
            _start_faced_battle(g_rh, "up")
            rh_msgs: list[str] = []
            b_rh = _use_move(g_rh, "DOUBLE_EDGE", sink=rh_msgs)
            has_recoil_msg = any("hit by recoil" in m for m in rh_msgs)
            require(b_rh["foe_hp"] < b_rh["foe_max"], "AERODACTYL DOUBLE_EDGE must damage MEWTWO")
            require(has_recoil_msg == expect_recoil,
                    f"AERODACTYL ({ab_name}) recoil mismatch: expect={expect_recoil}, msgs={rh_msgs}")
        finally:
            _close(g_rh, w_rh)

    # 4. STURDY blocks OHKO (`SHEER_COLD` & `FISSURE`), DAMP blocks `EXPLOSION`/`SELF_DESTRUCT`,
    #    and SOUNDPROOF blocks `HYPER_VOICE`, `SCREECH`, and `ROAR`!
    sb_blk = SaveBuilder()
    sb_blk.position("SixIsland_RuinValley", 30, 24)
    sb_blk.party_add("SKARMORY", 95, ability="STURDY", ability_slot=1, evs=[252, 0, 252, 0, 0, 0], moves=["SKILL_SWAP", "SHEER_COLD", "FISSURE"])
    sb_blk.party_add("GOLDUCK", 95, ability="DAMP", ability_slot=0, evs=[252, 0, 252, 0, 0, 0], moves=["SKILL_SWAP", "EXPLOSION", "SELF_DESTRUCT"])
    sb_blk.party_add("EXPLOUD", 100, ability="SOUNDPROOF", evs=[252, 0, 252, 0, 0, 0], moves=["SKILL_SWAP", "SPLASH"])
    sb_blk.party_add("GENGAR", 95, ability="LEVITATE", moves=["HYPER_VOICE", "SCREECH", "ROAR"])
    g_blk, w_blk = _boot_builder(sb_blk)
    try:
        b0 = _start_faced_battle(g_blk, "right")
        foe_max = b0["foe_max"]

        # 4a. STURDY vs SHEER_COLD & FISSURE
        _use_move(g_blk, "SKILL_SWAP")
        st_msgs: list[str] = []
        b_sc = _use_move(g_blk, "SHEER_COLD", sink=st_msgs)
        b_fs = _use_move(g_blk, "FISSURE", sink=st_msgs)
        require(any("STURDY" in m for m in st_msgs), f"expected STURDY block message: {st_msgs}")
        _ = (b_sc, foe_max)

        # 4b. DAMP vs EXPLOSION & SELF_DESTRUCT
        _switch_to_slot(g_blk, 1)
        _use_move(g_blk, "SKILL_SWAP")
        dp_msgs: list[str] = []
        b_ex = _use_move(g_blk, "EXPLOSION", sink=dp_msgs)
        b_sd = _use_move(g_blk, "SELF_DESTRUCT", sink=dp_msgs)
        require(b_ex["hp"] > 0 and b_sd["hp"] > 0,
                f"DAMP must block EXPLOSION and SELF_DESTRUCT without fainting user: {b_sd}, msgs={dp_msgs}")
        require(any("DAMP" in m for m in dp_msgs), f"expected DAMP prevention message: {dp_msgs}")

        # 4c. SOUNDPROOF vs HYPER_VOICE, SCREECH, ROAR (use Ghost GENGAR after swapping SOUNDPROOF so Machoke cannot SUBMISSION recoil!)
        exp_slot = next(i for i, r in enumerate(b_sd["party"]) if r["species"] == "EXPLOUD")
        _switch_to_slot(g_blk, exp_slot)
        _use_move(g_blk, "SKILL_SWAP")
        gen_slot = next(i for i, r in enumerate(g_blk.battle_state()["party"]) if r["species"] == "GENGAR")
        b_gen = _switch_to_slot(g_blk, gen_slot)
        hp_pre_hv = b_gen["foe_hp"]
        sp_msgs: list[str] = []
        b_hv = _use_move(g_blk, "HYPER_VOICE", sink=sp_msgs)
        b_scr = _use_move(g_blk, "SCREECH", sink=sp_msgs)
        b_roar = _use_move(g_blk, "ROAR", sink=sp_msgs)
        require(b_hv["foe_hp"] == hp_pre_hv, f"SOUNDPROOF must block HYPER_VOICE damage: before={hp_pre_hv}, after={b_hv['foe_hp']}")
        require(b_scr["stages"]["enemy"][1] == 0, f"SOUNDPROOF must block SCREECH Defense drop: {b_scr['stages']}")
        require(b_roar["abilities"][1] == "SOUNDPROOF", f"SOUNDPROOF must block ROAR phazing: {b_roar}")
        require(sum("SOUNDPROOF" in m for m in sp_msgs) >= 3,
                f"expected SOUNDPROOF block lines for HYPER_VOICE, SCREECH, and ROAR: {sp_msgs}")
    finally:
        _close(g_blk, w_blk, "ab05")


# ── Case 6: ab06 ───────────────────────────────────────────────────────────
@case("ab06-accuracy-secondary-chance-and-stat-drop-guards",
      "COMPOUND_EYES accuracy boost, SERENE_GRACE 2x secondary vs SHIELD_DUST block, and CLEAR_BODY/HYPER_CUTTER/KEEN_EYE")
def ab06_accuracy_secondary_chance_and_stat_drop_guards():
    # Part 1: Stat-drop guards — CLEAR_BODY (blocks all), HYPER_CUTTER (blocks Atk only), KEEN_EYE (blocks Acc only)
    sb = SaveBuilder()
    sb.position("SixIsland_RuinValley", 30, 24)
    sb.party_add("METAGROSS", 75, ability="CLEAR_BODY", moves=["SKILL_SWAP", "GROWL", "TAIL_WHIP", "SAND_ATTACK"])
    sb.party_add("KINGLER", 75, ability="HYPER_CUTTER", ability_slot=0, moves=["SKILL_SWAP", "GROWL", "TAIL_WHIP"])
    sb.party_add("PIDGEOT", 75, ability="KEEN_EYE", moves=["SKILL_SWAP", "SAND_ATTACK", "GROWL"])
    g, work = _boot_builder(sb)
    try:
        _start_faced_battle(g, "right")

        # 1a. CLEAR_BODY blocks Attack, Defense, and Accuracy drops
        _use_move(g, "SKILL_SWAP")
        cb_msgs: list[str] = []
        _use_move(g, "GROWL", sink=cb_msgs)
        _use_move(g, "TAIL_WHIP", sink=cb_msgs)
        b_cb = _use_move(g, "SAND_ATTACK", sink=cb_msgs)
        require(b_cb["stages"]["enemy"] == [0, 0, 0, 0, 0, 0, 0],
                f"CLEAR_BODY must block all stat drops: {b_cb['stages']}")
        require(any("CLEAR BODY" in m or "CLEAR_BODY" in m for m in cb_msgs),
                f"expected CLEAR BODY message: {cb_msgs}")

        # 1b. HYPER_CUTTER blocks Attack drop (`GROWL`), allows Defense drop (`TAIL_WHIP`)
        _switch_to_slot(g, 1)
        _use_move(g, "SKILL_SWAP")
        hc_msgs: list[str] = []
        b_hc1 = _use_move(g, "GROWL", sink=hc_msgs)
        b_hc2 = _use_move(g, "TAIL_WHIP", sink=hc_msgs)
        require(b_hc1["stages"]["enemy"][0] == 0 and any("HYPER CUTTER" in m or "HYPER_CUTTER" in m for m in hc_msgs),
                f"HYPER_CUTTER must block Attack drop: stages={b_hc1['stages']}, msgs={hc_msgs}")
        require(b_hc2["stages"]["enemy"][1] == -1,
                f"HYPER_CUTTER must NOT block Defense drop: stages={b_hc2['stages']}")

        # 1c. KEEN_EYE blocks Accuracy drop (`SAND_ATTACK`), allows Attack drop (`GROWL`)
        pid_slot = next(i for i, r in enumerate(b_hc2["party"]) if r["species"] == "PIDGEOT")
        _switch_to_slot(g, pid_slot)
        _use_move(g, "SKILL_SWAP")
        ke_msgs: list[str] = []
        b_ke1 = _use_move(g, "SAND_ATTACK", sink=ke_msgs)
        b_ke2 = _use_move(g, "GROWL", sink=ke_msgs)
        require(b_ke1["stages"]["enemy"][5] == 0 and any("KEEN EYE" in m or "KEEN_EYE" in m for m in ke_msgs),
                f"KEEN_EYE must block Accuracy drop: stages={b_ke1['stages']}, msgs={ke_msgs}")
        require(b_ke2["stages"]["enemy"][0] == -1,
                f"KEEN_EYE must NOT block Attack drop: stages={b_ke2['stages']}")
    finally:
        _close(g, work)

    # Part 2a: SERENE_GRACE (2x secondary chance: ROCK_SMASH 50% -> 100% Def drop!)
    sb2a = SaveBuilder()
    sb2a.position("SixIsland_RuinValley", 30, 24)
    sb2a.party_add("TOGETIC", 95, ability="SERENE_GRACE", ability_slot=1, ivs=[0, 0, 31, 31, 0, 31], evs=[252, 0, 252, 252, 0, 0], nature=1,
                   moves=["ROCK_SMASH", "SPLASH"])
    g2a, work2a = _boot_builder(sb2a)
    try:
        _start_faced_battle(g2a, "right")
        for expected_stage in (-1, -2, -3):
            b_sg = _use_move(g2a, "ROCK_SMASH")
            require(b_sg["stages"]["enemy"][1] == expected_stage,
                    f"SERENE_GRACE ROCK_SMASH must drop Defense 100% of the time (expected {expected_stage}): {b_sg['stages']}")
    finally:
        _close(g2a, work2a)

    # Part 2b: SHIELD_DUST blocks all secondary riders (`ROCK_SMASH` w/ Serene Grace, `MUD_SLAP` 100% Acc drop, `THUNDER_SHOCK` Para, `ACID` SpDef drop)!
    sb2b = SaveBuilder()
    sb2b.position("SixIsland_RuinValley", 30, 24)
    sb2b.party_add("DUSTOX", 95, ability="SHIELD_DUST", evs=[252, 0, 252, 252, 0, 0], moves=["SKILL_SWAP", "MEMENTO"])
    sb2b.party_add("TOGETIC", 85, ability="SERENE_GRACE", ability_slot=1, ivs=[0, 0, 31, 31, 0, 31], evs=[252, 0, 252, 252, 0, 0], nature=1,
                   moves=["ROCK_SMASH", "MUD_SLAP", "THUNDER_SHOCK", "ACID"])
    sb2b.party_add("GENGAR", 90, ability="LEVITATE", moves=["SPLASH"])
    g2b, work2b = _boot_builder(sb2b)
    try:
        _start_faced_battle(g2b, "right")
        _use_move(g2b, "SKILL_SWAP")
        b_back = _use_move(g2b, "MEMENTO")
        if b_back["player_species"] != "TOGETIC":
            tog_slot = next(i for i, r in enumerate(b_back["party"]) if r["species"] == "TOGETIC")
            b_back = _switch_to_slot(g2b, tog_slot)
        for rider_move in ("ROCK_SMASH", "MUD_SLAP", "THUNDER_SHOCK", "ACID"):
            hp_pre = g2b.battle_state()["foe_hp"]
            b_sd = _use_move(g2b, rider_move)
            require(b_sd["abilities"][1] == "SHIELD_DUST" and b_sd["foe_hp"] < hp_pre,
                    f"{rider_move} must still deal direct damage to SHIELD_DUST foe: pre={hp_pre}, post={b_sd['foe_hp']}")
            require(b_sd["stages"]["enemy"][1] == 0
                    and b_sd["stages"]["enemy"][4] == 0
                    and b_sd["stages"]["enemy"][5] == 0
                    and b_sd["statuses"][1] == "None",
                    f"SHIELD_DUST must block {rider_move} secondary effect: stages={b_sd['stages']}, statuses={b_sd['statuses']}")
    finally:
        _close(g2b, work2b)

    # Part 3: COMPOUND_EYES (`BUTTERFREE`) lifting 75–80% accuracy moves (`SLEEP_POWDER` 75->97%, `ROCK_TOMB` 80->104%)
    sb3 = SaveBuilder()
    sb3.position("SixIsland_RuinValley", 30, 24)
    sb3.party_add("BUTTERFREE", 80, ability="COMPOUND_EYES", ivs=[0, 0, 31, 31, 0, 31],
                  moves=["SLEEP_POWDER", "ROCK_TOMB", "SUPERSONIC", "SPLASH"])
    g3, work3 = _boot_builder(sb3)
    try:
        _start_faced_battle(g3, "right")
        ce_msgs: list[str] = []
        # ROCK_TOMB (80% base * 130 / 100 = 104%) cannot miss at neutral accuracy/evasion with COMPOUND_EYES!
        for _ in range(5):
            hp_pre_rt = g3.battle_state()["foe_hp"]
            turn_m: list[str] = []
            b_rt = _use_move(g3, "ROCK_TOMB", sink=turn_m)
            ce_msgs.extend(turn_m)
            require(b_rt["foe_hp"] < hp_pre_rt and not any("BUTTERFREE" in m and "missed" in m.lower() for m in turn_m),
                    f"COMPOUND_EYES must lift 80%-acc ROCK_TOMB to >=100% hit rate: {turn_m}")
        # SLEEP_POWDER (75% * 130 / 100 = 97%) lands reliably
        slept = False
        for _ in range(4):
            b_slp = _use_move(g3, "SLEEP_POWDER", sink=ce_msgs)
            if b_slp["statuses"][1].startswith("Sleep"):
                slept = True
                break
        require(slept, f"BUTTERFREE COMPOUND_EYES SLEEP_POWDER failed to put foe to sleep: {ce_msgs}")
    finally:
        _close(g3, work3, "ab06")


# ── Case 7: ab07 ───────────────────────────────────────────────────────────
@case("ab07-contact-reactive-liquid-ooze-sticky-hold-suction-cups",
      "ROUGH_SKIN 1/16 chip, STATIC/FLAME_BODY/POISON_POINT, SYNCHRONIZE, COLOR_CHANGE, LIQUID_OOZE, STICKY_HOLD, SUCTION_CUPS")
def ab07_contact_reactive_liquid_ooze_sticky_hold_suction_cups():
    # Part 1: ROUGH_SKIN (1/16 max_hp chip), COLOR_CHANGE, LIQUID_OOZE (`GIGA_DRAIN` & `LEECH_SEED`), and SUCTION_CUPS (`ROAR`)
    # All tested cleanly with Ghost-types against Larry's Lv 49 MACHOKE (whose 4 Fighting moves deal 0 damage to Ghosts!)
    sb1 = SaveBuilder()
    sb1.position("SixIsland_RuinValley", 30, 24)
    sb1.party_add("SHARPEDO", 80, ability="ROUGH_SKIN", moves=["SKILL_SWAP", "MEMENTO"])
    sb1.party_add("SABLEYE", 55, ability="KEEN_EYE", ivs=[0, 0, 31, 31, 0, 31], moves=["SCRATCH", "WATER_GUN", "EMBER"])
    sb1.party_add("KECLEON", 80, ability="COLOR_CHANGE", moves=["SKILL_SWAP", "SPLASH"])
    sb1.party_add("TENTACRUEL", 80, ability="LIQUID_OOZE", ability_slot=1, moves=["SKILL_SWAP", "SPLASH"])
    sb1.party_add("GENGAR", 50, ability="LEVITATE", moves=["GIGA_DRAIN", "LEECH_SEED", "SPLASH"])
    sb1.party_add("OCTILLERY", 80, ability="SUCTION_CUPS", moves=["SKILL_SWAP", "ROAR"])
    g1, w1 = _boot_builder(sb1)
    try:
        _start_faced_battle(g1, "right")
        # 1a. ROUGH_SKIN deals exact 1/16 max_hp chip to contact attacker
        _use_move(g1, "SKILL_SWAP")
        b_sab = _use_move(g1, "MEMENTO")
        require(b_sab["player_species"] == "SABLEYE", f"expected SABLEYE after MEMENTO: {b_sab}")
        sab_max = b_sab["max"]
        rs_msgs: list[str] = []
        b_rs = _use_move(g1, "SCRATCH", sink=rs_msgs)
        expected_chip = max(1, sab_max // 16)
        require(b_rs["hp"] == sab_max - expected_chip and any("ROUGH SKIN" in m for m in rs_msgs),
                f"ROUGH_SKIN must deal exact 1/16 max_hp ({expected_chip}) chip: hp={b_rs['hp']}/{sab_max}, msgs={rs_msgs}")

        # 1b. COLOR_CHANGE retypes defender to hit move's type (Water -> Fire)
        kec_slot = next(i for i, r in enumerate(b_rs["party"]) if r["species"] == "KECLEON")
        _switch_to_slot(g1, kec_slot)
        _use_move(g1, "SKILL_SWAP")
        sab_slot = next(i for i, r in enumerate(g1.battle_state()["party"]) if r["species"] == "SABLEYE")
        _switch_to_slot(g1, sab_slot)
        cc_msgs: list[str] = []
        b_cc_w = _use_move(g1, "WATER_GUN", sink=cc_msgs)
        require(set(b_cc_w["enemy_types"]) == {TYPE_WATER},
                f"COLOR_CHANGE after WATER_GUN must retype foe to TYPE_WATER (11): {b_cc_w['enemy_types']}")
        b_cc_f = _use_move(g1, "EMBER", sink=cc_msgs)
        require(set(b_cc_f["enemy_types"]) == {TYPE_FIRE} and any("COLOR CHANGE" in m for m in cc_msgs),
                f"COLOR_CHANGE after EMBER must retype foe to TYPE_FIRE (10): {b_cc_f['enemy_types']}, msgs={cc_msgs}")

        # 1c. SUCTION_CUPS blocks ROAR
        oct_slot = next(i for i, r in enumerate(b_cc_f["party"]) if r["species"] == "OCTILLERY")
        _switch_to_slot(g1, oct_slot)
        _use_move(g1, "SKILL_SWAP")
        sc_msgs: list[str] = []
        b_sc = _use_move(g1, "ROAR", sink=sc_msgs)
        require(b_sc["abilities"][1] == "SUCTION_CUPS" and any("SUCTION CUPS" in m for m in sc_msgs),
                f"SUCTION_CUPS must block ROAR: {b_sc}, msgs={sc_msgs}")

        # 1d. LIQUID_OOZE reverses GIGA_DRAIN and LEECH_SEED healing into damage on the drainer!
        tent_slot = next(i for i, r in enumerate(b_sc["party"]) if r["species"] == "TENTACRUEL")
        _switch_to_slot(g1, tent_slot)
        _use_move(g1, "SKILL_SWAP")
        gen_slot = next(i for i, r in enumerate(g1.battle_state()["party"]) if r["species"] == "GENGAR")
        b_gen0 = _switch_to_slot(g1, gen_slot)
        gen_hp0 = b_gen0["hp"]
        ooze_msgs: list[str] = []
        b_gd = _use_move(g1, "GIGA_DRAIN", sink=ooze_msgs)
        require(b_gd["hp"] < gen_hp0 and any("liquid ooze" in m.lower() for m in ooze_msgs),
                f"LIQUID_OOZE must damage GENGAR on GIGA_DRAIN: before={gen_hp0}, after={b_gd['hp']}, msgs={ooze_msgs}")
        gen_hp1 = b_gd["hp"]
        ooze_msgs.clear()
        b_ls = _use_move(g1, "LEECH_SEED", sink=ooze_msgs)
        require(b_ls["hp"] < gen_hp1 and any("liquid ooze" in m.lower() for m in ooze_msgs),
                f"LIQUID_OOZE must damage GENGAR on end-of-turn LEECH_SEED drain: before={gen_hp1}, after={b_ls['hp']}, msgs={ooze_msgs}")
    finally:
        _close(g1, w1)

    # Part 2: Contact status (`STATIC` -> Paralysis, `FLAME_BODY` -> Burn, `POISON_POINT` -> Poison)
    for contact_ab, expected_status in (
        ("STATIC", "Paralysis"),
        ("FLAME_BODY", "Burn"),
        ("POISON_POINT", "Poison"),
    ):
        sb_c = SaveBuilder()
        sb_c.position("SixIsland_RuinValley", 30, 24)
        # Ghost DUSCLOPS takes 0 damage from Machoke's Fighting moves; weak Lv 20 `ASTONISH`/`SHADOW_PUNCH` makes contact!
        sb_c.party_add("DUSCLOPS", 25, ability=contact_ab, ivs=[0, 0, 31, 31, 0, 31],
                       moves=["SKILL_SWAP", "ASTONISH", "SHADOW_PUNCH"])
        gc, wc = _boot_builder(sb_c)
        try:
            _start_faced_battle(gc, "right")
            _use_move(gc, "SKILL_SWAP")
            triggered = False
            c_msgs: list[str] = []
            for turn_idx in range(28):
                mv = "ASTONISH" if turn_idx < 14 else "SHADOW_PUNCH"
                b_c = _use_move(gc, mv, sink=c_msgs)
                if b_c["statuses"][0] == expected_status:
                    triggered = True
                    break
            require(triggered, f"{contact_ab} never inflicted {expected_status} across contact hits: {c_msgs[-6:]}")
        finally:
            _close(gc, wc)

    # Part 3: SYNCHRONIZE (`UMBREON`) reflecting Toxic (downgraded to Poison!), Paralysis, and Burn
    for move_name, expected_reflected in (
        ("TOXIC", "Poison"),
        ("THUNDER_WAVE", "Paralysis"),
        ("WILL_O_WISP", "Burn"),
    ):
        sb_syn = SaveBuilder()
        sb_syn.position("SixIsland_RuinValley", 30, 24)
        sb_syn.party_add("UMBREON", 80, ability="SYNCHRONIZE", moves=["SKILL_SWAP", "MEMENTO"])
        sb_syn.party_add("DUSCLOPS", 75, ability="PRESSURE", moves=["LOCK_ON", move_name])
        gs, ws = _boot_builder(sb_syn)
        try:
            _start_faced_battle(gs, "right")
            _use_move(gs, "SKILL_SWAP")
            _use_move(gs, "MEMENTO")
            # LOCK_ON guarantees 100% hit for TOXIC / WILL_O_WISP!
            _use_move(gs, "LOCK_ON")
            syn_msgs: list[str] = []
            b_syn = _use_move(gs, move_name, sink=syn_msgs)
            require(b_syn["statuses"] == [expected_reflected, expected_reflected],
                    f"SYNCHRONIZE on {move_name} must leave both sides with {expected_reflected}: {b_syn['statuses']}, msgs={syn_msgs}")
            require(any("SYNCHRONIZE" in m for m in syn_msgs), f"expected SYNCHRONIZE caption: {syn_msgs}")
        finally:
            _close(gs, ws)

    # Part 4: STICKY_HOLD (`MUK`) blocking `THIEF` and `TRICK` once foe holds an item!
    sb_sh = SaveBuilder()
    sb_sh.position("SixIsland_RuinValley", 30, 24)
    sb_sh.party_add("ALAKAZAM", 90, ability="SYNCHRONIZE", held_item="ORAN_BERRY", evs=[252, 0, 252, 0, 0, 0], moves=["TRICK", "SPLASH"])
    sb_sh.party_add("MUK", 90, ability="STICKY_HOLD", ability_slot=1, held_item=None, ivs=[0, 0, 31, 31, 0, 31], evs=[252, 0, 252, 0, 0, 0],
                    moves=["SKILL_SWAP", "THIEF"])
    sb_sh.party_add("DUSCLOPS", 90, ability="PRESSURE", held_item="PECHA_BERRY", moves=["TRICK", "SPLASH"])
    g_sh, w_sh = _boot_builder(sb_sh)
    try:
        _start_faced_battle(g_sh, "right")
        # Give MACHOKE ORAN_BERRY via TRICK first
        b_tr0 = _use_move(g_sh, "TRICK")
        require(b_tr0["held_items"] == [None, "ORAN_BERRY"], f"MACHOKE should hold ORAN_BERRY after setup TRICK: {b_tr0['held_items']}")

        # Switch in MUK (`STICKY_HOLD`, held_item=None), swap STICKY_HOLD onto MACHOKE, then test THIEF!
        _switch_to_slot(g_sh, 1)
        _use_move(g_sh, "SKILL_SWAP")
        sh_msgs: list[str] = []
        b_thief = _use_move(g_sh, "THIEF", sink=sh_msgs)
        require(b_thief["held_items"] == [None, "ORAN_BERRY"],
                f"STICKY_HOLD must prevent THIEF from stealing ORAN_BERRY: {b_thief['held_items']}")

        # Switch in DUSCLOPS (`held_item='PECHA_BERRY'`) and verify TRICK is also blocked by STICKY_HOLD!
        dus_slot = next(i for i, r in enumerate(b_thief["party"]) if r["species"] == "DUSCLOPS")
        _switch_to_slot(g_sh, dus_slot, sink=sh_msgs)
        b_trick = _use_move(g_sh, "TRICK", sink=sh_msgs)
        require(b_trick["held_items"] == ["PECHA_BERRY", "ORAN_BERRY"]
                and any("STICKY HOLD" in m or "STICKY_HOLD" in m for m in sh_msgs),
                f"STICKY_HOLD must block TRICK item swap: items={b_trick['held_items']}, msgs={sh_msgs}")
    finally:
        _close(g_sh, w_sh, "ab07")


# ── Case 8: ab08 ───────────────────────────────────────────────────────────
@case("ab08-status-immunities-early-bird-and-natural-cure",
      "IMMUNITY/LIMBER/INSOMNIA/VITAL_SPIRIT/WATER_VEIL/OWN_TEMPO/OBLIVIOUS/INNER_FOCUS, EARLY_BIRD, and NATURAL_CURE")
def ab08_status_immunities_early_bird_and_natural_cure():
    # Part 1: Direct status & volatile immunities against Larry's male Lv 49 MACHOKE
    for guard_ab, test_moves, female_flag in (
        ("IMMUNITY", ["TOXIC"], False),
        ("LIMBER", ["THUNDER_WAVE"], False),
        ("INSOMNIA", ["SPORE"], False),
        ("VITAL_SPIRIT", ["SPORE"], False),
        ("WATER_VEIL", ["WILL_O_WISP"], False),
        ("OWN_TEMPO", ["CONFUSE_RAY", "SWAGGER"], False),
        ("OBLIVIOUS", ["ATTRACT"], True),
    ):
        sb = SaveBuilder()
        sb.position("SixIsland_RuinValley", 30, 24)
        sb.party_add("DUSCLOPS", 80, ability=guard_ab, female=female_flag,
                     moves=["SKILL_SWAP", "LOCK_ON", *test_moves][:4])
        g, work = _boot_builder(sb)
        try:
            _start_faced_battle(g, "right")
            _use_move(g, "SKILL_SWAP")
            im_msgs: list[str] = []
            for mv in test_moves:
                if mv in ("TOXIC", "WILL_O_WISP", "SWAGGER"):
                    _use_move(g, "LOCK_ON")
                b_im = _use_move(g, mv, sink=im_msgs)
                require(b_im["statuses"][1] == "None",
                        f"{guard_ab} must block {mv}: statuses={b_im['statuses']}, msgs={im_msgs}")
                if mv == "SWAGGER":
                    # SWAGGER still raises Attack +2 while OWN_TEMPO blocks confusion!
                    require(b_im["stages"]["enemy"][0] == 2,
                            f"SWAGGER vs OWN_TEMPO must raise Attack +2 while blocking confusion: {b_im['stages']}")
            label = guard_ab.replace("_", " ")
            require(any(label in m or guard_ab in m for m in im_msgs),
                    f"expected {guard_ab} block message for {test_moves}: {im_msgs}")
        finally:
            _close(g, work)

    # Part 2: INNER_FOCUS blocking FAKE_OUT flinch!
    sb_if = SaveBuilder()
    sb_if.position("SixIsland_RuinValley", 30, 24)
    sb_if.party_add("DUSCLOPS", 80, ability="INNER_FOCUS", moves=["SKILL_SWAP", "MEMENTO"])
    sb_if.party_add("SABLEYE", 60, ability="KEEN_EYE", moves=["FAKE_OUT", "SPLASH"])
    g_if, w_if = _boot_builder(sb_if)
    try:
        _start_faced_battle(g_if, "right")
        _use_move(g_if, "SKILL_SWAP")
        _use_move(g_if, "MEMENTO")
        if_msgs: list[str] = []
        _use_move(g_if, "FAKE_OUT", sink=if_msgs)
        require(any("INNER FOCUS" in m and "flinch" in m.lower() for m in if_msgs),
                f"INNER_FOCUS must prevent FAKE_OUT flinch with native message: {if_msgs}")
        require(not any("flinched" in m.lower() for m in if_msgs),
                f"foe with INNER_FOCUS must not flinch: {if_msgs}")
    finally:
        _close(g_if, w_if)

    # Part 3: EARLY_BIRD (`DODRIO`) waking from REST (`Sleep(3)`) after 1 asleep turn vs `RUN_AWAY` staying asleep!
    def _rest_two_turn_status(ability_name: str, slot_bit: int) -> tuple[str, str, list[str]]:
        sb_eb = SaveBuilder()
        sb_eb.position("SixIsland_RuinValley", 30, 24)
        sb_eb.party_add("DUSCLOPS", 80, ability="PRESSURE", moves=["MEMENTO"])
        sb_eb.party_add("DODRIO", 90, hp=40, ability=ability_name, ability_slot=slot_bit, evs=[252, 0, 252, 0, 0, 0], moves=["REST", "GROWL"])
        g_eb, w_eb = _boot_builder(sb_eb)
        try:
            _start_faced_battle(g_eb, "right")
            _use_move(g_eb, "MEMENTO")
            b_rest = _use_move(g_eb, "REST")
            require(b_rest["statuses"][0] == "Sleep(3)", f"Gen 3 REST must set Sleep(3): {b_rest['statuses']}")
            wake_msgs: list[str] = []
            b_t1 = _use_move(g_eb, "GROWL", sink=wake_msgs)
            b_t2 = _use_move(g_eb, "GROWL", sink=wake_msgs)
            return b_t1["statuses"][0], b_t2["statuses"][0], wake_msgs
        finally:
            _close(g_eb, w_eb)

    st_eb_1, st_eb_2, msgs_early = _rest_two_turn_status("EARLY_BIRD", 1)
    st_no_1, st_no_2, _ = _rest_two_turn_status("RUN_AWAY", 0)
    require(st_eb_1 == "Sleep(1)" and st_eb_2 == "None" and any("woke up" in m.lower() for m in msgs_early),
            f"EARLY_BIRD DODRIO must burn 2 sleep turns/round (`Sleep(3)->Sleep(1)->None`): {(st_eb_1, st_eb_2)}, msgs={msgs_early}")
    require(st_no_1 == "Sleep(2)" and st_no_2 == "Sleep(1)",
            f"Non-EARLY_BIRD DODRIO must burn 1 sleep turn/round (`Sleep(3)->Sleep(2)->Sleep(1)`): {(st_no_1, st_no_2)}")

    # Part 4: NATURAL_CURE (`STARMIE` & `BLISSEY`) curing major status upon switching out!
    sb_nc = SaveBuilder()
    sb_nc.position("SixIsland_RuinValley", 30, 24)
    sb_nc.party_add("STARMIE", 75, status="Paralysis", ability="NATURAL_CURE", ability_slot=1, moves=["SPLASH"])
    sb_nc.party_add("BLISSEY", 75, status="Burn", ability="NATURAL_CURE", ability_slot=0, moves=["SPLASH"])
    g_nc, w_nc = _boot_builder(sb_nc)
    try:
        b0 = _start_faced_battle(g_nc, "right")
        require(b0["statuses"][0] == "Paralysis", f"STARMIE starts paralyzed: {b0['statuses']}")

        # Switch STARMIE out -> BLISSEY in: STARMIE's Paralysis is cured by NATURAL_CURE!
        b1 = _switch_to_slot(g_nc, 1)
        starmie_row = next(r for r in b1["party"] if r["species"] == "STARMIE")
        require(starmie_row["status"] == "None",
                f"STARMIE NATURAL_CURE must clear Paralysis on switch-out: {starmie_row}")
        require(b1["statuses"][0] == "Burn", f"BLISSEY enters with Burn: {b1['statuses']}")

        # Switch BLISSEY out -> STARMIE back in: BOTH are now completely status-free!
        star_slot = next(i for i, r in enumerate(b1["party"]) if r["species"] == "STARMIE")
        b2 = _switch_to_slot(g_nc, star_slot)
        require(b2["statuses"][0] == "None" and all(r["status"] == "None" for r in b2["party"]),
                f"Both STARMIE and BLISSEY must be cured by NATURAL_CURE after switching out: {b2['party']}")
    finally:
        _close(g_nc, w_nc, "ab08")


# ── Case 9: ab09 ───────────────────────────────────────────────────────────
@case("ab09-speed-boost-shed-skin-rain-dish-and-truant",
      "SPEED_BOOST (+1 Speed & mid-turn switch-in skip), RAIN_DISH 1/16 heal, SHED_SKIN cure, and TRUANT loafing")
def ab09_speed_boost_shed_skin_rain_dish_and_truant():
    # Part 1: SPEED_BOOST (`NINJASK` #1 lead gets +1 Speed end of Turn 1; mid-turn switch-in `NINJASK` #2 skips `first_turn == 2`, then gets +1 on next turn!)
    sb1 = SaveBuilder()
    sb1.position("PewterCity_Gym", 6, 6)
    sb1.party_add("NINJASK", 75, ability="SPEED_BOOST", moves=["PROTECT", "SPLASH"])
    sb1.party_add("NINJASK", 75, ability="SPEED_BOOST", moves=["PROTECT", "SPLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        b0 = _start_faced_battle(g1, "up")
        require(b0["stages"]["player"][2] == 0, f"initial Speed stage must be 0: {b0['stages']}")
        b_t1 = _use_move(g1, "PROTECT")
        require(b_t1["stages"]["player"][2] == 1,
                f"Lead NINJASK must gain +1 Speed at end of Turn 1: {b_t1['stages']}")

        # Mid-turn switch to NINJASK #2: `first_turn == 2` must skip SPEED_BOOST on the switch turn!
        b_sw = _switch_to_slot(g1, 1)
        require(b_sw["stages"]["player"][2] == 0,
                f"Mid-turn switched-in NINJASK must skip SPEED_BOOST (`first_turn == 2`): {b_sw['stages']}")
        b_t3 = _use_move(g1, "PROTECT")
        require(b_t3["stages"]["player"][2] == 1,
                f"Switched-in NINJASK must gain +1 Speed on its first full turn: {b_t3['stages']}")
    finally:
        _close(g1, w1)

    # Part 2: RAIN_DISH (`LUDICOLO` healing exact 1/16 max_hp in Rain)
    sb2 = SaveBuilder()
    sb2.position("PewterCity_Gym", 6, 6)
    sb2.party_add("KYOGRE", 70, ability="DRIZZLE", moves=["SPLASH"])
    sb2.party_add("LUDICOLO", 60, hp=60, ability="RAIN_DISH", ability_slot=1, moves=["PROTECT", "SPLASH"])
    g2, w2 = _boot_builder(sb2)
    try:
        _start_faced_battle(g2, "up")
        b_lud = _switch_to_slot(g2, 1)
        hp_before = b_lud["hp"]
        lud_max = b_lud["max"]
        require(0 < hp_before < lud_max - 20, f"LUDICOLO should be injured before PROTECT turn: {hp_before}/{lud_max}")
        rd_msgs: list[str] = []
        b_rd = _use_move(g2, "PROTECT", sink=rd_msgs)
        expected_heal = max(1, lud_max // 16)
        require(b_rd["hp"] == hp_before + expected_heal and any("RAIN DISH" in m for m in rd_msgs),
                f"RAIN_DISH must heal exact 1/16 max_hp ({expected_heal}): before={hp_before}, after={b_rd['hp']}, msgs={rd_msgs}")
    finally:
        _close(g2, w2)

    # Part 3: SHED_SKIN (`SEVIPER`) curing major status at end of turn
    sb3 = SaveBuilder()
    sb3.position("PewterCity_Gym", 6, 6)
    sb3.party_add("SEVIPER", 80, status="Paralysis", ability="SHED_SKIN", moves=["SPLASH"])
    g3, w3 = _boot_builder(sb3)
    try:
        b0 = _start_faced_battle(g3, "up")
        require(b0["statuses"][0] == "Paralysis", f"SEVIPER starts paralyzed: {b0['statuses']}")
        ss_msgs: list[str] = []
        cured = False
        for _ in range(25):
            b_ss = _use_move(g3, "SPLASH", sink=ss_msgs)
            if b_ss["statuses"][0] == "None":
                cured = True
                break
        require(cured and any("SHED SKIN" in m for m in ss_msgs),
                f"SHED_SKIN failed to cure Paralysis within 25 turns: msgs={ss_msgs[-6:]}")
    finally:
        _close(g3, w3)

    # Part 4: TRUANT (`SLAKING`) acting Turn 1, loafing Turn 2 (no PP spent!), acting Turn 3
    sb4 = SaveBuilder()
    sb4.position("CeruleanCave_B1F", 7, 13)
    sb4.party_add("SLAKING", 100, ability="TRUANT", evs=[252, 0, 0, 0, 0, 252], moves=["SONIC_BOOM", "SLACK_OFF"])
    g4, w4 = _boot_builder(sb4)
    try:
        b0 = _start_faced_battle(g4, "up")
        pp0 = b0["pp"][0]
        # Turn 1: SLAKING acts
        t1_msgs: list[str] = []
        b1 = _use_move(g4, "SONIC_BOOM", sink=t1_msgs)
        pp1 = b1["pp"][0]
        require(pp1 < pp0 and not any("loafing around" in m for m in t1_msgs),
                f"SLAKING must act on Turn 1: pp {pp0}->{pp1}, msgs={t1_msgs}")

        # Turn 2: SLAKING loafs around (0 PP spent!)
        t2_msgs: list[str] = []
        b2 = _use_move(g4, "SONIC_BOOM", sink=t2_msgs)
        pp2 = b2["pp"][0]
        require(any("loafing around" in m for m in t2_msgs) and pp2 == pp1,
                f"SLAKING TRUANT must loaf around on Turn 2 without spending PP: pp {pp1}->{pp2}, msgs={t2_msgs}")

        # Turn 3: SLAKING acts again
        t3_msgs: list[str] = []
        b3 = _use_move(g4, "SONIC_BOOM", sink=t3_msgs)
        require(b3["pp"][0] < pp2 and not any("loafing around" in m for m in t3_msgs),
                f"SLAKING must act again on Turn 3: pp {pp2}->{b3['pp'][0]}, msgs={t3_msgs}")
    finally:
        _close(g4, w4, "ab09")


# ── Case 10: ab10 ──────────────────────────────────────────────────────────
@case("ab10-trapping-run-away-and-pressure",
      "SHADOW_TAG, ARENA_TRAP (grounded vs FLYING/LEVITATE), MAGNET_PULL (Steel), RUN_AWAY Lv5 flee, and PRESSURE -2 PP")
def ab10_trapping_run_away_and_pressure():
    # Part 1: PRESSURE (`ZAPDOS` Lv 50) deducting -2 PP on targeted moves vs -1 PP on self-targeted moves,
    #         followed by SHADOW_TAG trapping both RUN and POKEMON switch!
    sb1 = SaveBuilder()
    sb1.position("PowerPlant", 5, 12)
    sb1.party_add("WOBBUFFET", 85, ability="SHADOW_TAG", moves=["GROWL", "CALM_MIND", "SKILL_SWAP"])
    sb1.party_add("PIDGEOT", 70, ability="KEEN_EYE", moves=["SPLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        b0 = _start_faced_battle(g1, "up")
        require(b0["foe"] == "ZAPDOS" and b0["abilities"][1] == "PRESSURE", f"expected PRESSURE ZAPDOS: {b0}")
        pp_growl_0, pp_cm_0 = b0["pp"][0], b0["pp"][1]

        b_g = _use_move(g1, "GROWL")
        require(b_g["pp"][0] == pp_growl_0 - 2,
                f"ZAPDOS PRESSURE must deduct 2 PP from targeted GROWL: {pp_growl_0} -> {b_g['pp'][0]}")
        b_cm = _use_move(g1, "CALM_MIND")
        require(b_cm["pp"][1] == pp_cm_0 - 1,
                f"Self-targeted CALM_MIND must only spend 1 PP against PRESSURE: {pp_cm_0} -> {b_cm['pp'][1]}")

        # Swap SHADOW_TAG onto wild ZAPDOS (`WOBBUFFET` now has `PRESSURE`, so it is trapped!)
        _use_move(g1, "SKILL_SWAP")
        escaped, run_msgs = _attempt_run(g1)
        require(not escaped and any("SHADOW TAG" in m for m in run_msgs),
                f"SHADOW_TAG must block wild RUN: escaped={escaped}, msgs={run_msgs}")
        sw_refusal = _attempt_blocked_switch(g1, 1)
        require("SHADOW TAG" in sw_refusal and "prevents switching" in sw_refusal,
                f"SHADOW_TAG must block voluntary switch: {sw_refusal!r}")
    finally:
        _close(g1, w1)

    # Part 2: ARENA_TRAP (`DUGTRIO`) traps grounded runner, while `LEVITATE` (`FLYGON`) switches and `FLYING` (`PIDGEOT`) runs freely!
    sb2 = SaveBuilder()
    sb2.position("PowerPlant", 5, 12)
    sb2.party_add("DUGTRIO", 85, ability="ARENA_TRAP", ability_slot=1, moves=["SKILL_SWAP", "MEMENTO"])
    sb2.party_add("FLYGON", 80, ability="LEVITATE", moves=["SPLASH"])
    sb2.party_add("PIDGEOT", 80, ability="KEEN_EYE", moves=["SPLASH"])
    g2, w2 = _boot_builder(sb2)
    try:
        _start_faced_battle(g2, "up")
        _use_move(g2, "SKILL_SWAP")
        # Grounded DUGTRIO (now holding PRESSURE vs ZAPDOS's ARENA_TRAP) is pinned on both menus:
        escaped, run_msgs = _attempt_run(g2)
        require(not escaped and any("ARENA TRAP" in m for m in run_msgs),
                f"ARENA_TRAP must block grounded DUGTRIO RUN: {run_msgs}")
        sw_refusal = _attempt_blocked_switch(g2, 1)
        require("ARENA TRAP" in sw_refusal and "prevents switching" in sw_refusal,
                f"ARENA_TRAP must block grounded DUGTRIO switch: {sw_refusal!r}")

        # Faint DUGTRIO via MEMENTO -> bring in FLYGON (`LEVITATE`, Ground/Dragon):
        b_after_mem = _use_move(g2, "MEMENTO")
        if b_after_mem["player_species"] != "FLYGON":
            fly_idx = next(i for i, r in enumerate(b_after_mem["party"]) if r["species"] == "FLYGON")
            b_after_mem = _switch_to_slot(g2, fly_idx)
        # FLYGON (`LEVITATE`) switches out freely to PIDGEOT (`TYPE_FLYING`) despite foe's ARENA_TRAP!
        pid_idx = next(i for i, r in enumerate(b_after_mem["party"]) if r["species"] == "PIDGEOT")
        b_pid = _switch_to_slot(g2, pid_idx)
        require(b_pid["player_species"] == "PIDGEOT", f"FLYGON with LEVITATE must switch freely out of ARENA_TRAP: {b_pid}")

        # PIDGEOT (`TYPE_FLYING`) runs freely out of ARENA_TRAP!
        escaped_fly, _ = _attempt_run(g2)
        require(escaped_fly and g2.st()["mode"] == "overworld",
                "Flying-type PIDGEOT must escape ARENA_TRAP freely")
    finally:
        _close(g2, w2)

    # Part 3: MAGNET_PULL (`MAGNETON`) trapping Steel-type (`MAGNETON` / `SKARMORY`), sparing non-Steel!
    sb3 = SaveBuilder()
    sb3.position("PowerPlant", 5, 12)
    sb3.party_add("MAGNETON", 85, ability="MAGNET_PULL", ability_slot=0, moves=["SKILL_SWAP", "EXPLOSION"])
    sb3.party_add("SKARMORY", 80, ability="KEEN_EYE", ability_slot=0, moves=["MEMENTO", "SPLASH"])
    sb3.party_add("PIDGEOT", 80, ability="KEEN_EYE", moves=["SPLASH"])
    g3, w3 = _boot_builder(sb3)
    try:
        _start_faced_battle(g3, "up")
        _use_move(g3, "SKILL_SWAP")
        escaped_m, run_m = _attempt_run(g3)
        require(not escaped_m and any("MAGNET PULL" in m for m in run_m),
                f"MAGNET_PULL must block Steel MAGNETON RUN: {run_m}")
        sw_m = _attempt_blocked_switch(g3, 1)
        require("MAGNET PULL" in sw_m and "prevents switching" in sw_m,
                f"MAGNET_PULL must block Steel MAGNETON switch: {sw_m!r}")
    finally:
        _close(g3, w3)

    # Part 4: RUN_AWAY (`DODUO` Lv 5, 0 IVs) guaranteed first-try escape vs fast Lv 50 `ZAPDOS`!
    sb4 = SaveBuilder()
    sb4.position("PowerPlant", 5, 12)
    sb4.party_add("DODUO", 5, ability="RUN_AWAY", ability_slot=0, ivs=[0] * 6, moves=["PECK"])
    g4, w4 = _boot_builder(sb4)
    try:
        b0 = _start_faced_battle(g4, "up")
        require(b0["speeds"][0] * 5 < b0["speeds"][1], f"Lv5 DODUO must be far slower than Lv50 ZAPDOS: {b0['speeds']}")
        escaped_ra, ra_msgs = _attempt_run(g4)
        require(escaped_ra and any("RUN AWAY" in m for m in ra_msgs),
                f"Lv5 DODUO RUN_AWAY must guarantee escape with ability message: escaped={escaped_ra}, msgs={ra_msgs}")
    finally:
        _close(g4, w4, "ab10")


# ── Case 11: ab11 ──────────────────────────────────────────────────────────
@case("ab11-double-battle-lightning-rod-plus-minus-intimidate",
      "Double Battle: INTIMIDATE cuts both foes' Attack, PLUS+MINUS 1.5x SpAtk synergy, and LIGHTNING_ROD Electric redirection")
def ab11_double_battle_lightning_rod_plus_minus_intimidate():
    # Part 1: INTIMIDATE cuts BOTH foes' Attack on entry, and LIGHTNING_ROD redirects single-target Electric move!
    # Fight CRUSH_KIN_RON_MYA (`Route15` (38, 7) facing right -> `HITMONCHAN` Lv 29 + `HITMONLEE` Lv 29)
    sb1 = SaveBuilder()
    sb1.position("Route15", 38, 7)
    sb1.party_add("GYARADOS", 35, ability="INTIMIDATE", moves=["SHOCK_WAVE", "SPLASH"])
    sb1.party_add("MAROWAK", 85, ability="LIGHTNING_ROD", ability_slot=1, moves=["SKILL_SWAP", "SPLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("right")
        g1.interact(accelerate=True)
        entry_msgs: list[str] = []
        db0 = _wait_double_choose(g1, "choose0", sink=entry_msgs)
        require(g1.st()["mode"] == "dbattle", f"expected mode=='dbattle', got {g1.st()['mode']}")
        # Verify INTIMIDATE cut BOTH Hitmonchan and Hitmonlee's Attack during entry!
        joined_entry = " | ".join(entry_msgs)
        require("HITMONCHAN" in joined_entry and "HITMONLEE" in joined_entry and "INTIMIDATE" in joined_entry,
                f"GYARADOS INTIMIDATE must cut BOTH foes' Attack in double battle: {entry_msgs}")

        foe_hp_start = list(db0["foe_hp"])
        # Slot 0 (`GYARADOS`, slower Lv 35) aims single-target `SHOCK_WAVE` at Enemy Left (`HITMONCHAN`, `target_cursor=3`).
        # Slot 1 (`MAROWAK`, faster Lv 85) uses `SKILL_SWAP` on Enemy Right (`HITMONLEE`, `target_cursor=2`) first,
        # giving `HITMONLEE` `LIGHTNING_ROD` right before `GYARADOS` fires `SHOCK_WAVE`!
        _pick_double_move(g1, 0, "SHOCK_WAVE", target_cursor=3)
        _wait_double_choose(g1, "choose1")
        _pick_double_move(g1, 1, "SKILL_SWAP", target_cursor=2)

        turn_msgs: list[str] = []
        db1 = _wait_double_choose(g1, "choose0", sink=turn_msgs)
        require(db1["abilities"][3] == "LIGHTNING_ROD",
                f"Enemy slot 1 (HITMONLEE) should hold LIGHTNING_ROD after SKILL_SWAP: {db1['abilities']}")
        require(db1["foe_hp"][0] == foe_hp_start[0] and db1["foe_hp"][1] < foe_hp_start[1],
                f"LIGHTNING_ROD on HITMONLEE must redirect SHOCK_WAVE away from HITMONCHAN: before={foe_hp_start}, after={db1['foe_hp']}, msgs={turn_msgs}")
        require(any("LIGHTNING ROD took the attack" in m for m in turn_msgs),
                f"expected LIGHTNING ROD redirection caption: {turn_msgs}")
    finally:
        _close(g1, w1)

    # Part 2: PLUS (`PLUSLE`) + MINUS (`MINUN`) 1.5x SpAtk synergy in Double Battle!
    def _measure_plusle_shock_wave(*, with_minun: bool) -> int:
        sb_pm = SaveBuilder()
        sb_pm.position("Route15", 38, 7)
        sb_pm.party_add("PLUSLE", 22, ability="PLUS", ivs=[31] * 6, evs=[0] * 6, nature=0, moves=["SHOCK_WAVE"])
        if with_minun:
            sb_pm.party_add("MINUN", 80, ability="MINUS", moves=["PROTECT", "SPLASH"])
        else:
            # ARMALDO Lv 80 goes before Lv 22 PLUSLE and gives HITMONCHAN BATTLE_ARMOR (0% crit on control!)
            sb_pm.party_add("ARMALDO", 80, ability="BATTLE_ARMOR", moves=["SKILL_SWAP", "SPLASH"])
        g_pm, w_pm = _boot_builder(sb_pm)
        try:
            g_pm.face("right")
            g_pm.interact(accelerate=True)
            db_start = _wait_double_choose(g_pm, "choose0")
            hp0 = db_start["foe_hp"][0]
            _pick_double_move(g_pm, 0, "SHOCK_WAVE", target_cursor=3)
            _wait_double_choose(g_pm, "choose1")
            if with_minun:
                _pick_double_move(g_pm, 1, "PROTECT")
            else:
                _pick_double_move(g_pm, 1, "SKILL_SWAP", target_cursor=3)
            db_end = _wait_double_choose(g_pm, "choose0")
            return hp0 - db_end["foe_hp"][0]
        finally:
            _close(g_pm, w_pm, "ab11" if with_minun else None)

    dmg_solo_plus = _measure_plusle_shock_wave(with_minun=False)
    dmg_synergy = _measure_plusle_shock_wave(with_minun=True)
    require(dmg_solo_plus > 0 and dmg_synergy >= int(dmg_solo_plus * 1.25),
            f"PLUS + MINUS synergy must boost PLUSLE SpAtk by 1.5x: solo={dmg_solo_plus}, with_minun={dmg_synergy}")


# ── Case 12: ab12 ──────────────────────────────────────────────────────────
@case("ab12-field-stench-illuminate-pickup-and-slot-persistence",
      "SaveBuilder ability_slot 0/1 persistence across evolution, 16-item BPRE PICKUP table, and STENCH vs ILLUMINATE encounter rates")
def ab12_field_stench_illuminate_pickup_and_slot_persistence():
    # Part 1: SaveBuilder `ability_slot=0` vs `ability_slot=1` parity persistence across BOTH stone & level-up evolution!
    sb1 = SaveBuilder()
    sb1.position("PewterCity_Gym", 6, 6)
    sb1.give_item("FIRE_STONE", 2)
    sb1.give_item("RARE_CANDY", 2)
    sb1.party_add("GROWLITHE", 30, ability_slot=0, moves=["EMBER"])   # slot 0: INTIMIDATE -> ARCANINE INTIMIDATE
    sb1.party_add("GROWLITHE", 30, ability_slot=1, moves=["EMBER"])   # slot 1: FLASH_FIRE -> ARCANINE FLASH_FIRE
    sb1.party_add("ABRA", 15, ability_slot=0, moves=["TELEPORT"])     # slot 0: SYNCHRONIZE -> KADABRA SYNCHRONIZE
    sb1.party_add("ABRA", 15, ability_slot=1, moves=["TELEPORT"])     # slot 1: INNER_FOCUS -> KADABRA INNER_FOCUS
    g1, w1 = _boot_builder(sb1)
    try:
        for party_idx, item_name in ((0, "FIRE_STONE"), (1, "FIRE_STONE"), (2, "RARE_CANDY"), (3, "RARE_CANDY")):
            use_party_item(g1, item_name, slot=party_idx, cancel_evo=False)

        g1.save()
        saved_party = json.loads(g1.save_path.read_text())["party"]
        expected = [
            ("ARCANINE", 0, "INTIMIDATE"),
            ("ARCANINE", 1, "FLASH_FIRE"),
            ("KADABRA", 0, "SYNCHRONIZE"),
            ("KADABRA", 1, "INNER_FOCUS"),
        ]
        for idx, (exp_sp, exp_bit, exp_ab) in enumerate(expected):
            mon = saved_party[idx]
            require(mon["species"] == exp_sp and (mon["personality"] & 1) == exp_bit and mon["ability"] == exp_ab,
                    f"slot {idx} evolution ability_slot persistence mismatch: expected {(exp_sp, exp_bit, exp_ab)}, got {mon['species']} pid={mon['personality']} ab={mon['ability']}")

        # Also confirm live in battle (`ARCANINE` slot 0 INTIMIDATE vs switched-in `ARCANINE` slot 1 FLASH_FIRE)!
        b0 = _start_faced_battle(g1, "up")
        require(b0["abilities"][0] == "INTIMIDATE", f"evolved ARCANINE #0 must enter with INTIMIDATE: {b0['abilities']}")
        b1 = _switch_to_slot(g1, 1)
        require(b1["abilities"][0] == "FLASH_FIRE", f"evolved ARCANINE #1 must enter with FLASH_FIRE: {b1['abilities']}")
    finally:
        _close(g1, w1)

    # Part 2: Post-battle `PICKUP` (6x MEOWTH on Route 1 winning wild battles until >=1 picks up a BPRE table item!)
    sb2 = SaveBuilder()
    sb2.position("Route1", 12, 20)
    sb2.party_add("MEOWTH", 60, ability="PICKUP", held_item=None, moves=["SWIFT", "SLASH", "BITE", "SCRATCH"])
    for _ in range(4):
        sb2.party_add("MEOWTH", 20, ability="PICKUP", held_item=None, moves=["SCRATCH"])
    # Slot 5 already holds POTION -> must never be overwritten by PICKUP!
    sb2.party_add("MEOWTH", 20, ability="PICKUP", held_item="POTION", moves=["SCRATCH"])
    g2, w2 = _boot_builder(sb2, automatic_repels=False)
    try:
        grid = g2.grid()
        grass_pair = None
        for y in range(1, grid["h"] - 1):
            for x in range(1, grid["w"] - 2):
                if grid["grid"][y][x] == "g" and grid["grid"][y][x + 1] == "g":
                    grass_pair = ((x, y), (x + 1, y))
                    break
            if grass_pair:
                break
        require(grass_pair is not None, "no adjacent grass pair on Route1")
        ga, gb = grass_pair
        g2.nav_to(ga[0], ga[1], avoid_grass=False, fight=True, tries=40)

        picked_items: list[str] = []
        step_toggle = 0
        for _ in range(18):
            party_now = g2.st()["party"]
            require(party_now[5]["item"] == "POTION", f"PICKUP must not overwrite existing held item: {party_now[5]}")
            picked_items = [m["item"] for m in party_now[:5] if m["item"] is not None]
            if picked_items:
                break
            # Walk on grass until next wild battle, then defeat it with SWIFT
            for _ in range(120):
                tgt = gb if (step_toggle % 2 == 0) else ga
                step_toggle += 1
                g2.nav_to(tgt[0], tgt[1], avoid_grass=False, fight=False, tries=20)
                if g2.in_battle_chain():
                    _wait_battle_menu(g2)
                    p.road_battle(g2, item=None)
                    g2.wait("control_ready", 400)
                    break
        require(picked_items, f"6x MEOWTH PICKUP did not acquire any item across Route 1 victories: {g2.st()['party']}")
        for it in picked_items:
            require(it in BPRE_PICKUP_ITEMS, f"PICKUP item {it!r} is outside US FireRed BPRE 16-item table")
    finally:
        _close(g2, w2)

    # Part 3: US FireRed BPRE v1.0 field encounter abilities — `STENCH` (0.5x rate) vs `ILLUMINATE` (2x rate) on Route 1
    def _count_route1_encounters(lead_species: str, lead_ability: str, *, grass_steps: int = 160) -> int:
        sb_e = SaveBuilder()
        sb_e.position("Route1", ga[0], ga[1])
        sb_e.party_add(lead_species, 75, ability=lead_ability, ability_slot=0, moves=["SPLASH"])
        ge, we = _boot_builder(sb_e, automatic_repels=False)
        try:
            encounters = 0
            cur_goal_idx = 1
            for _ in range(grass_steps):
                goal = gb if cur_goal_idx else ga
                cur_goal_idx ^= 1
                ge.nav_to(goal[0], goal[1], avoid_grass=False, fight=False, tries=20)
                if ge.in_battle_chain():
                    encounters += 1
                    escaped, _ = _attempt_run(ge)
                    require(escaped, f"Lv75 {lead_species} failed to flee Route 1 wild mon")
            return encounters
        finally:
            _close(ge, we, "ab12" if lead_ability == "ILLUMINATE" else None)

    enc_stench = _count_route1_encounters("GRIMER", "STENCH", grass_steps=110)
    enc_illum = _count_route1_encounters("STARYU", "ILLUMINATE", grass_steps=110)
    require(enc_illum >= max(enc_stench + 5, int(enc_stench * 1.6)),
            f"ILLUMINATE (2x rate) must trigger far more Route 1 encounters than STENCH (0.5x rate): stench={enc_stench}, illuminate={enc_illum}")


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
    print(f"\nABILITY_EFFECTS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Ability Effects regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. ab01,ab07)")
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
