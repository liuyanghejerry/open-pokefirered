#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Contextual Help System & `OPTION` `BUTTON MODE` Suite (`hs01`–`hs10`).

Covers the full US retail Pokémon FireRed (`pret/pokefirered` `src/help_system*.c`) `L`/`R` Help
overlay across all 35 contexts, 3-level drilldown, story-flag gates, audio ducking & task suspension,
and `OPTION` `BUTTON MODE` (`HELP` / `LR` / `L=A`):

  hs01  Cold-boot & Title/Intro/Naming Help: Boot disabled, Title first-time Welcome (`A`-only), `welcome_end` `level=0`, & Naming `R`-guard
  hs02  Overworld & Map Contexts (`14` House, `15` Lab, `16` Center, `17` Mart, `18` Gym + `TypeMatchup`, `19` Indoors, `20` Overworld, `21` Dungeon, `22` Surfing)
  hs03  `START` Submenu Contexts (`4` Pokédex `R`-guard, `5` Party, `6..8` Summary 3 pages, `9` Bag, `10..11` Trainer Card Front/Back, `12` Save, `13` Option)
  hs04  Bedroom PC (`32..34`) & Pokémon Center PC (`27..31`) Contexts + `FLAG_SYS_GAME_CLEAR` `HowToDo` item `48` (`Using HALL OF FAME`) unlock
  hs05  Battle Contexts (`23` Wild, `24` Single, `25` Double, `26` Safari): `SetHelpContext` `5..9` subscreen guard & `TypeMatchup` 36-row table
  hs06  3-Level Drilldown (`level 0 -> 1 -> 2`), D-Pad scroll (`input_delay=2`), `Left`/`Right` 7-item page jump, `B` back, & `L`/`R` instant close
  hs07  Story-Flag Progression Gates (`FLAG_SYS_POKEMON_GET`, `CaughtAfterStarter`, `TOWN_MAP`, `POKEDEX`, `BADGE01`/`BROCK` `BASIC_TERMS`, `HM01`, `BICYCLE`)
  hs08  Audio Ducking (`256 -> 128`), Background Task Suspension (`tasks_suspended`), & Pokédex (`context=4`) `volume_reduction_disabled` exception
  hs09  `BUTTON MODE: LR` (`1`): `SAVE` + cold reboot persistence, Help suppression, & live `L`/`R` paging across PC Boxes, Bag Pockets, & Pokédex
  hs10  `BUTTON MODE: L=A` (`2`): Help suppression, `R` no-op, & `L` acting as `A` across Overworld NPC dialogue, `START` menus, Single & Double Battles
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

from boot_intro_regression import (
    ColdRoot,
    _advance_controls_and_pikachu_to_oak,
    _advance_oak_to_gender_menu,
    _reach_controls_guide,
    _wait_naming_ready,
    ensure_startup_binary,
)
from double_battle_regression import _start_twins_battle
from field_moves_regression import _wait_field_effect_done, pick_field_move
from frlg import Game, ensure_binary, new_run_dir, require
from pc_storage_regression import (
    attach_and_write_mail_from_bag,
    choose_pc_selector_row,
    close_player_pc_to_overworld,
    close_storage_all,
    enter_storage_option,
    exit_storage_to_root,
    idle_storage,
    logoff_center_pc,
    open_bedroom_pc,
    open_center_pc,
    open_center_players_pc,
    open_pc_item_submenu,
    open_storage_root,
    player_pc_select_top_row,
    send_party_mail_to_pc,
    wait_pc_selector,
    wait_player_pc_top,
)
from safari_zone_regression import _enter_safari_from_gate, _trigger_safari_grass_battle
from save_builder import SaveBuilder
from scenarios import _open_start_root, _step_into_route1_wild_battle
from trainer_tower_playthrough import save_with_menu
from ui_cards_options_regression import _close_start_to_overworld, _dex_screen

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, seen_help: bool = True, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-hs-")
    save_path = work / "save.json"
    sb.data["text_speed"] = 2
    if seen_help:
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


def _open_help(g: Game, button: str = "l") -> dict:
    """Press `L` or `R` and step through `video_state 1..4` until `video_state == 5`."""
    g.tap(button, gap=6)
    for _ in range(30):
        hp = g.st().get("help") or {}
        if hp.get("video_state") == 5 and hp.get("in_help") == 1:
            return hp
        g.step(2)
    raise AssertionError(f"Help did not open on {button!r}: {g.st().get('help')}")


def _close_help(g: Game, button: str = "l") -> dict:
    """Close open Help via shoulder (`l`/`r`) or `b` (at level 0) and wait for `video_state == 0`."""
    g.tap(button, gap=6)
    for _ in range(30):
        hp = g.st().get("help") or {}
        if hp.get("video_state") == 0 and hp.get("in_help") == 0:
            return hp
        g.step(2)
    raise AssertionError(f"Help did not close on {button!r}: {g.st().get('help')}")


def _open_topic(g: Game, topic_id: int) -> dict:
    """From Help Level 0 (`menu_state == 0`), move cursor onto `topic_id` and press `A` -> Level 1."""
    hp = g.st()["help"]
    items = hp["items"]
    require(topic_id in items, f"topic {topic_id} not in main items {items} (ctx={hp['context']})")
    target_idx = items.index(topic_id)
    for _ in range(12):
        hp = g.st()["help"]
        cur = int(hp["items_above"]) + int(hp["cursor_pos"])
        if cur == target_idx:
            g.tap("a", gap=4)
            break
        g.tap("down" if cur < target_idx else "up", gap=3)
    for _ in range(20):
        hp = g.st()["help"]
        if hp["level"] == 1 and hp["menu_state"] == 3 and hp["input_delay"] == 0:
            return hp
        g.step(2)
    raise AssertionError(f"Help topic {topic_id} did not open Level 1: {g.st()['help']}")


def _set_option_button_mode(g: Game, target_mode: int):
    """Open `START -> OPTION`, navigate to row 4 (`BUTTON MODE`), set `0/1/2`, and exit with `B`."""
    _open_start_root(g)
    g.menu_action_to("OPTION")
    g.tap("a", gap=8)
    for _ in range(80):
        st = g.st()
        menu = st.get("menu") or {}
        if st.get("option_menu") is not None and not menu.get("locked") and not menu.get("entry"):
            break
        g.step(4)
    else:
        raise AssertionError(f"OPTION menu did not open: {g.st().get('menu')}")

    for _ in range(12):
        om = g.st().get("option_menu") or {}
        if om.get("row") == 4:
            break
        g.tap("down", gap=4)
    require((g.st().get("option_menu") or {}).get("row") == 4, f"failed to reach row 4: {g.st().get('option_menu')}")

    for _ in range(8):
        om = g.st().get("option_menu") or {}
        if om.get("button_mode") == target_mode:
            break
        g.tap("right", gap=4)
    require((g.st().get("option_menu") or {}).get("button_mode") == target_mode,
            f"failed to set button_mode={target_mode}: {g.st().get('option_menu')}")

    # Exit OPTION -> START -> Overworld (note: once in L=A mode, B still closes!)
    _close_start_to_overworld(g)
    require(g.st()["button_mode"] == target_mode, f"expected button_mode={target_mode}, got {g.st()['button_mode']}")


@case("hs01-cold-boot-and-title-welcome-gate",
      "Cold-boot BootScreens disabled, Title first-time Welcome (A-only), welcome_end level=0, & Naming R-guard")
