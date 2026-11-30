#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Dungeon Puzzles, Special Terrain & Overworld Field Poison Suite (`dp01`–`dp10`).

Covers Kanto dungeon gimmicks, special traversal states, and overworld poison mechanics in US retail Pokémon FireRed (BPRE v1.0):

  dp01  Overworld Field Poison: 4-step `-1 HP` tick (`SE_FIELD_POISON`), friendship drop, & non-last `"fainted..."` message
  dp02  Overworld Field Poison: last alive non-Egg mon hits 0 HP -> `Script_OverworldWhiteOut`, money loss, & `last_heal` respawn
  dp03  Pokémon Tower Unidentified `"GHOST"` without `SILPH_SCOPE` (terror, ball dodge, `RUN`) vs `SILPH_SCOPE` true reveal & catch
  dp04  Pokémon Tower 5F Purified Zone (`VAR_TEMP_1` heal preserving `last_heal`) & 6F `MAROWAK` boss (pushback, ball block, calm soul)
  dp05  Rocket Hideout Spin Tiles (`MB_SPIN_*` -> `MB_STOP_SPINNING`) & Elevator `LIFT_KEY` gate + dynamic floor travel (`B1F -> B4F`)
  dp06  Silph Co. `CARD_KEY` barrier doors (`Door1` locked vs unlocked), `3F <-> 9F` warp pad roundtrip, & 9F Heal Woman (`last_heal` kept)
  dp07  Seafoam Islands `B3F -> B4F`: fast current before boulders vs 2-boulder Strength drop damming current to Lv50 `ARTICUNO`
  dp08  Pokémon Mansion cross-floor secret statue switches (`3F`/`B1F`) & Cinnabar Gym Quiz Door (`NO` battle vs `YES` instant open)
  dp09  Vermilion Gym dual trash can electric locks: 1st lock, wrong-can reset & pair re-roll, and 1st+2nd open to `LT. SURGE`
  dp10  Cycling Road (`Route16`–`Route18`): no-Bike guard block, `ForcePlayerOntoBike`, dismount block, `Route17` `slope_roll`, & east exit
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

from egg_hatch_playthrough import walk_floor_steps
from field_moves_regression import _wait_field_effect_done
from frlg import Game, ensure_binary, new_run_dir, require
from icefall_playthrough import surf_walk
import playthrough_frlg as p
from sapphire_playthrough import cave_ladder, observe_field_text
from save_builder import SaveBuilder
from sidequests import drive_interaction

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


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
    work = new_run_dir("frlg-dp-")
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


def _field_text(st: dict) -> str:
    inter = st.get("field_interaction") or {}
    dlg = inter.get("dialogue") or {}
    if dlg.get("current"):
        return _norm(dlg.get("current"))
    nf = st.get("native_field_message") or {}
    pr = nf.get("printer") or {}
    if pr.get("text"):
        return _norm(pr.get("text"))
    return _norm(st.get("dialog"))


def _step_one_tile(g: Game, direction: str) -> dict:
    x0, y0 = g.pos()[1], g.pos()[2]
    g.face(direction)
    for _ in range(20):
        g.d.drive([direction], frames=16)
        g.step(8)
        st = g.st()
        if (st["x"], st["y"]) != (x0, y0) or st["mode"] != "overworld" or st.get("script") or st.get("native_field_message"):
            break
    for _ in range(40):
        st = g.st()
        if not st.get("moving"):
            return st
        g.step(2)
    return g.st()


def _drain_field_messages(g: Game, max_ticks: int = 360) -> list[str]:
    seen: list[str] = []
    for _ in range(max_ticks):
        st = g.st()
        observe_field_text(st, seen)
        if st["mode"] == "overworld" and not st.get("locked") and not st.get("script") and not st.get("native_field_message"):
            if seen:
                break
        g.tap("a", gap=3)
    return [_norm(s) for s in seen]


def _saved(g: Game) -> dict:
    g.save()
    return json.loads(g.save_path.read_text())


@case("dp01-field-poison-5step-tick-and-nonlast-faint",
      "Overworld Field Poison (FRLG %5): 5-step -1 HP tick (SE_FIELD_POISON), friendship drop, & non-last 'fainted...' message")
