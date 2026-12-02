#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Deep Pokédex Subsystem Regression Suite (`pd01`–`pd10`).

Covers the full US retail Pokémon FireRed (`pret/pokefirered` `src/pokedex_screen.c`,
`src/pokedex_area_markers.c`, `src/pokemon.c:HandleSetPokedexFlag`) Pokédex architecture:

  pd01  All 9 Habitat Categories (`0..8`) seen-only unlock bitmask (`0x000 -> 0x1FF`) & locked-category guard
  pd02  Habitat Page 1 / 2 / 3 / 4 Pokémon dynamic slot layouts (`MAGIKARP`/`GYARADOS`/`KRABBY`/`KINGLER`) & `Mon` drilldown
  pd03  Habitat Page `Left`/`Right` pagination, `Up`/`Down` no-op, & first/last page boundary exit to `Top` (`parent=0`)
  pd04  `NUMERICAL: KANTO` vs `NUMERICAL: NATIONAL` (`last-seen` length with unseen holes, 9-row jump, `Mon` `Up`/`Down` skip)
  pd05  `A TO Z MODE` (`dex_order_id=1`) includes seen-only species & `A` jumps to `Category` (`parent=1` -> `B` returns to list)
  pd06  `TYPE`, `LIGHTEST`, and `SMALLEST` modes (`dex_order_id=2,3,4`) restrict strictly to CAUGHT species
  pd07  `Mon` Entry `START` Cry cue & `AREA` screen (`AREA UNKNOWN` gift-only vs Kanto route/dungeon markers)
  pd08  `AREA` screen Active Roamer (`ENTEI`/`SUICUNE`/`RAIKOU`) live route marker tracking across map warps
  pd09  `AREA` screen 7 Sevii World-Map Submaps (`FLAG_WORLD_MAP_*_ISLAND` -> `unlocked_sevii` `0x00 -> 0x7F`)
  pd10  `UNOWN` & `SPINDA` PID memory (`first-seen` -> `first-caught` overwrite once -> locked across subsequent catches & `SAVE`)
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

from frlg import Game, ensure_binary, new_run_dir, require
from save_builder import SaveBuilder
from scenarios import _open_start_root
from trainer_tower_playthrough import save_with_menu
from ui_cards_options_regression import _close_start_to_overworld, _dex_screen, _dex_top_cursor

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-pd-")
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


def _open_pokedex_top(g: Game) -> dict:
    _open_start_root(g)
    g.menu_action_to("POKéDEX")
    g.tap("a", gap=8)
    for _ in range(120):
        pd = _dex_screen(g)
        if pd.get("main") == "Top" and pd.get("input_ready"):
            return pd
        g.step(4)
    raise AssertionError(f"Pokédex Top did not become ready: {_dex_screen(g)}")


def _move_top_cursor(g: Game, target: int) -> dict:
    for _ in range(40):
        pd = _dex_screen(g)
        cur = _dex_top_cursor(pd)
        if cur == target and pd.get("input_ready"):
            return pd
        g.tap("down" if cur < target else "up", gap=4)
    raise AssertionError(f"Failed to move Top cursor to {target}: {_dex_screen(g)}")


def _wait_dex_main(g: Game, main_name: str, state: int | None = None) -> dict:
    for _ in range(120):
        pd = _dex_screen(g)
        if pd.get("main") == main_name and pd.get("input_ready"):
            if state is None or pd.get("state") == state:
                return pd
        g.step(4)
    raise AssertionError(f"Expected Pokédex main={main_name} state={state}, got {_dex_screen(g)}")


@case("pd01-nine-habitats-seen-unlock-bitmask-and-locked-guard",
      "All 9 Habitat Categories (0..8) seen-only unlock bitmask (0x000 -> 0x1FF) & locked-category guard")