def hs01_cold_boot_and_title_welcome():
    ensure_startup_binary()
    r = ColdRoot(cold_boot=True)
    try:
        # 1. BootScreens (`Copyright` & `GameFreak`): Help is disabled (`enabled == 0`), `L`/`R` do NOT open Help
        st_copy = r.step(30)
        require(st_copy["scene"] == "boot" and st_copy["phase"] == "copyright", f"expected copyright: {st_copy}")
        require(st_copy["help"]["enabled"] == 0, f"Help must be disabled during Copyright: {st_copy['help']}")
        r.tap("l", gap=4)
        r.tap("r", gap=4)
        require(r.state()["help"]["in_help"] == 0 and r.state()["help"]["video_state"] == 0,
                f"L/R must not open Help during Copyright: {r.state()['help']}")

        st_gf = r.step(180)
        require(st_gf["scene"] == "boot" and st_gf["phase"] == "game_freak", f"expected game_freak: {st_gf}")
        r.tap("l", gap=4)
        require(r.state()["help"]["in_help"] == 0, "L must not open Help during GameFreak")

        # 2. Skip to TitleScreen -> skip startup (`A`) -> `title_running == True` enables `context == 1` (`TitleScreen`)
        r.tap("a", gap=2)
        r.step(6)
        r.tap("a", gap=2)
        st_title = r.state()
        hp_title = st_title["game"]["help"]
        require(st_title.get("title_running") is True and hp_title["enabled"] == 1 and hp_title["context"] == 1,
                f"Title Run must enable Help context 1: {hp_title}")
        require(hp_title["seen_intro"] == 0, f"Cold-boot seen_intro must start 0: {hp_title}")

        # 3. First `L` press opens Welcome (`menu_state == 9`); `B`, `L`, `R` are ignored; ONLY `A` advances -> `menu_state == 0`!
        r.tap("l", gap=6)
        hp_wel = r.state()["game"]["help"]
        require(hp_wel["in_help"] == 1 and hp_wel["video_state"] == 5 and hp_wel["menu_state"] == 9,
                f"First Help open must land on Welcome menu_state=9: {hp_wel}")
        require(hp_wel["seen_intro"] == 1 and r.state()["game"]["help_seen_intro_flag"] is True,
                "Opening Welcome must set seen_intro=1 and FLAG_SYS_SAW_HELP_SYSTEM_INTRO")

        for ignored_btn in ("b", "l", "r"):
            r.tap(ignored_btn, gap=3)
            hp_still = r.state()["game"]["help"]
            require(hp_still["in_help"] == 1 and hp_still["menu_state"] == 9,
                    f"{ignored_btn.upper()} must NOT advance or close Welcome screen: {hp_still}")

        r.tap("a", gap=4)
        hp_main = r.state()["game"]["help"]
        require(hp_main["menu_state"] == 0 and hp_main["level"] == 0 and hp_main["items"] == [3, -2],
                f"A on Welcome must advance to Title main topics [3, -2]: {hp_main}")

        # 4. Drill into AboutGame (`level == 1`), close with `L`, reopen with `R`: skips Welcome & resets `level == 0`!
        r.tap("a", gap=6)
        require(r.state()["game"]["help"]["level"] == 1, f"expected level 1: {r.state()['game']['help']}")
        r.tap("l", gap=6)
        require(r.state()["game"]["help"]["video_state"] == 0, "L must close Help from Title")
        r.tap("r", gap=6)
        hp_reopen = r.state()["game"]["help"]
        require(hp_reopen["video_state"] == 5 and hp_reopen["menu_state"] == 0 and hp_reopen["level"] == 0,
                f"Subsequent Help open must skip Welcome and reset level=0: {hp_reopen}")
        r.tap("b", gap=6)
        require(r.state()["game"]["help"]["video_state"] == 0, "B at level 0 must close Help")

        # 5. Advance to ControlsGuide (`context == 2`), Oak Speech (`context == 2`), and Player Naming (`context == 3`, `r_toggle_disabled == 1`)
        r.tap("start", gap=2)
        for _ in range(80):
            st = r.step(4)
            intro = ((st.get("game") or {}).get("intro")) or {}
            if st.get("started") and intro.get("page") == 0 and intro.get("guide_entry") == 0:
                break
        require(r.state()["game"]["help"]["context"] == 2, f"ControlsGuide must have context 2: {r.state()['game']['help']}")

        _advance_controls_and_pikachu_to_oak(r)
        require(r.state()["game"]["help"]["context"] == 2, f"Oak Speech must keep context 2: {r.state()['game']['help']}")
        _advance_oak_to_gender_menu(r)
        r.tap("a", gap=4)  # BOY
        _wait_naming_ready(r, rival=False)
        hp_nm = r.state()["game"]["help"]
        require(hp_nm["context"] == 3 and hp_nm["backup_context"] == 2,
                f"NamingScreen must set context=3 & backup_context=2: {hp_nm}")

        # Both `L` and `R` open Help (`context == 3`, items `[3, 1, -2]`) on NamingScreen in HELP mode!
        r.tap("l", gap=6)
        hp_nm_open = r.state()["game"]["help"]
        require(hp_nm_open["in_help"] == 1 and hp_nm_open["context"] == 3 and hp_nm_open["items"] == [3, 1, -2],
                f"L on NamingScreen must open context 3 [AboutGame, HowToDo, Exit]: {hp_nm_open}")
        r.tap("l", gap=6)
        r.tap("r", gap=6)
        require(r.state()["game"]["help"]["in_help"] == 1 and r.state()["game"]["help"]["context"] == 3,
                "R on NamingScreen in HELP mode must also open context 3")
        r.tap("r", gap=6)
    finally:
        r.close("hs01")


@case("hs02-overworld-map-contexts-and-surfing-override",
      "Map Help contexts (14 House, 15 Lab, 16 Center, 17 Mart, 18 Gym + TypeMatchup, 19 Indoors, 20 Overworld, 21 Dungeon, 22 Surfing)")