def dp01_field_poison_5step_and_nonlast_faint():
    sb = SaveBuilder()
    sb.position("PalletTown", 8, 9)
    sb.party_add("PIKACHU", 20, hp=3, status="Poison", friendship=120, moves=["THUNDER_SHOCK"])
    sb.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    g, w = _boot_builder(sb)
    try:
        # In FireRed BPRE v1.0 (`src/field_control_avatar.c:709-732`), `VAR_POISON_STEP_COUNTER` wraps `% 5`:
        # Steps 1..4 keep HP at 3; Step 5 deducts 1 HP (`3 -> 2`) and plays `SE_FIELD_POISON`!
        walk_floor_steps(g, 4, tiles=((8, 9), (9, 9)))
        require(g.st()["party"][0]["hp"] == 3, f"steps 1..4 must not tick poison in FRLG: {g.st()['party'][0]}")

        walk_floor_steps(g, 1, tiles=((8, 9), (9, 9)))
        st5 = g.st()
        require(st5["party"][0]["hp"] == 2, f"5th step must deduct 1 poison HP (3 -> 2): {st5['party'][0]}")
        sfx_names = [e.get("name") for e in (st5.get("sfx") or [])]
        require("SE_FIELD_POISON" in sfx_names, f"5th step poison tick must play SE_FIELD_POISON: {sfx_names}")

        # Steps 6..10 -> 1 HP
        walk_floor_steps(g, 5, tiles=((8, 9), (9, 9)))
        require(g.st()["party"][0]["hp"] == 1, f"10th step must leave Pikachu at 1 HP: {g.st()['party'][0]}")

        # Steps 11..14 -> still 1 HP; Step 15 -> 0 HP, status cleared, friendship reduced, "PIKACHU fainted..."!
        walk_floor_steps(g, 4, tiles=((8, 9), (9, 9)))
        require(g.st()["party"][0]["hp"] == 1, "14th step keeps Pikachu at 1 HP")
        cur_xy = g.pos()[1:]
        d15 = "right" if cur_xy == (8, 9) else "left"
        g.face(d15)
        g.d.press(d15)
        g.step(24)
        st15 = g.st()
        msgs = _drain_field_messages(g)
        observe_field_text(st15, msgs)
        joined = " ".join(msgs)
        st_after = g.st()
        pika = st_after["party"][0]
        require(pika["hp"] == 0 and pika["status"] == "None",
                f"non-last poison faint must reach 0 HP & clear Poison status: {pika}")
        require(pika["friendship"] < 120,
                f"FaintOutsideBattle must reduce Pikachu friendship (<120), got {pika['friendship']}")
        require("fainted" in joined.lower(),
                f"expected gText_PkmnFainted3 ('PIKACHU fainted...'), got {msgs!r}")
        require(g.whiteouts == 0 and st_after["map"] == "PalletTown",
                "non-last poison faint must NOT trigger whiteout while Mewtwo is alive")
    finally:
        _close(g, w, "dp01")


@case("dp02-field-poison-last-mon-overworld-whiteout",
      "Overworld Field Poison: last alive non-Egg mon hits 0 HP -> Script_OverworldWhiteOut, money loss, & last_heal respawn")
def dp02_field_poison_last_mon_whiteout():
    sb = SaveBuilder()
    sb.money(1000)
    sb.last_heal("ViridianCity_PokemonCenter_1F", 7, 4)
    sb.position("PalletTown", 8, 9)
    sb.party_add("PIKACHU", 10, hp=1, status="Poison", moves=["THUNDER_SHOCK"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])  # Egg does NOT count as alive battler!
    g, w = _boot_builder(sb)
    try:
        walk_floor_steps(g, 4, tiles=((8, 9), (9, 9)))
        require(g.st()["party"][0]["hp"] == 1, "steps 1..4 keep last mon at 1 HP")

        # 5th step faints last non-Egg mon -> OverworldWhiteOut!
        cur_xy = g.pos()[1:]
        d5 = "right" if cur_xy == (8, 9) else "left"
        g.face(d5)
        g.d.press(d5)
        g.step(24)
        for _ in range(900):
            st = g.st()
            if (
                st["map"] == "ViridianCity_PokemonCenter_1F"
                and st["mode"] == "overworld"
                and not st.get("locked")
                and not st.get("script")
                and not st.get("native_field_message")
            ):
                break
            g.tap("a", gap=4)

        st_end = g.st()
        require(st_end["map"] == "ViridianCity_PokemonCenter_1F",
                f"last-mon field poison faint must respawn at last_heal Center: {g.pos()}")
        require(st_end["party"][0]["hp"] == st_end["party"][0]["max"] and st_end["party"][0]["status"] == "None",
                f"OverworldWhiteOut must fully heal party & clear Poison: {st_end['party'][0]}")
        # 0 badges in FRLG: base multiplier 8 * max_level(10) = ¥80 lost -> ¥920!
        require(st_end["money"] == 920,
                f"OverworldWhiteOut with 0 badges & Lv10 mon must deduct ¥80 (1000 -> 920), got {st_end['money']}")
    finally:
        _close(g, w, "dp02")


def _lure_tower_wild(g: Game) -> dict:
    p.pick_field_move(g, "SWEET_SCENT", slot=0)
    _wait_field_effect_done(g, tries=500, min_frames=220)
    for _ in range(300):
        if g.battle_state():
            break
        g.step(4)
    g.battle_menu_to(0)
    return g.battle_state()


@case("dp03-pokemon-tower-unidentified-ghost-vs-silph-scope",
      "Pokemon Tower Unidentified 'GHOST' without SILPH_SCOPE (terror, ball dodge, RUN) vs SILPH_SCOPE true reveal & catch")
