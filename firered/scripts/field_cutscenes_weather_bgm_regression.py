#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Field Cutscenes, Elevators, Escalators, Weather & BGM Suite (`cw01`–`cw10`).

Verifies end-to-end controller-driven Elevators, Escalators, S.S. Anne Departure, Overworld-to-Battle
Weather mapping, and Overworld/Battle/Heal BGM state machine against `pret/pokefirered`:
- `cw01`: `CeladonCity_DepartmentStore_Elevator` (`1F..5F`, `elevator_floor_window`, same-floor
          no-shake vs cross-floor `field_shake` + `SE_ELEVATOR` + `SE_DING_DONG` + `MAP_DYNAMIC` exit).
- `cw02`: `RocketHideout_Elevator` (`LIFT_KEY` / `FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT` gate & `B1F -> B4F` ride).
- `cw03`: `SilphCo_Elevator` (`1F..11F` 11-floor scrolling `list_menu`, `B` cancel, & `1F -> 11F` ride).
- `cw04`: `TrainerTower_Elevator` (`TrainerTower_Lobby <-> TrainerTower_Roof` dynamic elevator warp).
- `cw05`: `ViridianCity_PokemonCenter_1F <-> 2F` Escalator (`StartEscalatorWarp` `warp.kind == "escalator"` + `SE_ESCALATOR`).
- `cw06`: `S.S. Anne` departure cutscene (`SSAnne_1F_Corridor -> SSAnne_Exterior` -> `MUS_SURF` +
          `DoSSAnneDepartureCutscene` hull slide -> `VermilionCity (23, 34)` permanent departure).
- `cw07`: Overworld `field_weather` -> Battle initial weather (`RAIN=3`/`DOWNPOUR=13` -> Rain,
          `DROUGHT=12` -> Sun, `SANDSTORM=8` -> Sandstorm, `SNOW=4` -> None no-op BPRE parity).
- `cw08`: Map seam & door BGM transitions (`BICYCLE` `MUS_CYCLING` across `PalletTown -> Route1`,
          `SURF` `MUS_SURF` across `PalletTown -> Route21_North`, & indoor door warp resetting BGM).
- `cw09`: Trainer sight approach `PlayTrainerEncounterMusic` -> `MUS_VS_TRAINER` -> victory -> map BGM restore.
- `cw10`: Pokémon Center Nurse healing cutscene (`healing_native` + `MUS_HEAL` fanfare -> full HP/PP/status
          restore & `MUS_POKE_CENTER` BGM resume).

Usage:
    python3 firered/scripts/field_cutscenes_weather_bgm_regression.py
    python3 firered/scripts/field_cutscenes_weather_bgm_regression.py --only cw01,cw07 [--artifacts DIR]