def hs02_overworld_map_contexts():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_1F", 4, 5)
    sb.party_add("LAPRAS", 30, moves=["SURF", "ICE_BEAM"])
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6)
    sb.var("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2)
    sb.flag("FLAG_BADGE01_GET", False)  # 0 badges -> prove Gym TypeMatchup is context-gated, NOT game-clear gated!
    sb.flag("FLAG_BADGE05_GET", True)   # allow SURF field move
    sb.flag("FLAG_GOT_HM03", True)
    g, work = _boot_builder(sb)
    try:
        expected_map_contexts = [
            ("PalletTown_PlayersHouse_1F", 4, 5, 14),
            ("PalletTown", 6, 8, 20),
            ("PalletTown_ProfessorOaksLab", 6, 11, 15),
            ("ViridianCity_PokemonCenter_1F", 7, 5, 16),
            ("ViridianCity_Mart", 4, 5, 17),
            ("PewterCity_Gym", 4, 13, 18),
            ("ViridianCity_House", 4, 5, 19),
            ("MtMoon_1F", 15, 22, 21),
        ]
        for map_name, x, y, expected_ctx in expected_map_contexts:
            if g.st()["map"] != map_name:
                g.cmd(cmd="warp", map=map_name, x=x, y=y)
                g.step(2)
                g.wait("control_ready", 300)
            hp = g.st()["help"]
            require(hp["context"] == expected_ctx, f"{map_name} expected context {expected_ctx}, got {hp['context']}")
            hp_open = _open_help(g, "l")
            if expected_ctx == 18:
                require(4 in hp_open["items"], f"Gym (18) must expose TypeMatchup (4) even at 0 badges: {hp_open['items']}")
            elif expected_ctx == 20:
                require(4 not in hp_open["items"], f"Overworld (20) must NOT expose TypeMatchup (4): {hp_open['items']}")
            _close_help(g, "l")

        # Surfing override (`20 Overworld` -> `22 Surfing` -> step ashore -> `20 Overworld`)
        g.cmd(cmd="warp", map="PalletTown", x=7, y=16)
        g.step(2)
        g.wait("control_ready", 300)
        g.face("down")
        require(g.st()["help"]["context"] == 20, "shoreline before SURF must be Overworld (20)")
        pick_field_move(g, "SURF", slot=0)
        _wait_field_effect_done(g)
        require(g.st().get("surfing") is True and g.st()["help"]["context"] == 22,
                f"Surfing on PalletTown water must switch Help context to 22: {g.st()['help']}")
        hp_surf = _open_help(g, "r")
        require(hp_surf["context"] == 22, f"open Help while surfing must retain 22: {hp_surf}")
        _close_help(g, "r")

        g.nav_to(7, 16)
        g.wait("control_ready", 200)
        require(not g.st().get("surfing") and g.st()["help"]["context"] == 20,
                f"Disembarking from water must restore Overworld context 20: {g.st()['help']}")
    finally:
        _close(g, work, "hs02")


@case("hs03-start-menu-pokedex-summary-bag-card-save-options-contexts",
      "START Submenus: Pokédex (4 + R-guard), Party (5), Summary 3 pages (6/7/8), Bag (9), Card Front/Back (10/11), Save (12), Option (13)")
def hs03_start_submenu_contexts():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("CHARIZARD", 40, moves=["FLAMETHROWER", "FLY", "SLASH", "GROWL"])
    sb.dex_caught(["BULBASAUR", "CHARIZARD", "PIKACHU"])
    sb.give_item("POTION", 3)
    g, work = _boot_builder(sb)
    try:
        require(g.st()["help"]["context"] == 20, "base context on PalletTown must be 20")

        # 1. POKéDEX (`context == 4`, `L` & `R` open Help in HELP mode)
        _open_start_root(g)
        require(g.st()["help"]["context"] == 20, "START root keeps Overworld context 20")
        g.menu_action_to("POKéDEX")
        g.tap("a", gap=8)
        for _ in range(120):
            if _dex_screen(g).get("main") == "Top" and _dex_screen(g).get("input_ready"):
                break
            g.step(4)
        hp_dex = g.st()["help"]
        require(hp_dex["context"] == 4, f"Pokédex must set context=4: {hp_dex}")
        require(_open_help(g, "l")["context"] == 4, "L must open Help context 4 inside Pokédex")
        _close_help(g, "l")
        require(_open_help(g, "r")["context"] == 4, "R in HELP mode must also open Help context 4 inside Pokédex")
        _close_help(g, "r")
        g.tap("b", gap=8)
        for _ in range(80):
            if (g.st().get("menu") or {}).get("state") == "root" and not (g.st().get("menu") or {}).get("entry"):
                break
            g.step(4)

        # 2. POKéMON Party (`5`) -> SUMMARY Info (`6`), Skills (`7`), Moves (`8`) -> back (`5`)
        g.menu_action_to("POKéMON")
        g.tap("a", gap=8)
        for _ in range(80):
            m = g.st().get("menu") or {}
            if m.get("state") == "party" and not m.get("entry") and not m.get("locked"):
                break
            g.step(4)
        require(g.st()["help"]["context"] == 5, f"Party screen must set context 5: {g.st()['help']}")
        g.tap("a", gap=6)  # open slot submenu -> SUMMARY is row 0
        g.tap("a", gap=8)
        for _ in range(80):
            sd = g.st().get("summary_debug") or {}
            if sd.get("summary_page") == "info" and not sd.get("summary_fade"):
                break
            g.step(4)
        require(g.st()["help"]["context"] == 6, f"Summary Info must set context 6: {g.st()['help']}")
        g.tap("right", gap=8)
        for _ in range(40):
            if (g.st().get("summary_debug") or {}).get("summary_page") == "skills":
                break
            g.step(2)
        require(g.st()["help"]["context"] == 7, f"Summary Skills must set context 7: {g.st()['help']}")
        g.tap("right", gap=8)
        for _ in range(40):
            if (g.st().get("summary_debug") or {}).get("summary_page") == "moves":
                break
            g.step(2)
        require(g.st()["help"]["context"] == 8, f"Summary Moves must set context 8: {g.st()['help']}")
        for _ in range(80):
            m = g.st().get("menu") or {}
            if m.get("state") == "party" and not m.get("entry") and not m.get("locked"):
                break
            g.tap("b", gap=6)
        require(g.st()["help"]["context"] == 5, "Closing Summary must restore Party context 5")
        g.tap("b", gap=8)
        for _ in range(80):
            if (g.st().get("menu") or {}).get("state") == "root" and not (g.st().get("menu") or {}).get("entry"):
                break
            g.step(4)

        # 3. BAG (`9`)
        g.menu_action_to("BAG")
        g.tap("a", gap=8)
        for _ in range(80):
            pb = g.st().get("native_party_bag_parent") or {}
            if pb.get("ready"):
                break
            g.step(4)
        require(g.st()["help"]["context"] == 9, f"Field Bag must set context 9: {g.st()['help']}")
        for _ in range(80):
            if (g.st().get("menu") or {}).get("state") == "root" and not (g.st().get("menu") or {}).get("entry"):
                break
            g.tap("b", gap=6)

        # 4. TRAINER CARD Front (`10`) <-> Back (`11`)
        for row_label in (g.st().get("menu") or {}).get("root_items") or []:
            if row_label not in ("POKéDEX", "POKéMON", "BAG", "SAVE", "OPTION", "EXIT"):
                g.menu_action_to(row_label)
                break
        g.tap("a", gap=8)
        for _ in range(80):
            tc = g.st().get("trainer_card") or {}
            if tc.get("ready") and not tc.get("back"):
                break
            g.step(4)
        require(g.st()["help"]["context"] == 10, f"Trainer Card Front must set context 10: {g.st()['help']}")
        g.tap("a", gap=8)
        for _ in range(80):
            tc = g.st().get("trainer_card") or {}
            if tc.get("ready") and tc.get("back"):
                break
            g.step(4)
        require(g.st()["help"]["context"] == 11, f"Trainer Card Back must set context 11: {g.st()['help']}")
        for _ in range(80):
            if (g.st().get("menu") or {}).get("state") == "root" and not (g.st().get("menu") or {}).get("entry"):
                break
            g.tap("b", gap=6)

        # 5. SAVE (`12`) & OPTION (`13`) -> Overworld (`20`)
        g.menu_action_to("SAVE")
        g.tap("a", gap=8)
        for _ in range(60):
            if g.st()["help"]["context"] == 12:
                break
            g.step(4)
        require(g.st()["help"]["context"] == 12, f"SAVE prompt must set context 12: {g.st()['help']}")
        for _ in range(80):
            if g.st()["mode"] == "overworld" and not g.st().get("menu") and not g.st().get("script"):
                break
            g.tap("b", gap=6)

        _open_start_root(g)
        g.menu_action_to("OPTION")
        g.tap("a", gap=8)
        for _ in range(80):
            if g.st().get("option_menu") is not None and not (g.st().get("menu") or {}).get("entry"):
                break
            g.step(4)
        require(g.st()["help"]["context"] == 13, f"OPTION screen must set context 13: {g.st()['help']}")
        _close_start_to_overworld(g)
        require(g.st()["help"]["context"] == 20, f"Exiting START must restore Overworld 20: {g.st()['help']}")
    finally:
        _close(g, work, "hs03")


@case("hs04-pc-and-bedroom-pc-contexts-plus-hof-unlock",
      "Bedroom PC (32..34) & Center PC (27..31) contexts + FLAG_SYS_GAME_CLEAR HowToDo item 48 (Using HALL OF FAME) unlock")
def hs04_pc_and_bedroom_pc_contexts():
    # 1. Bedroom PC (`PalletTown_PlayersHouse_2F` at `(1, 2)`): `32` root -> `33` Item Storage -> `34` Mailbox
    sb1 = SaveBuilder()
    sb1.position("PalletTown_PlayersHouse_2F", 1, 2)
    sb1.party_add("PIKACHU", 20, moves=["THUNDER_SHOCK"])
    sb1.give_item("POTION", 2)
    g1, w1 = _boot_builder(sb1)
    try:
        open_bedroom_pc(g1)
        require(g1.st()["help"]["context"] == 32, f"Bedroom PC top must set context 32: {g1.st()['help']}")
        open_pc_item_submenu(g1)
        require(g1.st()["help"]["context"] == 33, f"Bedroom PC Item Storage must set context 33: {g1.st()['help']}")
        g1.tap("b", gap=4)
        wait_player_pc_top(g1)
        require(g1.st()["help"]["context"] == 32, "Returning to Bedroom PC top must restore 32")

        # Empty Mailbox still transitions context or message; store 1 mail onsave via sb2 or check Mailbox when non-empty!
        close_player_pc_to_overworld(g1, is_bedroom=True)
        require(g1.st()["help"]["context"] == 14, f"Exiting Bedroom PC must restore PlayersHouse 14: {g1.st()['help']}")
    finally:
        _close(g1, w1)

    # Check Bedroom PC Mailbox (`34`) + Center PC (`27..31`) pre-HoF vs post-HoF (`item 48`)!
    sb2 = SaveBuilder()
    sb2.position("PalletTown_PlayersHouse_2F", 1, 2)
    sb2.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb2.dex_caught(["BULBASAUR", "PIKACHU"])
    sb2.give_item("ORANGE_MAIL", 1)
    sb2.flag("FLAG_SYS_GAME_CLEAR", False)
    g2, w2 = _boot_builder(sb2)
    try:
        attach_and_write_mail_from_bag(g2, "ORANGE_MAIL", party_slot=0)
        send_party_mail_to_pc(g2, party_slot=0)
        open_bedroom_pc(g2)
        player_pc_select_top_row(g2, 1)  # MAILBOX
        for _ in range(200):
            mb = g2.st().get("mailbox_native") or {}
            if (mb.get("controller") or {}).get("task") == "Task_MailboxPcHandleInput" and not (mb.get("fade") or {}).get("active"):
                break
            g2.step(2)
        require(g2.st()["help"]["context"] == 34, f"Bedroom PC Mailbox must set context 34: {g2.st()['help']}")
        g2.tap("b", gap=4)
        wait_player_pc_top(g2)
        close_player_pc_to_overworld(g2, is_bedroom=True)

        # Warp to Viridian Pokemon Center (`(11, 2)`): check `27 = Pc` pre-HoF `HowToDo` (12 items, no `48`), `28 = BillsPc`, `29 = PlayersPcItems`, `30 = PlayersPcMailbox`, `31 = PcMisc`
        g2.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=2)
        g2.step(2)
        g2.wait("control_ready", 300)
        open_center_pc(g2)
        require(g2.st()["help"]["context"] == 27, f"Center PC root must set context 27: {g2.st()['help']}")
        _open_help(g2, "l")
        sub_pre = _open_topic(g2, 1)["items"]
        require(48 not in sub_pre and len(sub_pre) == 12,
                f"Pre-HoF Center PC HowToDo must have 12 rows without item 48, got {len(sub_pre)}: {sub_pre}")
        _close_help(g2, "l")

        # `28 = BillsPc`
        open_storage_root(g2)
        require(g2.st()["help"]["context"] == 28, f"Storage root must set context 28 (BillsPc): {g2.st()['help']}")
        enter_storage_option(g2, 2)
        require(g2.st()["help"]["context"] == 28, f"StorageRuntime must keep context 28: {g2.st()['help']}")
        close_storage_all(g2)

        # `29 = PlayersPcItems` & `30 = PlayersPcMailbox`
        open_center_players_pc(g2)
        open_pc_item_submenu(g2)
        require(g2.st()["help"]["context"] == 29, f"Player's PC Item Storage must set context 29: {g2.st()['help']}")
        g2.tap("b", gap=4)
        wait_player_pc_top(g2)
        player_pc_select_top_row(g2, 1)
        for _ in range(120):
            mb = g2.st().get("mailbox_native") or {}
            if (mb.get("controller") or {}).get("task") == "Task_MailboxPcHandleInput":
                break
            g2.step(2)
        require(g2.st()["help"]["context"] == 30, f"Player's PC Mailbox must set context 30: {g2.st()['help']}")
        g2.tap("b", gap=4)
        wait_player_pc_top(g2)
        player_pc_select_top_row(g2, 2)
        wait_pc_selector(g2)

        # `31 = PcMisc` (`PROF. OAK's PC`, row 2)
        choose_pc_selector_row(g2, 2)
        saw_31 = False
        for _ in range(200):
            st = g2.st()
            if st["help"]["context"] == 31:
                saw_31 = True
            if st.get("mchoice") and st["mchoice"].get("items") != ["YES", "NO"]:
                break
            if st.get("mchoice") and st["mchoice"].get("items") == ["YES", "NO"]:
                g2.tap("b", gap=3)
            else:
                g2.tap("a", gap=3)
        require(saw_31, "PROF. OAK'S PC must switch Help context to 31 (PcMisc)")
        logoff_center_pc(g2)

        # Post-HoF (`FLAG_SYS_GAME_CLEAR`): `HowToDo` in `Pc (27)` grows from 12 -> 13 rows with `48` (`Using HALL OF FAME`)!
        g2.cmd(cmd="set_flag", name="FLAG_SYS_GAME_CLEAR", value=True)
        open_center_pc(g2)
        _open_help(g2, "l")
        sub_post = _open_topic(g2, 1)["items"]
        require(48 in sub_post and len(sub_post) == 13,
                f"Post-HoF Center PC HowToDo must have 13 rows including 48 (Using HALL OF FAME), got {sub_post}")
        _close_help(g2, "l")
        logoff_center_pc(g2)
    finally:
        _close(g2, w2, "hs04")


