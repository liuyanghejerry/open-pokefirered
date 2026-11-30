#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Battle Economy, Pokérus, Repel, Roaming Beasts, Trainer Sight & Struggle Suite (`be01`–`be10`).

Covers Gen 3 progression math, overworld encounter modifiers, roaming legendaries, line-of-sight queues, and Struggle/lock-in rules in US retail Pokémon FireRed (BPRE v1.0):

  be01  `EXP_SHARE` integer split: bench split, fainted holder 0-EXP non-dilution, & participant+holder stack
  be02  `LUCKY_EGG` `1.5x` EXP bonus in both 1v1 Single (`+314`) and 2v2 Double (`+607` vs `+405`) battles
  be03  `AMULET_COIN` non-stacking latch across holder KO (`2x`), `PAY_DAY` `2x` stacking (`+¥400`), & bench non-trigger
  be04  `MACHO_BRACE` & Active (`0x12`) / Cured (`0x10`) `Pokérus` EV multipliers (`4x`/`2x`/`1x`) + FRLG frozen no-spread
  be05  Repel Lead Rule (`IsWildLevelAllowedByRepel`): scans first alive non-Egg mon, skipping slot-0 Egg & fainted mons
  be06  Overworld Encounter Rate Modifiers: `WHITE_FLUTE`/`BLACK_FLUTE` toggle + `ILLUMINATE` vs `STENCH` + `CLEANSE_TAG` + Bike
  be07  Roaming Beast (`ENTEI` Lv50): Pokédex `AREA` live marker, seam-walk adjacency + history, & Warp/`FLY` random jump
  be08  Roaming Beast (`SUICUNE` Lv50): `MEAN_LOOK` Turn-1 trap, persisted HP & `Paralysis` across flee, & KO/catch deactivation
  be09  Trainer Sight (`!`): tall-grass LOS & 2 single trainers sequential 1v1 queue (`SSAnne_2F_Room4`) vs `Double` pair
  be10  `STRUGGLE` (`0 PP` typeless vs `GHOST` + `1/4` dealt recoil + `GAME_STAT_USED_STRUGGLE`) & `UPROAR`/`OUTRAGE` 1-PP lock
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

from double_battle_regression import RING_E0, RING_E1, _pick_slot_move, _resolve_double_round, _start_twins_battle
from field_moves_regression import _wait_field_effect_done
from frlg import Game, ensure_binary, new_run_dir, require
from item_use_regression import use_field_bag_direct
import playthrough_frlg as p
from pokecenter_regression import talk_nurse
from save_builder import SaveBuilder
from sidequests import walk_seam
from ui_cards_options_regression import _close_start_to_overworld, _dex_screen, _dex_top_cursor, _open_start_root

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


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-be-")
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


def _saved(g: Game) -> dict:
    g.save()
    return json.loads(g.save_path.read_text())


def _win_single_trainer_battle(g: Game, facing: str):
    g.face(facing)
    g.tap("a", gap=3)
    fought = False
    for _ in range(1400):
        st = g.st()
        if g.in_battle_chain(st):
            fought = True
            bs = st.get("battle") or {}
            if bs.get("phase") == "menu":
                g.battle_action("FIGHT")
                g.battle_move_to(0)
                g.tap("a", gap=2)
            elif bs.get("phase") == "switch":
                g.tap("b", gap=4)
            else:
                g.tap("a", gap=3)
            continue
        if fought and st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            return
        g.tap("a", gap=3)
    raise AssertionError(f"trainer battle did not complete from {g.pos()}")


@case("be01-exp-share-integer-split-fainted-zero-and-holder-stack",
      "EXP_SHARE integer split: bench split, fainted holder 0-EXP non-dilution, & participant+holder stack")
def be01_exp_share_splits():
    # Run A: Route3 `BUG_CATCHER_COLTON` (Lv10 CATERPIE, Lv10 WEEDLE, Lv10 CATERPIE)
    # Party: [PIKACHU Lv30, MEOWTH Lv10 @ EXP_SHARE, JOLTEON Lv10 hp=0 @ EXP_SHARE]
    sb1 = SaveBuilder()
    sb1.data["battle_style_set"] = True
    sb1.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb1.party_add("MEOWTH", 10, held_item="EXP_SHARE", moves=["SCRATCH"])
    sb1.party_add("JOLTEON", 10, hp=0, held_item="EXP_SHARE", moves=["TACKLE"])
    sb1.position("Route3", 11, 6, facing=4)
    g1, w1 = _boot_builder(sb1)
    try:
        exp0 = [m["exp"] for m in g1.st()["party_ot"]]
        _win_single_trainer_battle(g1, "right")
        exp1 = [m["exp"] for m in g1.st()["party_ot"]]
        deltas = [b - a for a, b in zip(exp0, exp1)]
        require(deltas == [165, 165, 0],
                f"fainted EXP_SHARE holder must get 0 EXP without diluting split ([165, 165, 0]), got {deltas}")
    finally:
        _close(g1, w1)

    # Run B: Route3 `YOUNGSTER_BEN` (Lv11 RATTATA, Lv11 EKANS) with participant ALSO holding `EXP_SHARE`!
    sb2 = SaveBuilder()
    sb2.data["battle_style_set"] = True
    sb2.party_add("PIKACHU", 30, held_item="EXP_SHARE", moves=["THUNDERBOLT"])
    sb2.party_add("MEOWTH", 10, held_item="EXP_SHARE", moves=["SCRATCH"])
    sb2.position("Route3", 16, 4, facing=4)
    g2, w2 = _boot_builder(sb2)
    try:
        exp0 = [m["exp"] for m in g2.st()["party_ot"]]
        _win_single_trainer_battle(g2, "right")
        exp1 = [m["exp"] for m in g2.st()["party_ot"]]
        deltas = [b - a for a, b in zip(exp0, exp1)]
        require(deltas == [207, 69],
                f"participant holding EXP_SHARE must receive participant half + holder share ([207, 69]), got {deltas}")
    finally:
        _close(g2, w2, "be01")