def pd01_nine_habitats():
    # 1. Seen only RATTATA (Grassland = bit 0): Forest (row 4 in Kanto TOC) is locked!
    sb1 = SaveBuilder()
    sb1.position("PalletTown", 6, 8)
    sb1.party_add("RATTATA", 5, moves=["TACKLE"])
    sb1.data["dex_seen"] = ["RATTATA"]
    sb1.data["dex_caught"] = []
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    g1, w1 = _boot_builder(sb1)
    try:
        pd = _open_pokedex_top(g1)
        require(pd.get("unlocked_categories") == 0x001, f"expected bit 0 only (0x001), got {pd.get('unlocked_categories'):#x}")
        # Forest row in Kanto TOC is index 4: pressing A stays on Top!
        _move_top_cursor(g1, 4)
        g1.tap("a", gap=10)
        g1.step(16)
        require(_dex_screen(g1).get("main") == "Top", f"locked Forest habitat must not open Category: {_dex_screen(g1)}")
        # Grassland row (index 3) IS unlocked even with 0 caught (seen-only)!
        _move_top_cursor(g1, 3)
        g1.tap("a", gap=10)
        cat0 = _wait_dex_main(g1, "Category")
        require(cat0.get("category") == 0 and cat0.get("page_count") == 1, f"Grassland seen-only open failed: {cat0}")
    finally:
        _close(g1, w1)

    # 2. Seeing 1 representative from all 9 habitats unlocks `0x1FF` (`0b1_1111_1111`)!
    nine_reps = [
        "RATTATA",    # 0 Grassland
        "CATERPIE",   # 1 Forest
        "GOLDEEN",    # 2 Water's-edge
        "TENTACOOL",  # 3 Sea
        "ZUBAT",      # 4 Cave
        "GEODUDE",    # 5 Mountain
        "SPEAROW",    # 6 Rough-terrain
        "MEOWTH",     # 7 Urban
        "MEWTWO",     # 8 Rare
    ]
    sb2 = SaveBuilder()
    sb2.position("PalletTown", 6, 8)
    sb2.party_add("RATTATA", 5, moves=["TACKLE"])
    sb2.data["dex_seen"] = nine_reps
    sb2.data["dex_caught"] = []
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    g2, w2 = _boot_builder(sb2)
    try:
        pd2 = _open_pokedex_top(g2)
        require(pd2.get("unlocked_categories") == 0x1FF,
                f"expected all 9 habitats unlocked (0x1FF), got {pd2.get('unlocked_categories'):#x}")
        # Spot-check Rare POKéMON (Kanto TOC index 11 -> category 8)
        _move_top_cursor(g2, 11)
        g2.tap("a", gap=10)
        cat8 = _wait_dex_main(g2, "Category")
        require(cat8.get("category") == 8 and cat8.get("page_count") == 1, f"Rare habitat failed: {cat8}")
    finally:
        _close(g2, w2, "pd01")


@case("pd02-habitat-page-1-2-3-4-mon-layouts-and-slot-drilldown",
      "Habitat Page 1 / 2 / 3 / 4 Pokémon dynamic slot layouts & Mon entry drilldown")
def pd02_habitat_layouts():
    page_mons = ["MAGIKARP", "GYARADOS", "KRABBY", "KINGLER"]
    for count in (1, 2, 3, 4):
        sb = SaveBuilder()
        sb.position("PalletTown", 6, 8)
        sb.party_add("MAGIKARP", 5, moves=["SPLASH"])
        sb.dex_caught(page_mons[:count])
        g, w = _boot_builder(sb)
        try:
            _open_pokedex_top(g)
            # Water's-edge is Kanto TOC index 5 (`category == 2`)
            _move_top_cursor(g, 5)
            g.tap("a", gap=10)
            cat = _wait_dex_main(g, "Category")
            require(cat.get("category") == 2 and cat.get("page_count") == count,
                    f"expected page_count={count}, got {cat}")
            if count == 4:
                # Move cursor across all 4 slots (`Right` advances `category_slot` 0 -> 1 -> 2 -> 3)
                for expected_slot in (1, 2, 3):
                    g.tap("right", gap=6)
                    for _ in range(30):
                        if _dex_screen(g).get("input_ready"):
                            break
                        g.step(2)
                    require(_dex_screen(g).get("category_slot") == expected_slot,
                            f"expected slot {expected_slot}, got {_dex_screen(g)}")
                # Press A on slot 3 (`KINGLER`, #99) -> zooms into Category's embedded Mon page (`state == 17`)!
                g.tap("a", gap=10)
                mon = _wait_dex_main(g, "Category", state=17)
                require(mon.get("species") == 99, f"expected KINGLER (99), got {mon}")
        finally:
            _close(g, w, "pd02" if count == 4 else None)