@case("hs05-battle-contexts-subscreen-guard-and-type-matchup",
      "Battle Help contexts (23 Wild, 24 Single, 25 Double, 26 Safari): SetHelpContext 5..9 subscreen guard & 36-row TypeMatchup")
def hs05_battle_contexts_and_subscreen_guard():
    # 1. Wild Battle (`23`): Action Menu, Move Selection, Battle Bag, Battle Party, & Battle Summary ALL retain `23`!
    sb1 = SaveBuilder()
    sb1.position("Route1", 12, 20)
    sb1.party_add("PIKACHU", 25, moves=["THUNDERBOLT", "QUICK_ATTACK"])
    sb1.party_add("EEVEE", 20, moves=["TACKLE"])
    sb1.give_item("POTION", 2)
    sb1.flag("FLAG_BADGE01_GET", False)  # 0 badges -> TypeMatchup (4) still appears!
    g1, w1 = _boot_builder(sb1, automatic_repels=False)
    try:
        _step_into_route1_wild_battle(g1)
        for _ in range(200):
            if (g1.battle_state() or {}).get("phase") == "menu":
                break
            g1.tap("a", gap=3)
        require(g1.st()["help"]["context"] == 23, f"Wild Battle Action Menu must be 23: {g1.st()['help']}")

        # Open Help on Action Menu -> verify TypeMatchup (4) has 36 rows `[1..=35, -2]`
        hp_w = _open_help(g1, "l")
        require(4 in hp_w["items"], f"Wild Battle must include TypeMatchup (4) at 0 badges: {hp_w['items']}")
        tm_sub = _open_topic(g1, 4)["items"]
        require(tm_sub == list(range(1, 36)) + [-2], f"TypeMatchup must list 1..35 + -2 (36 rows): {tm_sub}")
        _close_help(g1, "l")

        # Move Selection (`phase == "moves"`) -> still `23`
        g1.battle_action("FIGHT")
        require(g1.st()["help"]["context"] == 23, "Move selection must keep context 23")
        g1.tap("b", gap=4)

        # Battle BAG (`phase == "bag"`) -> SetHelpContext(9) ignored -> stays `23`!
        g1.battle_action("BAG")
        for _ in range(60):
            if (g1.battle_state() or {}).get("phase") == "bag":
                break
            g1.step(2)
        require(g1.st()["help"]["context"] == 23, f"Battle Bag must preserve context 23 (not 9): {g1.st()['help']}")
        for _ in range(60):
            if (g1.battle_state() or {}).get("phase") == "menu":
                break
            g1.tap("b", gap=4)

        # Battle Party (`phase == "switch"`) & Battle Summary (`6..8` ignored) -> stays `23`!
        g1.battle_action("POKEMON")
        for _ in range(60):
            if (g1.battle_state() or {}).get("phase") == "switch":
                break
            g1.step(2)
        require(g1.st()["help"]["context"] == 23, f"Battle Party must preserve context 23 (not 5): {g1.st()['help']}")
        g1.tap("a", gap=4)
        g1.tap("down", gap=3)  # SUMMARY on active mon
        g1.tap("a", gap=6)
        g1.step(16)
        require(g1.st()["help"]["context"] == 23, f"Battle Summary Info must preserve context 23 (not 6): {g1.st()['help']}")
        g1.tap("right", gap=6)
        require(g1.st()["help"]["context"] == 23, f"Battle Summary Skills must preserve context 23 (not 7): {g1.st()['help']}")
        for _ in range(80):
            if (g1.battle_state() or {}).get("phase") == "menu":
                break
            g1.tap("b", gap=4)

        # Run from wild battle -> restores Overworld (`20`)
        g1.battle_action("RUN")
        for _ in range(160):
            if g1.st()["mode"] == "overworld" and not g1.st().get("locked"):
                break
            g1.tap("a", gap=3)
        require(g1.st()["help"]["context"] == 20, f"Exiting wild battle must restore Overworld 20: {g1.st()['help']}")
    finally:
        _close(g1, w1)

    # 2. Single Trainer Battle (`24`), Double Trainer Battle (`25`), & Safari Battle (`26`)
    sb2 = SaveBuilder()
    sb2.position("Route3", 11, 6, facing=4)
    sb2.party_add("MEWTWO", 70, moves=["PSYCHIC", "SWIFT"])
    sb2.party_add("ZAPDOS", 70, moves=["THUNDERBOLT", "DRILL_PECK"])
    g2, w2 = _boot_builder(sb2)
    try:
        # Single Trainer (`Route3` `BUG_CATCHER_COLTON` at `(12, 6)`) -> `context == 24`
        g2.face("right")
        g2.tap("a", gap=3)
        for _ in range(300):
            if (g2.battle_state() or {}).get("phase") == "menu":
                break
            g2.tap("a", gap=3)
        require(g2.st()["help"]["context"] == 24, f"Single Trainer Battle must set context 24: {g2.st()['help']}")
        require(4 in _open_help(g2, "l")["items"], "Single Trainer Battle must expose TypeMatchup (4)")
        _close_help(g2, "l")
    finally:
        _close(g2, w2)

    # Double Trainer (`TWINS` on `Route14` `(11, 51)`) -> `context == 25`
    sb3 = SaveBuilder()
    sb3.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb3.party_add("ZAPDOS", 70, moves=["THUNDERBOLT"])
    sb3.position("Route14", 11, 51)
    g3, w3 = _boot_builder(sb3)
    try:
        _start_twins_battle(g3)
        require(g3.st()["help"]["context"] == 25, f"Double Trainer Battle must set context 25: {g3.st()['help']}")
        require(4 in _open_help(g3, "l")["items"], "Double Trainer Battle must expose TypeMatchup (4)")
        _close_help(g3, "l")
    finally:
        _close(g3, w3)

    # Safari Battle (`SafariZone_Center` entry via Fuchsia Safari Gate or Safari state) -> `context == 26`
    sb4 = SaveBuilder()
    sb4.money(5000)
    sb4.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb4.position("FuchsiaCity_SafariZone_Entrance", 4, 4, facing=2)
    g4, w4 = _boot_builder(sb4, automatic_repels=False)
    try:
        _enter_safari_from_gate(g4)
        _trigger_safari_grass_battle(g4)
        require(g4.st()["help"]["context"] == 26, f"Safari Battle must set context 26: {g4.st()['help']}")
        require(4 in _open_help(g4, "l")["items"], "Safari Battle must expose TypeMatchup (4)")
        _close_help(g4, "l")
    finally:
        _close(g4, w4, "hs05")