@case("be02-lucky-egg-single-and-double-battle-exp-bonus",
      "LUCKY_EGG 1.5x EXP bonus in both 1v1 Single (+314) and 2v2 Double (+607 vs +405) battles")
def be02_lucky_egg_single_and_double():
    # 1. Single Battle: Route3 `LASS_JANICE` `(19, 9)` (2x Lv9 PIDGEY) -> `+314` (`157 * 2`) EXP!
    sb1 = SaveBuilder()
    sb1.data["battle_style_set"] = True
    sb1.party_add("PIKACHU", 30, held_item="LUCKY_EGG", moves=["THUNDERBOLT"])
    sb1.position("Route3", 20, 9, facing=3)
    g1, w1 = _boot_builder(sb1)
    try:
        e0 = g1.st()["party_ot"][0]["exp"]
        _win_single_trainer_battle(g1, "left")
        e1 = g1.st()["party_ot"][0]["exp"]
        require(e1 - e0 == 314, f"Single battle LUCKY_EGG must award +314 EXP vs 2x Lv9 Pidgey, got +{e1 - e0}")
    finally:
        _close(g1, w1)

    # 2. Double Battle: Route14 `TWINS_KIRI_JAN` (`CHARMANDER` Lv29 + `SQUIRTLE` Lv29) -> `[+607, +405]`!
    sb2 = SaveBuilder().postgame(team=[])
    sb2.flag("TRAINER_FLAGS_TWINS_KIRI_JAN", False)
    sb2.party_add("PIKACHU", 50, held_item="LUCKY_EGG", moves=["THUNDERBOLT"])
    sb2.party_add("JOLTEON", 50, moves=["THUNDERBOLT"])
    sb2.position("Route14", 11, 51, facing=4)
    g2, w2 = _boot_builder(sb2)
    try:
        e0 = [m["exp"] for m in g2.st()["party_ot"]]
        _start_twins_battle(g2)
        _pick_slot_move(g2, 0, 0, RING_E0)
        _pick_slot_move(g2, 1, 0, RING_E1)
        _, done = _resolve_double_round(g2)
        require(done, "Lv50 Pikachu & Jolteon Thunderbolts must KO Twins on Turn 1")
        e1 = [m["exp"] for m in g2.st()["party_ot"]]
        deltas = [b - a for a, b in zip(e0, e1)]
        require(deltas == [607, 405],
                f"Double battle LUCKY_EGG must boost holder 1.5x ([607, 405]), got {deltas}")
    finally:
        _close(g2, w2, "be02")


@case("be03-amulet-coin-nonstack-ko-latch-and-pay-day-double",
      "AMULET_COIN non-stacking latch across holder KO (2x), PAY_DAY 2x stacking (+400), & bench non-trigger")