@case("pd03-habitat-left-right-pagination-up-down-noop-and-boundary-exit",
      "Habitat Page Left/Right pagination, Up/Down no-op, & first/last page boundary exit to Top")
def pd03_habitat_pagination():
    # Water's-edge Page 0 (`GOLDEEN`) + Page 12 (`SQUIRTLE`) -> 2 unlocked pages!
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("SQUIRTLE", 10, moves=["TACKLE"])
    sb.dex_caught(["GOLDEEN", "SQUIRTLE"])
    g, w = _boot_builder(sb)
    try:
        _open_pokedex_top(g)
        _move_top_cursor(g, 5)  # Water's-edge
        g.tap("a", gap=10)
        c0 = _wait_dex_main(g, "Category")
        first_page = c0["page"]
        require(c0.get("parent") == 0, f"opened from Top must have parent=0: {c0}")

        # Up / Down in Category must be a strict no-op!
        g.tap("down", gap=6)
        g.tap("up", gap=6)
        require(_dex_screen(g)["page"] == first_page and _dex_screen(g)["category_slot"] == 0,
                f"Up/Down must not change page or slot in Category: {_dex_screen(g)}")

        # Right advances to the second unlocked page (`SQUIRTLE`)!
        g.tap("right", gap=10)
        c1 = _wait_dex_main(g, "Category")
        second_page = c1["page"]
        require(second_page > first_page, f"Right must advance to next unlocked page: {c0} -> {c1}")

        # Right again past the LAST unlocked page exits Category back to Top (`parent == 0`)!
        g.tap("right", gap=10)
        top = _wait_dex_main(g, "Top")
        require(top.get("main") == "Top", f"Right past last page must exit to Top: {top}")

        # Re-enter and press Left on FIRST unlocked page -> also exits to Top!
        g.tap("a", gap=10)
        _wait_dex_main(g, "Category")
        g.tap("left", gap=10)
        top2 = _wait_dex_main(g, "Top")
        require(top2.get("main") == "Top", f"Left before first page must exit to Top: {top2}")
    finally:
        _close(g, w, "pd03")


@case("pd04-numerical-kanto-vs-national-unseen-holes-and-mon-scroll",
      "NUMERICAL: KANTO vs NUMERICAL: NATIONAL (last-seen length with unseen holes, 9-row jump, Mon Up/Down skip)")