@case("hs06-three-level-drilldown-dpad-paging-and-shoulder-close",
      "3-level drilldown (0->1->2), Up/Down scroll (input_delay=2), Left/Right 7-row page jump, B back, & L/R instant close")
def hs06_three_level_drilldown_and_paging():
    sb = SaveBuilder().postgame()
    sb.position("PewterCity_Gym", 4, 12)
    g, work = _boot_builder(sb)
    try:
        # Level 0 on Gym (`18`): main topics `[0, 1, 2, 4, -2]`; `EXIT (-2)` via `A` closes Help!
        hp0 = _open_help(g, "l")
        require(hp0["items"] == [0, 1, 2, 4, -2] and hp0["level"] == 0, f"unexpected Gym main topics: {hp0}")
        for _ in range(6):
            g.tap("down", gap=2)
        require(g.st()["help"]["cursor_pos"] == 4, f"cursor must clamp at bottom row 4 (no wrap): {g.st()['help']}")
        g.tap("a", gap=6)
        for _ in range(20):
            if g.st()["help"]["video_state"] == 0:
                break
            g.step(2)
        require(g.st()["help"]["video_state"] == 0, "Selecting EXIT (-2) on Level 0 must close Help")

        # Reopen -> select `TypeMatchup (4)` -> Level 1 (36 rows: `[1..=35, -2]`)
        _open_help(g, "l")
        hp1 = _open_topic(g, 4)
        require(len(hp1["items"]) == 36 and hp1["max_showed"] == 7, f"expected 36 TypeMatchup rows, got {hp1}")

        # `RIGHT` jumps +7 rows; `LEFT` jumps -7 rows
        g.tap("right", gap=4)
        hp_r = g.st()["help"]
        pos_r = int(hp_r["items_above"]) + int(hp_r["cursor_pos"])
        require(pos_r == 7, f"RIGHT in Level 1 must jump +7 rows (0 -> 7), got {pos_r}: {hp_r}")

        g.tap("right", gap=4)
        hp_r2 = g.st()["help"]
        pos_r2 = int(hp_r2["items_above"]) + int(hp_r2["cursor_pos"])
        require(pos_r2 == 14 and hp_r2["items_above"] > 0, f"second RIGHT must reach row 14 with scroll: {hp_r2}")

        g.tap("left", gap=4)
        hp_l = g.st()["help"]
        pos_l = int(hp_l["items_above"]) + int(hp_l["cursor_pos"])
        require(pos_l == 7, f"LEFT in Level 1 must jump -7 rows (14 -> 7), got {pos_l}: {hp_l}")

        # Drill into Level 2 Q&A (`A`), verify `A` or `B` returns to Level 1 preserving exact `(items_above, cursor_pos)`!
        saved_above, saved_cur = hp_l["items_above"], hp_l["cursor_pos"]
        g.tap("a", gap=4)
        hp2 = g.st()["help"]
        require(hp2["level"] == 2 and hp2["menu_state"] == 6, f"expected Level 2 Q&A, got {hp2}")
        g.tap("b", gap=6)
        hp_back1 = g.st()["help"]
        require(hp_back1["level"] == 1 and hp_back1["items_above"] == saved_above and hp_back1["cursor_pos"] == saved_cur,
                f"B from Level 2 must preserve Level 1 scroll ({saved_above}, {saved_cur}): {hp_back1}")

        # Drill into Level 2 again and close directly with `R` -> `video_state == 0`, then reopen -> `level == 0`!
        g.tap("a", gap=4)
        require(g.st()["help"]["level"] == 2, "expected Level 2 before shoulder close")
        _close_help(g, "r")
        hp_fresh = _open_help(g, "l")
        require(hp_fresh["level"] == 0 and hp_fresh["menu_state"] == 0,
                f"Reopening after Level 2 shoulder close must start at Level 0: {hp_fresh}")
        _close_help(g, "b")
    finally:
        _close(g, work, "hs06")


