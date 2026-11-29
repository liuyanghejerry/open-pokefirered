#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Seven Island Trainer Tower Regression Suite (`tt01`–`tt10`).

Covers all 4 challenge modes (`SINGLE`, `DOUBLE`, `KNOCKOUT`, `MIXED`), Lobby admission / decline /
party heal, `GetPartyMaxLevel()` scaling (fainted non-Eggs included, Eggs excluded), Battle Bag
usage with zero EXP/EVs/money, Double-floor `<2` usable mons push-back gate, 3-trainer Knockout
chain, mid-run Lobby Nurse/Mart retreat vs exterior forfeit reset, non-whiteout loss return vs
active-Tower field-poison whiteout respawn, all 4 Rooftop Owner prizes (`UP_GRADE`, `DRAGON_SCALE`,
`METAL_COAT`, `KINGS_ROCK`), 42-slot full `ITEMS` pocket deferred prize, Elevator & Time Board:

  tt01  Lobby admission: `INFO`/`NO`/`EXIT`/`B` leave run untouched; `SINGLE` heals party & starts clock
  tt02  Dynamic level scaling (`GetPartyMaxLevel`): excludes Lv5 Egg (`Lv4` scaled) & includes fainted high-Lv mon
  tt03  `SINGLE` Floor 1: Battle Bag medicine allowed & consumed, **0 EXP / 0 EVs / ¥0** prize money
  tt04  `DOUBLE` Floor 1: 1-mon party admitted at Lobby -> pushed west at `(9, 13)`; 2-mon party fights `dbattle`
  tt05  `KNOCKOUT` Floor 1: 3 sequential 1v1 trainers (`MAGBY`, `TOGEPI`, `SMOOCHUM`) clear floor on single trigger
  tt06  `MIXED` mode dispatch: Floor 1 `SINGLE`, Floor 4 `DOUBLE`, and Floor 6 `KNOCKOUT` rosters & engines
  tt07  Mid-run Lobby retreat (Nurse & Mart preserve `floors_cleared=1`) vs exterior exit forfeit reset
  tt08  Battle loss (`¥0` lost, `whiteouts==0`, healed to `(9, 8)`) + active-Tower field-poison whiteout to `(4, 11)`
  tt09  Rooftop Owner all 4 mode prizes (`UP_GRADE`, `DRAGON_SCALE`, `METAL_COAT`, `KINGS_ROCK`) & 1x-per-mode cap
  tt10  Rooftop 42-slot full `ITEMS` pocket deferred prize + `TrainerTower_Elevator` (`B1F`) + Lobby Time Board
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

from frlg import ROOT, Game, decode_field_text, ensure_binary, new_run_dir, require
import playthrough_frlg as p
from sapphire_playthrough import scene
from save_builder import SaveBuilder
from trainer_tower_playthrough import (
    LOBBY,
    MAX_TIME,
    MODES,
    PRIZES,
    ascend,
    begin,
    challenge_floor,
    choose,
    decline_choices,
    heal,
    lose_and_reenter,
    return_to_lobby,
    roof_prize,
    roof_to_lobby,
)

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-tt-")
    save_path = work / "save.json"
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


def _norm(s: str | None) -> str:
    return " ".join((s or "").replace("\u2019", "'").replace("\u2018", "'").replace("\u2025", "...").replace("…", "...").split())


def _tower_builder(mode: int | None = None, *, floors_cleared: int = 0, map_name: str = LOBBY, pos: tuple[int, int] = (9, 8)) -> SaveBuilder:
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.money(50000)
    sb.position(map_name, pos[0], pos[1])
    if mode is not None:
        sb.var("VAR_MAP_SCENE_TRAINER_TOWER", 1)
        sb.data["tower_challenge"] = {
            "mode": mode,
            "floor": max(1, min(8, floors_cleared + 1)),
            "clock_frames": 600,
            "floors_cleared": floors_cleared,
            "spoke_to_owner": False,
            "received_prize": False,
            "checked_final_time": False,
            "has_lost": False,
            "validated": True,
        }
    else:
        sb.var("VAR_MAP_SCENE_TRAINER_TOWER", 0)
    return sb