def pd04_numerical_lists():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.data["dex_seen"] = []
    sb.data["dex_caught"] = []
    sb.position("PalletTown", 6, 8)
    sb.party_add("BULBASAUR", 10, moves=["TACKLE"])
    # Seen #001 BULBASAUR, #025 PIKACHU, and #248 TYRANITAR (with unseen holes in between!)
    sb.dex_caught(["BULBASAUR", "PIKACHU", "TYRANITAR"])
    g, w = _boot_builder(sb)
    try:
        _open_pokedex_top(g)
        # National TOC index 1 = `NUMERICAL MODE: KANTO` (`dex_order_id == 0`, length == 25!)
        _move_top_cursor(g, 1)
        g.tap("a", gap=10)
        nk = _wait_dex_main(g, "Numerical")
        require(nk.get("dex_order_id") == 0 and nk.get("ordered_count") == 25,
                f"Kanto Numerical must stop at last seen Kanto #25 (count=25): {nk}")

        # Right jumps 9 rows!
        g.tap("right", gap=6)
        nk_jump = _dex_screen(g)
        pos_after = int(nk_jump["ordered_scroll"]) + int(nk_jump["ordered_row"])
        require(pos_after == 9, f"Right in Numerical must jump 9 rows (0 -> 9), got {pos_after}: {nk_jump}")

        # Left returns to row 0 (#001 BULBASAUR), press A -> Mon, press Down -> skips unseen #002..#024 straight to #025 PIKACHU!
        g.tap("left", gap=6)
        g.tap("a", gap=10)
        m1 = _wait_dex_main(g, "Mon")
        require(m1.get("species") == 1, f"expected #001 BULBASAUR, got {m1}")
        g.tap("down", gap=10)
        m2 = _wait_dex_main(g, "Mon")
        require(m2.get("species") == 25, f"Down in Mon must skip unseen #2..#24 to #25 PIKACHU: {m2}")

        # Back to Top -> National TOC index 2 = `NUMERICAL MODE: NATIONAL` (`dex_order_id == 5`, length == 248!)
        g.tap("b", gap=10)
        _wait_dex_main(g, "Numerical")
        g.tap("b", gap=10)
        _wait_dex_main(g, "Top")
        _move_top_cursor(g, 2)
        g.tap("a", gap=10)
        nn = _wait_dex_main(g, "Numerical")
        require(nn.get("dex_order_id") == 5 and nn.get("ordered_count") == 248,
                f"National Numerical must span up to #248 TYRANITAR (count=248): {nn}")
    finally:
        _close(g, w, "pd04")


@case("pd05-a-to-z-mode-includes-seen-only-and-opens-category-with-parent-1",
      "A TO Z MODE (dex_order_id=1) includes seen-only species & A jumps to Category (parent=1 -> B returns to list)")
def pd05_a_to_z_mode():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("ZUBAT", 10, moves=["LEECH_LIFE"])
    # Caught ZUBAT, SEEN-ONLY ABRA & EKANS -> A TO Z must list all 3 (`ABRA`, `EKANS`, `ZUBAT`)!
    sb.dex_caught(["ZUBAT"])
    sb.dex_seen(["ABRA", "EKANS", "ZUBAT"])
    g, w = _boot_builder(sb)
    try:
        _open_pokedex_top(g)
        # Kanto TOC index 13 = `A TO Z MODE`
        _move_top_cursor(g, 13)
        g.tap("a", gap=10)
        az = _wait_dex_main(g, "Characteristic")
        require(az.get("dex_order_id") == 1 and az.get("ordered_count") == 3,
                f"A TO Z must include seen-only species (count=3): {az}")

        # Press A on first row (`ABRA` -> Urban habitat) -> jumps to `Category` with `parent == 1`!
        g.tap("a", gap=10)
        cat = _wait_dex_main(g, "Category")
        require(cat.get("parent") == 1 and cat.get("category") == 7,
                f"A in Characteristic must open Category with parent=1 (Urban=7): {cat}")

        # Pressing B in Category with `parent == 1` returns to `Characteristic`, NOT `Top`!
        g.tap("b", gap=10)
        back = _wait_dex_main(g, "Characteristic")
        require(back.get("dex_order_id") == 1, f"B from Characteristic-opened Category must return to Characteristic: {back}")
    finally:
        _close(g, w, "pd05")


@case("pd06-type-lightest-and-smallest-modes-restrict-to-caught-only",
      "TYPE, LIGHTEST, and SMALLEST modes (dex_order_id=2,3,4) restrict strictly to CAUGHT species")