@case("hs07-story-flag-progression-gates-across-topics",
      "Story-flag gates: pre-starter -> POKEMON_GET/CaughtAfterStarter/TOWN_MAP/POKEDEX -> BADGE01/BROCK BASIC_TERMS/HM01/BICYCLE")
def hs07_story_flag_progression_gates():
    # Stage A: Bare pre-starter state on `PlayersHouse (14)` (`[3, 0, 1, 2, -2]` includes `AboutGame (3)`!)
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_1F", 4, 5)
    sb.data["bag"]["slots"] = []  # remove default TOWN_MAP so Gate::HasTownMap starts False!
    sb.flag("FLAG_SYS_POKEMON_GET", False)
    sb.flag("FLAG_SYS_POKEDEX_GET", False)
    sb.flag("FLAG_DEFEATED_BROCK", False)
    sb.flag("FLAG_BADGE01_GET", False)
    sb.flag("FLAG_BADGE02_GET", False)
    g, work = _boot_builder(sb)
    try:
        _open_help(g, "l")
        about_0 = _open_topic(g, 3)["items"]
        require(about_0 == [1, 2, 3, 7, -2], f"0-badge AboutGame must be [1,2,3,7,-2], got {about_0}")
        _close_help(g, "l")

        # Warp to `PalletTown` (`Overworld` 20 -> `[0, 1, 2, -2]`) to inspect `HowToDo (1)` & `Terms (2)`
        g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
        g.step(2)
        g.wait("control_ready", 200)
        _open_help(g, "l")
        how_0 = _open_topic(g, 1)["items"]
        for gated_id in (1, 2, 4, 14, 15, 16, 17, 18):
            require(gated_id not in how_0, f"pre-starter HowToDo must exclude gated item {gated_id}: {how_0}")
        g.tap("b", gap=6)
        terms_0 = _open_topic(g, 2)["items"]
        require(1 not in terms_0 and terms_0[0] != 9, f"pre-Brock/pre-starter Terms must not use BASIC_TERMS [9,1,...]: {terms_0}")
        _close_help(g, "l")

        # Stage B: Starter + 2nd caught Kanto mon (`CaughtAfterStarter`) + `TOWN_MAP` + `POKEDEX` -> Stage C: 2 Badges + Brock + HM01 + Bicycle
    finally:
        _close(g, work)

    sb2 = SaveBuilder()
    sb2.position("PalletTown", 6, 8)
    sb2.party_add("BULBASAUR", 10, moves=["TACKLE"])
    sb2.party_add("PIDGEY", 5, moves=["TACKLE"])
    sb2.flag("FLAG_SYS_POKEMON_GET", True)
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.flag("FLAG_DEFEATED_BROCK", False)
    sb2.flag("FLAG_BADGE01_GET", False)
    sb2.flag("FLAG_BADGE02_GET", False)
    sb2.dex_caught(["BULBASAUR", "PIDGEY"])
    g2, w2 = _boot_builder(sb2)
    try:
        # Overworld (`20`): unlocks `1 (POKEDEX)` and `2 (POKEMON)`
        _open_help(g2, "l")
        how_1 = _open_topic(g2, 1)["items"]
        for expected_id in (1, 2):
            require(expected_id in how_1, f"Stage B Overworld HowToDo must unlock {expected_id}: {how_1}")
        for still_locked in (15, 16, 17, 18):
            require(still_locked not in how_1, f"Stage B Overworld HowToDo must still exclude {still_locked}: {how_1}")
        _close_help(g2, "l")

        # Party (`5`): unlocks `4 (SWITCH)` via `CaughtAfterStarter`; Bag (`9`): unlocks `14 (TOWN_MAP)` via `HasTownMap`!
        _open_start_root(g2)
        g2.menu_action_to("POKéMON")
        g2.tap("a", gap=8)
        for _ in range(60):
            if (g2.st().get("menu") or {}).get("state") == "party" and not (g2.st().get("menu") or {}).get("entry"):
                break
            g2.step(4)
        _open_help(g2, "l")
        party_how = _open_topic(g2, 1)["items"]
        require(4 in party_how, f"PartyMenu HowToDo must unlock 4 (SWITCH) when >1 Kanto caught: {party_how}")
        _close_help(g2, "l")
        g2.tap("b", gap=8)
        for _ in range(60):
            if (g2.st().get("menu") or {}).get("state") == "root" and not (g2.st().get("menu") or {}).get("entry"):
                break
            g2.step(4)
        g2.menu_action_to("BAG")
        g2.tap("a", gap=8)
        for _ in range(80):
            if (g2.st().get("native_party_bag_parent") or {}).get("ready"):
                break
            g2.step(4)
        _open_help(g2, "l")
        bag_how = _open_topic(g2, 1)["items"]
        require(14 in bag_how, f"Bag HowToDo must unlock 14 (TOWN_MAP) when TOWN_MAP in Bag: {bag_how}")
        _close_help(g2, "l")
        for _ in range(80):
            st = g2.st()
            if st["mode"] == "overworld" and not st.get("menu") and not st.get("native_party_bag_parent"):
                break
            g2.tap("b", gap=8)

        # Stage C: `FLAG_DEFEATED_BROCK` + `BADGE01` + `BADGE02` + `HM01` + `BICYCLE`
        for fl in ("FLAG_DEFEATED_BROCK", "FLAG_BADGE01_GET", "FLAG_BADGE02_GET", "FLAG_GOT_HM01", "FLAG_GOT_BICYCLE"):
            g2.cmd(cmd="set_flag", name=fl, value=True)

        # Overworld (`20`): `HowToDo` unlocks `17 (HELP_USING_MOVE_OUTSIDE_OF_BATTLE)` and `Terms` switches to `BASIC_TERMS` `[9, 1, 2, ...]`!
        _open_help(g2, "l")
        how_2 = _open_topic(g2, 1)["items"]
        require(17 in how_2, f"Stage C Overworld HowToDo must unlock 17 (field move): {how_2}")
        g2.tap("b", gap=6)
        terms_2 = _open_topic(g2, 2)["items"]
        require(terms_2[1:5] == [9, 1, 2, 3], f"FLAG_DEFEATED_BROCK must switch Terms to BASIC_TERMS order [..., 9, 1, 2, 3]: {terms_2[:8]}")
        _close_help(g2, "l")

        # Bag (`9`): `HowToDo` unlocks `15 (TM)`, `16 (HM)`, and `18 (BICYCLE)`!
        _open_start_root(g2)
        g2.menu_action_to("BAG")
        g2.tap("a", gap=8)
        for _ in range(80):
            if (g2.st().get("native_party_bag_parent") or {}).get("ready"):
                break
            g2.step(4)
        _open_help(g2, "l")
        bag_how_2 = _open_topic(g2, 1)["items"]
        for expected_id in (15, 16, 18):
            require(expected_id in bag_how_2, f"Stage C Bag HowToDo must unlock {expected_id}: {bag_how_2}")
        _close_help(g2, "l")
        for _ in range(80):
            st = g2.st()
            if st["mode"] == "overworld" and not st.get("menu") and not st.get("native_party_bag_parent"):
                break
            g2.tap("b", gap=8)

        # Warp to `PokeCenter` (`16`, `AboutGame = [3, 7, 4, 5, 6, -2]`) -> verify `AboutGame (3)` unlocked `5` & `6`!
        g2.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=7, y=5)
        g2.step(2)
        g2.wait("control_ready", 200)
        _open_help(g2, "l")
        about_2 = _open_topic(g2, 3)["items"]
        require(5 in about_2 and 6 in about_2, f"2-badge PokeCenter AboutGame must unlock 5 & 6: {about_2}")
        _close_help(g2, "l")
    finally:
        _close(g2, w2, "hs07")