def be03_amulet_coin_and_pay_day():
    # Run A: Route14 `TWINS_KIRI_JAN` (`¥696` base prize):
    # `[PERSIAN Lv40 hp=1 @ AMULET_COIN (PAY_DAY), PIKACHU Lv50 @ AMULET_COIN (EARTHQUAKE, THUNDERBOLT), JOLTEON Lv50 (THUNDERBOLT)]`
    # Turn 1: Persian outspeeds Pikachu -> hits Squirtle with PAY_DAY (`5 * 40 = 200`), Pikachu uses EARTHQUAKE KOing 1-HP Persian + Charmander!
    # Jolteon replaces Persian and Turn 2 KOs Squirtle -> wallet `1000 + 1392 (2x prize, non-4x) + 400 (2x Pay Day) = 2792`!
    sb1 = SaveBuilder().postgame(team=[])
    sb1.flag("TRAINER_FLAGS_TWINS_KIRI_JAN", False)
    sb1.money(1000)
    sb1.party_add("PERSIAN", 40, hp=1, held_item="AMULET_COIN", ivs=[31] * 6, evs=[0, 0, 0, 252, 0, 0], nature=10, moves=["PAY_DAY"])
    sb1.party_add("PIKACHU", 50, held_item="AMULET_COIN", ivs=[0] * 6, nature=2, moves=["EARTHQUAKE", "THUNDERBOLT"])
    sb1.party_add("JOLTEON", 50, moves=["THUNDERBOLT"])
    sb1.position("Route14", 11, 51, facing=4)
    g1, w1 = _boot_builder(sb1)
    try:
        _start_twins_battle(g1)
        _pick_slot_move(g1, 0, 0, RING_E1)  # Persian PAY_DAY -> Squirtle
        _pick_slot_move(g1, 1, 0, None)     # Pikachu EARTHQUAKE -> hits Persian + foes
        _, done1 = _resolve_double_round(g1, bench_choices=[2])
        if not done1:
            _pick_slot_move(g1, 0, 0, RING_E1)
            _pick_slot_move(g1, 1, 1, RING_E1)
            _, done2 = _resolve_double_round(g1)
            require(done2, "Turn 2 must finish Squirtle")
        require(g1.st()["money"] == 2792,
                f"expected ¥2792 (1000 + 1392 non-stacking 2x Amulet Coin + 400 2x Pay Day), got ¥{g1.st()['money']}")
    finally:
        _close(g1, w1)

    # Run B: Bench-only `AMULET_COIN` never sent into battle -> `1x` prize (`+¥144` vs `LASS_JANICE`)!
    sb2 = SaveBuilder()
    sb2.money(500)
    sb2.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb2.party_add("MEOWTH", 15, held_item="AMULET_COIN", moves=["SCRATCH"])
    sb2.position("Route3", 20, 9, facing=3)
    g2, w2 = _boot_builder(sb2)
    try:
        _win_single_trainer_battle(g2, "left")
        require(g2.st()["money"] == 644,
                f"bench-only AMULET_COIN must NOT double prize (500 + 144 = 644), got ¥{g2.st()['money']}")
    finally:
        _close(g2, w2, "be03")


@case("be04-macho-brace-and-active-cured-pokerus-ev-multipliers",
      "MACHO_BRACE & Active (0x12) / Cured (0x10) Pokerus EV multipliers (4x/2x/1x) + FRLG frozen no-spread")
def be04_macho_brace_and_pokerus():
    # `TWINS_KIRI_JAN` yields +1 Spe (Charmander) + +1 Def (Squirtle) = `[0, 0, 1, 1, 0, 0]` base EVs!
    sb = SaveBuilder().postgame(team=[])
    sb.flag("TRAINER_FLAGS_TWINS_KIRI_JAN", False)
    sb.party_add("PIKACHU", 50, held_item="MACHO_BRACE", pokerus=0x12, moves=["THUNDERBOLT"])
    sb.party_add("JOLTEON", 50, pokerus=0x10, moves=["THUNDERBOLT"])  # Cured Pokérus (`0x10`) still doubles EVs!
    sb.party_add("MEOWTH", 20, held_item="EXP_SHARE", pokerus=0x00, moves=["SCRATCH"])
    sb.position("Route14", 11, 51, facing=4)
    g, w = _boot_builder(sb)
    try:
        _start_twins_battle(g)
        _pick_slot_move(g, 0, 0, RING_E0)
        _pick_slot_move(g, 1, 0, RING_E1)
        _, done = _resolve_double_round(g)
        require(done, "Twins 2v2 battle must finish")

        party = g.st()["party"]
        require(party[0]["evs"] == [0, 0, 4, 4, 0, 0], f"MACHO_BRACE + active Pokerus must grant 4x EVs: {party[0]['evs']}")
        require(party[1]["evs"] == [0, 0, 2, 2, 0, 0], f"cured Pokerus (0x10) must still grant 2x EVs: {party[1]['evs']}")
        require(party[2]["evs"] == [0, 0, 1, 1, 0, 0], f"uninfected EXP_SHARE mon must get 1x EVs: {party[2]['evs']}")
        require([m["pokerus"] for m in party] == [0x12, 0x10, 0x00],
                f"FireRed BPRE (no RTC) must NEVER spread or tick Pokerus bytes: {[m['pokerus'] for m in party]}")

        # Healing at Fuchsia Pokemon Center completes cleanly without any RSE Pokérus lecture!
        g.cmd(cmd="warp", map="FuchsiaCity_PokemonCenter_1F", x=7, y=4)
        g.step(20)
        g.wait("control_ready", 300)
        talk_nurse(g, answer="YES")
        require(g.st()["pokecenter_uses"] == 1, "Nurse Joy heal with active Pokerus must complete normally in FRLG")
    finally:
        _close(g, w, "be04")


@case("be05-repel-first-alive-non-egg-lead-rule",
      "Repel Lead Rule (IsWildLevelAllowedByRepel): scans first alive non-Egg mon, skipping slot-0 Egg & fainted mons")