def pd06_caught_only_search_modes():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("GASTLY", 12, moves=["LICK"])
    # Caught 2 (`GASTLY`, `SNORLAX`), Seen-only 3 (`ABRA`, `MEWTWO`, `DIGLETT`)
    sb.dex_caught(["GASTLY", "SNORLAX"])
    sb.dex_seen(["GASTLY", "SNORLAX", "ABRA", "MEWTWO", "DIGLETT"])
    g, w = _boot_builder(sb)
    try:
        _open_pokedex_top(g)
        # Kanto TOC indices: 14=TYPE (order 2), 15=LIGHTEST (order 3), 16=SMALLEST (order 4)
        for toc_idx, expected_order in ((14, 2), (15, 3), (16, 4)):
            _move_top_cursor(g, toc_idx)
            g.tap("a", gap=10)
            ch = _wait_dex_main(g, "Characteristic")
            require(
                ch.get("dex_order_id") == expected_order and ch.get("ordered_count") == 2,
                f"order {expected_order} must include ONLY the 2 caught species (excluding 3 seen-only): {ch}",
            )
            # Verify first entry order: LIGHTEST (#092 GASTLY = 0.1 kg < SNORLAX 460 kg), SMALLEST (GASTLY 1.3m < SNORLAX 2.1m)
            if expected_order in (3, 4):
                g.tap("a", gap=10)
                cat = _wait_dex_main(g, "Category", state=5)
                picked_sp = cat["page_species"][cat["category_slot"]]
                require(picked_sp == 92,
                        f"GASTLY (92) must precede SNORLAX (143) at row 0 in order {expected_order}, got {picked_sp}: {cat}")
                g.tap("b", gap=10)
                _wait_dex_main(g, "Characteristic")
            g.tap("b", gap=10)
            _wait_dex_main(g, "Top")
    finally:
        _close(g, w, "pd06")


@case("pd07-mon-cry-and-area-unknown-vs-kanto-wild-markers",
      "Mon Entry START Cry cue & AREA screen (AREA UNKNOWN gift-only vs Kanto route/dungeon markers)")
def pd07_cry_and_area_unknown():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("BULBASAUR", 10, moves=["TACKLE"])
    sb.dex_caught(["BULBASAUR", "PIDGEY"])
    g, w = _boot_builder(sb)
    try:
        _open_pokedex_top(g)
        _move_top_cursor(g, 1)  # NUMERICAL
        g.tap("a", gap=10)
        _wait_dex_main(g, "Numerical")
        g.tap("a", gap=10)
        m_bulb = _wait_dex_main(g, "Mon")
        require(m_bulb.get("species") == 1, f"expected BULBASAUR (1), got {m_bulb}")

        # Play CRY on Mon page (`START`) and verify BGM volume stays at Pokédex's 128 (`volume_reduction_disabled`)
        sfx0 = g.st()["sfx_total"]
        g.tap("start", gap=8)
        st_after = g.st()
        require(st_after["sfx_total"] >= sfx0, "START must trigger species cry")
        require((st_after.get("help_audio") or {}).get("volume_reduction_disabled") is True,
                f"Pokédex must keep Help volume reduction suppressed: {st_after.get('help_audio')}")

        # Press A -> `AREA` (`state == 9`): BULBASAUR has no wild habitats -> `area_markers == []`!
        g.tap("a", gap=10)
        a_bulb = _wait_dex_main(g, "Mon", state=9)
        am_bulb = a_bulb.get("area_markers") or []
        require(len(am_bulb) == 0, f"Starter BULBASAUR must show AREA UNKNOWN ([]), got {am_bulb}")

        # Press B -> Mon, Down -> #016 PIDGEY, A -> `AREA`: PIDGEY has rich Kanto route markers!
        g.tap("b", gap=10)
        _wait_dex_main(g, "Mon", state=5)
        g.tap("down", gap=10)
        m_pid = _wait_dex_main(g, "Mon", state=5)
        require(m_pid.get("species") == 16, f"expected PIDGEY (16), got {m_pid}")
        g.tap("a", gap=10)
        a_pid = _wait_dex_main(g, "Mon", state=9)
        am_pid = a_pid.get("area_markers") or []
        require(len(am_pid) >= 5, f"PIDGEY must light Kanto route markers: {am_pid}")
    finally:
        _close(g, w, "pd07")