@case("hs08-audio-ducking-task-suspension-and-pokedex-exception",
      "Audio ducking (256 -> 128), task suspension while in Help, & Pokédex (context=4) volume_reduction_disabled exception")
def hs08_audio_ducking_and_pokedex_exception():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("BULBASAUR", 12, moves=["TACKLE"])
    sb.dex_caught(["BULBASAUR", "PIDGEY"])
    g, work = _boot_builder(sb)
    try:
        # 1. Overworld: `bgm_volume == 256` -> open Help -> `bgm_volume == 128`, `tasks_suspended == True` -> close -> `256`, `False`
        au0 = g.st()["help_audio"]
        require(au0["bgm_volume"] == 256 and not au0["tasks_suspended"] and not au0["volume_reduction_disabled"],
                f"Overworld baseline audio must be 256/unsuspended: {au0}")

        _open_help(g, "l")
        au_open = g.st()["help_audio"]
        require(au_open["bgm_volume"] == 128 and au_open["tasks_suspended"] is True,
                f"Opening Help in Overworld must duck bgm_volume=128 and suspend tasks: {au_open}")

        # Step 60 frames inside Help -> NPCs & tasks remain suspended (`tasks_suspended == True`, `in_help == 1`)
        g.step(60)
        require(g.st()["help"]["in_help"] == 1 and g.st()["help_audio"]["tasks_suspended"] is True,
                "Tasks must stay suspended throughout Help session")

        _close_help(g, "l")
        au_closed = g.st()["help_audio"]
        require(au_closed["bgm_volume"] == 256 and not au_closed["tasks_suspended"],
                f"Closing Help in Overworld must restore bgm_volume=256 and resume tasks: {au_closed}")

        # 2. Pokédex (`context == 4`): Pokédex sets `bgm_volume == 128, volume_reduction_disabled == True`;
        #    closing Help inside Pokédex MUST keep `bgm_volume == 128` until Pokédex itself exits!
        _open_start_root(g)
        g.menu_action_to("POKéDEX")
        g.tap("a", gap=8)
        for _ in range(120):
            if _dex_screen(g).get("main") == "Top" and _dex_screen(g).get("input_ready"):
                break
            g.step(4)
        au_dex = g.st()["help_audio"]
        require(au_dex["bgm_volume"] == 128 and au_dex["volume_reduction_disabled"] is True,
                f"Pokédex must duck BGM to 128 and set volume_reduction_disabled=True: {au_dex}")

        _open_help(g, "l")
        require(g.st()["help_audio"]["bgm_volume"] == 128, "Help inside Pokédex keeps bgm_volume=128")
        _close_help(g, "l")
        au_dex_after = g.st()["help_audio"]
        require(au_dex_after["bgm_volume"] == 128 and au_dex_after["volume_reduction_disabled"] is True,
                f"Closing Help inside Pokédex MUST NOT restore bgm_volume to 256: {au_dex_after}")

        _close_start_to_overworld(g)
        au_back = g.st()["help_audio"]
        require(au_back["bgm_volume"] == 256 and not au_back["volume_reduction_disabled"],
                f"Exiting Pokédex back to Overworld must restore bgm_volume=256: {au_back}")
    finally:
        _close(g, work, "hs08")


@case("hs09-button-mode-lr-suppresses-help-and-pages-ui",
      "BUTTON MODE: LR (1) SAVE + cold reboot persistence, Help suppression, & L/R paging in PC Boxes, Bag Pockets, & Pokédex")