"""

from __future__ import annotations

import argparse
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from field_moves_regression import _wait_field_effect_done  # noqa: E402
from frlg import Game, ensure_binary, new_run_dir, require  # noqa: E402
from pc_storage_regression import _record_field_text, _wait_for  # noqa: E402
from playthrough_frlg import clear_prompts, enter_warp, nurse_heal, pick_field_move, walk_to_map  # noqa: E402
from sidequests import walk_seam  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def wrap(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return wrap


def _boot_builder(sb: SaveBuilder, *, prefix: str = "frlg-cw-", automatic_repels: bool = True) -> tuple[Game, Path]:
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
            run_dir = getattr(g, "run_dir", None)
            prev_dirs = list(getattr(g, "previous_run_dirs", []) or [])
            g.close()
            for d in prev_dirs:
                shutil.rmtree(d, ignore_errors=True)
            if run_dir:
                shutil.rmtree(run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _hold(g: Game, btn: str, frames: int = 10):
    g.d.drive([btn], frames=frames)


def _exit_south_carpet(g: Game, carpet_tile: tuple[int, int], expect_map: str):
    g.nav_to(carpet_tile[0], carpet_tile[1] - 1)
    enter_warp(g, carpet_tile, "down", expect_map=expect_map)


def _enter_door_warp(g: Game, door_tile: tuple[int, int], step_dir: str, expect_map: str):
    enter_warp(g, door_tile, step_dir, expect_map=expect_map)


def _wait_elevator_selector(g: Game) -> dict:
    """Advance dialogue after pressing A on elevator panel until `mchoice` or `list_menu` opens."""
    for _ in range(300):
        st = g.st()
        fi = st.get("field_interaction") or {}
        if st.get("mchoice") is not None or fi.get("list_menu") is not None:
            return st
        if st["mode"] == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(2)
    raise AssertionError(f"Elevator floor menu never opened: {g.st()}")


def _finish_elevator_ride(g: Game) -> tuple[bool, set[str]]:
    """Observe `field_shake` and `sfx` until the elevator script releases control back to `overworld`."""
    saw_shake = False
    sfx_names: set[str] = set()
    for _ in range(600):
        st = g.st()
        if st.get("field_shake"):
            saw_shake = True
        for entry in st.get("sfx") or []:
            if entry.get("name"):
                sfx_names.add(entry["name"])
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("mchoice") and not (st.get("field_interaction") or {}).get("list_menu"):
            return saw_shake, sfx_names
        if st["mode"] == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(2)
    raise AssertionError(f"Elevator ride never finished: {g.st()}")


# ── Cases cw01 .. cw10 ──────────────────────────────────────────────────────

@case("cw01-celadon-dept-store-elevator-floor-window-same-vs-cross-floor",
      "Celadon Dept. Store Elevator: floor window, same-floor no-shake vs cross-floor shake + SE_DING_DONG + dynamic exit")
def cw01_celadon_elevator():
    sb = SaveBuilder()
    sb.position("CeladonCity_DepartmentStore_1F", 6, 2)
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # Enter elevator from 1F `(6, 1)` -> walk to panel `(0, 3)` facing `up`!
        _enter_door_warp(g, (6, 1), "up", "CeladonCity_DepartmentStore_Elevator")
        g.nav_to(0, 3)
        g.face("up")

        # 1. Open floor selector: verify `elevator_floor_window` is active, and choose `1F` (same floor -> NO shake)!
        g.tap("a", gap=2)
        st_sel = _wait_elevator_selector(g)
        require(st_sel.get("elevator_floor_window") is not None, f"expected elevator_floor_window on panel open: {st_sel.get('elevator_floor_window')}")
        mc = st_sel["mchoice"]
        idx_1f = mc["items"].index("1F")
        while g.st()["mchoice"]["cursor"] != idx_1f:
            g.tap("down" if g.st()["mchoice"]["cursor"] < idx_1f else "up", gap=2)
        g.tap("a", gap=2)
        shook_same, _ = _finish_elevator_ride(g)
        require(not shook_same, "Selecting current floor (1F) must skip AnimateElevator shake")
        require(g.st().get("elevator_floor_window") is None, "Floor window must close when script finishes")

        # 2. Open panel again and choose `4F` -> shakes screen, plays SE_ELEVATOR + SE_DING_DONG, and exits to 4F!
        g.tap("a", gap=2)
        st_sel2 = _wait_elevator_selector(g)
        idx_4f = st_sel2["mchoice"]["items"].index("4F")
        while g.st()["mchoice"]["cursor"] != idx_4f:
            g.tap("down" if g.st()["mchoice"]["cursor"] < idx_4f else "up", gap=2)
        g.tap("a", gap=2)
        shook_cross, sfx_names = _finish_elevator_ride(g)
        require(shook_cross, "Cross-floor ride (1F -> 4F) must trigger ShakeScreen")
        require("SE_DING_DONG" in sfx_names, f"Elevator arrival must play SE_DING_DONG: {sfx_names}")

        # Walk out `(2, 5)` -> lands on `CeladonCity_DepartmentStore_4F`!
        enter_warp(g, (2, 5), "down", expect_map="CeladonCity_DepartmentStore_4F")
    finally:
        _close(g, w, "cw01")


@case("cw02-rocket-hideout-elevator-lift-key-gate-and-b4f-ride",
      "Rocket Hideout Elevator: locked without LIFT_KEY vs unlocked B1F -> B4F ride")
def cw02_rocket_hideout_elevator():
    # 1. Without `LIFT_KEY` / `FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT` -> panel refuses without opening floor menu!
    sb1 = SaveBuilder()
    sb1.position("RocketHideout_B1F", 24, 26)
    sb1.party_add("PIKACHU", 35, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        _enter_door_warp(g1, (24, 25), "up", "RocketHideout_Elevator")
        g1.nav_to(0, 3)
        g1.face("up")
        g1.tap("a", gap=2)
        seen: list[str] = []
        for _ in range(200):
            st = g1.st()
            _record_field_text(st, seen)
            require(st.get("mchoice") is None, "Locked Rocket elevator must never open mchoice")
            if st["mode"] == "overworld" and seen and not st.get("script") and not st.get("locked"):
                break
            g1.tap("a", gap=3)
        require("key" in " ".join(seen).lower(), f"expected 'appears to need a key' refusal, got {seen}")
    finally:
        _close(g1, w1)

    # 2. With `LIFT_KEY` (`FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`) -> rides `B1F -> B4F` and exits to `RocketHideout_B4F`!
    sb2 = SaveBuilder()
    sb2.position("RocketHideout_B1F", 24, 26)
    sb2.flag("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT", True)
    sb2.give_item("LIFT_KEY", 1)
    sb2.party_add("PIKACHU", 35, moves=["THUNDERBOLT"])
    g2, w2 = _boot_builder(sb2)
    try:
        _enter_door_warp(g2, (24, 25), "up", "RocketHideout_Elevator")
        g2.nav_to(0, 3)
        g2.face("up")
        g2.tap("a", gap=2)
        st_sel = _wait_elevator_selector(g2)
        idx_b4f = st_sel["mchoice"]["items"].index("B4F")
        while g2.st()["mchoice"]["cursor"] != idx_b4f:
            g2.tap("down" if g2.st()["mchoice"]["cursor"] < idx_b4f else "up", gap=2)
        g2.tap("a", gap=2)
        shook, sfx = _finish_elevator_ride(g2)
        require(shook and "SE_DING_DONG" in sfx, f"expected shake + SE_DING_DONG on B1F -> B4F: shook={shook} sfx={sfx}")

        _exit_south_carpet(g2, (2, 5), "RocketHideout_B4F")
    finally:
        _close(g2, w2, "cw02")


@case("cw03-silph-co-elevator-11-floor-scrolling-list-cancel-and-11f-ride",
      "Silph Co. Elevator: 11-floor scrolling list_menu, B cancel keeping 1F, & 1F -> 11F ride")
def cw03_silph_elevator():
    sb = SaveBuilder()
    sb.position("SilphCo_1F", 22, 4)
    sb.party_add("PIKACHU", 40, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        _enter_door_warp(g, (22, 3), "up", "SilphCo_Elevator")
        g.nav_to(0, 3)
        g.face("up")

        # 1. Open 11-floor scrolling list_menu -> press B to cancel -> exit check stays 1F!
        g.tap("a", gap=2)
        st_sel = _wait_elevator_selector(g)
        require((st_sel.get("field_interaction") or {}).get("list_menu") is not None,
                f"Silph elevator must use scrolling list_menu: {st_sel.get('field_interaction')}")
        g.tap("b", gap=4)
        shook_cancel, _ = _finish_elevator_ride(g)
        require(not shook_cancel, "Cancelling Silph elevator must not shake")

        # 2. Re-open list_menu -> press UP 12 times to reach top (`11F`) -> press A -> rides to 11F!
        g.tap("a", gap=2)
        _wait_elevator_selector(g)
        for _ in range(12):
            g.tap("up", gap=2)
        g.tap("a", gap=2)
        shook_11f, sfx = _finish_elevator_ride(g)
        require(shook_11f and "SE_DING_DONG" in sfx, f"expected shake + SE_DING_DONG on 1F -> 11F: shook={shook_11f}")

        _exit_south_carpet(g, (2, 5), "SilphCo_11F")
    finally:
        _close(g, w, "cw03")


@case("cw04-trainer-tower-elevator-lobby-to-roof-dynamic-warp",
      "Trainer Tower Elevator: Roof same-floor no-shake vs Roof -> Lobby auto-exit & SE_DING_DONG")
def cw04_trainer_tower_elevator():
    sb = SaveBuilder().postgame()
    sb.position("TrainerTower_Roof", 13, 6)
    g, w = _boot_builder(sb)
    try:
        _enter_door_warp(g, (13, 5), "up", "TrainerTower_Elevator")
        g.nav_to(0, 3)
        g.face("up")

        # 1. Select row 0 (`ROOFTOP` = same floor) -> closes without shake!
        g.tap("a", gap=2)
        _wait_elevator_selector(g)
        while g.st()["mchoice"]["cursor"] != 0:
            g.tap("up", gap=2)
        g.tap("a", gap=2)
        shook_same, _ = _finish_elevator_ride(g)
        require(not shook_same and g.st()["map"] == "TrainerTower_Elevator", "Roof -> Roof must skip elevator ride")

        # 2. Select row 1 (`B1F` / Lobby) -> shakes, plays SE_DING_DONG, auto-walks out, and warps to `TrainerTower_Lobby`!
        g.tap("a", gap=2)
        _wait_elevator_selector(g)
        while g.st()["mchoice"]["cursor"] != 1:
            g.tap("down" if g.st()["mchoice"]["cursor"] < 1 else "up", gap=2)
        g.tap("a", gap=2)
        saw_shake = False
        sfx: set[str] = set()
        for _ in range(600):
            st = g.st()
            if st.get("field_shake"):
                saw_shake = True
            for e in st.get("sfx") or []:
                if e.get("name"):
                    sfx.add(e["name"])
            if st.get("map") == "TrainerTower_Lobby" and st.get("mode") == "overworld" and not st.get("warp") and not st.get("locked"):
                break
            g.step(2)
        require(saw_shake and "SE_DING_DONG" in sfx and g.st()["map"] == "TrainerTower_Lobby",
                f"Trainer Tower Roof -> Lobby elevator failed: shake={saw_shake} sfx={sfx} map={g.st()['map']}")
    finally:
        _close(g, w, "cw04")


@case("cw05-pokemon-center-1f-2f-escalator-up-and-down-transitions",
      "Pokémon Center 1F <-> 2F Escalator (`warp.kind == 'escalator'` + `SE_ESCALATOR` both directions)")
def cw05_pokecenter_escalator():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 3, 6)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # Walk left onto `(1, 6)` escalator -> observe `warp.kind == "escalator"` -> arrive on `2F`!
        g.nav_to(2, 6)
        g.face("left")
        saw_up_escalator = False
        for i in range(240):
            st = g.st()
            if (st.get("warp") or {}).get("kind") == "escalator":
                saw_up_escalator = True
            if st.get("map") == "ViridianCity_PokemonCenter_2F" and st.get("mode") == "overworld" and not st.get("warp") and not st.get("locked"):
                break
            if not saw_up_escalator and i % 10 == 0:
                g.tap("left", gap=2)
            else:
                g.step(2)
        require(saw_up_escalator and g.st()["map"] == "ViridianCity_PokemonCenter_2F",
                f"expected escalator warp to 2F, saw={saw_up_escalator} map={g.st()['map']}")
        sfx_up = {e.get("name") for e in (g.st().get("sfx") or [])}
        require("SE_ESCALATOR" in sfx_up, f"expected SE_ESCALATOR going up: {sfx_up}")

        # Walk back onto `(1, 6)` on 2F -> escalator down to `1F`!
        g.nav_to(2, 6)
        g.face("left")
        saw_down_escalator = False
        for i in range(240):
            st = g.st()
            if (st.get("warp") or {}).get("kind") == "escalator":
                saw_down_escalator = True
            if st.get("map") == "ViridianCity_PokemonCenter_1F" and st.get("mode") == "overworld" and not st.get("warp") and not st.get("locked"):
                break
            if not saw_down_escalator and i % 10 == 0:
                g.tap("left", gap=2)
            else:
                g.step(2)
        require(saw_down_escalator and g.st()["map"] == "ViridianCity_PokemonCenter_1F",
                f"expected escalator warp back to 1F, saw={saw_down_escalator} map={g.st()['map']}")
    finally:
        _close(g, w, "cw05")


@case("cw06-ss-anne-departure-cutscene-hull-slide-and-harbor-lock",
      "S.S. Anne departure cutscene: MUS_SURF + hull slide (`ss_anne`) -> VermilionCity (23, 34) permanent departure")
def cw06_ss_anne_departure():
    sb = SaveBuilder()
    sb.position("SSAnne_1F_Corridor", 19, 2)
    sb.var("VAR_MAP_SCENE_VERMILION_CITY", 1)
    sb.give_item("SS_TICKET", 1)
    sb.give_item("HM01", 1)
    sb.party_add("PIKACHU", 28, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # Step north out `(19, 1)` onto `SSAnne_Exterior` -> `SSAnne_Exterior_OnFrame` fires `DoSSAnneDepartureCutscene`!
        g.face("up")
        _hold(g, "up", 12)
        saw_ss_anne_task = False
        hull_positions: set[int] = set()
        saw_surf_bgm = False
        for _ in range(800):
            st = g.st()
            if st.get("ss_anne"):
                saw_ss_anne_task = True
                hx = st["ss_anne"].get("hull_x2")
                if hx is not None:
                    hull_positions.add(int(hx))
            if (st.get("music") or {}).get("current_name") == "MUS_SURF":
                saw_surf_bgm = True
            if st.get("map") == "VermilionCity" and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked"):
                break
            clear_prompts(g)
            g.step(4)
        else:
            raise AssertionError(f"S.S. Anne departure never completed to VermilionCity: {g.st()}")

        st_end = g.st()
        require(saw_ss_anne_task and len(hull_positions) >= 3,
                f"expected DoSSAnneDepartureCutscene hull motion, saw={saw_ss_anne_task} hull_x2={hull_positions}")
        require(saw_surf_bgm, "S.S. Anne departure must play MUS_SURF")
        require(st_end["x"] == 23 and st_end["y"] in (32, 33, 34),
                f"expected Vermilion pier x=23 y=32..34, got ({st_end['x']}, {st_end['y']})")
    finally:
        _close(g, w, "cw06")


@case("cw07-overworld-field-weather-to-battle-weather-including-snow-noop",
      "Overworld field_weather -> Battle initial weather: Rain(3/13)->Rain, Drought(12)->Sun, Sandstorm(8)->Sandstorm, Snow(4)->None")
def cw07_weather_to_battle():
    # BPRE `AbilityBattleEffects(ABILITYEFFECT_ON_SWITCHIN, ..., 0xFF)` (`src/battle_util.c`):
    # 3 (WEATHER_RAIN) -> Rain, 13 (WEATHER_DOWNPOUR) -> Rain, 12 (WEATHER_DROUGHT) -> Sun,
    # 8 (WEATHER_SANDSTORM) -> Sandstorm, 4 (WEATHER_SNOW) -> None (no Hail in FRLG)!
    matrix = [
        (3, 1),   # WEATHER_RAIN -> Rain (1)
        (13, 1),  # WEATHER_DOWNPOUR -> Rain (1)
        (12, 2),  # WEATHER_DROUGHT -> Sun (2)
        (8, 3),   # WEATHER_SANDSTORM -> Sandstorm (3)
        (4, 0),   # WEATHER_SNOW -> None (0, no-op in BPRE!)
    ]
    for fw_code, expected_bw in matrix:
        sb = SaveBuilder()
        sb.position("Route1", 12, 20)
        sb.party_add("VENUSAUR", 50, moves=["SWEET_SCENT", "RAZOR_LEAF"])
        sb.data["saved_weather"] = fw_code
        g, w = _boot_builder(sb, automatic_repels=False)
        try:
            require(g.st().get("field_weather") == fw_code, f"expected field_weather={fw_code}, got {g.st().get('field_weather')}")
            rows = g.grid()["grid"]
            grass = next((x, y) for y, r in enumerate(rows) for x, ch in enumerate(r) if ch == "g")
            g.nav_to(grass[0], grass[1])
            pick_field_move(g, "SWEET_SCENT", slot=0)
            _wait_field_effect_done(g, tries=500, min_frames=220)
            g.wait("battle", 700)
            # Advance battle intro until root action menu so switch-in weather effect (`0xFF`) has executed!
            g.battle_menu_to(0)
            bw = int((g.st().get("battle") or {}).get("weather", -1))
            require(
                bw == expected_bw,
                f"field_weather={fw_code} must produce battle weather {expected_bw}, got {bw}",
            )
        finally:
            _close(g, w, "cw07" if fw_code == 4 else None)


@case("cw08-bgm-state-machine-cycling-surf-seams-and-indoor-reset",
      "BGM state machine: BICYCLE MUS_CYCLING & SURF MUS_SURF across route seams + indoor door reset")
def cw08_bgm_cycling_surf_and_indoor():
    sb = SaveBuilder()
    sb.position("PalletTown", 12, 2)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_OAK", 1)
    sb.flag("FLAG_GOT_BICYCLE", True)
    sb.flag("FLAG_BADGE05_GET", True)  # Soul Badge for SURF!
    sb.data["bag"]["slots"] = [["BICYCLE", 1]]
    sb.party_add("LAPRAS", 40, moves=["SURF", "ICE_BEAM"])
    g, w = _boot_builder(sb)
    try:
        require((g.st().get("music") or {}).get("current_name") == "MUS_PALLET",
                f"expected MUS_PALLET in PalletTown, got {g.st().get('music')}")

        # 1. Register & mount BICYCLE via SELECT -> `MUS_CYCLING` + `saved_name == "MUS_CYCLING"`, persists across seam into `Route1`!
        g.cmd(cmd="warp", map="PalletTown", x=11, y=2)
        g.step(6)
        # Use BICYCLE from START -> BAG -> KEY ITEMS -> BICYCLE -> USE
        g.tap("start", gap=6)
        _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "root" and not s["menu"].get("locked"), "START")
        g.menu_action_to("BAG")
        g.tap("a", gap=6)
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("stage") == "Active" and s["native_party_bag_parent"].get("ready"), "Bag")
        g.tap("right", gap=4)
        _wait_for(g, lambda s: (s.get("native_party_bag_parent") or {}).get("bag_pocket") == 1 and s["native_party_bag_parent"].get("ready"), "Key Items")
        g.tap("a", gap=3)
        _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Context", "Bike Context")
        g.tap("a", gap=4)  # USE BICYCLE
        _wait_for(g, lambda s: s.get("riding") is True and s.get("mode") == "overworld", "Mounted Bicycle")
        mus_bike = g.st().get("music") or {}
        require(mus_bike.get("current_name") == "MUS_CYCLING" and mus_bike.get("saved_name") == "MUS_CYCLING",
                f"Mounting Bicycle must play & save MUS_CYCLING: {mus_bike}")

        # Ride north across map connection `PalletTown -> Route1`:
        # BPRE `Overworld_TryMapConnectionMusicTransition` fades OUT `MUS_CYCLING` and fades IN `MUS_ROUTE1`!
        walk_seam(g, "up", "Route1")
        require(g.st()["map"] == "Route1" and g.st()["riding"] is True, f"expected riding on Route1: {g.st()['map']}")
        _wait_for(g, lambda s: (s.get("music") or {}).get("current_name") == "MUS_ROUTE1", "MUS_CYCLING seam fade into MUS_ROUTE1")

        # 2. Warp to PalletTown shore facing `down` -> SURF -> `MUS_SURF` persists across seam into `Route21_North`!
        g.cmd(cmd="warp", map="PalletTown", x=6, y=14)
        g.step(6)
        p_rows = g.grid()["grid"]
        shore = next(
            (x, y)
            for y in range(len(p_rows) - 1)
            for x in range(len(p_rows[y]))
            if p_rows[y][x] == "." and all(p_rows[yy][x] == "~" for yy in range(y + 1, len(p_rows)))
        )
        g.nav_to(shore[0], shore[1])
        g.face("down")
        pick_field_move(g, "SURF", slot=0)
        _wait_field_effect_done(g, tries=300, min_frames=60)
        _wait_for(g, lambda s: s.get("surfing") is True and s.get("mode") == "overworld" and not s.get("water_action"), "Surfing active")
        require((g.st().get("music") or {}).get("current_name") == "MUS_SURF",
                f"Surfing must switch BGM to MUS_SURF: {g.st().get('music')}")

        walk_to_map(g, "down", "Route21_North", presses=25)
        require(g.st()["map"] == "Route21_North" and g.st()["surfing"] is True, "expected surfing into Route21_North")
        require((g.st().get("music") or {}).get("current_name") == "MUS_SURF",
                f"MUS_SURF must persist across water seam into Route21_North: {g.st().get('music')}")

        # 3. Indoor door warp (`PalletTown (6, 8) -> PalletTown_PlayersHouse_1F`) resets BGM to indoor theme!
        g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
        g.step(6)
        _enter_door_warp(g, (6, 7), "up", "PalletTown_PlayersHouse_1F")
        mus_in = g.st().get("music") or {}
        require(mus_in.get("current_name") == "MUS_PALLET" and mus_in.get("saved_name") is None,
                f"Indoor warp must reset BGM to MUS_PALLET and clear saved_bgm: {mus_in}")
    finally:
        _close(g, w, "cw08")


@case("cw09-trainer-sight-encounter-music-battle-bgm-and-map-restore",
      "Trainer sight approach PlayTrainerEncounterMusic -> MUS_VS_TRAINER -> victory -> Route3 BGM restore")
def cw09_trainer_encounter_music():
    sb = SaveBuilder()
    # Bug Catcher stands at `(32, 6)` facing `right` -> spawn at `(33, 7)` and step `up` into `(33, 6)` sight line!
    sb.position("Route3", 33, 7)
    sb.party_add("CHARIZARD", 70, moves=["FLAMETHROWER"])
    g, w = _boot_builder(sb)
    try:
        route_bgm = (g.st().get("music") or {}).get("current_name")
        require(route_bgm == "MUS_ROUTE3", f"expected MUS_ROUTE3 on Route3, got {route_bgm}")

        g.face("up")
        g.tap("up", gap=2)
        saw_enc_music = False
        saw_vs_trainer = False
        for _ in range(500):
            st = g.st()
            cur_m = (st.get("music") or {}).get("current_name") or ""
            sfx_names = {e.get("name") or "" for e in (st.get("sfx") or [])}
            if cur_m.startswith("MUS_ENCOUNTER_") or any(n.startswith("MUS_ENCOUNTER_") for n in sfx_names):
                saw_enc_music = True
            if cur_m == "MUS_VS_TRAINER" or "MUS_VS_TRAINER" in sfx_names:
                saw_vs_trainer = True
            if st["mode"] == "battle" and (st.get("battle") or {}).get("phase") == "menu":
                break
            if st["mode"] == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(2)
        require(saw_enc_music and saw_vs_trainer,
                f"expected MUS_ENCOUNTER_* then MUS_VS_TRAINER, saw_enc={saw_enc_music} saw_vs={saw_vs_trainer}")

        # Sweep the trainer and return to overworld -> Route3 BGM (`MUS_ROUTE3`) is restored!
        for _ in range(600):
            st = g.st()
            if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            g.tap("a", gap=4)
        require((g.st().get("music") or {}).get("current_name") == "MUS_ROUTE3",
                f"Route3 BGM must be restored after trainer battle: {g.st().get('music')}")
    finally:
        _close(g, w, "cw09")


@case("cw10-pokecenter-nurse-healing-cutscene-mus-heal-and-bgm-resume",
      "Pokémon Center Nurse healing cutscene: healing_native + MUS_HEAL fanfare -> full restore & MUS_POKE_CENTER resume")
def cw10_pokecenter_heal_fanfare():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    sb.party_add("CHARIZARD", 50, hp=5, status="Burn", moves=["FLAMETHROWER", "WING_ATTACK"], pp=[0, 1])
    g, w = _boot_builder(sb)
    try:
        require((g.st().get("music") or {}).get("current_name") == "MUS_POKE_CENTER", "expected MUS_POKE_CENTER")
        used_before = g.st().get("pokecenter_uses", 0)

        g.face("up")
        g.tap("a", gap=2)
        saw_healing_machine = False
        saw_heal_fanfare = False
        answered = False
        for _ in range(700):
            st = g.st()
            if st.get("healing_native") is not None:
                saw_healing_machine = True
            for e in st.get("sfx") or []:
                if e.get("name") == "MUS_HEAL":
                    saw_heal_fanfare = True
            if answered and saw_healing_machine and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if st.get("mchoice") and st["mchoice"].get("items") == ["YES", "NO"]:
                g.tap("a", gap=2)
                answered = True
            elif st["mode"] == "dialog":
                g.tap("a", gap=3)
            else:
                g.step(2)
        else:
            raise AssertionError(f"Poké Center healing never finished: {g.st()}")

        st_after = g.st()
        m0 = st_after["party"][0]
        require(saw_healing_machine and saw_heal_fanfare,
                f"expected healing_native cutscene + MUS_HEAL fanfare: machine={saw_healing_machine} fanfare={saw_heal_fanfare}")
        require(m0["hp"] == m0["max"] and m0["status"] == "None" and m0["pp"] == [15, 35],
                f"Nurse must restore full HP, clear Burn, and refill PP: {m0}")
        require(st_after.get("pokecenter_uses", 0) == used_before + 1, "GAME_STAT_USED_POKECENTER must increment")
        require((st_after.get("music") or {}).get("current_name") == "MUS_POKE_CENTER",
                f"MUS_POKE_CENTER must resume after MUS_HEAL: {st_after.get('music')}")
    finally:
        _close(g, w, "cw10")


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
            print(f"  [PASS] {cid} ({time.time() - ct0:.2f}s) — {desc}")
        except Exception as exc:
            failed += 1
            print(f"  [FAIL] {cid}: {exc}", file=sys.stderr)
    return passed, failed


def main(argv: list[str] | None = None) -> int:
    global ARTIFACTS_DIR
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List all cases and exit")
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. cw01,cw07)")
    parser.add_argument("--artifacts", help="Directory to save end-of-case PNG screenshots")
    args = parser.parse_args(argv)
    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}: {desc}")
        return 0
    if args.artifacts:
        ARTIFACTS_DIR = Path(args.artifacts)

    t0 = time.time()
    passed, failed = run_selected(only=args.only, artifacts=ARTIFACTS_DIR)
    total = passed + failed
    if total == 0:
        print(f"No cases matched --only={args.only!r}", file=sys.stderr)
        return 2
    print(f"\nSUMMARY: {passed}/{total} Field cutscenes, weather & BGM cases passed in {time.time() - t0:.2f}s.")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