def be05_repel_lead_rule():
    # Run A: `[EGG, MEWTWO Lv50 hp=0, PIKACHU Lv2]` + `MAX_REPEL` -> skips Egg & fainted Mewtwo, reads Lv2 Pikachu -> Route1 Lv2-5 encounter FIRES!
    sb1 = SaveBuilder()
    sb1.give_item("MAX_REPEL", 1)
    sb1.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    sb1.party_add("MEWTWO", 50, hp=0, moves=["PSYCHIC"])
    sb1.party_add("PIKACHU", 2, moves=["THUNDER_SHOCK"])
    sb1.position("Route1", 12, 28)
    g1, w1 = _boot_builder(sb1)
    try:
        use_field_bag_direct(g1, "MAX_REPEL")
        require(g1.st()["repel"] == 250, "MAX_REPEL must activate")
        encountered = False
        for i in range(180):
            if g1.in_battle_chain():
                g1.wait("battle", 600)
                encountered = True
                break
            tx = 13 if (i % 2 == 0) else 12
            g1.nav_to(tx, 28, fight=False, avoid_grass=False, tries=20)
        require(encountered and g1.st()["repel"] > 0,
                "Repel with [Egg, Fainted Lv50, Alive Lv2] must use Lv2 lead and allow Route1 wild encounters")
    finally:
        _close(g1, w1)

    # Run B: `[PIKACHU Lv2 hp=0, MEWTWO Lv50]` + `SUPER_REPEL` -> skips fainted Lv2 slot 0, reads Lv50 Mewtwo -> 0 encounters over 60 grass steps!
    sb2 = SaveBuilder()
    sb2.give_item("SUPER_REPEL", 1)
    sb2.party_add("PIKACHU", 2, hp=0, moves=["THUNDER_SHOCK"])
    sb2.party_add("MEWTWO", 50, moves=["PSYCHIC"])
    sb2.position("Route1", 12, 28)
    g2, w2 = _boot_builder(sb2)
    try:
        use_field_bag_direct(g2, "SUPER_REPEL")
        for i in range(60):
            require(not g2.in_battle_chain(), f"fainted Lv2 + alive Lv50 must repel all Route1 encounters (failed at step {i})")
            tx = 13 if (i % 2 == 0) else 12
            g2.nav_to(tx, 28, fight=False, avoid_grass=False, tries=20)
    finally:
        _close(g2, w2, "be05")


@case("be06-encounter-rate-modifiers-flutes-cleanse-tag-bike-and-abilities",
      "Overworld Encounter Rate Modifiers: WHITE/BLACK_FLUTE toggle + ILLUMINATE vs STENCH + CLEANSE_TAG + Bike")
def be06_encounter_rate_modifiers():
    def _count_encounters(*, high_mode: bool) -> int:
        sb = SaveBuilder()
        sb.give_item("WHITE_FLUTE", 1)
        sb.give_item("BLACK_FLUTE", 1)
        sb.give_item("BICYCLE", 1)
        sb.data["registered_item"] = "BICYCLE"
        if high_mode:
            sb.party_add("STARYU", 50, ability="ILLUMINATE", moves=["SURF"])
        else:
            sb.party_add("GRIMER", 50, ability="STENCH", held_item="CLEANSE_TAG", moves=["SLUDGE"])
        sb.position("Route1", 12, 28)
        g, w = _boot_builder(sb)
        try:
            if high_mode:
                use_field_bag_direct(g, "WHITE_FLUTE")
                require(g.bag_count("WHITE_FLUTE") == 1 and "FLAG_SYS_WHITE_FLUTE_ACTIVE" in g.st()["flags"],
                        "WHITE_FLUTE must remain in Bag and set FLAG_SYS_WHITE_FLUTE_ACTIVE")
            else:
                # Play WHITE_FLUTE then BLACK_FLUTE -> verifies mutual exclusion!
                use_field_bag_direct(g, "WHITE_FLUTE")
                use_field_bag_direct(g, "BLACK_FLUTE")
                fl = set(g.st()["flags"])
                require(
                    g.bag_count("BLACK_FLUTE") == 1
                    and "FLAG_SYS_BLACK_FLUTE_ACTIVE" in fl
                    and "FLAG_SYS_WHITE_FLUTE_ACTIVE" not in fl,
                    f"BLACK_FLUTE must clear WHITE_FLUTE flag without consuming item: {fl}",
                )
                g.tap("select", gap=8)
                require(g.st()["riding"] is True, "must mount BICYCLE for damped encounter rate")

            hits = 0
            for i in range(90):
                tx = 13 if (i % 2 == 0) else 12
                g.nav_to(tx, 28, fight=False, avoid_grass=False, tries=20)
                if g.in_battle_chain():
                    hits += 1
                    g.wait("battle", 600)
                    g.battle_menu_to(0)
                    g.battle_action("RUN")
                    for _ in range(240):
                        if not g.in_battle_chain():
                            break
                        g.tap("a", gap=3)
                    g.wait("control_ready", 400)
            return hits
        finally:
            _close(g, w, "be06" if not high_mode else None)

    high_hits = _count_encounters(high_mode=True)
    low_hits = _count_encounters(high_mode=False)
    require(high_hits >= 10 and low_hits <= 4 and high_hits >= low_hits + 6,
            f"ILLUMINATE+WHITE_FLUTE ({high_hits}) must strongly exceed STENCH+CLEANSE_TAG+BLACK_FLUTE+Bike ({low_hits})")