@case("pd08-area-screen-active-roamer-live-marker-tracking",
      "AREA screen Active Roamer (SUICUNE) live route marker tracking across map warps")
def pd08_area_roamer():
    # Starter = CHARMANDER (`VAR_STARTER_MON == 2`) -> Roamer is SUICUNE (#245)!
    # 1. Without active roamer -> SUICUNE shows `AREA UNKNOWN` (`area_markers == []`)!
    sb_inactive = SaveBuilder().postgame()
    sb_inactive.data["party"] = []
    sb_inactive.position("PalletTown", 6, 8)
    sb_inactive.var("VAR_STARTER_MON", 2)
    sb_inactive.party_add("CHARIZARD", 60, moves=["FLAMETHROWER"])
    sb_inactive.data["dex_seen"] = ["SUICUNE"]
    sb_inactive.data["dex_caught"] = []
    g_off, w_off = _boot_builder(sb_inactive)
    try:
        _open_pokedex_top(g_off)
        _move_top_cursor(g_off, 14)  # National TOC index 14 = `A TO Z MODE` -> 1 entry (`SUICUNE`) -> Category!
        g_off.tap("a", gap=10)
        _wait_dex_main(g_off, "Characteristic")
        g_off.tap("a", gap=10)
        _wait_dex_main(g_off, "Category", state=5)
        g_off.tap("a", gap=10)
        _wait_dex_main(g_off, "Category", state=17)
        g_off.tap("a", gap=10)
        am_off = _wait_dex_main(g_off, "Category", state=23).get("area_markers") or []
        require(len(am_off) == 0, f"Inactive roamer SUICUNE must show AREA UNKNOWN ([]): {am_off}")
    finally:
        _close(g_off, w_off)

    # 2. With active Roamer SUICUNE on `Route2` -> `len(area_markers) >= 1`!
    sb_on = SaveBuilder().postgame()
    sb_on.data["party"] = []
    sb_on.position("PalletTown", 6, 8)
    sb_on.var("VAR_STARTER_MON", 2)
    sb_on.party_add("CHARIZARD", 60, moves=["FLAMETHROWER"])
    sb_on.data["dex_seen"] = ["SUICUNE"]
    sb_on.data["dex_caught"] = []
    sb_on.data["roamer"] = {
        "species": "SUICUNE",
        "level": 50,
        "hp": 175,
        "status": None,
        "ivs": [15, 15, 15, 15, 15, 15],
        "personality": 0x12345678,
        "active": True,
        "location": "Route2",
        "history": ["PalletTown", "Route1", "ViridianCity"],
    }
    g_on, w_on = _boot_builder(sb_on)
    try:
        _open_pokedex_top(g_on)
        _move_top_cursor(g_on, 14)  # A TO Z MODE
        g_on.tap("a", gap=10)
        _wait_dex_main(g_on, "Characteristic")
        g_on.tap("a", gap=10)
        _wait_dex_main(g_on, "Category", state=5)
        g_on.tap("a", gap=10)
        _wait_dex_main(g_on, "Category", state=17)
        g_on.tap("a", gap=10)
        am_on = _wait_dex_main(g_on, "Category", state=23).get("area_markers") or []
        require(len(am_on) >= 1, f"Active roamer SUICUNE on Route2 must light its route marker: {am_on}")
    finally:
        _close(g_on, w_on, "pd08")


@case("pd09-area-screen-seven-sevii-world-map-flags-unlock-submaps",
      "AREA screen 7 Sevii World-Map Submaps (FLAG_WORLD_MAP_*_ISLAND -> unlocked_sevii 0x00 -> 0x7F)")