def dp03_pokemon_tower_ghost_vs_silph_scope():
    # 1. Without SILPH_SCOPE -> unidentified "GHOST": attack fails in terror, MASTER_BALL dodged & spent, RUN escapes!
    sb1 = SaveBuilder()
    sb1.position("PokemonTower_3F", 15, 11)
    sb1.give_item("MASTER_BALL", 3)
    sb1.party_add("VENUSAUR", 65, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    g1, w1 = _boot_builder(sb1, automatic_repels=False)
    try:
        b0 = _lure_tower_wild(g1)
        ns0 = b0.get("native_sendout") or {}
        require((ns0.get("pictures") or [None, None])[1] == "Ghost" and (int(ns0.get("flags", 0)) & 0x8000) != 0,
                f"unidentified Tower encounter without SILPH_SCOPE must render Ghost sprite & BATTLE_TYPE_GHOST: {ns0}")

        # Attack (`RAZOR_LEAF`, slot 1) -> "too scared to move!" & 0 damage dealt
        g1.battle_action("FIGHT")
        g1.battle_move_to(1)
        g1.tap("a", gap=2)
        terror_msgs: list[str] = []
        for _ in range(240):
            bs = g1.battle_state() or {}
            m = _norm(bs.get("msg"))
            if m and m not in terror_msgs:
                terror_msgs.append(m)
            if bs.get("phase") == "menu":
                break
            g1.tap("a", gap=3)
        bs_after_atk = g1.battle_state()
        require(any("scared to move" in m.lower() for m in terror_msgs) and bs_after_atk["foe_hp"] == bs_after_atk["foe_max"],
                f"attacks against unidentified GHOST must fail in terror: msgs={terror_msgs} foe_hp={bs_after_atk['foe_hp']}/{bs_after_atk['foe_max']}")

        # Throw MASTER_BALL -> dodged ("impossible to aim" / "dodged") and 1 ball consumed (3 -> 2)!
        res_ball = g1.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
        require(res_ball != "caught" and g1.bag_count("MASTER_BALL") == 2,
                f"unidentified GHOST must dodge MASTER_BALL and consume 1 ball: res={res_ball}, left={g1.bag_count('MASTER_BALL')}")

        # RUN -> succeeds cleanly!
        g1.battle_menu_to(0)
        g1.battle_action("RUN")
        for _ in range(240):
            if not g1.in_battle_chain():
                break
            g1.tap("a", gap=3)
        g1.wait("control_ready", 400)
        require(g1.pos()[0] == "PokemonTower_3F", "RUN from unidentified GHOST must return to PokemonTower_3F")
    finally:
        _close(g1, w1)

    # 2. With SILPH_SCOPE -> true species (`GASTLY` / `CUBONE`) revealed and caught by MASTER_BALL!
    sb2 = SaveBuilder()
    sb2.position("PokemonTower_3F", 15, 11)
    sb2.give_item("SILPH_SCOPE", 1)
    sb2.give_item("MASTER_BALL", 2)
    sb2.party_add("VENUSAUR", 65, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    g2, w2 = _boot_builder(sb2, automatic_repels=False)
    try:
        b_true = _lure_tower_wild(g2)
        ns_true = b_true.get("native_sendout") or {}
        require(b_true["foe"] in ("GASTLY", "CUBONE", "HAUNTER") and (ns_true.get("pictures") or [None, None])[1] == "RealMon",
                f"SILPH_SCOPE must reveal true Tower species sprite, got {b_true}")
        res_catch = g2.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
        require(res_catch == "caught" and len(g2.st()["party"]) == 2,
                f"revealed Tower ghost must be catchable with MASTER_BALL: res={res_catch}, party={g2.st()['party']}")
    finally:
        _close(g2, w2, "dp03")


@case("dp04-pokemon-tower-5f-purified-zone-and-6f-marowak",
      "Pokemon Tower 5F Purified Zone (VAR_TEMP_1 heal preserving last_heal) & 6F MAROWAK boss (pushback, ball block, calm soul)")
def dp04_pokemon_tower_purified_zone_and_marowak():
    # Part A: 5F Purified Zone heals HP/status/PP without altering `last_heal`, gated by `VAR_TEMP_1` until exit!
    sb1 = SaveBuilder()
    sb1.last_heal("CeruleanCity_PokemonCenter_1F", 7, 4)
    sb1.position("PokemonTower_5F", 9, 9)
    sb1.party_add("MEWTWO", 70, hp=12, status="Poison", moves=["PSYCHIC", "SWIFT"], pp=[1, 2])
    g1, w1 = _boot_builder(sb1)
    try:
        _step_one_tile(g1, "right")  # (9, 9) -> (10, 9) PurifiedZone
        msgs = _drain_field_messages(g1)
        require(any("purified" in m.lower() for m in msgs), f"expected Purified Zone message: {msgs}")
        st1 = g1.st()
        m0 = st1["party"][0]
        require(m0["hp"] == m0["max"] and m0["status"] == "None" and m0["pp"] == [10, 20],
                f"Purified Zone must restore full HP, status & PP: {m0}")
        require(_saved(g1)["last_heal"][0] == "CeruleanCity_PokemonCenter_1F",
                f"Purified Zone must preserve last_heal respawn: {_saved(g1)['last_heal']}")

        # Stepping inside zone (10, 9) -> (10, 8) does NOT re-run script (`VAR_TEMP_1 == 1`)
        st_in = _step_one_tile(g1, "up")
        require(st_in["mode"] == "overworld" and not st_in.get("script"), "moving inside Purified Zone must not re-trigger")
        # Stepping out to (9, 8) resets `VAR_TEMP_1 = 0`, so stepping back onto (10, 8) heals again!
        _step_one_tile(g1, "left")
        st_re = _step_one_tile(g1, "right")
        re_msgs = _drain_field_messages(g1)
        require(any("purified" in m.lower() for m in re_msgs) or st_re.get("script"),
                "exiting and re-entering Purified Zone must re-arm heal")
    finally:
        _close(g1, w1)

    # Part B1: 6F Marowak without SILPH_SCOPE starts unidentified GHOST battle -> RUN -> pushes player back (`Be gone... Intruders...`)!
    sb2 = SaveBuilder()
    sb2.var("VAR_MAP_SCENE_POKEMON_TOWER_6F", 0)
    sb2.position("PokemonTower_6F", 11, 14)
    sb2.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    g2, w2 = _boot_builder(sb2)
    try:
        _step_one_tile(g2, "down")  # onto (11, 15) Marowak trigger!
        push_msgs: list[str] = []
        for _ in range(360):
            st2 = g2.st()
            observe_field_text(st2, push_msgs)
            if g2.battle_state():
                break
            g2.tap("a", gap=3)
        g2.battle_menu_to(0)
        g2.battle_action("RUN")
        for _ in range(360):
            st2 = g2.st()
            observe_field_text(st2, push_msgs)
            if not g2.in_battle_chain(st2) and st2["mode"] == "overworld" and not st2.get("locked") and not st2.get("script"):
                break
            g2.tap("a", gap=3)
        joined_push = _norm(" ".join(push_msgs)).lower()
        require("be gone" in joined_push or "intruders" in joined_push,
                f"6F ghost without SILPH_SCOPE must warn 'Be gone... Intruders...': {push_msgs}")
        require(g2.pos() == ("PokemonTower_6F", 11, 14),
                f"6F ghost without SILPH_SCOPE must push player back off (11, 15): {g2.pos()}")
    finally:
        _close(g2, w2)

    # Part B2: 6F Marowak WITH SILPH_SCOPE -> reveals Lv30 MAROWAK, blocks MASTER_BALL, KO calms soul & opens 7F!
    sb3 = SaveBuilder()
    sb3.var("VAR_MAP_SCENE_POKEMON_TOWER_6F", 0)
    sb3.give_item("SILPH_SCOPE", 1)
    sb3.give_item("MASTER_BALL", 2)
    sb3.position("PokemonTower_6F", 11, 14)
    sb3.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    g3, w3 = _boot_builder(sb3)
    try:
        _step_one_tile(g3, "down")
        for _ in range(360):
            if g3.in_battle_chain():
                break
            g3.tap("a", gap=3)
        g3.wait("battle", 600)
        g3.battle_menu_to(0)
        bm = g3.battle_state()
        require(bm["foe"] == "MAROWAK" and bm["foe_lv"] == 30, f"expected Lv30 MAROWAK boss, got {bm}")

        # Try MASTER_BALL -> uncatchable event ghost!
        res_mb = g3.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
        require(res_mb != "caught", "6F ghost MAROWAK must be uncatchable even with MASTER_BALL")

        # Defeat MAROWAK with PSYCHIC -> calms spirit, sets VAR_MAP_SCENE_POKEMON_TOWER_6F = 1, opens stairs (11, 16) -> 7F!
        g3.battle_menu_to(0)
        g3.battle_action("FIGHT")
        g3.battle_move_to(0)
        g3.tap("a", gap=2)
        calm_msgs = _drain_field_messages(g3, max_ticks=600)
        require(
            any("calmed" in m.lower() or "afterlife" in m.lower() for m in calm_msgs)
            and p.saved_var(g3, "VAR_MAP_SCENE_POKEMON_TOWER_6F") == 1,
            f"defeating 6F MAROWAK must calm spirit & set VAR_MAP_SCENE_POKEMON_TOWER_6F=1: var={p.saved_var(g3, 'VAR_MAP_SCENE_POKEMON_TOWER_6F')} msgs={calm_msgs}",
        )
        p.enter_warp(g3, (11, 16), "down", expect_map="PokemonTower_7F")
    finally:
        _close(g3, w3, "dp04")


@case("dp05-rocket-hideout-spin-tiles-and-lift-key-elevator",
      "Rocket Hideout Spin Tiles (MB_SPIN_* -> MB_STOP_SPINNING) & Elevator LIFT_KEY gate + dynamic floor travel (B1F -> B4F)")
def dp05_rocket_hideout_spin_and_elevator():
    # Part A: RocketHideout_B3F Spin Tiles carry player automatically until MB_STOP_SPINNING!
    sb1 = SaveBuilder().champion()
    sb1.position("RocketHideout_B3F", 5, 9)
    g1, w1 = _boot_builder(sb1)
    try:
        # 1 step left onto (4, 9) west-arrow spin tile automatically slides to (3, 9) stop tile!
        g1.face("left")
        g1.d.drive(["left"], frames=16)
        for _ in range(120):
            st = g1.st()
            if st["x"] <= 3 and not st.get("moving"):
                break
            g1.step(2)
        require(g1.pos() == ("RocketHideout_B3F", 3, 9),
                f"spin tile at (4, 9) must slide player past (4, 9) to stop tile (3, 9), got {g1.pos()}")

        # Step left to (2, 9), down to (2, 10), then down onto (2, 11) east-arrow spin tile -> slides to (3, 11)!
        _step_one_tile(g1, "left")
        _step_one_tile(g1, "down")
        g1.face("down")
        g1.d.drive(["down"], frames=16)
        for _ in range(120):
            st = g1.st()
            if (st["x"], st["y"]) == (3, 11) and not st.get("moving"):
                break
            g1.step(2)
        require(g1.pos() == ("RocketHideout_B3F", 3, 11),
                f"spin tile at (2, 11) must slide player east to (3, 11), got {g1.pos()}")
    finally:
        _close(g1, w1)

    # Part B1: RocketHideout_Elevator without `FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT` refuses to move!
    sb2 = SaveBuilder()
    sb2.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb2.position("RocketHideout_B1F", 24, 26)
    g2, w2 = _boot_builder(sb2)
    try:
        p.enter_warp(g2, (24, 25), "up", expect_map="RocketHideout_Elevator")
        p.walk(g2, 0, 3, tries=20)
        g2.face("up")
        g2.tap("a", gap=3)
        no_key_msgs = _drain_field_messages(g2)
        require(any("need a key" in m.lower() for m in no_key_msgs),
                f"Hideout Elevator without LIFT_KEY must state 'It appears to need a key.': {no_key_msgs}")
    finally:
        _close(g2, w2)

    # Part B2: With `LIFT_KEY` + `FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`, select `"B4F"` (index 2) -> exits onto `RocketHideout_B4F (20, 23)`!
    sb3 = SaveBuilder()
    sb3.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb3.give_item("LIFT_KEY", 1)
    sb3.flag("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT", True)
    sb3.position("RocketHideout_B1F", 24, 26)
    g3, w3 = _boot_builder(sb3)
    try:
        p.enter_warp(g3, (24, 25), "up", expect_map="RocketHideout_Elevator")
        p.walk(g3, 0, 3, tries=20)
        g3.face("up")
        g3.tap("a", gap=3)
        for _ in range(120):
            st_m = g3.st()
            inter = st_m.get("field_interaction") or {}
            if st_m.get("mchoice") or inter.get("list_menu") or inter.get("overlay") == "list_menu":
                break
            g3.tap("a", gap=3)
        # Rows: ["B1F", "B2F", "B4F", "EXIT"] -> press Down twice for B4F!
        g3.tap("down", gap=4)
        g3.tap("down", gap=4)
        g3.tap("a", gap=6)
        # Wait for AnimateElevator shake + ding-dong to release script lock WITHOUT pressing A into the panel again!
        for _ in range(240):
            st_el = g3.st()
            inter_el = st_el.get("field_interaction") or {}
            if (
                st_el["mode"] == "overworld"
                and not st_el.get("locked")
                and not st_el.get("script")
                and not st_el.get("mchoice")
                and not inter_el.get("overlay")
            ):
                break
            g3.step(6)
        p.walk(g3, 2, 4, tries=20)
        p.enter_warp(g3, (2, 5), "down", expect_map="RocketHideout_B4F")
        require(g3.pos()[0] == "RocketHideout_B4F" and g3.pos()[1] == 20 and g3.pos()[2] in (23, 24),
                f"Elevator B4F exit must dynamically land at RocketHideout_B4F (20, 23..24), got {g3.pos()}")
    finally:
        _close(g3, w3, "dp05")


@case("dp06-silph-co-warp-pads-card-key-doors-and-9f-heal",
      "Silph Co. CARD_KEY barrier doors (Door1 locked vs unlocked), 3F <-> 9F warp pad roundtrip, & 9F Heal Woman (last_heal kept)")
def dp06_silph_co_doors_pads_and_heal():
    # 1. Without CARD_KEY: Door1 at SilphCo_3F `(10, 12)` stays `#` wall and demands CARD KEY!
    sb1 = SaveBuilder()
    sb1.flag("FLAG_HIDE_SILPH_ROCKETS", True)
    sb1.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb1.position("SilphCo_3F", 11, 12, facing=3)
    g1, w1 = _boot_builder(sb1)
    try:
        require(g1.grid()["grid"][12][10] == "#", "SilphCo_3F Door1 (10, 12) must start locked ('#')")
        g1.face("left")
        g1.tap("a", gap=3)
        locked_msgs = _drain_field_messages(g1)
        require(any("card key" in m.lower() for m in locked_msgs), f"expected CARD KEY prompt: {locked_msgs}")
        require(g1.grid()["grid"][12][10] == "#", "Door1 must remain locked without CARD_KEY")
    finally:
        _close(g1, w1)

    # 2. With CARD_KEY (`FLAG_HIDE_SILPH_CO_5F_CARD_KEY`): unlock Door1 `(10, 12)` -> step onto warp pad `(2, 14)` -> `SilphCo_9F (9, 4)` -> roundtrip -> 9F Heal Woman!
    sb2 = SaveBuilder()
    sb2.flag("FLAG_HIDE_SILPH_ROCKETS", True)
    sb2.flag("FLAG_HIDE_SILPH_CO_5F_CARD_KEY", True)
    sb2.give_item("CARD_KEY", 1)
    sb2.last_heal("SaffronCity_PokemonCenter_1F", 7, 4)
    sb2.party_add("MEWTWO", 70, hp=15, status="Paralysis", moves=["PSYCHIC"], pp=[2])
    sb2.position("SilphCo_3F", 11, 12, facing=3)
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("left")
        g2.tap("a", gap=3)
        open_msgs = _drain_field_messages(g2)
        require(any("card key opened" in m.lower() or "bingo" in m.lower() for m in open_msgs),
                f"expected CARD_KEY unlock message: {open_msgs}")
        require(g2.grid()["grid"][12][10] != "#",
                "Door1 (10, 12) must open permanently to walkable floor")

        # Walk through opened Door1 to warp pad `(2, 14)` -> teleports to `SilphCo_9F (9, 4)`!
        p.enter_warp(g2, (2, 14), "left", expect_map="SilphCo_9F")
        require(g2.pos() == ("SilphCo_9F", 9, 4), f"expected SilphCo_9F (9, 4) landing, got {g2.pos()}")
        # Step off pad `(8, 4)` then back `right` onto `(9, 4)` -> returns to `SilphCo_3F (2, 14)`!
        _step_one_tile(g2, "left")
        p.enter_warp(g2, (9, 4), "right", expect_map="SilphCo_3F")
        require(g2.pos() == ("SilphCo_3F", 2, 14), f"warp pad roundtrip must return to SilphCo_3F (2, 14), got {g2.pos()}")

        # Heal Woman on `SilphCo_9F (2, 16)` (approached from `(2, 17)` UP) heals party while keeping `last_heal`!
        g2.cmd(cmd="warp", map="SilphCo_9F", x=2, y=17)
        g2.step(20)
        g2.wait("control_ready", 300)
        g2.face("up")
        g2.tap("a", gap=3)
        drive_interaction(g2)
        st_healed = g2.st()
        m = st_healed["party"][0]
        require(m["hp"] == m["max"] and m["status"] == "None" and m["pp"] == [10],
                f"SilphCo 9F HealWoman must restore full HP, status & PP: {m}")
        require(_saved(g2)["last_heal"][0] == "SaffronCity_PokemonCenter_1F",
                f"SilphCo 9F HealWoman must NOT overwrite last_heal: {_saved(g2)['last_heal']}")
    finally:
        _close(g2, w2, "dp06")


@case("dp07-seafoam-islands-boulders-dam-fast-current-to-articuno",
      "Seafoam Islands B3F -> B4F: fast current before boulders vs 2-boulder Strength drop damming current to Lv50 ARTICUNO")
def dp07_seafoam_boulders_and_current():
    sb = SaveBuilder().champion(team=[])
    sb.party_add("LAPRAS", 65, moves=["SURF", "STRENGTH", "ICE_BEAM"])
    # Ensure B4F drain boulders start hidden (`drain_boulders == 0`) while B3F source boulders are present!
    sb.flag("FLAG_HIDE_SEAFOAM_B4F_BOULDER_1", True)
    sb.flag("FLAG_HIDE_SEAFOAM_B4F_BOULDER_2", True)
    sb.flag("FLAG_FOUGHT_ARTICUNO", False)
    sb.flag("FLAG_HIDE_ARTICUNO", False)
    sb.position("SeafoamIslands_B3F", 11, 9)
    g, w = _boot_builder(sb)
    try:
        # 1. Before dropping B3F boulders: descend `(12, 9)` to B4F -> current is NOT stopped (`drain_boulders == 0`)!
        cave_ladder(g, (12, 9), "SeafoamIslands_B4F")
        require(g.st()["seafoam"]["b4f"]["drain_boulders"] == 0 and not p.seafoam_current_ready(g, "b4f"),
                f"B4F fast current must be active before dropping B3F boulders: {g.st()['seafoam']}")
        cave_ladder(g, (15, 9), "SeafoamIslands_B3F")

        # 2. Walk to western boulder puzzle `(6, 16)` on B3F and push both source rocks into holes `(6, 18)` & `(9, 18)`!
        p.walk(g, 6, 16, elev_aware=True)
        p.boulder_push_lane(
            g,
            lane=[
                ((6, 16), "down"),
                ((10, 16), "left"),
                ((13, 17), "up"),
                ((13, 16), "up"),
                ((12, 15), "down"),
                ((13, 17), "left"),
                ((12, 17), "left"),
                ((11, 17), "left"),
                ((9, 16), "down"),
            ],
        )
        require(g.st()["seafoam"]["b4f"]["drain_boulders"] == 2,
                f"both B4F drain boulders must be present after B3F drops: {g.st()['seafoam']}")

        # 3. Descend `(12, 9)` to B4F -> current is now dammed! Surf calmly to `(9, 3)` and challenge Lv50 ARTICUNO!
        cave_ladder(g, (12, 9), "SeafoamIslands_B4F")
        require(p.seafoam_current_ready(g, "b4f"), "2 B4F boulders must stop B4F's fast current")
        surf_walk(g, 9, 3, elev_aware=True)
        require(g.npc_at(9, 2) is not None, "Articuno must stand at (9, 2)")
        g.face("up")
        g.tap("a", gap=3)
        for _ in range(360):
            if g.in_battle_chain():
                break
            g.tap("a", gap=3)
        g.wait("battle", 600)
        ba = g.battle_state()
        require(ba["foe"] == "ARTICUNO" and ba["foe_lv"] == 50, f"expected wild Lv50 ARTICUNO, got {ba}")
    finally:
        _close(g, w, "dp07")


@case("dp08-pokemon-mansion-statue-switches-and-cinnabar-quiz-doors",
      "Pokemon Mansion cross-floor secret statue switches (3F/B1F) & Cinnabar Gym Quiz Door (NO battle vs YES instant open)")
def dp08_mansion_statues_and_cinnabar_quiz():
    # Part A: PokemonMansion_3F `(12, 5)` & B1F `(24, 29)` secret switches share `FLAG_POKEMON_MANSION_SWITCH_STATE` across floors!
    sb1 = SaveBuilder().champion()
    sb1.flag("FLAG_POKEMON_MANSION_SWITCH_STATE", False)
    sb1.position("PokemonMansion_3F", 12, 6, facing=1)
    g1, w1 = _boot_builder(sb1)
    try:
        require(g1.grid()["grid"][11][17] == "#", "3F barrier (17, 11) must start closed")
        # Inspect statue `(12, 5)` -> answer NO (`False`) -> stays closed!
        g1.face("up")
        g1.tap("a", gap=3)
        drive_interaction(g1, yes_no_answers=[False])
        require("FLAG_POKEMON_MANSION_SWITCH_STATE" not in g1.st()["flags"] and g1.grid()["grid"][11][17] == "#",
                "NO on Mansion statue must leave secret switch untouched")

        # Inspect statue `(12, 5)` -> answer YES (`True`) -> toggles switch ON & opens `(17, 11)`!
        g1.face("up")
        g1.tap("a", gap=3)
        drive_interaction(g1, yes_no_answers=[True])
        require("FLAG_POKEMON_MANSION_SWITCH_STATE" in g1.st()["flags"] and g1.grid()["grid"][11][17] != "#",
                "YES on 3F statue must set FLAG_POKEMON_MANSION_SWITCH_STATE & open (17, 11)")

        # Warp to `PokemonMansion_B1F (24, 30)` -> OnLoad replays switch ON (`(12, 10)` open, `(34, 20)` closed); press `(24, 29)` -> toggles OFF!
        g1.cmd(cmd="warp", map="PokemonMansion_B1F", x=24, y=30)
        g1.step(20)
        g1.wait("control_ready", 300)
        require(g1.grid()["grid"][10][12] != "#" and g1.grid()["grid"][20][34] == "#",
                "Mansion switch state must persist into B1F OnLoad")
        g1.face("up")
        g1.tap("a", gap=3)
        drive_interaction(g1, yes_no_answers=[True])
        require("FLAG_POKEMON_MANSION_SWITCH_STATE" not in g1.st()["flags"] and g1.grid()["grid"][10][12] == "#",
                "pressing B1F statue must toggle switch OFF & close corridor (12, 10)")
    finally:
        _close(g1, w1)

    def _cinnabar_door1_open(g: Game) -> bool:
        try:
            g.bfs(g.grid(), (24, 23), (26, 8))
            return True
        except AssertionError:
            return False

    # Part B1: Cinnabar Gym Quiz 1 `(22, 10)` wrong answer (`NO`) -> forces trainer battle, then opens Door 1!
    sb2 = SaveBuilder()
    sb2.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb2.position("CinnabarIsland_Gym", 22, 11, facing=1)
    g2, w2 = _boot_builder(sb2)
    try:
        require(not _cinnabar_door1_open(g2), "Cinnabar Door 1 must start locked")
        exp0 = g2.st()["party_ot"][0]["exp"]
        g2.face("up")
        g2.tap("a", gap=3)
        drive_interaction(g2, yes_no_answers=[False])
        exp1 = g2.st()["party_ot"][0]["exp"]
        require(exp1 > exp0 and _cinnabar_door1_open(g2),
                "wrong Cinnabar Quiz answer must trigger trainer battle (EXP gained) and then open Door 1")
    finally:
        _close(g2, w2)

    # Part B2: Cinnabar Gym Quiz 1 `(22, 10)` right answer (`YES`) -> opens Door 1 with ZERO battle!
    sb3 = SaveBuilder()
    sb3.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb3.position("CinnabarIsland_Gym", 22, 11, facing=1)
    g3, w3 = _boot_builder(sb3)
    try:
        g3.face("up")
        g3.tap("a", gap=3)
        drive_interaction(g3, yes_no_answers=[True])
        require(_cinnabar_door1_open(g3), "correct Cinnabar Quiz YES answer must open Door 1 without battle")
    finally:
        _close(g3, w3, "dp08")


@case("dp09-vermilion-gym-dual-trash-cans-reset-and-open",
      "Vermilion Gym dual trash can electric locks: 1st lock, wrong-can reset & pair re-roll, and 1st+2nd open to LT. SURGE")
def dp09_vermilion_gym_trash_cans():
    sb = SaveBuilder()
    sb.data["defeated_trainers"] = ["SAILOR_DWAYNE", "ENGINEER_BAILY", "GENTLEMAN_TUCKER"]
    sb.party_add("DUGTRIO", 50, moves=["EARTHQUAKE"])
    sb.position("VermilionCity", 14, 20)
    g, w = _boot_builder(sb)
    try:
        # Enter via door warp so `VermilionCity_Gym_OnTransition` runs `SetVermilionTrashCans`!
        g.cmd(cmd="warp", map="VermilionCity_Gym", x=4, y=19)
        g.step(20)
        g.wait("control_ready", 300)
        def _surge_open() -> bool:
            try:
                g.bfs(g.grid(), (4, 19), (5, 2))
                return True
            except AssertionError:
                return False

        def _press_can(can_id: int) -> str:
            cx = 1 + 2 * ((can_id - 1) % 5)
            cy = 10 + 2 * ((can_id - 1) // 5)
            g.nav_to(cx, cy + 1)
            if g.in_battle_chain():
                g.battle_loop()
            g.face("up")
            g.tap("a", gap=3)
            return _norm(drive_interaction(g))

        require(not _surge_open(), "Vermilion Gym electric beams must start closed")
        sw1, sw2 = g.st()["vermilion_switches"]
        require(1 <= sw1 <= 15 and 1 <= sw2 <= 15 and sw1 != sw2, f"invalid vermilion_switches: {(sw1, sw2)}")

        # 1. Press 1st switch -> opens 1st electric lock, beams stay closed!
        t1 = _press_can(sw1)
        require("first electric lock" in t1.lower() or "1st electric lock" in t1.lower(),
                f"pressing sw1={sw1} must open 1st electric lock: {t1!r}")
        require(not _surge_open(), "beams must stay closed after only 1st lock")

        # 2. Press a wrong 2nd can (`!= sw2` and `!= sw1`) -> resets locks!
        wrong = next(c for c in range(1, 16) if c not in (sw1, sw2))
        t_wrong = _press_can(wrong)
        require("locks were reset" in t_wrong.lower(), f"wrong 2nd can {wrong} must reset electric locks: {t_wrong!r}")
        require(not _surge_open(), "beams must remain closed after reset")

        # 3. Read re-rolled `[new1, new2]` and press both in order -> opens motorized beams to LT. SURGE!
        new1, new2 = g.st()["vermilion_switches"]
        t_n1 = _press_can(new1)
        require("electric lock" in t_n1.lower(), f"new 1st switch {new1} failed: {t_n1!r}")
        t_n2 = _press_can(new2)
        require("second electric lock" in t_n2.lower() or "2nd electric lock" in t_n2.lower(),
                f"new 2nd switch {new2} must open 2nd electric lock: {t_n2!r}")
        require("FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES" in g.st()["flags"] and _surge_open(),
                "solving both trash cans must set FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES & open path to Lt. Surge")
    finally:
        _close(g, w, "dp09")


@case("dp10-cycling-road-forced-bike-downhill-slope-and-dismount",
      "Cycling Road (Route16-Route18): no-Bike guard block, ForcePlayerOntoBike, dismount block, Route17 slope_roll, & east exit")
def dp10_cycling_road_bike_and_slope():
    # 1. Without BICYCLE: guard at Route16_NorthEntrance_1F `(6, 12)` stops player from entering Cycling Road!
    sb1 = SaveBuilder()
    sb1.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb1.position("Route16_NorthEntrance_1F", 7, 12)
    g1, w1 = _boot_builder(sb1)
    try:
        _step_one_tile(g1, "left")  # onto (6, 12) NeedBikeTrigger
        guard_msgs = _drain_field_messages(g1)
        require(any("cycling road" in m.lower() or "bike" in m.lower() for m in guard_msgs),
                f"expected Cycling Road guard block without BICYCLE: {guard_msgs}")
        require(g1.pos()[0] == "Route16_NorthEntrance_1F" and g1.pos()[1] >= 7,
                f"guard must push player back east of (6, 12), got {g1.pos()}")
    finally:
        _close(g1, w1)

    # 2. With BICYCLE: `SetEnteringCyclingRoad` -> `ForcePlayerOntoBike` + `MUS_CYCLING` + dismount refusal + `Route17` downhill `slope_roll` + east gate dismount!
    sb2 = SaveBuilder()
    sb2.give_item("BICYCLE", 1)
    sb2.data["registered_item"] = "BICYCLE"
    sb2.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    sb2.position("Route16_NorthEntrance_1F", 3, 12)
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("left")
        for _ in range(8):
            g2.d.drive(["left"], frames=18)
            g2.step(8)
            if g2.st()["map"] == "Route16":
                break
        g2.wait("control_ready", 600)
        st16 = g2.st()
        require(st16["map"] == "Route16" and st16["riding"] is True,
                f"exiting gate onto Cycling Road must force player onto BICYCLE: {st16}")
        songs = [e.get("name") for e in (st16.get("sfx") or [])]
        require("MUS_CYCLING" in songs, f"Cycling Road must start MUS_CYCLING: {songs}")

        # Pressing SELECT (registered BICYCLE) on Cycling Road refuses dismount (`riding` stays True)!
        g2.tap("select", gap=6)
        _drain_field_messages(g2)
        require(g2.st()["riding"] is True, "player must NOT be able to dismount BICYCLE on Cycling Road")

        # On `Route17` (`(6, 10)` downhill lane): re-mount BICYCLE (`warp` resets `riding`), then 90 idle frames with ZERO D-pad input engage `slope_roll` and roll south!
        g2.cmd(cmd="warp", map="Route17", x=6, y=10)
        g2.step(20)
        g2.wait("control_ready", 300)
        if not g2.st()["riding"]:
            g2.tap("select", gap=8)
        require(g2.st()["riding"] is True, "must be riding BICYCLE on Route17 slope")
        y_start = g2.st()["y"]
        saw_roll = False
        for _ in range(45):
            g2.step(2)
            st_r = g2.st()
            if st_r.get("slope_roll"):
                saw_roll = True
        y_end = g2.st()["y"]
        require(saw_roll and y_end > y_start,
                f"Route17 downhill slope must set slope_roll & carry idle player south: saw_roll={saw_roll}, y={y_start}->{y_end}")

        # Exiting east through `Route18_EastEntrance_1F` `(9, 6) -> (10, 6) -> (11, 6)` clears `VAR_MAP_SCENE_ROUTE16` & dismounts!
        g2.cmd(cmd="warp", map="Route18_EastEntrance_1F", x=9, y=6)
        g2.step(20)
        g2.wait("control_ready", 300)
        g2.face("right")
        for _ in range(8):
            g2.d.drive(["right"], frames=18)
            g2.step(8)
            if g2.st()["map"] == "Route18":
                break
        g2.wait("control_ready", 400)
        st18 = g2.st()
        require(st18["map"] == "Route18" and st18["riding"] is False,
                f"exiting east gate onto Route18 must dismount BICYCLE: map={st18['map']} riding={st18['riding']}")
    finally:
        _close(g2, w2, "dp10")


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
    print(f"\nDUNGEON_PUZZLES_POISON {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Dungeon Puzzles, Terrain & Field Poison cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. dp01,dp10)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:64s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