def hs09_button_mode_lr():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.dex_kanto_complete()
    sb.give_item("POTION", 2)
    sb.give_item("TOWN_MAP", 1)
    sb.give_item("POKE_BALL", 5)
    g1, work = _boot_builder(sb)
    save_path = work / "save.json"
    g2 = None
    try:
        # 1. Set OPTION `BUTTON MODE: LR` (`1`), SAVE via START menu, and cold-reboot into `g2`
        _set_option_button_mode(g1, 1)
        save_with_menu(g1)
        g1.close()
        for d in getattr(g1, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g1, "run_dir", None):
            shutil.rmtree(g1.run_dir, ignore_errors=True)
        g1 = None

        g2 = Game(save_path=save_path, cwd=work, automatic_repels=True)
        g2.wait("control_ready", 400)
        require(g2.st()["button_mode"] == 1, f"Cold reboot must preserve button_mode=1 (LR), got {g2.st()['button_mode']}")

        # 2. `L` & `R` in Overworld NEVER open Help (`in_help == 0`)
        g2.tap("l", gap=6)
        g2.tap("r", gap=6)
        require(g2.st()["help"]["in_help"] == 0 and g2.st()["help"]["video_state"] == 0,
                f"L/R must not open Help in LR mode: {g2.st()['help']}")

        # 3. Bag Pockets: `R` & `L` switch pockets (`ITEMS -> KEY ITEMS -> ITEMS`)!
        _open_start_root(g2)
        g2.menu_action_to("BAG")
        g2.tap("a", gap=8)
        for _ in range(80):
            pb = g2.st().get("native_party_bag_parent") or {}
            if pb.get("ready"):
                break
            g2.step(4)
        p0 = g2.st()["bag_navigation"]["pocket"]
        g2.tap("r", gap=16)
        p1 = g2.st()["bag_navigation"]["pocket"]
        g2.tap("l", gap=16)
        p2 = g2.st()["bag_navigation"]["pocket"]
        require(p1 != p0 and p2 == p0 and g2.st()["help"]["in_help"] == 0,
                f"LR mode in Field Bag must switch pockets (p0={p0} -> R={p1} -> L={p2}) without opening Help")
        for _ in range(80):
            st = g2.st()
            if st["mode"] == "overworld" and not st.get("menu") and not st.get("native_party_bag_parent"):
                break
            g2.tap("b", gap=8)

        # 4. Pokédex Habitat Category (`Grassland` cursor 3 in Kanto TOC): `R` & `L` flip Habitat pages (`page_num` `0 -> >0 -> 0`)!
        _open_start_root(g2)
        g2.menu_action_to("POKéDEX")
        g2.tap("a", gap=8)
        for _ in range(120):
            if _dex_screen(g2).get("main") == "Top" and _dex_screen(g2).get("input_ready"):
                break
            g2.step(4)
        for _ in range(12):
            if int(_dex_screen(g2).get("top_scroll", 0)) + int(_dex_screen(g2).get("top_row", 0)) >= 3:
                break
            g2.tap("down", gap=4)
        g2.tap("a", gap=8)
        for _ in range(80):
            if _dex_screen(g2).get("main") == "Category" and _dex_screen(g2).get("input_ready"):
                break
            g2.step(4)
        pg0 = int(_dex_screen(g2).get("page", 0))
        g2.tap("r", gap=24)
        for _ in range(40):
            if _dex_screen(g2).get("input_ready"):
                break
            g2.step(2)
        pg_r = int(_dex_screen(g2).get("page", 0))
        g2.tap("l", gap=24)
        for _ in range(40):
            if _dex_screen(g2).get("input_ready"):
                break
            g2.step(2)
        pg_l = int(_dex_screen(g2).get("page", 0))
        require(pg_r > pg0 and pg_l == pg0 and g2.st()["help"]["in_help"] == 0,
                f"LR mode in Pokédex Habitat must flip pages (0={pg0} -> R={pg_r} -> L={pg_l})")
        _close_start_to_overworld(g2)

        # 5. Bill's PC `MOVE POKéMON`: `R` & `L` switch `BOX 1 (0) -> BOX 2 (1) -> BOX 1 (0)` directly from `area == 0`!
        enter_storage_option(g2, 2)
        box0 = g2.st()["pc"][1]
        g2.tap("r", gap=6)
        idle_storage(g2)
        box_r = g2.st()["pc"][1]
        g2.tap("l", gap=6)
        idle_storage(g2)
        box_l = g2.st()["pc"][1]
        require(box0 == 0 and box_r == 1 and box_l == 0 and g2.st()["help"]["in_help"] == 0,
                f"LR mode in PC Storage must cycle boxes directly (0={box0} -> R={box_r} -> L={box_l})")
        close_storage_all(g2)
    finally:
        if g1 is not None:
            _close(g1, work)
        else:
            _close(g2, work, "hs09")


@case("hs10-button-mode-l-equals-a-across-overworld-menus-and-battles",
      "BUTTON MODE: L=A (2) suppresses Help, makes R no-op, & drives Overworld NPC dialogue, START menus, Single & Double Battles with L")
def hs10_button_mode_l_equals_a():
    # 1. Overworld NPC interaction + START -> POKéMON -> SUMMARY + 1v1 Single Battle driven purely with `L`!
    sb1 = SaveBuilder()
    sb1.data["battle_style_set"] = True
    sb1.position("PalletTown", 3, 11)  # Sign Lady is at `(3, 10)` -> face `up` and press `L`!
    sb1.party_add("MEWTWO", 70, moves=["PSYCHIC", "SWIFT"])
    sb1.party_add("ZAPDOS", 70, moves=["THUNDERBOLT", "DRILL_PECK"])
    g1, w1 = _boot_builder(sb1)
    try:
        _set_option_button_mode(g1, 2)

        # `R` neither opens Help nor interacts with Sign Lady at `(3, 10)`
        g1.face("up")
        g1.tap("r", gap=6)
        st_r = g1.st()
        require(st_r["help"]["in_help"] == 0 and not st_r.get("script") and not st_r.get("dtext"),
                f"R in L=A mode must neither open Help nor trigger interaction: {st_r['help']}")

        # `L` talks to Sign Lady and advances/dismisses dialogue back to `overworld`!
        g1.tap("l", gap=6)
        saw_npc = False
        for _ in range(120):
            st = g1.st()
            if st.get("script") or st.get("dtext") or (st.get("native_field_message") or {}).get("script_owner"):
                saw_npc = True
                g1.tap("l", gap=4)
            elif saw_npc and st["mode"] == "overworld" and not st.get("locked"):
                break
            else:
                g1.step(2)
        require(saw_npc and g1.st()["help"]["in_help"] == 0, "L in L=A mode must talk to Overworld NPC and close dialogue")

        # `START` -> `POKéMON` -> `SUMMARY` opened purely with `L`!
        _open_start_root(g1)
        g1.menu_action_to("POKéMON")
        g1.tap("l", gap=8)
        for _ in range(80):
            m = g1.st().get("menu") or {}
            if m.get("state") == "party" and not m.get("entry") and not m.get("locked"):
                break
            g1.step(4)
        require((g1.st().get("menu") or {}).get("state") == "party", "L must open POKéMON from START menu")
        g1.tap("l", gap=8)
        g1.tap("l", gap=12)
        for _ in range(80):
            if (g1.st().get("menu") or {}).get("summary_page") == "info":
                break
            g1.step(4)
        require((g1.st().get("menu") or {}).get("summary_page") == "info", "L must open Summary from Party")
        _close_start_to_overworld(g1)

        # Single Trainer Battle (`Route3` `(11, 6)` facing `'right'`): start & sweep entire battle pressing ONLY `L`!
        g1.cmd(cmd="warp", map="Route3", x=11, y=6)
        g1.step(2)
        g1.wait("control_ready", 300)
        g1.face("right")
        g1.tap("l", gap=4)
        fought_single = False
        for _ in range(900):
            st = g1.st()
            if g1.in_battle_chain(st):
                fought_single = True
                require(st["help"]["in_help"] == 0, "L during Single Battle in L=A mode must not open Help")
                g1.tap("l", gap=3)
            elif fought_single and st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                break
            else:
                g1.tap("l", gap=3)
        require(fought_single and g1.st()["mode"] == "overworld", "L must drive 1v1 Single Battle to victory")
    finally:
        _close(g1, w1)

    # 2. 2v2 Double Battle (`TWINS` on `Route14` `(11, 51)`): confirm both battlers' moves & targets purely with `L`!
    sb2 = SaveBuilder()
    sb2.data["button_mode"] = 2
    sb2.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb2.party_add("ZAPDOS", 70, moves=["THUNDERBOLT"])
    sb2.position("Route14", 11, 51)
    g2, w2 = _boot_builder(sb2)
    try:
        _start_twins_battle(g2)
        require(g2.st()["button_mode"] == 2, "expected button_mode=2 in Double Battle")
        won_double = False
        for _ in range(900):
            st = g2.st()
            require(st["help"]["in_help"] == 0, "L in Double Battle L=A mode must never open Help")
            if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                won_double = True
                break
            g2.tap("l", gap=3)
        require(won_double, f"L in L=A mode must complete 2v2 Double Battle: {g2.st().get('double_battle')}")
    finally:
        _close(g2, w2, "hs10")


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
    print(f"\nHELP_SYSTEM {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Help System & BUTTON MODE cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. hs01,hs10)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:68s} {desc}")
        return 0

    ensure_binary()
    ensure_startup_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