@case("be07-roamer-pokedex-area-seam-walk-and-warp-fly-jump",
      "Roaming Beast (ENTEI Lv50): Pokedex AREA live marker, seam-walk adjacency + history, & Warp/FLY random jump")
def be07_roamer_area_seam_and_warp():
    sb = SaveBuilder().postgame(team=[])
    sb.data["dex_seen"] = []
    sb.data["dex_caught"] = []
    sb.party_add("PIDGEOT", 55, moves=["FLY", "WING_ATTACK"])
    sb.dex_seen(["ENTEI"])
    sb.set_roamer(species="ENTEI", level=50, map_name="Route2")
    sb.position("Route1", 12, 35)
    g, w = _boot_builder(sb, automatic_repels=True)
    try:
        # 1. Open `START -> POKéDEX -> RARE POKéMON (cursor 14) -> ENTEI (#244) -> Mon -> AREA` (`state == 9`)!
        _open_start_root(g)
        g.menu_action_to("POKéDEX")
        g.tap("a", gap=8)
        for _ in range(120):
            pd = _dex_screen(g)
            if pd.get("main") == "Top" and pd.get("input_ready"):
                break
            g.step(4)
        for _ in range(25):
            if _dex_top_cursor(_dex_screen(g)) >= 14:
                break
            g.tap("down", gap=4)
        g.tap("a", gap=10)  # A TO Z MODE (`main == "Characteristic"`, `ordered_count == 2`: ENTEI row 0!)
        for _ in range(100):
            pd = _dex_screen(g)
            if pd.get("main") == "Characteristic" and pd.get("input_ready"):
                break
            g.step(4)
        g.tap("a", gap=10)  # Characteristic -> Category page (`main == "Category"`, `state == 5`)
        for _ in range(100):
            pd = _dex_screen(g)
            if pd.get("main") == "Category" and pd.get("state") == 5 and pd.get("input_ready"):
                break
            g.step(4)
        g.tap("a", gap=10)  # Category (state 5) -> Mon zoom page (`main == "Category"`, `state == 17`, `species == 244`)
        for _ in range(120):
            pd = _dex_screen(g)
            if pd.get("main") == "Category" and pd.get("state") == 17 and pd.get("input_ready"):
                break
            g.step(4)
        require(_dex_screen(g).get("species") == 244, f"expected ENTEI (#244) selected: {_dex_screen(g)}")
        g.tap("a", gap=10)  # Category Mon (state 17) -> AREA (`state == 23`)
        saw_area = False
        for _ in range(100):
            if _dex_screen(g).get("state") == 23:
                saw_area = True
                break
            g.step(4)
        require(saw_area, f"expected Pokedex AREA screen (state=23) for roaming ENTEI: {_dex_screen(g)}")
        _close_start_to_overworld(g)

        # 2. Seam walk `Route1 -> PalletTown`: `UpdateLocationHistoryForRoamer` records player's maps & `RoamerMove` steps `ENTEI` to an adjacent route!
        loc_before_seam = _saved(g)["roamer"]["location"]
        walk_seam(g, "down", "PalletTown")
        r_seam = _saved(g)["roamer"]
        require(
            r_seam["location"] != loc_before_seam
            and r_seam["history"][0] == "PalletTown"
            and r_seam["history"][1] == "Route1",
            f"seam crossing must advance player location history & move roamer ({loc_before_seam} -> {r_seam})",
        )

        # 3. `FLY` to `ViridianCity` (`RoamerMoveToOtherLocationSet`): jumps `ENTEI` to a new route!
        from field_travel_playthrough import fly
        prev_loc = r_seam["location"]
        fly(g, "VIRIDIAN_CITY", "ViridianCity")
        r_fly = _saved(g)["roamer"]
        require(r_fly["active"] is True and r_fly["location"] != prev_loc,
                f"FLY warp must jump roamer via RoamerMoveToOtherLocationSet ({prev_loc} -> {r_fly['location']})")
    finally:
        _close(g, w, "be07")


@case("be08-roamer-trap-persisted-hp-status-and-ko-catch-deactivation",
      "Roaming Beast (SUICUNE Lv50): MEAN_LOOK Turn-1 trap, persisted HP & Paralysis across flee, & KO/catch deactivation")