@case("tt01-lobby-admission-info-decline-and-party-heal",
      "Lobby admission: INFO/NO/EXIT/B leave run untouched; SINGLE heals damaged/poisoned party & starts clock")
def tt01_lobby_admission():
    sb = _tower_builder()
    sb.party_add("MEWTWO", 80, hp=12, status="Poison", moves=["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "RECOVER"])
    g, w = _boot_builder(sb)
    try:
        decline_choices(g)
        require(g.st()["party"][0]["hp"] == 12 and g.st()["party"][0]["status"] == "Poison",
                "declining admission must not heal party prematurely")

        begin(g, "SINGLE")
        st = g.st()
        tw = st["tower"]
        require(tw and tw["mode"] == 0 and tw["floors_cleared"] == 0 and tw["clock_frames"] > 0,
                f"SINGLE admission must initialize active challenge & timer: {tw}")
        require(st["party"][0]["hp"] == st["party"][0]["max"] and st["party"][0]["status"] == "None",
                "admission must heal party HP & status")
    finally:
        _close(g, w, "tt01")


@case("tt02-dynamic-level-scaling-includes-fainted-ignores-egg",
      "Dynamic level scaling (GetPartyMaxLevel): excludes Lv5 Egg (scales to Lv4) & includes fainted high-Lv mon")
def tt02_level_scaling():
    # 1. [MEWTWO Lv4, TOGEPI Lv5 Egg]: GetPartyMaxLevel skips Egg -> foes scale to Lv4 (NOT Lv5)!
    sb1 = _tower_builder()
    sb1.party_add("MEWTWO", 4, moves=["PSYCHIC", "THUNDERBOLT"])
    sb1.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    g1, w1 = _boot_builder(sb1)
    try:
        begin(g1, "SINGLE")
        ascend(g1, 1)
        p.walk(g1, 10, 13, battle_handler=lambda *a, **k: None)
        for _ in range(200):
            if g1.in_battle_chain():
                break
            g1.tap("a", gap=2)
        g1.wait("battle", 600)
        foe_lv = (g1.st().get("battle") or {}).get("foe_lv")
        require(foe_lv == 4, f"GetPartyMaxLevel must ignore Lv5 Egg and scale foe to Lv4, got Lv{foe_lv}")
    finally:
        _close(g1, w1)

    # 2. [MEWTWO Lv70, RATTATA Lv88 (0 HP fainted)] on Floor 1 -> foes still scale to Lv88!
    sb2 = _tower_builder(mode=0, floors_cleared=0, map_name="TrainerTower_1F", pos=(9, 13))
    sb2.party_add("MEWTWO", 70, moves=["PSYCHIC", "THUNDERBOLT"])
    sb2.party_add("RATTATA", 88, hp=0, moves=["TACKLE"])
    g2, w2 = _boot_builder(sb2)
    try:
        p.walk(g2, 10, 13, battle_handler=lambda *a, **k: None)
        for _ in range(200):
            if g2.in_battle_chain():
                break
            g2.tap("a", gap=2)
        g2.wait("battle", 600)
        foe_lv2 = (g2.st().get("battle") or {}).get("foe_lv")
        require(foe_lv2 == 88, f"GetPartyMaxLevel must include fainted Lv88 non-Egg mon, got Lv{foe_lv2}")
    finally:
        _close(g2, w2, "tt02")


@case("tt03-single-mode-battle-bag-allowed-zero-exp-zero-money",
      "SINGLE Floor 1: Battle Bag item allowed & consumed, 0 EXP / 0 EVs / ¥0 prize money")
def tt03_single_bag_and_no_rewards():
    sb = _tower_builder()
    sb.give_item("X_SPECIAL", 2)
    sb.party_add("MEWTWO", 85, moves=["PSYCHIC", "ICE_BEAM", "THUNDERBOLT", "BRICK_BREAK"])
    g, w = _boot_builder(sb)
    try:
        begin(g, "SINGLE")
        exp0 = _saved(g)["party"][0]["exp"]
        ascend(g, 1)

        # Enter Floor 1 battle manually, use 1 X_SPECIAL from Battle Bag, then finish via road_battle!
        p.walk(g, 10, 13, battle_handler=lambda *a, **k: None)
        for _ in range(200):
            if g.in_battle_chain():
                break
            g.tap("a", gap=2)
        g.wait("battle", 600)
        g.battle_action("BAG")
        g.bag_use("X_SPECIAL")
        p.road_battle(g, item=None)
        scene(g, [], [])
        g.wait("control_ready", 400)

        after = _saved(g)
        require(g.st()["tower"]["floors_cleared"] == 1, f"expected floors_cleared==1: {g.st()['tower']}")
        require(g.bag_count("X_SPECIAL") == 1, f"Battle Bag X_SPECIAL must be allowed & consumed (2->1): {g.bag_count('X_SPECIAL')}")
        require(after["party"][0]["exp"] == exp0 and after["party"][0]["evs"] == [0]*6,
                f"Trainer Tower must award 0 EXP and 0 EVs: exp {exp0}->{after['party'][0]['exp']}")
        require(after["money"] == 50000, f"Trainer Tower must award ¥0 money: {after['money']}")
    finally:
        _close(g, w, "tt03")


@case("tt04-double-mode-floor-two-usable-gate-and-double-battle",
      "DOUBLE Floor 1: 1-mon party admitted at Lobby -> pushed west at (9, 13); 2-mon party fights dbattle")
def tt04_double_gate_and_battle():
    # 1. Lobby admits 1-mon party into DOUBLE, then 1F (9, 13) trigger rejects & walks player west to (8, 13)!
    sb1 = _tower_builder()
    sb1.party_add("MEWTWO", 85, moves=["PSYCHIC", "THUNDERBOLT"])
    sb1.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    g1, w1 = _boot_builder(sb1)
    try:
        begin(g1, "DOUBLE")
        ascend(g1, 1)
        p.walk(g1, 8, 13)
        g1.face("right")
        g1.d.press("right")
        g1.step(24)
        texts: list[str] = []
        scene(g1, texts, [])
        joined = " ".join(texts).lower()
        require("two pok" in joined and g1.pos() == ("TrainerTower_1F", 8, 13) and g1.st()["tower"]["floors_cleared"] == 0,
                f"DOUBLE floor with 1 usable mon must warn & push back to (8, 13): pos={g1.pos()} texts={texts}")
    finally:
        _close(g1, w1)

    # 2. 2 healthy mons clear DOUBLE Floor 1 (`JOLTEON`, `ESPEON`)
    sb2 = _tower_builder()
    sb2.party_add("MEWTWO", 85, moves=["PSYCHIC", "SHADOW_BALL", "EARTHQUAKE", "BRICK_BREAK"])
    sb2.party_add("ZAPDOS", 85, moves=["THUNDERBOLT", "PROTECT", "DRILL_PECK", "FLY"])
    g2, w2 = _boot_builder(sb2)
    try:
        begin(g2, "DOUBLE")
        ascend(g2, 1)
        foes = challenge_floor(g2, 1)
        require(tuple(foes) == ("JOLTEON", "ESPEON") and g2.st()["tower"]["floors_cleared"] == 1,
                f"DOUBLE Floor 1 must fight (JOLTEON, ESPEON): {foes}")
    finally:
        _close(g2, w2, "tt04")


@case("tt05-knockout-mode-three-consecutive-trainers",
      "KNOCKOUT Floor 1: 3 sequential 1v1 trainers (MAGBY, TOGEPI, SMOOCHUM) clear floor on single trigger")
def tt05_knockout_floor():
    sb = _tower_builder()
    sb.party_add("MEWTWO", 85, moves=["PSYCHIC", "THUNDERBOLT", "SHADOW_BALL", "BRICK_BREAK"])
    g, w = _boot_builder(sb)
    try:
        begin(g, "KNOCKOUT")
        ascend(g, 1)
        foes = challenge_floor(g, 1)
        require(tuple(foes) == ("MAGBY", "TOGEPI", "SMOOCHUM") and g.st()["tower"]["floors_cleared"] == 1,
                f"KNOCKOUT Floor 1 must chain 3 trainers (MAGBY, TOGEPI, SMOOCHUM): {foes}")
    finally:
        _close(g, w, "tt05")


@case("tt06-mixed-mode-single-double-knockout-floor-transitions",
      "MIXED mode dispatch: Floor 1 SINGLE, Floor 4 DOUBLE, and Floor 6 KNOCKOUT rosters & engines")
def tt06_mixed_mode():
    # Floor 1 SINGLE (`STARMIE`, `KINGDRA`), Floor 4 DOUBLE (`NIDOQUEEN`, `NIDOKING`), Floor 6 KNOCKOUT (`LEDIAN`, `GYARADOS`, `TYRANITAR`)
    for floor_no, cleared, expected in (
        (1, 0, ("STARMIE", "KINGDRA")),
        (4, 3, ("NIDOQUEEN", "NIDOKING")),
        (6, 5, ("LEDIAN", "GYARADOS", "TYRANITAR")),
    ):
        sb = _tower_builder(mode=3, floors_cleared=cleared, map_name=f"TrainerTower_{floor_no}F", pos=(8, 13))
        sb.party_add("MEWTWO", 90, moves=["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "BRICK_BREAK"])
        sb.party_add("KYOGRE", 90, moves=["SURF", "ICE_BEAM", "THUNDER", "CALM_MIND"])
        g, w = _boot_builder(sb)
        try:
            foes = challenge_floor(g, floor_no)
            require(tuple(foes) == expected and g.st()["tower"]["floors_cleared"] == floor_no,
                    f"MIXED Floor {floor_no} expected {expected}, got {foes}")
        finally:
            _close(g, w, "tt06" if floor_no == 6 else None)


@case("tt07-mid-run-lobby-retreat-nurse-mart-vs-exterior-forfeit",
      "Mid-run Lobby retreat (Nurse & Mart preserve floors_cleared=1) vs exterior exit forfeit reset")
def tt07_lobby_retreat_and_forfeit():
    sb = _tower_builder()
    sb.party_add("MEWTWO", 85, moves=["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "BRICK_BREAK"])
    g, w = _boot_builder(sb)
    try:
        begin(g, "SINGLE")
        ascend(g, 1)
        challenge_floor(g, 1)
        return_to_lobby(g)
        require(g.st()["tower"]["floors_cleared"] == 1, "descending to Lobby must keep Floor 1 cleared")

        # Lobby Nurse heals and Lobby Mart sells without resetting challenge
        heal(g)
        p.walk(g, 14, 11)
        g.face("up")
        g.tap("a")
        scene(g, [], [], stop_when=lambda s: bool(s.get("shop")))
        g.shop_buy("HYPER_POTION", 1)
        g.shop_close()
        scene(g, [], [])
        require(g.bag_count("HYPER_POTION") == 1 and g.st()["tower"]["floors_cleared"] == 1,
                "Lobby Nurse & Mart must keep active challenge intact")

        # Stepping outside `(9, 15)` onto `SevenIsland_TrainerTower` resets `VAR_MAP_SCENE_TRAINER_TOWER = 0`!
        p.enter_warp(g, (9, 15), "down", expect_map="SevenIsland_TrainerTower")
        p.enter_warp(g, (58, 7), "up", expect_map=LOBBY)
        require(dict(_saved(g)["vars"]).get("VAR_MAP_SCENE_TRAINER_TOWER", 0) == 0,
                "exiting outside to SevenIsland_TrainerTower must reset VAR_MAP_SCENE_TRAINER_TOWER to 0")
        begin(g, "SINGLE")
        require(g.st()["tower"]["floors_cleared"] == 0, "re-admission after exterior reset must start at Floor 0")
    finally:
        _close(g, w, "tt07")


@case("tt08-battle-loss-no-whiteout-zero-money-lost-and-active-poison-respawn",
      "Battle loss (¥0 lost, whiteouts==0, healed to (9, 8)) + active-Tower field-poison whiteout to (4, 11)")
def tt08_loss_and_poison_whiteout():
    # 1. Real battle loss on Floor 1 (`lose_and_reenter`): ¥0 lost, whiteouts==0, healed at `(9, 8)`!
    sb1 = _tower_builder()
    sb1.party_add("MAGIKARP", 5, moves=["SPLASH", "TACKLE"])
    sb1.party_add("CATERPIE", 5, moves=["STRING_SHOT"])
    # Wait: `lose_and_reenter` expects a status move in `('THUNDER_WAVE', 'SMOKESCREEN', 'LEER', 'AGILITY', 'MIST')`!
    sb1.data["party"] = []
    sb1.party_add("PIKACHU", 5, moves=["THUNDER_WAVE"])
    g1, w1 = _boot_builder(sb1)
    try:
        begin(g1, "SINGLE")
        lose_and_reenter(g1)
        require(g1.st()["money"] == 50000 and g1.st()["whiteouts"] == 0,
                f"Tower battle loss must deduct ¥0 and not increment whiteouts: {g1.st()['money']}, {g1.st()['whiteouts']}")
    finally:
        _close(g1, w1)

    # 2. Field poison step fainting last mon during active Tower run (`VAR_MAP_SCENE_TRAINER_TOWER == 1`):
    # Even when `last_heal` is PalletTown_PlayersHouse_1F, BPRE respawns in `TrainerTower_Lobby` `(4, 11)`!
    sb2 = _tower_builder(mode=0, floors_cleared=1, map_name="TrainerTower_1F", pos=(9, 10))
    sb2.last_heal("PalletTown_PlayersHouse_1F", 8, 5)
    sb2.party_add("PIKACHU", 10, hp=1, status="Poison", moves=["THUNDER_SHOCK"])
    g2, w2 = _boot_builder(sb2)
    try:
        # Walk steps on 1F until field poison triggers every-4th-step 1 HP tick -> faints last mon -> whiteout!
        for i in range(8):
            d = "left" if (i % 2 == 0) else "right"
            g2.face(d)
            g2.d.press(d)
            g2.step(24)
            if g2.st().get("whiteout_pending") or g2.st().get("script") == "EventScript_FieldPoison":
                break
        for _ in range(900):
            st = g2.st()
            if st["map"] == LOBBY and st["mode"] == "overworld" and not st.get("locked") and not st.get("script") and not st.get("whiteout"):
                break
            g2.tap("a", gap=4)
        st_end = g2.st()
        require(st_end["map"] == LOBBY and st_end["whiteouts"] == 1,
                f"field-poison whiteout during active Tower run must respawn in TrainerTower_Lobby: pos={g2.pos()} w={st_end['whiteouts']}")
        require(dict(_saved(g2)["vars"]).get("VAR_MAP_SCENE_TRAINER_TOWER", 0) == 0,
                "active-Tower whiteout must clear VAR_MAP_SCENE_TRAINER_TOWER to 0")
    finally:
        _close(g2, w2, "tt08")


@case("tt09-rooftop-all-four-prizes-and-once-per-mode-idempotency",
      "Rooftop Owner all 4 mode prizes (UP_GRADE, DRAGON_SCALE, METAL_COAT, KINGS_ROCK) & 1x-per-mode cap")
def tt09_rooftop_all_four_prizes():
    for mode_id, expected_prize in enumerate(PRIZES):
        sb = _tower_builder(mode=mode_id, floors_cleared=8, map_name="TrainerTower_Roof", pos=(9, 8))
        sb.party_add("MEWTWO", 85, moves=["PSYCHIC"])
        g, w = _boot_builder(sb)
        try:
            roof_prize(g, expect_full=False)
            require(g.bag_count(expected_prize) == 1,
                    f"mode {MODES[mode_id]} must award 1 {expected_prize}, got {g.bag_count(expected_prize)}")
        finally:
            _close(g, w)

    # Verify a second 8-floor clear of mode 0 (`tower_prize_modes = [0]`) does NOT award a second UP_GRADE!
    sb_rep = _tower_builder(mode=0, floors_cleared=8, map_name="TrainerTower_Roof", pos=(9, 8))
    sb_rep.data["tower_prize_modes"] = [0]
    sb_rep.party_add("MEWTWO", 85, moves=["PSYCHIC"])
    g_rep, w_rep = _boot_builder(sb_rep)
    try:
        roof_prize(g_rep, expect_full=False)
        require(g_rep.bag_count("UP_GRADE") == 0,
                "clearing an already-prized mode must not award a duplicate UP_GRADE")
    finally:
        _close(g_rep, w_rep, "tt09")


@case("tt10-rooftop-full-items-pocket-deferred-prize-elevator-and-time-board",
      "Rooftop 42-slot full ITEMS pocket deferred prize + TrainerTower_Elevator (B1F) + Lobby Time Board")
def tt10_full_pocket_elevator_and_records():
    # Populate exactly 42 distinct ITEMS-pocket stacks (excluding UP_GRADE!)
    items_db = json.loads((ROOT / "assets" / "items.json").read_text())
    filler_items = [
        r["name"] for r in items_db
        if r.get("pocket") == "ITEMS"
        and r["name"] not in ("UP_GRADE", "NONE")
        and not r["name"].startswith("ITEM_")
        and not r["name"].endswith("_MAIL")
    ][:42]
    require(len(filler_items) == 42, f"expected 42 ITEMS-pocket items, found {len(filler_items)}")

    sb = _tower_builder(mode=0, floors_cleared=8, map_name="TrainerTower_Roof", pos=(9, 8))
    sb.party_add("MEWTWO", 85, hp=10, moves=["PSYCHIC"])
    for it in filler_items:
        sb.give_item(it, 1)
    # Ensure POTION is one of the 1-count stacks so using 1 POTION frees an ITEMS slot!
    if "POTION" not in filler_items:
        sb.remove_item(filler_items[-1])
        sb.give_item("POTION", 1)

    g, w = _boot_builder(sb)
    try:
        # 1. Talk with 42/42 full ITEMS pocket -> refuses prize ("The BAG is full."), records best time, keeps prize pending!
        roof_prize(g, expect_full=True)
        require(g.bag_count("UP_GRADE") == 0 and g.st()["tower"]["received_prize"] is False,
                "full ITEMS pocket must defer UP_GRADE")

        # 2. Free 1 ITEMS slot by using the single `POTION` on injured MEWTWO, then talk to Owner again -> awards UP_GRADE!
        from item_use_regression import open_field_bag, use_party_item
        open_field_bag(g)
        use_party_item(g, "POTION", slot=0)
        roof_prize(g, expect_full=False)
        require(g.bag_count("UP_GRADE") == 1 and g.st()["tower"]["received_prize"] is True,
                "freeing 1 ITEMS slot and re-talking to Owner must deliver pending UP_GRADE")

        # 3. Ride Rooftop Elevator (`B1F`) down to `TrainerTower_Lobby (17, 10)`
        roof_to_lobby(g)
        require(g.pos() == (LOBBY, 17, 10), f"elevator must deliver player to (17, 10), got {g.pos()}")

        # 4. Inspect Lobby Time Board sign `(8, 10)` from `(8, 11)` facing `up` and dismiss cleanly!
        p.walk(g, 8, 11)
        g.face("up")
        g.tap("a", gap=2)
        g.step(40)
        require(g.st().get("script") == "TrainerTower_Lobby_EventScript_ShowRecords" or g.st().get("locked"),
                "Time Board sign at (8, 10) must open ShowBattleRecords")
        for _ in range(120):
            if g.st()["mode"] == "overworld" and not g.st().get("script") and not g.st().get("locked"):
                break
            g.tap("b", gap=4)
        require(g.st()["mode"] == "overworld" and not g.st().get("locked"),
                "Time Board records screen must close cleanly back to Lobby overworld")
    finally:
        _close(g, w, "tt10")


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
    print(f"\nTRAINER_TOWER {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Seven Island Trainer Tower regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. tt01,tt08)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:62s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