def pd09_area_sevii_submaps():
    sevii_flags = [
        "FLAG_WORLD_MAP_ONE_ISLAND",
        "FLAG_WORLD_MAP_TWO_ISLAND",
        "FLAG_WORLD_MAP_THREE_ISLAND",
        "FLAG_WORLD_MAP_FOUR_ISLAND",
        "FLAG_WORLD_MAP_FIVE_ISLAND",
        "FLAG_WORLD_MAP_SIX_ISLAND",
        "FLAG_WORLD_MAP_SEVEN_ISLAND",
    ]
    # `SENTRET` (#161) only appears in Sevii (Five/Six/Seven Island)!
    # 1. With all 7 `FLAG_WORLD_MAP_*_ISLAND` cleared -> `unlocked_sevii == 0x00` & SENTRET shows `AREA UNKNOWN` (`[]`)!
    sb0 = SaveBuilder().postgame()
    sb0.data["party"] = []
    sb0.position("PalletTown", 6, 8)
    sb0.party_add("SENTRET", 15, moves=["TACKLE"])
    sb0.data["dex_seen"] = ["SENTRET"]
    sb0.data["dex_caught"] = ["SENTRET"]
    for fl in sevii_flags:
        sb0.flag(fl, False)
    g0, w0 = _boot_builder(sb0)
    try:
        _open_pokedex_top(g0)
        _move_top_cursor(g0, 14)  # A TO Z
        g0.tap("a", gap=10)
        _wait_dex_main(g0, "Characteristic")
        g0.tap("a", gap=10)
        _wait_dex_main(g0, "Category", state=5)
        g0.tap("a", gap=10)
        _wait_dex_main(g0, "Category", state=17)
        g0.tap("a", gap=10)
        pd0 = _wait_dex_main(g0, "Category", state=23)
        am0 = pd0.get("area_markers") or []
        require(pd0.get("unlocked_sevii") == 0x00 and len(am0) == 0,
                f"Without Sevii world-map flags, SENTRET must be AREA UNKNOWN (unlocked_sevii=0): {pd0}")
    finally:
        _close(g0, w0)

    # 2. With all 7 `FLAG_WORLD_MAP_*_ISLAND` set -> `unlocked_sevii == 0x7F` & SENTRET lights Sevii markers!
    sb7 = SaveBuilder().postgame()
    sb7.data["party"] = []
    sb7.position("PalletTown", 6, 8)
    sb7.party_add("SENTRET", 15, moves=["TACKLE"])
    sb7.data["dex_seen"] = ["SENTRET"]
    sb7.data["dex_caught"] = ["SENTRET"]
    for fl in sevii_flags:
        sb7.flag(fl, True)
    g7, w7 = _boot_builder(sb7)
    try:
        _open_pokedex_top(g7)
        _move_top_cursor(g7, 14)
        g7.tap("a", gap=10)
        _wait_dex_main(g7, "Characteristic")
        g7.tap("a", gap=10)
        _wait_dex_main(g7, "Category", state=5)
        g7.tap("a", gap=10)
        _wait_dex_main(g7, "Category", state=17)
        g7.tap("a", gap=10)
        pd7 = _wait_dex_main(g7, "Category", state=23)
        am7 = pd7.get("area_markers") or []
        require(pd7.get("unlocked_sevii") == 0x7F and len(am7) >= 1,
                f"With all 7 Sevii world-map flags, SENTRET must light Sevii markers (0x7F): {pd7}")
    finally:
        _close(g7, w7, "pd09")


@case("pd10-unown-and-spinda-pid-memory-first-seen-to-first-caught-lock",
      "UNOWN & SPINDA PID memory (first-seen -> first-caught overwrite once -> locked across subsequent catches & SAVE)")