def be08_roamer_trap_persistence_and_deactivation():
    sb = SaveBuilder().postgame(team=[])
    sb.give_item("MAX_REPEL", 10)
    sb.give_item("MASTER_BALL", 2)
    sb.party_add("GENGAR", 49, ivs=[31] * 6, evs=[0, 0, 0, 252, 0, 0], nature=10, moves=["MEAN_LOOK", "THUNDER_WAVE", "NIGHT_SHADE"])
    sb.party_add("PIKACHU", 49, held_item="LIGHT_BALL", ivs=[31] * 6, evs=[0, 0, 0, 252, 252, 0], nature=15, moves=["SPLASH", "THUNDERBOLT"])
    sb.set_roamer(species="SUICUNE", level=50, map_name="Route1", hp=150)
    sb.data["repel_steps"] = 250
    sb.position("Route1", 12, 30)
    g, w = _boot_builder(sb, automatic_repels=False)
    try:
        def _hop_suicune_to_route1():
            for hop_i in range(200):
                st = g.st()
                rm = st.get("roamer") or {}
                if st["map"] == "Route1" and (rm.get("location") == "Route1" or rm.get("map") == st["mid"]):
                    return
                if st.get("repel", 0) == 0:
                    use_field_bag_direct(g, "MAX_REPEL")
                if hop_i < 6:
                    if st["map"] == "Route1":
                        walk_seam(g, "down", "PalletTown")
                    else:
                        walk_seam(g, "up", "Route1")
                else:
                    # Warp `Route1` triggers `RoamerMoveToOtherLocationSet()` uniformly across all 26 Kanto routes!
                    g.cmd(cmd="warp", map="Route1", x=12, y=30)
                    g.step(12)
                    g.wait("control_ready", 200)
            raise AssertionError(f"SUICUNE never reached Route1: {g.st().get('roamer')}")

        def _find_suicune():
            _hop_suicune_to_route1()
            for i in range(600):
                if g.in_battle_chain():
                    g.wait("battle", 600)
                    g.battle_menu_to(0)
                    bs = g.battle_state()
                    require(bs["foe"] == "SUICUNE", f"expected roaming SUICUNE, got {bs}")
                    return bs
                if g.st().get("repel", 0) == 0:
                    use_field_bag_direct(g, "MAX_REPEL")
                tx = 13 if (i % 2 == 0) else 12
                g.nav_to(tx, 28, fight=False, avoid_grass=False, tries=25)
            raise AssertionError("roaming SUICUNE did not appear on Route1 within 600 grass steps")

        def _use_single_move(slot_idx: int):
            g.battle_menu_to(0)
            g.battle_action("FIGHT")
            g.battle_move_to(slot_idx)
            g.tap("a", gap=2)
            for _ in range(360):
                bs = g.battle_state()
                if not bs or bs.get("phase") == "menu":
                    return bs
                g.tap("a", gap=3)
            raise AssertionError("single move turn did not settle")

        # 1. Encounter SUICUNE (`150 HP`): Turn 1 `MEAN_LOOK` traps SUICUNE so it CANNOT flee!
        b0 = _find_suicune()
        require(b0["foe_hp"] == 150, f"expected initial 150 HP SUICUNE: {b0}")
        b1 = _use_single_move(0)  # MEAN_LOOK
        require(b1 is not None and g.in_battle_chain(), "MEAN_LOOK must prevent SUICUNE from fleeing on Turn 1")

        # 2. Paralyze (`THUNDER_WAVE`) + wound (`NIGHT_SHADE` = `-49 HP` -> `101 HP`), then switch to `PIKACHU` so `MEAN_LOOK` lifts & `SUICUNE` flees!
        _use_single_move(1)  # THUNDER_WAVE
        b3 = _use_single_move(2)  # NIGHT_SHADE (-49 HP)
        wounded_hp = b3["foe_hp"]
        require(wounded_hp < 150, f"NIGHT_SHADE must wound trapped SUICUNE (<150 HP), got {wounded_hp}")
        g.switch_in(1)
        for _ in range(360):
            if not g.in_battle_chain():
                break
            g.tap("a", gap=3)
        g.wait("control_ready", 400)

        r_fled = _saved(g)["roamer"]
        require(r_fled["active"] is True and r_fled["hp"] == wounded_hp and r_fled["status"] == "Paralysis",
                f"fleeing roamer must persist wounded HP ({wounded_hp}) & Paralysis: {r_fled}")

        # 3. Relocate `SUICUNE` back to `Route1`, save snapshot, then test BOTH KO and Catch deactivation!
        _hop_suicune_to_route1()
        g.save()
        snap_bytes = g.save_path.read_bytes()

        # Branch A: Re-encounter SUICUNE -> carries `wounded_hp`! KO it (`THUNDERBOLT`, slot 1) -> `active == False`!
        g.party_lead(1)  # PIKACHU (SPLASH, THUNDERBOLT)
        b_re = _find_suicune()
        require(b_re["foe_hp"] == wounded_hp, f"re-encountered SUICUNE must keep HP={wounded_hp}, got {b_re['foe_hp']}")
        while g.in_battle_chain():
            bs = g.battle_state() or {}
            if bs.get("phase") == "menu":
                g.battle_action("FIGHT")
                g.battle_move_to(1)
                g.tap("a", gap=2)
            else:
                g.tap("a", gap=3)
        g.wait("control_ready", 400)
        require(_saved(g)["roamer"]["active"] is False, "KOing roamer in BPRE v1.0 must set roamer.active = False")
        g.close()
        g = None

        # Branch B: Reload pre-KO snapshot -> catch SUICUNE with `MASTER_BALL` -> `active == False` & joins party!
        (w / "save.json").write_bytes(snap_bytes)
        g = Game(save_path=w / "save.json", cwd=w, automatic_repels=False)
        g.wait("control_ready", 400)
        b_re2 = _find_suicune()
        require(b_re2["foe_hp"] == wounded_hp, "reloaded snapshot must preserve wounded SUICUNE HP")
        res_c = g.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
        require(res_c == "caught" and _saved(g)["roamer"]["active"] is False,
                "catching roamer with MASTER_BALL must deactivate roamer")
    finally:
        _close(g, w, "be08")


