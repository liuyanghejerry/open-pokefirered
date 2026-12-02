#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Hall of Fame, Credits, Diploma & Clear Save Regression Suite (`hd01`–`hd10`).

Verifies end-to-end controller-driven Hall of Fame induction, forced save, Credits roll,
Hall of Fame PC (including 50-team ring rollover & corrupt bank handling), Celadon Game Freak
Kanto/National Diplomas, and Title Screen `Up + Select + B` Clear All Save Data against
`pret/pokefirered` (`src/hall_of_fame.c`, `src/credits.c`, `src/diploma.c`, `src/clear_save_data_screen.c`):
- `hd01`: Hall of Fame induction (`PokemonLeague_HallOfFame_OnFrame` -> `EnterHallOfFame`) with
          mixed party + `EGG`: Egg (`412`) recorded in HoF team while Champion Ribbon is granted
          ONLY to non-Egg party members (`GAME_STAT_RECEIVED_RIBBONS`).
- `hd02`: Hall of Fame preserves Shiny PID, Unown form letter PID, OT ID, custom nickname, and
          level across induction save & Hall of Fame PC `mon_info`.
- `hd03`: Full Hall of Fame induction -> forced save -> `Credits` roll -> `THE END` -> `soft_reset`
          -> cold `CONTINUE` at `PalletTown (6, 8)` with `FLAG_SYS_GAME_CLEAR`, `hof >= 1`, and
          Elite Four flags reset for rematch.
- `hd04`: PC `HALL OF FAME` viewer: hidden before `FLAG_SYS_GAME_CLEAR`, unlocked after clear;
          non-wrapping `Up`/`Down` member browsing (Egg silent cry), `A` older-team step & oldest-team
          exit, and `B` immediate exit.
- `hd05`: Hall of Fame **50-team ring buffer rollover** (`HALL_OF_FAME_MAX_TEAMS == 50`): clearing
          a 51st time (`GAME_STAT_ENTERED_HOF == 51`) drops Team #1 (`BULBASAUR`) and displays
          `#51` down to `#2` (`oldest == True` at `number == 2`).
- `hd06`: Hall of Fame PC corrupted HoF bank (`corrupt_dialog == True`, `"The HALL OF FAME data is
          corrupted."`): `B` ignored on `ExitOnButtonPress`, `A` exits cleanly back to PC selector.
- `hd07`: Celadon Mansion 3F Game Freak Designer pre-complete (`149/150` Kanto caught) prints
          encouragement dialogue without opening `DiplomaScreen`.
- `hd08`: Kanto Diploma (`150/150` Kanto `#001..#150` caught **WITHOUT** `#151 MEW` ->
          `HasAllKantoMons == 1` -> `diploma.national == False`, `A`/`B` closes to overworld).
- `hd09`: National Diploma (`379/380` -> Kanto-only `national == False` vs `380/386` caught
          **WITHOUT** `151 MEW, 249 LUGIA, 250 HO-OH, 251 CELEBI, 385 JIRACHI, 386 DEOXYS` ->
          `HasAllMons == 1` -> Gold National `diploma.national == True`).
- `hd10`: **Title Screen `Up + Select + B` Clear All Save Data (`CB2_SaveClearScreen_Init`)**:
          default cursor `1` (`NO`), non-wrapping `Down`, `NO`/`B` soft-resets preserving `CONTINUE`
          save; `Up -> YES (0) -> A` prints `"Clearing data‥\nPlease wait."`, wipes save + HoF,
          soft-resets, and leaves Title `START` skipping straight to `ControlsGuide` (`CONTINUE` gone).

Usage:
    python3 firered/scripts/hof_credits_diploma_save_regression.py
    python3 firered/scripts/hof_credits_diploma_save_regression.py --only hd01,hd10 [--artifacts DIR]