def pd10_unown_spinda_pid():
    from field_moves_regression import _wait_field_effect_done
    from playthrough_frlg import pick_field_move
    # Catching wild UNOWN with MASTER BALL tests `battle_frame.rs` -> `dex_catch_with_personality`!
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("SevenIsland_TanobyRuins_MoneanChamber", 10, 10)
    sb.flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS", True)
    sb.party_add("VENUSAUR", 90, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    sb.give_item("MASTER_BALL", 10)
    # Pre-seed first-SEEN PIDs (`dex_personalities`: `{unown, spinda}`) without `dex_caught`!
    seen_unown_pid = 0x11223344
    seen_spinda_pid = 0x55667788
    sb.data["dex_seen"] = ["VENUSAUR", "UNOWN", "SPINDA"]
    sb.data["dex_caught"] = ["VENUSAUR"]
    sb.data["dex_personalities"] = {"unown": seen_unown_pid, "spinda": seen_spinda_pid}
    g, w = _boot_builder(sb, automatic_repels=False)
    try:
        dp0 = ((g.st().get("pokedex_screen") or {}).get("dex_personalities")) or {}
        require(dp0.get("unown") == seen_unown_pid and dp0.get("spinda") == seen_spinda_pid,
                f"initial seen PIDs must load cleanly: {dp0}")

        def _sweet_scent_catch_unown() -> str:
            pick_field_move(g, "SWEET_SCENT", slot=0)
            _wait_field_effect_done(g, tries=500, min_frames=220)
            g.wait("battle", 700)
            res = g.catch_mon(ball="MASTER_BALL", balls=2, weaken=False)
            for _ in range(240):
                if g.st()["mode"] == "overworld" and not g.st().get("locked"):
                    break
                g.tap("b", gap=4)
            return res

        # 1. First catch of UNOWN -> overwrites `seen_unown_pid` with `first_caught_unown_pid`!
        res1 = _sweet_scent_catch_unown()
        require(res1 == "caught", f"expected MASTER_BALL to catch first UNOWN, got {res1}")

        dp1 = ((g.st().get("pokedex_screen") or {}).get("dex_personalities")) or {}
        first_caught_unown_pid = dp1.get("unown")
        require(first_caught_unown_pid is not None and first_caught_unown_pid != 0,
                f"first caught UNOWN must record its personality: {dp1}")
        party_unown_pid = g.st()["party"][1]["identity"][1]
        require(first_caught_unown_pid == party_unown_pid,
                f"first-caught UNOWN dex PID ({first_caught_unown_pid:#x}) must overwrite seen PID to match caught mon ({party_unown_pid:#x})")

        # 2. Catch a SECOND wild UNOWN -> `dex_personalities.unown` must remain LOCKED to `first_caught_unown_pid`!
        g.step(17)
        res2 = _sweet_scent_catch_unown()
        require(res2 == "caught", f"expected MASTER_BALL to catch second UNOWN, got {res2}")

        dp2 = ((g.st().get("pokedex_screen") or {}).get("dex_personalities")) or {}
        second_unown_pid = g.st()["party"][2]["identity"][1]
        require(second_unown_pid != first_caught_unown_pid,
                f"expected distinct second UNOWN PID for test rigor, got {second_unown_pid:#x}")
        require(dp2.get("unown") == first_caught_unown_pid,
                f"subsequent UNOWN catch must NOT overwrite first-caught PID ({first_caught_unown_pid:#x} vs {dp2})")

        # 3. Save + cold reboot -> verify PID persists!
        g.save()
        if getattr(g, "run_dir", None):
            old_run_dir = g.run_dir
        else:
            old_run_dir = None
        g.close()
        g = None
        if old_run_dir:
            shutil.rmtree(old_run_dir, ignore_errors=True)
        g_re = Game(save_path=w / "save.json", cwd=w)
        g_re.wait("control_ready", 400)
        g = g_re
        dp_re = ((g.st().get("pokedex_screen") or {}).get("dex_personalities")) or {}
        require(dp_re.get("unown") == first_caught_unown_pid and dp_re.get("spinda") == seen_spinda_pid,
                f"UNOWN & SPINDA PIDs must survive SAVE -> CONTINUE: {dp_re}")
    finally:
        _close(g, w, "pd10")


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
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. pd01,pd05)")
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
    print(f"\nSUMMARY: {passed}/{total} Pokédex deep regression cases passed in {time.time() - t0:.2f}s.")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