@case("be09-trainer-sight-grass-and-dual-single-queue-vs-double-pair",
      "Trainer Sight (!): tall-grass LOS & 2 single trainers sequential 1v1 queue (SSAnne_2F_Room4) vs Double pair")
def be09_trainer_sight_queue_vs_double():
    # Run A: `SSAnne_2F_Room4` `(4, 5) -> (3, 5)` enters sight of BOTH `GENTLEMAN_LAMAR (0, 5)` and `LASS_DAWN (3, 3)`!
    # FireRed BPRE v1.0 runs two SEQUENTIAL 1v1 Single Battles with ZERO movement inputs between them!
    sb1 = SaveBuilder()
    sb1.data["battle_style_set"] = True
    sb1.party_add("PIKACHU", 55, moves=["THUNDERBOLT"])
    sb1.party_add("JOLTEON", 55, moves=["THUNDERBOLT"])
    sb1.position("SSAnne_2F_Room4", 4, 5)
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("left")
        g1.d.drive(["left"], frames=16)  # ONLY movement input!
        battles_won = 0
        in_one = False
        for _ in range(2400):
            st = g1.st()
            require(st.get("dbattle") is None, "2 separate single trainers in FRLG must NEVER merge into a DoubleBattle")
            if g1.in_battle_chain(st):
                in_one = True
                bs = st.get("battle") or {}
                if bs.get("phase") == "menu":
                    g1.battle_action("FIGHT")
                    g1.battle_move_to(0)
                    g1.tap("a", gap=2)
                elif bs.get("phase") == "switch":
                    g1.tap("b", gap=4)
                else:
                    g1.tap("a", gap=3)
                continue
            if in_one:
                battles_won += 1
                in_one = False
                if battles_won == 2:
                    break
            g1.tap("a", gap=3)  # Zero D-pad presses! 2nd trainer immediately `!`-approaches on unlock!
        g1.wait("control_ready", 400)
        require(battles_won == 2, f"stepping onto shared LOS tile (3, 5) must run 2 sequential 1v1 battles, got {battles_won}")
    finally:
        _close(g1, w1)

    # Run B: `Route14` `(12, 53) -> (12, 52)` across tall grass into `TWINS_KIRI_JAN` -> 1 `2v2 DoubleBattle` marks both defeated!
    sb2 = SaveBuilder().postgame(team=[])
    sb2.flag("TRAINER_FLAGS_TWINS_KIRI_JAN", False)
    sb2.party_add("PIKACHU", 55, moves=["THUNDERBOLT"])
    sb2.party_add("JOLTEON", 55, moves=["THUNDERBOLT"])
    sb2.position("Route14", 12, 53)
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        g2.d.drive(["up"], frames=16)
        _start_twins_battle(g2)
        _pick_slot_move(g2, 0, 0, RING_E0)
        _pick_slot_move(g2, 1, 0, RING_E1)
        _, done = _resolve_double_round(g2)
        require(done, "Twins 2v2 must finish")
        # Step right onto Jan's sight column `(13, 52)` -> no second battle!
        g2.face("right")
        g2.d.drive(["right"], frames=16)
        g2.step(30)
        require(not g2.in_battle_chain() and not g2.st().get("script"),
                "defeating Double pair must mark both Twins defeated")
    finally:
        _close(g2, w2, "be09")


@case("be10-struggle-typeless-recoil-stat-and-uproar-outrage-one-pp-lock",
      "STRUGGLE (0 PP typeless vs GHOST + 1/4 dealt recoil + GAME_STAT_USED_STRUGGLE) & UPROAR/OUTRAGE 1-PP lock")