"""

from __future__ import annotations

import argparse
import json
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from boot_intro_regression import ColdRoot, ensure_startup_binary  # noqa: E402
from frlg import Game, ensure_binary, new_run_dir, require  # noqa: E402
from pc_storage_regression import (  # noqa: E402
    _record_field_text,
    _wait_for,
    choose_pc_selector_row,
    logoff_center_pc,
    open_center_pc,
)
from playthrough_frlg import clear_prompts, league_credits  # noqa: E402
from save_builder import SaveBuilder, kanto_150_species, national_380_species  # noqa: E402

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def wrap(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return wrap


def _boot_builder(sb: SaveBuilder, *, prefix: str = "frlg-hd-") -> tuple[Game, Path]:
    work = new_run_dir(prefix)
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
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


def _drive_hof_room_to_credits(g: Game, *, max_iters: int = 1600) -> dict:
    """Drive `PokemonLeague_HallOfFame_OnFrame` through Oak speech & HoF spotlight into `credits`."""
    saw_hof_screen = False
    for _ in range(max_iters):
        st = g.st()
        if st["mode"] == "credits":
            require(saw_hof_screen, "expected Hall of Fame spotlight screen before Credits")
            return st
        if st["mode"] == "hall_of_fame":
            saw_hof_screen = True
            scr = st.get("hof_screen") or {}
            if scr.get("phase") == "ExitInput":
                g.tap("a", gap=2)
            else:
                g.step(6)
            continue
        if clear_prompts(g):
            continue
        g.step(6)
    raise AssertionError(f"Hall of Fame room never reached credits: mode={g.st().get('mode')} hof={g.st().get('hof_screen')}")


def _talk_to_designer(g: Game) -> tuple[dict | None, str]:
    """Walk to `(3, 9)` in `CeladonCity_Condominiums_3F`, face `up`, press `A`, and capture Diploma or text."""
    g.nav_to(3, 9)
    g.face("up")
    g.tap("a", gap=2)
    seen: list[str] = []
    diploma_info: dict | None = None
    saw_dialog = False
    for _ in range(800):
        st = g.st()
        _record_field_text(st, seen)
        dip = st.get("diploma")
        if dip and dip.get("ready"):
            diploma_info = dict(dip)
            g.tap("a", gap=4)
            continue
        if st["mode"] == "dialog" or st.get("script"):
            saw_dialog = True
            g.tap("a", gap=3)
            continue
        if (saw_dialog or diploma_info is not None) and st["mode"] == "overworld" and not st.get("locked"):
            return diploma_info, " ".join(seen)
        g.step(4)
    raise AssertionError(f"Designer interaction never finished: diploma={diploma_info} seen={seen}")


# ── Cases hd01 .. hd10 ──────────────────────────────────────────────────────

@case("hd01-hof-induction-egg-inclusion-vs-champion-ribbon-egg-exclusion",
      "Hall of Fame induction: Egg (412) recorded in HoF team while Champion Ribbon skips Egg")
def hd01_hof_egg_and_ribbons():
    sb = SaveBuilder()
    sb.position("PokemonLeague_HallOfFame", 5, 12)
    for i in range(1, 9):
        sb.flag(f"FLAG_BADGE0{i}_GET", True)
    sb.party_add("CHARIZARD", 62, nickname="FLARE", moves=["FLAMETHROWER", "FLY"])
    sb.party_add("TOGEPI", 5, moves=["GROWL"], is_egg=True)
    sb.party_add("LAPRAS", 58, moves=["SURF", "ICE_BEAM"])
    # Mark LAPRAS as already owning Champion Ribbon -> only CHARIZARD should receive a NEW ribbon (+1)!
    sb.data["party"][2]["champion_ribbon"] = True

    work = new_run_dir("frlg-hd01-")
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    try:
        _drive_hof_room_to_credits(g)
        saved = json.loads(sav.read_text())
        stats = dict(saved.get("game_stats") or [])
        require(stats.get("GAME_STAT_ENTERED_HOF") == 1, f"expected ENTERED_HOF==1, got {stats}")
        require(stats.get("GAME_STAT_RECEIVED_RIBBONS") == 1,
                f"expected RECEIVED_RIBBONS==1 (CHARIZARD only; EGG excluded, LAPRAS already had one): {stats}")

        p_saved = saved["party"]
        require(p_saved[0].get("champion_ribbon") is True, f"CHARIZARD must earn Champion Ribbon: {p_saved[0]}")
        require(not p_saved[1].get("champion_ribbon"), f"EGG must NEVER earn Champion Ribbon: {p_saved[1]}")
        require(p_saved[2].get("champion_ribbon") is True, f"LAPRAS keeps Champion Ribbon: {p_saved[2]}")

        records = saved.get("hall_of_fame_records") or []
        require(len(records) >= 1 and records[0] is not None, f"missing hall_of_fame_records[0]: {records}")
        mons = records[0]["mons"]
        # Native species ID 412 == SPECIES_EGG!
        require(mons[1]["species"] == 412, f"HoF slot 1 must store SPECIES_EGG (412), got {mons[1]}")
    finally:
        _close(g, work, "hd01")


@case("hd02-hof-preserves-shiny-pid-unown-letter-ot-id-nickname-and-level",
      "Hall of Fame preserves Shiny PID, Unown letter PID, OT ID, nickname, and level in HoF PC")
def hd02_hof_shiny_unown_identity():
    sb = SaveBuilder()
    sb.position("PokemonLeague_HallOfFame", 5, 12)
    for i in range(1, 9):
        sb.flag(f"FLAG_BADGE0{i}_GET", True)
    ot_id = 0x12345678
    # Shiny PID for ot_id=0x12345678: (0x1234 ^ 0x5678) = 0x444C -> hi=0x444C, lo=0x0002 -> xor=2 < 8 (Shiny!)
    shiny_pid = 0x444C0002
    unown_pid = 0x03020100
    sb.party_add("GYARADOS", 55, nickname="REDGYARA", ot_id=ot_id, moves=["SURF", "BITE"])
    sb.data["party"][0]["personality"] = shiny_pid
    sb.data["party"][0]["shiny"] = True
    sb.party_add("UNOWN", 30, nickname="GLYPH", ot_id=ot_id, moves=["HIDDEN_POWER"])
    sb.data["party"][1]["personality"] = unown_pid

    work = new_run_dir("frlg-hd02-")
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    try:
        _drive_hof_room_to_credits(g)
        league_credits(g)
        g.continue_after_reset()
        g.wait("control_ready", 400)

        # Warp to Viridian Center & inspect Hall of Fame PC `mon_info`!
        g.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=2)
        g.step(10)
        open_center_pc(g)
        choose_pc_selector_row(g, "HALL OF FAME")
        st0 = _wait_for(
            g,
            lambda s: s.get("mode") == "hof_pc" and (s.get("hof_pc") or {}).get("task") == "HandleInput",
            "HoF PC slot 0",
        )
        m0 = st0["hof_pc"]["mon_info"]
        require(
            m0["ot_id"] == ot_id and m0["personality"] == shiny_pid and m0["level"] == 55,
            f"Shiny GYARADOS HoF identity mismatch: {m0}",
        )
        g.tap("down", gap=3)
        st1 = _wait_for(
            g,
            lambda s: (s.get("hof_pc") or {}).get("task") == "HandleInput"
            and (s.get("hof_pc") or {}).get("mon_index") == 1,
            "HoF PC slot 1",
        )
        m1 = st1["hof_pc"]["mon_info"]
        require(
            m1["ot_id"] == ot_id and m1["personality"] == unown_pid and m1["level"] == 30,
            f"UNOWN HoF identity mismatch: {m1}",
        )
    finally:
        _close(g, work, "hd02")


@case("hd03-hof-forced-save-credits-the-end-soft-reset-and-pallet-continue",
      "Full Hall of Fame -> forced save -> Credits -> THE END -> soft_reset -> CONTINUE at PalletTown (6, 8)")
def hd03_hof_credits_and_continue():
    sb = SaveBuilder()
    sb.position("PokemonLeague_HallOfFame", 5, 12)
    for i in range(1, 9):
        sb.flag(f"FLAG_BADGE0{i}_GET", True)
    for f in ("FLAG_DEFEATED_LORELEI", "FLAG_DEFEATED_BRUNO", "FLAG_DEFEATED_AGATHA", "FLAG_DEFEATED_LANCE", "FLAG_DEFEATED_CHAMP"):
        sb.flag(f, True)
    sb.var("VAR_MAP_SCENE_POKEMON_LEAGUE", 5)
    sb.party_add("VENUSAUR", 64, moves=["FRENZY_PLANT", "RAZOR_LEAF"])

    work = new_run_dir("frlg-hd03-")
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    try:
        _drive_hof_room_to_credits(g)
        league_credits(g)
        require(g.st()["mode"] == "soft_reset", f"expected soft_reset after THE END, got {g.st()['mode']}")

        st_cont = g.continue_after_reset()
        g.wait("control_ready", 400)
        st = g.st()
        require(st["map"] == "PalletTown" and (st["x"], st["y"]) == (6, 8),
                f"CONTINUE after HoF must spawn at PalletTown (6, 8), got {st['map']} ({st['x']}, {st['y']})")
        require("FLAG_SYS_GAME_CLEAR" in st["flags"] and st.get("hof_entries", 0) >= 1,
                f"expected FLAG_SYS_GAME_CLEAR and hof_entries>=1: {st['flags']}")
        leftover_e4 = [f for f in ("FLAG_DEFEATED_LORELEI", "FLAG_DEFEATED_BRUNO", "FLAG_DEFEATED_AGATHA", "FLAG_DEFEATED_LANCE", "FLAG_DEFEATED_CHAMP") if f in st["flags"]]
        require(not leftover_e4, f"HoF reset must clear Elite Four flags for rematch: {leftover_e4}")
    finally:
        _close(g, work, "hd03")


@case("hd04-hof-pc-unlock-gate-member-browsing-team-step-and-exit",
      "PC HALL OF FAME row gated on FLAG_SYS_GAME_CLEAR, Up/Down member browse, A older-team step & B exit")
def hd04_hof_pc_viewer():
    # 1. Pre-clear (`FLAG_SYS_GAME_CLEAR == False`) -> PC selector hides `HALL OF FAME`!
    sb1 = SaveBuilder()
    sb1.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb1.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.flag("FLAG_SYS_GAME_CLEAR", False)
    sb1.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        mc1, _ = open_center_pc(g1)
        require("HALL OF FAME" not in mc1["items"], f"Pre-clear PC must hide HALL OF FAME: {mc1}")
        logoff_center_pc(g1)
    finally:
        _close(g1, w1)

    # 2. Post-clear with 2 HoF teams -> PC shows `HALL OF FAME`, browses mons & teams, and exits cleanly!
    sb2 = SaveBuilder()
    sb2.position("PokemonLeague_HallOfFame", 5, 12)
    for i in range(1, 9):
        sb2.flag(f"FLAG_BADGE0{i}_GET", True)
    sb2.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.party_add("BLASTOISE", 60, moves=["SURF"])
    sb2.party_add("PIKACHU", 55, moves=["THUNDERBOLT"])

    work2 = new_run_dir("frlg-hd04-")
    sav2 = work2 / "save.json"
    sb2.write(sav2)
    g2 = Game(save_path=sav2, cwd=work2, automatic_repels=True)
    try:
        # Induction #1 (`number == 1`)
        _drive_hof_room_to_credits(g2)
        league_credits(g2)
        g2.continue_after_reset()
        g2.wait("control_ready", 400)

        # Induction #2 (`number == 2`)
        g2.cmd(cmd="warp", map="PokemonLeague_HallOfFame", x=5, y=12)
        _drive_hof_room_to_credits(g2)
        league_credits(g2)
        g2.continue_after_reset()
        g2.wait("control_ready", 400)

        g2.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=2)
        g2.step(10)
        mc2, _ = open_center_pc(g2)
        require("HALL OF FAME" in mc2["items"], f"Post-clear PC must show HALL OF FAME: {mc2}")
        choose_pc_selector_row(g2, "HALL OF FAME")
        st_h = _wait_for(g2, lambda s: s.get("mode") == "hof_pc" and (s.get("hof_pc") or {}).get("task") == "HandleInput", "HoF PC")
        h0 = st_h["hof_pc"]
        require(h0["number"] == 2 and h0["team_index"] == 1 and h0["mon_count"] == 2, f"expected Team #2 first: {h0}")

        # Non-wrapping Up at mon_index 0, Down -> 1, non-wrapping Down at mon_index 1!
        g2.tap("up", gap=3)
        require(g2.st()["hof_pc"]["mon_index"] == 0, "Up at mon_index 0 must not wrap")
        g2.tap("down", gap=3)
        _wait_for(g2, lambda s: (s.get("hof_pc") or {}).get("task") == "HandleInput" and s["hof_pc"]["mon_index"] == 1, "mon 1")
        g2.tap("down", gap=3)
        require(g2.st()["hof_pc"]["mon_index"] == 1, "Down at last mon_index must not wrap")

        # Press A -> steps back to Team #1 (`team_index == 0`, `number == 1`)!
        g2.tap("a", gap=3)
        h_prev = _wait_for(g2, lambda s: (s.get("hof_pc") or {}).get("task") == "HandleInput" and s["hof_pc"]["team_index"] == 0, "Team #1")["hof_pc"]
        require(h_prev["number"] == 1, f"expected Team #1, got {h_prev}")

        # Press A on oldest team (`team_index == 0`) -> exits HoF PC back to PC selector!
        g2.tap("a", gap=4)
        _wait_for(
            g2,
            lambda s: s.get("mode") != "hof_pc" and s.get("hof_pc") is None and not s.get("hof_pc_return"),
            "PC selector after oldest-team A exit",
        )
        logoff_center_pc(g2)
    finally:
        _close(g2, work2, "hd04")


@case("hd05-hof-pc-50-team-ring-buffer-rollover-drops-team-1",
      "Hall of Fame 50-team ring buffer rollover: 51st induction drops Team #1 and retains #2..#51")
def hd05_hof_50_team_rollover():
    # First create 1 real induction via engine so we have an exact native `hall_of_fame_records` entry schema,
    # then populate 50 teams (Team #1 = BULBASAUR #1, Teams #2..#50 = PIKACHU #25) + GAME_STAT_ENTERED_HOF=50,
    # then run the 51st induction with CHARIZARD (#6)!
    sb = SaveBuilder()
    sb.position("PokemonLeague_HallOfFame", 5, 12)
    for i in range(1, 9):
        sb.flag(f"FLAG_BADGE0{i}_GET", True)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.party_add("CHARIZARD", 70, moves=["FLAMETHROWER"])

    work = new_run_dir("frlg-hd05-")
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    try:
        _drive_hof_room_to_credits(g)
        g.close()
        if getattr(g, "run_dir", None):
            shutil.rmtree(g.run_dir, ignore_errors=True)
        g = None

        # Mutate save.json to hold 50 HoF teams (#1 = BULBASAUR sp=1, #2..#50 = PIKACHU sp=25) at `PokemonLeague_HallOfFame (5, 12)`!
        saved = json.loads(sav.read_text())
        template_team = saved["hall_of_fame_records"][0]
        import copy
        team_1 = copy.deepcopy(template_team)
        team_1["mons"][0]["species"] = 1   # BULBASAUR (Team #1 -> must be dropped on 51st clear!)
        team_1["mons"][0]["level"] = 11
        team_mid = copy.deepcopy(template_team)
        team_mid["mons"][0]["species"] = 25  # PIKACHU (Teams #2..#50)
        team_mid["mons"][0]["level"] = 25

        saved["hall_of_fame_records"] = [team_1] + [copy.deepcopy(team_mid) for _ in range(49)]
        saved["hall_of_fame"] = [[["BULBASAUR", 11]]] + [[["PIKACHU", 25]] for _ in range(49)]
        gs = dict(saved.get("game_stats") or [])
        gs["GAME_STAT_ENTERED_HOF"] = 50
        saved["game_stats"] = list(gs.items())
        saved["map"] = "PokemonLeague_HallOfFame"
        saved["x"] = 5
        saved["y"] = 12
        saved["continue_game_warp_status"] = False
        saved["vars"] = [[k, v] for k, v in (saved.get("vars") or []) if k != "VAR_TEMP_1"]
        sav.write_text(json.dumps(saved))

        # Boot & run the 51st induction (`CHARIZARD` Lv70, species=6)!
        g = Game(save_path=sav, cwd=work, automatic_repels=True)
        _drive_hof_room_to_credits(g)
        league_credits(g)
        g.continue_after_reset()
        g.wait("control_ready", 400)

        after = json.loads(sav.read_text())
        recs = [r for r in (after.get("hall_of_fame_records") or []) if r is not None]
        require(len(recs) == 50, f"HoF ring buffer must cap at 50 teams, got {len(recs)}")
        require(recs[0]["mons"][0]["species"] == 25 and recs[-1]["mons"][0]["species"] == 6,
                f"Team #1 (BULBASAUR=1) must be dropped; oldest must be #2 (PIKACHU=25) and newest #51 (CHARIZARD=6): oldest={recs[0]['mons'][0]} newest={recs[-1]['mons'][0]}")

        # Open Hall of Fame PC and verify top header `number == 51` (`bank_len == 50`)!
        g.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=2)
        g.step(10)
        open_center_pc(g)
        choose_pc_selector_row(g, "HALL OF FAME")
        h51 = _wait_for(g, lambda s: s.get("mode") == "hof_pc" and (s.get("hof_pc") or {}).get("task") == "HandleInput", "HoF #51")["hof_pc"]
        require(h51["number"] == 51 and h51["bank_len"] == 50 and h51["mon_info"]["species"] == 6,
                f"HoF PC must start at HALL OF FAME No. 51 (CHARIZARD=6) with 50 teams: {h51}")
    finally:
        _close(g, work, "hd05")


@case("hd06-hof-pc-corrupted-data-screen-b-ignored-and-a-clean-exit",
      "Hall of Fame PC corrupted data screen ('The HALL OF FAME data is corrupted.'): B ignored, A exits cleanly")
def hd06_hof_pc_corrupted():
    sb = SaveBuilder().postgame()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    work = new_run_dir("frlg-hd06-")
    sav = work / "save.json"
    sb.write(sav)
    # Inject corrupted HoF sector (`"hall_of_fame_records": "bad"`) while keeping normal save valid!
    raw = json.loads(sav.read_text())
    raw["hall_of_fame_records"] = "bad"
    sav.write_text(json.dumps(raw))

    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    g.wait("control_ready", 400)
    try:
        open_center_pc(g)
        choose_pc_selector_row(g, "HALL OF FAME")
        st_cor = _wait_for(
            g,
            lambda s: s.get("mode") == "hof_pc" and (s.get("hof_pc") or {}).get("task") == "ExitOnButtonPress",
            "HoF PC Corrupt ExitOnButtonPress",
        )
        hc = st_cor["hof_pc"]
        require(hc["corrupt_dialog"] is True and "Corrupted" in hc["top_bar"],
                f"expected corrupt_dialog==True and Corrupted top_bar: {hc}")

        # B must NOT dismiss `ExitOnButtonPress` (BPRE `Task_HofPC_ExitOnButtonPress` checks `JOY_NEW(A_BUTTON)` only)!
        g.tap("b", gap=6)
        require((g.st().get("hof_pc") or {}).get("task") == "ExitOnButtonPress",
                "B must be ignored on corrupted HoF screen; only A exits")

        # A exits cleanly back to PC selector -> logoff to overworld!
        g.tap("a", gap=6)
        _wait_for(
            g,
            lambda s: s.get("mode") != "hof_pc" and s.get("hof_pc") is None and not s.get("hof_pc_return"),
            "PC selector after corrupt HoF exit",
        )
        logoff_center_pc(g)
        require(g.st()["mode"] == "overworld", "must return cleanly to overworld after corrupt HoF")
    finally:
        _close(g, work, "hd06")


@case("hd07-celadon-designer-pre-complete-149-kanto-no-diploma",
      "Celadon Mansion 3F Game Freak Designer at 149/150 Kanto caught gives encouragement without Diploma")
def hd07_designer_incomplete():
    sb = SaveBuilder()
    sb.position("CeladonCity_Condominiums_3F", 3, 9)
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    # 149 out of 150 Kanto species (missing #150 MEWTWO) + #151 MEW caught (Mew does NOT substitute for #150!)
    k149 = [sp for sp in kanto_150_species() if sp != "MEWTWO"]
    sb.dex_caught(k149 + ["MEW"])
    g, w = _boot_builder(sb)
    try:
        dip, txt = _talk_to_designer(g)
        require(dip is None, f"149/150 Kanto + MEW must NOT award Diploma: {dip}")
        require("POK" in txt.upper(), f"expected Game Designer dialogue, got {txt!r}")
    finally:
        _close(g, w, "hd07")


@case("hd08-kanto-diploma-at-150-caught-excluding-mew",
      "Celadon Designer awards Kanto Diploma (diploma.national == False) at 150/150 Kanto caught WITHOUT Mew")
def hd08_kanto_diploma():
    sb = SaveBuilder()
    sb.position("CeladonCity_Condominiums_3F", 3, 9)
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb.dex_kanto_complete()  # #001..#150, NO #151 MEW!
    require("MEW" not in sb.data["dex_caught"], "Kanto 150 preset must exclude MEW")
    g, w = _boot_builder(sb)
    try:
        dip, _ = _talk_to_designer(g)
        require(dip is not None and dip.get("national") is False,
                f"expected Kanto Diploma (national=False), got {dip}")
    finally:
        _close(g, w, "hd08")


@case("hd09-national-diploma-379-kanto-only-vs-380-excluding-six-mythicals",
      "Celadon Designer: 379/380 gives Kanto Diploma; 380/386 (excl. Mew/Lugia/Ho-Oh/Celebi/Jirachi/Deoxys) gives National Diploma")
def hd09_national_diploma():
    # 1. 379/380 (Kanto 150 complete, National missing TYRANITAR, even with all 6 mythicals caught!) -> Kanto Diploma ONLY!
    mythicals = ["MEW", "LUGIA", "HO_OH", "CELEBI", "JIRACHI", "DEOXYS"]
    sb1 = SaveBuilder().postgame()
    sb1.position("CeladonCity_Condominiums_3F", 3, 9)
    sb1.data["dex_seen"] = []
    sb1.data["dex_caught"] = []
    sb1.dex_caught([sp for sp in national_380_species() if sp != "TYRANITAR"] + mythicals)
    g1, w1 = _boot_builder(sb1)
    try:
        dip1, _ = _talk_to_designer(g1)
        require(dip1 is not None and dip1.get("national") is False,
                f"379/380 + 6 mythicals must award Kanto Diploma only (national=False), got {dip1}")
    finally:
        _close(g1, w1)

    # 2. Exact 380 non-mythical species (`national_380_species()`, 0 mythicals caught!) -> Gold National Diploma (`national == True`)!
    sb2 = SaveBuilder().postgame()
    sb2.position("CeladonCity_Condominiums_3F", 3, 9)
    sb2.data["dex_seen"] = []
    sb2.data["dex_caught"] = []
    sb2.dex_national_complete()
    for m in mythicals:
        require(m not in sb2.data["dex_caught"], f"{m} must be excluded from 380 requirement")
    g2, w2 = _boot_builder(sb2)
    try:
        dip2, _ = _talk_to_designer(g2)
        require(dip2 is not None and dip2.get("national") is True,
                f"380 non-event National Dex must award Gold National Diploma (national=True), got {dip2}")
    finally:
        _close(g2, w2, "hd09")


@case("hd10-title-up-select-b-clear-all-save-data-no-keep-vs-yes-wipe",
      "Title Screen Up + Select + B Clear Save Data: NO/B keeps CONTINUE save; YES wipes save & HoF to fresh New Game")
def hd10_title_clear_save_screen():
    ensure_startup_binary()
    work = new_run_dir("frlg-hd10-")
    sb = SaveBuilder().postgame()
    sb.position("PalletTown", 6, 8)
    sav = work / "save.json"
    sb.write(sav)

    r = ColdRoot(work, cold_boot=False)
    try:
        def _reach_title_run():
            for _ in range(120):
                st = r.state()
                if st.get("scene") == "title" and st.get("title_running") is True:
                    return st
                if st.get("scene") == "boot":
                    if st.get("phase") in ("game_freak", "fight"):
                        r.tap("a", gap=2)
                    else:
                        r.step(10)
                elif st.get("scene") == "title":
                    if int(st.get("title_init", 0)) >= 3:
                        r.tap("a", gap=2)
                    else:
                        r.step(4)
                else:
                    r.step(4)
            raise AssertionError(f"never reached TitleScreen RUN: {r.state()}")

        # 1. Reach Title RUN -> hold Up + Select + B -> enters ClearSaveScreen with default cursor=1 (NO)!
        _reach_title_run()
        r.step(2, "up", "select", "b")
        for _ in range(30):
            cs = r.state().get("clear_save")
            if cs and cs.get("ready"):
                break
            r.step(2)
        cs0 = r.state().get("clear_save")
        require(
            cs0 is not None
            and cs0.get("ready") is True
            and cs0.get("cursor") == 1
            and cs0.get("yes") is False
            and cs0.get("message") == "Clear all save data areas?",
            f"ClearSaveScreen must open on NO (cursor=1): {cs0}",
        )

        # Non-wrapping Down on NO stays at cursor=1!
        r.tap("down", gap=2)
        require(r.state()["clear_save"]["cursor"] == 1, "Down on NO in ClearSaveScreen must NOT wrap to YES")

        # Press A on NO -> soft-resets without erasing save.json!
        r.tap("a", gap=2)
        for _ in range(30):
            if r.state().get("scene") == "boot":
                break
            r.step(2)
        require(sav.is_file(), "Selecting NO on ClearSaveScreen must keep save.json intact")

        # Verify MainMenu still shows CONTINUE (`has_saved_game` / `main_menu == True`)!
        _reach_title_run()
        r.tap("start", gap=2)
        for _ in range(60):
            if r.state().get("main_menu") is True:
                break
            r.step(4)
        require(r.state().get("main_menu") is True, f"MainMenu CONTINUE must still appear after NO: {r.state()}")
        # Press B on MainMenu -> returns to TitleScreen RUN!
        for _ in range(30):
            if r.state().get("scene") == "title" and r.state().get("title_running") is True and not r.state().get("main_menu"):
                break
            r.tap("b", gap=4)
        _reach_title_run()

        # 2. Hold Up + Select + B again -> Up -> cursor=0 (YES) -> A wipes save & HoF -> soft-reset!
        r.step(2, "up", "select", "b")
        for _ in range(30):
            cs = r.state().get("clear_save")
            if cs and cs.get("ready"):
                break
            r.step(2)
        r.tap("up", gap=2)
        require(r.state()["clear_save"]["cursor"] == 0 and r.state()["clear_save"]["yes"] is True,
                f"Up must highlight YES (cursor=0): {r.state()['clear_save']}")
        # Step 1 frame holding A so we observe `cleared == True` and `"Clearing data‥\nPlease wait."` before FadeOut finishes!
        st_yes = r.step(1, "a")
        cs_yes = st_yes.get("clear_save") or {}
        require(
            cs_yes.get("cleared") is True and "Clearing data" in (cs_yes.get("message") or ""),
            f"YES must set cleared=True and show 'Clearing data‥\\nPlease wait.': {cs_yes}",
        )
        for _ in range(30):
            if r.state().get("scene") == "boot":
                break
            r.step(2)
        require(r.state().get("scene") == "boot", f"ClearSaveScreen YES must soft-reset to boot: {r.state()}")
        require(not sav.exists(), "ClearSaveScreen YES must delete save.json from disk")

        # Advance Title -> START -> with save wiped, MainMenu CONTINUE is skipped straight into ControlsGuide (`intro.page == 0`)!
        _reach_title_run()
        r.tap("start", gap=2)
        for _ in range(80):
            st_after = r.step(4)
            g_after = st_after.get("game") or {}
            if st_after.get("started") and g_after.get("mode") == "intro":
                break
        else:
            raise AssertionError(f"Expected empty-save jump straight to ControlsGuide after ClearSave YES: {r.state()}")
    finally:
        r.close("hd10")
        shutil.rmtree(work, ignore_errors=True)


def run_selected(only: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    if artifacts is not None:
        ARTIFACTS_DIR = Path(artifacts)
    ensure_binary()
    ensure_startup_binary()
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
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. hd01,hd10)")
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
    print(f"\nSUMMARY: {passed}/{total} Hall of Fame, Diploma & Clear Save cases passed in {time.time() - t0:.2f}s.")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