def be10_struggle_and_lock_in_moves():
    # Run A: `STRUGGLE` (`0 PP` `KARATE_CHOP`) vs `PokemonTower_3F` `CHANNELER_PATRICIA` (`GASTLY` Lv22)!
    sb1 = SaveBuilder()
    sb1.give_item("SILPH_SCOPE", 1)
    sb1.party_add("PRIMEAPE", 38, moves=["KARATE_CHOP"], pp=[0])
    sb1.position("PokemonTower_3F", 10, 15, facing=1)
    g1, w1 = _boot_builder(sb1)
    try:
        require(g1.st()["struggle_uses"] == 0, "GAME_STAT_USED_STRUGGLE must start at 0")
        max_hp = g1.st()["party"][0]["max"]
        g1.face("up")
        g1.tap("a", gap=3)
        for _ in range(400):
            if (g1.battle_state() or {}).get("phase") == "menu":
                break
            g1.tap("a", gap=3)
        foe_hp0 = g1.battle_state()["foe_hp"]

        # Press A on FIGHT -> skips `moves` menu (`all_moves_unusable`), prints `"has no moves left!"`, hits `GASTLY` typelessly!
        g1.battle_action("FIGHT")
        seen_msgs: list[str] = []
        for _ in range(800):
            st = g1.st()
            if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                break
            bs = st.get("battle") or {}
            require(bs.get("phase") != "moves", "0-PP FIGHT must bypass move selection menu and use STRUGGLE")
            m = _norm(bs.get("msg"))
            if m and m not in seen_msgs:
                seen_msgs.append(m)
            if bs.get("phase") == "menu":
                g1.battle_action("FIGHT")
            else:
                g1.tap("a", gap=3)

        joined = " ".join(seen_msgs)
        require("no moves left" in joined.lower() and "struggle" in joined.lower(),
                f"expected 'has no moves left!' + 'STRUGGLE': {seen_msgs}")
        expected_recoil = max(1, foe_hp0 // 4)
        hp_after = g1.st()["party"][0]["hp"]
        require(hp_after == max_hp - expected_recoil,
                f"Gen 3 STRUGGLE recoil must be max(1, dealt//4)={expected_recoil} (hp {max_hp} -> {max_hp - expected_recoil}), got {hp_after}")
        require(g1.st()["struggle_uses"] >= 1,
                f"STRUGGLE must increment GAME_STAT_USED_STRUGGLE, got {g1.st()['struggle_uses']}")
    finally:
        _close(g1, w1)

    # Run B: `UPROAR` & `OUTRAGE` vs `Route3` `BUG_CATCHER_COLTON` (3 mons, `SET` style): auto-locks Turn 2 & spends ONLY `1 PP` total!
    for move_name, sp_name, base_pp in (("UPROAR", "DODRIO", 10), ("OUTRAGE", "DRAGONITE", 15)):
        sb2 = SaveBuilder()
        sb2.data["battle_style_set"] = True
        sb2.party_add(sp_name, 55, moves=[move_name, "AGILITY"])
        sb2.position("Route3", 11, 6, facing=4)
        g2, w2 = _boot_builder(sb2)
        try:
            g2.face("right")
            g2.tap("a", gap=3)
            for _ in range(400):
                if (g2.battle_state() or {}).get("phase") == "menu":
                    break
                g2.tap("a", gap=3)
            # Pick `move_name` ONCE on Turn 1; then press ONLY `A` on `menu` if fatigue unlocks on Turn 3, verifying Turn 2 NEVER visits `moves` and total PP spent for the lock is 1!
            g2.battle_action("FIGHT")
            g2.battle_move_to(0)
            g2.tap("a", gap=2)
            menu_visits_after_t1 = 0
            for _ in range(1200):
                st = g2.st()
                if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                    break
                bs = st.get("battle") or {}
                if bs.get("phase") == "menu":
                    menu_visits_after_t1 += 1
                    # Turn 2 MUST be auto-locked (so if `menu` appears again, at least 2 mons are already down -> `foe_idx` / 3rd mon)!
                    pp_now = bs["pp"][0]
                    require(pp_now == base_pp - 1,
                            f"{move_name} locked continuation turns must deduct 0 extra PP (expected {base_pp - 1}, got {pp_now})")
                    g2.battle_action("FIGHT")
                    g2.battle_move_to(0)
                    g2.tap("a", gap=2)
                else:
                    g2.tap("a", gap=3)
            # Across all 3 mons, `menu_visits_after_t1` is either 0 (3-turn lock swept all 3 mons -> 1 PP spent!) or 1 (2-turn lock swept 2 mons for 1 PP, then Turn 3 spent 1 more PP = 2 PP)!
            pp_end = g2.st()["party"][0]["pp"][0]
            expected_pp = base_pp - 1 - menu_visits_after_t1
            require(menu_visits_after_t1 <= 1 and pp_end == expected_pp,
                    f"{move_name} must auto-lock >=2 turns spending 1 PP per lock: visits={menu_visits_after_t1}, pp={pp_end}/{base_pp}")
        finally:
            _close(g2, w2, "be10" if move_name == "OUTRAGE" else None)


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
    print(f"\nBATTLE_ECONOMY_SIGHT {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Battle Economy, Roamer, Sight & Struggle cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. be01,be10)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:68s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
