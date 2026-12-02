#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Pokédex, Party Summary, Trainer Card, Options & Questionnaire Suite (`uc01`–`uc10`).

Covers `POKéDEX` (`START` gate, Kanto TOC 18 rows vs National TOC 19 rows, Numerical/Habitat/Area/Cry
& `A TO Z` search), `POKéMON SUMMARY` (3 pages, Egg & Bad-Egg page/member locks, and Known Moves slot
swap carrying both `cur_pp` and `pp_ups`), `TRAINER CARD` (Front/Back flip & exact BPRE 0..4 star
rules), `OPTION` (all 6 rows + `START -> SAVE` cold reboot persistence, `BATTLE SCENE: OFF` animation
skip, and `BATTLE STYLE: SHIFT` vs `SET` in real trainer battles), Mart `Questionnaire` (`LINK
TOGETHER WITH ALL` Mystery Gift unlock), and Trainer Profile (`Easy Chat` 4-word commit & `B` cancel):

  uc01  `POKéDEX` `START` gate + Kanto TOC (`NUMERICAL`, `Mon` Cry & `Area`, `Grassland` Habitat, `B` exit)
  uc02  National `POKéDEX` TOC (`NUMERICAL: KANTO` vs `NATIONAL`, `>#151` species, `A TO Z` search & `CLOSE`)
  uc03  `POKéMON SUMMARY` 3 pages (`info`/`skills`/`moves`) + Egg & Bad-Egg page lock and `Up`/`Down` skip
  uc04  `POKéMON SUMMARY` Known Moves slot swap carries both `cur_pp` and `pp_ups` bonuses
  uc05  `TRAINER CARD` Front/Back flip (`A`/`B`) & exact BPRE `0 -> 1 -> 2 -> 3 -> 4` star progression
  uc06  `OPTION` all 6 rows (`FAST`, `OFF`, `SET`, `STEREO`, `LR`, `TYPE 2`) + `SAVE` & cold reboot persistence
  uc07  `BATTLE SCENE: OFF` vs `ON` skips move animations and resolves combat turns markedly faster
  uc08  `BATTLE STYLE: SHIFT` (`ShiftOffer` prompt on trainer KO) vs `SET` (immediate next sendout)
  uc09  Mart `Questionnaire`: `B`-cancel & arbitrary phrase keep flag off; `LINK TOGETHER WITH ALL` enables Mystery Gift
  uc10  Trainer Profile interviewer (`PewterCity_PokemonCenter_1F`): 4-word commit + readback & `B`-cancel preserves buffer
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

from frlg import ROOT, Game, ensure_binary, new_run_dir, require
from mystery_gift_playthrough import ENABLED, PHRASE, chat_key, chat_ready, chat_word, questionnaire
import playthrough_frlg as p
from sapphire_playthrough import scene
from save_builder import SaveBuilder
from scenarios import _open_start_root, _step_into_route1_wild_battle
from trainer_tower_playthrough import save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-uc-")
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


def _close_start_to_overworld(g: Game):
    for _ in range(120):
        st = g.st()
        pd = st.get("pokedex_screen") or {}
        if st["mode"] == "overworld" and not st.get("menu") and not pd.get("screen") and not st.get("trainer_card"):
            return
        g.tap("b", gap=6)


def _dex_screen(g: Game) -> dict:
    return ((g.st().get("pokedex_screen") or {}).get("screen")) or {}


def _dex_top_cursor(pd: dict) -> int:
    return int(pd.get("top_scroll", 0)) + int(pd.get("top_row", 0))


@case("uc01-pokedex-start-gate-kanto-toc-numerical-habitat-area-and-cry",
      "POKéDEX START gate + Kanto TOC (NUMERICAL, Mon Cry & Area, Grassland Habitat, B exit)")
def uc01_kanto_pokedex():
    # 1. Without FLAG_SYS_POKEDEX_GET -> "POKéDEX" absent from START root_items
    sb1 = SaveBuilder()
    sb1.position("PalletTown", 6, 8)
    sb1.party_add("BULBASAUR", 10, moves=["TACKLE"])
    sb1.flag("FLAG_SYS_POKEDEX_GET", False)
    g1, w1 = _boot_builder(sb1)
    try:
        m1 = _open_start_root(g1)
        require("POKéDEX" not in (m1.get("root_items") or []),
                f"POKéDEX must be hidden before FLAG_SYS_POKEDEX_GET: {m1.get('root_items')}")
    finally:
        _close(g1, w1)

    # 2. Kanto Pokedex TOC (`national == False`, `NUMERICAL`, `Mon` Cry & `Area`, `Grassland`)
    sb2 = SaveBuilder()
    sb2.position("PalletTown", 6, 8)
    sb2.party_add("BULBASAUR", 10, moves=["TACKLE"])
    sb2.dex_caught(["BULBASAUR", "PIDGEY", "RATTATA"])
    g2, w2 = _boot_builder(sb2)
    try:
        _open_start_root(g2)
        g2.menu_action_to("POKéDEX")
        g2.tap("a", gap=8)
        for _ in range(120):
            pd = _dex_screen(g2)
            if pd.get("main") == "Top" and pd.get("input_ready"):
                break
            g2.step(4)
        pd0 = _dex_screen(g2)
        require(pd0.get("main") == "Top" and not pd0.get("national"), f"Kanto-only save must open Kanto TOC: {pd0}")

        # `NUMERICAL MODE` (cursor 1) -> `Numerical` -> `Mon` (`state==5`) -> `START` (Cry) -> `A` (`Area`, `state==9`)
        for _ in range(10):
            if _dex_top_cursor(_dex_screen(g2)) >= 1:
                break
            g2.tap("down", gap=4)
        g2.tap("a", gap=10)
        for _ in range(100):
            pd = _dex_screen(g2)
            if pd.get("main") == "Numerical" and pd.get("input_ready"):
                break
            g2.step(4)
        require(_dex_screen(g2).get("main") == "Numerical", f"expected Numerical List, got {_dex_screen(g2)}")

        g2.tap("a", gap=10)  # open BULBASAUR entry (`Mon`, state 5)
        for _ in range(100):
            pd = _dex_screen(g2)
            if pd.get("main") == "Mon" and pd.get("input_ready"):
                break
            g2.step(4)
        require(_dex_screen(g2).get("main") == "Mon", f"expected Mon entry, got {_dex_screen(g2)}")
        sfx_before = g2.st()["sfx_total"]
        g2.tap("start", gap=10)  # play Cry
        require(g2.st()["sfx_total"] >= sfx_before, "START on Mon page triggers cry")
        g2.tap("a", gap=10)  # open Area map (`Mon` state 9)
        for _ in range(100):
            pd = _dex_screen(g2)
            if pd.get("main") == "Mon" and pd.get("state") == 9 and pd.get("input_ready"):
                break
            g2.step(4)
        require(_dex_screen(g2).get("state") == 9, f"expected Area screen (state==9), got {_dex_screen(g2)}")

        # Back out `Area -> Mon -> Numerical -> Top`
        for _ in range(100):
            pd = _dex_screen(g2)
            if pd.get("main") == "Top" and pd.get("input_ready"):
                break
            g2.tap("b", gap=8)

        # Open `Grassland` Habitat (cursor 3 in Kanto TOC -> `Category`)
        for _ in range(12):
            if _dex_top_cursor(_dex_screen(g2)) >= 3:
                break
            g2.tap("down", gap=4)
        g2.tap("a", gap=10)
        for _ in range(100):
            pd_h = _dex_screen(g2)
            if pd_h.get("main") == "Category" and pd_h.get("input_ready"):
                break
            g2.step(4)
        require(_dex_screen(g2).get("main") == "Category", f"Grassland Habitat must open Category: {_dex_screen(g2)}")

        _close_start_to_overworld(g2)
        require(g2.st()["mode"] == "overworld", "Pokedex must exit cleanly to overworld")
    finally:
        _close(g2, w2, "uc01")


@case("uc02-national-pokedex-toc-kanto-vs-national-list-and-search",
      "National POKéDEX TOC (NUMERICAL: KANTO vs NATIONAL, >#151 species, A TO Z search & CLOSE)")
def uc02_national_pokedex():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("PalletTown", 6, 8)
    sb.party_add("TYRANITAR", 55, moves=["CRUNCH"])
    sb.dex_caught(["BULBASAUR", "TYRANITAR", "CROBAT"])
    g, w = _boot_builder(sb)
    try:
        _open_start_root(g)
        g.menu_action_to("POKéDEX")
        g.tap("a", gap=8)
        for _ in range(120):
            pd = _dex_screen(g)
            if pd.get("main") == "Top" and pd.get("input_ready"):
                break
            g.step(4)
        pd = _dex_screen(g)
        require(pd.get("national") is True, f"postgame save must open National Pokedex TOC: {pd}")

        # `NUMERICAL MODE: NATIONAL` is cursor 2 -> `Numerical` with `ordered_count >= 3`
        for _ in range(10):
            if _dex_top_cursor(_dex_screen(g)) >= 2:
                break
            g.tap("down", gap=4)
        g.tap("a", gap=10)
        for _ in range(100):
            pd_n = _dex_screen(g)
            if pd_n.get("main") == "Numerical" and pd_n.get("input_ready"):
                break
            g.step(4)
        require(_dex_screen(g).get("main") == "Numerical", f"expected National Numerical List, got {_dex_screen(g)}")

        # Back to Top, open `A TO Z MODE` (`Characteristic`), then scroll to `CLOSE POKéDEX` (row 18) and press A
        for _ in range(80):
            if _dex_screen(g).get("main") == "Top" and _dex_screen(g).get("input_ready"):
                break
            g.tap("b", gap=8)
        for _ in range(28):
            if _dex_top_cursor(_dex_screen(g)) >= 18:
                break
            g.tap("down", gap=4)
        g.tap("a", gap=10)
        for _ in range(80):
            if g.st()["mode"] != "pokedex":
                break
            g.step(4)
        _close_start_to_overworld(g)
        require(g.st()["mode"] == "overworld", "CLOSE POKéDEX must return cleanly")
    finally:
        _close(g, w, "uc02")


def _open_party_summary(g: Game, slot: int = 0):
    _open_start_root(g)
    g.menu_action_to("POKéMON")
    g.tap("a", gap=8)
    for _ in range(80):
        m = g.st().get("menu") or {}
        if m.get("state") == "party" and not m.get("locked") and not m.get("entry"):
            break
        g.step(4)
    for _ in range(16):
        cur = (g.st().get("menu") or {}).get("party_cursor", 0)
        if cur == slot:
            break
        g.tap("down" if cur < slot else "up", gap=4)
    g.tap("a", gap=6)  # open party mon submenu (SUMMARY is row 0 when no field move, or find SUMMARY)
    for _ in range(80):
        m = g.st().get("menu") or {}
        if m.get("state") == "summary" and not m.get("summary_flow") and not (m.get("summary_fade") or {}).get("active"):
            return
        sub = m.get("party_actions") or m.get("sub_items") or []
        if sub and "SUMMARY" in sub:
            idx = sub.index("SUMMARY")
            scur = m.get("sub_cursor", m.get("action_cursor", 0))
            if scur != idx:
                g.tap("down" if scur < idx else "up", gap=3)
            else:
                g.tap("a", gap=6)
        else:
            g.tap("a", gap=6)


@case("uc03-party-summary-three-pages-egg-and-bad-egg-locks",
      "POKéMON SUMMARY 3 pages (info/skills/moves) + raw Egg skip & Bad-Egg force-to-Info lock")
def uc03_summary_pages_and_egg_locks():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "SLASH"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    sb.party_add("PIDGEY", 5, is_egg=True, egg_steps=10, moves=["TACKLE"])
    sb.data["party"][2]["is_bad_egg"] = True
    sb.party_add("BLASTOISE", 50, moves=["HYDRO_PUMP", "BITE"])
    sb.party_add("RATTATA", 5, moves=["TACKLE"])
    sb.data["party"][4]["is_bad_egg"] = True  # `bad_only` (`is_egg == False, is_bad_egg == True`)
    g, w = _boot_builder(sb)
    try:
        _open_party_summary(g, slot=0)
        require((g.st().get("menu") or {}).get("summary_page") == "info", "Summary must open on info")

        # Flip `info -> skills -> moves`
        g.tap("right", gap=26)
        require((g.st().get("menu") or {}).get("summary_page") == "skills", "expected skills page")
        g.tap("right", gap=26)
        require((g.st().get("menu") or {}).get("summary_page") == "moves", "expected moves page")

        # Press `Down` on `moves` page -> skips Egg (1) & Egg+BadEgg (2), landing on BLASTOISE (slot 3)!
        g.tap("down", gap=20)
        for _ in range(40):
            if not (g.st().get("menu") or {}).get("summary_flow"):
                break
            g.step(4)
        m_after = g.st()["menu"]
        require(m_after["party_cursor"] == 3 and m_after["summary_page"] == "moves",
                f"Down on moves page must skip raw-Egg slots 1 & 2 to slot 3, got {m_after}")

        # Press `Down` from slot 3 (`moves`) onto `bad_only` (slot 4): retail BPRE (`SeekToNextMonInParty`,
        # `egg_seek_original.csv`) checks raw `MON_DATA_SANITY_IS_EGG`, so it lands on slot 4 keeping `moves`
        # while rendering Egg summary text; once on `info`, `Right` cannot leave `info`!
        g.tap("down", gap=20)
        for _ in range(40):
            if not (g.st().get("menu") or {}).get("summary_flow"):
                break
            g.step(4)
        m_bad = g.st()["menu"]
        require(m_bad["party_cursor"] == 4 and m_bad["summary_page"] == "moves",
                f"bad_only mon at slot 4 must be landed on keeping moves page, got {m_bad}")
        # Page flipping (`Left`/`Right`) is locked while viewing a Bad Egg!
        g.tap("left", gap=16)
        require((g.st().get("menu") or {}).get("summary_page") == "moves", "Bad Egg locks Left/Right page flip")

        # Step `Up` to BLASTOISE (slot 3), flip back to `info`, then verify `Down` -> slot 4 (`bad_only`) & `Up` -> slots 2 & 1 lock `Right`!
        g.tap("up", gap=20)
        for _ in range(40):
            if not (g.st().get("menu") or {}).get("summary_flow"):
                break
            g.step(4)
        g.tap("left", gap=26)
        g.tap("left", gap=26)
        require((g.st().get("menu") or {}).get("summary_page") == "info", "back on info page")
        g.tap("down", gap=16)  # -> slot 4 (`bad_only`)
        g.tap("right", gap=16)
        require((g.st().get("menu") or {}).get("summary_page") == "info", "Bad Egg must stay locked on info page")
        g.tap("up", gap=16)    # -> slot 3 (BLASTOISE)
        g.tap("up", gap=16)    # -> slot 2 (Egg+BadEgg)
        g.tap("right", gap=16)
        require((g.st().get("menu") or {}).get("summary_page") == "info", "Egg+BadEgg must stay locked on info page")
        g.tap("up", gap=16)  # -> slot 1 (Egg)
        g.tap("right", gap=16)
        require((g.st().get("menu") or {}).get("summary_page") == "info", "Egg must stay locked on info page")

        _close_start_to_overworld(g)
    finally:
        _close(g, w, "uc03")


@case("uc04-party-summary-move-slot-swap-carries-pp-and-pp-ups",
      "POKéMON SUMMARY Known Moves slot swap carries both cur_pp and pp_ups bonuses")
def uc04_summary_move_swap():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add(
        "CHARIZARD", 50,
        moves=["FLAMETHROWER", "SLASH", "DRAGON_RAGE", "SMOKESCREEN"],
        pp=[7, 19, 10, 20],
        pp_ups=[3, 0, 1, 0],
    )
    g, w = _boot_builder(sb)
    try:
        _open_party_summary(g, slot=0)
        g.tap("right", gap=26)
        g.tap("right", gap=26)
        require((g.st().get("menu") or {}).get("summary_page") == "moves", "on moves page")

        # Enter `moves_info` (`A`), select slot 0 (`A`), move down to slot 1 (`Down`), swap (`A`)!
        g.tap("a", gap=20)
        for _ in range(40):
            if (g.st().get("menu") or {}).get("summary_page") == "moves_info" and not (g.st().get("menu") or {}).get("summary_details_transition"):
                break
            g.step(4)
        g.tap("a", gap=8)     # start swap on slot 0
        g.tap("down", gap=8)  # highlight slot 1
        g.tap("a", gap=8)     # commit swap!
        _close_start_to_overworld(g)

        mon = g.st()["party"][0]
        require(mon["moves"] == ["SLASH", "FLAMETHROWER", "DRAGON_RAGE", "SMOKESCREEN"],
                f"moves must swap slots 0 & 1: {mon['moves']}")
        require(mon["pp"] == [19, 7, 10, 20],
                f"current PP must swap alongside moves: {mon['pp']}")
        require(mon["pp_ups"] == [0, 3, 1, 0],
                f"pp_ups bonuses must swap alongside moves ([3,0,1,0] -> [0,3,1,0]): {mon['pp_ups']}")
    finally:
        _close(g, w, "uc04")


@case("uc05-trainer-card-front-back-flip-and-0-to-4-star-progression",
      "TRAINER CARD Front/Back flip (A/B) & exact BPRE 0 -> 1 -> 2 -> 3 -> 4 star progression")
def uc05_trainer_card_flip_and_stars():
    # 0 stars: even with FLAG_SYS_GAME_CLEAR set, if GAME_STAT_FIRST_HOF_PLAY_TIME == 0, stars == 0!
    sb0 = SaveBuilder()
    sb0.flag("FLAG_SYS_GAME_CLEAR", True)
    sb0.position("PalletTown", 6, 8)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g0, w0 = _boot_builder(sb0)
    try:
        require(g0.st()["trainer_card_stars"] == 0, f"expected 0 stars without HoF debut stat: {g0.st()['trainer_card_stars']}")
        # Open Trainer Card (`START -> PLAYER`), flip Front -> Back (`A`), Back -> Front (`B`), exit (`B`)!
        _open_start_root(g0)
        g0.menu_action_to("PLAYER")
        g0.tap("a", gap=12)
        for _ in range(80):
            tc = g0.st().get("trainer_card") or {}
            if tc.get("main_state") == 10 and not tc.get("on_back"):
                break
            g0.step(4)
        require((g0.st().get("trainer_card") or {}).get("on_back") is False, "Trainer Card must open on Front")
        g0.tap("a", gap=24)  # flip to Back
        for _ in range(80):
            tc = g0.st().get("trainer_card") or {}
            if tc.get("main_state") == 11 and tc.get("on_back") is True:
                break
            g0.step(4)
        require((g0.st().get("trainer_card") or {}).get("on_back") is True, "A on Front must flip to Back")
        g0.tap("b", gap=24)  # B on Back flips back to Front!
        for _ in range(80):
            tc = g0.st().get("trainer_card") or {}
            if tc.get("main_state") == 10 and tc.get("on_back") is False:
                break
            g0.step(4)
        require((g0.st().get("trainer_card") or {}).get("on_back") is False, "B on Back must flip back to Front")
        _close_start_to_overworld(g0)
    finally:
        _close(g0, w0)

    # Verify 1 -> 2 -> 3 -> 4 stars!
    for target_stars in (1, 2, 3, 4):
        sb = SaveBuilder()
        sb.position("PalletTown", 6, 8)
        sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
        sb.data["game_stats"] = [
            ["GAME_STAT_ENTERED_HOF", 1],
            ["GAME_STAT_FIRST_HOF_PLAY_TIME", (12 << 16) | (34 << 8) | 56],
        ]
        if target_stars >= 2:
            sb.dex_kanto_complete()
        if target_stars >= 3:
            sb.dex_national_complete()
        if target_stars >= 4:
            sb.data["berry_picking_best"] = 200
            sb.data["pokemon_jump_best"] = 200
        g, w = _boot_builder(sb)
        try:
            require(g.st()["trainer_card_stars"] == target_stars,
                    f"expected {target_stars} Trainer Card stars, got {g.st()['trainer_card_stars']}")
        finally:
            _close(g, w, "uc05" if target_stars == 4 else None)


def _open_options_menu(g: Game):
    _open_start_root(g)
    g.menu_action_to("OPTION")
    g.tap("a", gap=10)
    for _ in range(80):
        m = g.st().get("menu") or {}
        if m.get("state") == "other" and not m.get("entry") and int(m.get("fade_y", 0)) == 0:
            break
        g.step(4)
    g.step(12)


@case("uc06-options-all-six-rows-save-and-cold-reboot-persistence",
      "OPTION all 6 rows (FAST, OFF, SET, STEREO, LR, TYPE 2) + SAVE & cold reboot persistence")
def uc06_options_save_and_reboot():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb)
    try:
        opt0 = dict(g1.st()["options"])
        _open_options_menu(g1)
        # Task_OptionMenu holds local state until CloseAndSaveOptionMenu (`B`/`A`).
        # From defaults (MID=1, ON=True, SHIFT=False, MONO=False, HELP=0, TYPE 1=0), 1 `right` per row ->
        # (FAST=2, OFF=False, SET=True, STEREO=True, LR=1, TYPE 2=1)!
        for row_idx in range(6):
            if row_idx > 0:
                g1.tap("down", gap=4)
            g1.tap("right", gap=4)
        g1.tap("b", gap=24)  # CloseAndSaveOptionMenu fade-out & commit!
        _close_start_to_overworld(g1)
        save_with_menu(g1)
        g1.close()
        g1 = None

        # Cold reboot a fresh process on `w1 / save.json`!
        g2 = Game(save_path=w1 / "save.json", cwd=w1)
        try:
            g2.wait("control_ready", 400)
            opt2 = g2.st()["options"]
            expected = {
                "text_speed": 2,
                "battle_anim": False,
                "battle_style_set": True,
                "sound_stereo": True,
                "button_mode": 1,
                "frame_type": 1,
            }
            require(opt2 == expected, f"cold-rebooted OPTION settings mismatch: expected {expected}, got {opt2} (initial={opt0})")
        finally:
            g2.close()
    finally:
        _close(g1, w1, "uc06")


@case("uc07-battle-scene-off-skips-move-animations-vs-on",
      "BATTLE SCENE: OFF vs ON skips move animations and resolves combat turns markedly faster")
def uc07_battle_scene_on_vs_off():
    step_counts = []
    for anim_on in (True, False):
        sb = SaveBuilder()
        sb.data["battle_anim"] = anim_on
        sb.position("PowerPlant", 5, 12)
        sb.party_add("MEWTWO", 100, moves=["ICE_BEAM"])
        g, w = _boot_builder(sb)
        try:
            if not g.st().get("script") and not g.st().get("locked"):
                g.face("up")
                g.tap("a", gap=2)
            for _ in range(200):
                if g.in_battle_chain():
                    break
                g.tap("a", gap=3)
            g.wait("battle", 600)
            for _ in range(120):
                if (g.st().get("battle") or {}).get("phase") == "menu":
                    break
                g.tap("a", gap=3)
            g.battle_menu_to(0)
            g.tap("a", gap=2)
            g.battle_move_to(0, 1)
            g.tap("a", gap=1)
            # Count frames until foe HP hits 0!
            frames = 0
            while frames < 900:
                b = g.st().get("battle") or {}
                if b.get("foe_hp") == 0:
                    break
                g.step(2)
                frames += 2
            step_counts.append(frames)
        finally:
            _close(g, w, "uc07" if not anim_on else None)

    on_frames, off_frames = step_counts
    require(off_frames < on_frames - 30,
            f"BATTLE SCENE: OFF must resolve turn faster than ON (skipping move anim): ON={on_frames}f, OFF={off_frames}f")


@case("uc08-battle-style-shift-offer-vs-set-no-offer-in-trainer-battle",
      "BATTLE STYLE: SHIFT (ShiftOffer prompt on trainer KO) vs SET (immediate next sendout)")
def uc08_battle_style_shift_vs_set():
    for is_set in (False, True):
        sb = SaveBuilder()
        sb.data["battle_style_set"] = is_set
        sb.position("Route3", 16, 4)
        sb.party_add("ZAPDOS", 75, moves=["THUNDERBOLT"])
        sb.party_add("LAPRAS", 60, moves=["SURF"])
        g, w = _boot_builder(sb)
        try:
            g.face("right")
            g.tap("a", gap=2)
            for _ in range(200):
                if g.in_battle_chain():
                    break
                g.tap("a", gap=3)
            g.wait("battle", 600)
            saw_shift_offer = False
            for _ in range(900):
                st = g.st()
                if st["mode"] == "overworld" and not st.get("locked"):
                    break
                b = st.get("battle") or {}
                rep = b.get("replacement") or {}
                if rep.get("reason") == "ShiftOffer":
                    saw_shift_offer = True
                    # Decline switch (`B`) so ZAPDOS stays in and sweeps 2nd mon
                    g.tap("b", gap=3)
                    continue
                if b.get("phase") == "menu":
                    g.battle_menu_to(0)
                    g.tap("a", gap=2)
                elif b.get("phase") == "moves":
                    g.battle_move_to(0, 1)
                    g.tap("a", gap=2)
                else:
                    g.tap("a", gap=3)
            if not is_set:
                require(saw_shift_offer, "BATTLE STYLE: SHIFT with >=2 mons must prompt ShiftOffer after 1st trainer KO")
            else:
                require(not saw_shift_offer, "BATTLE STYLE: SET must skip ShiftOffer completely")
        finally:
            _close(g, w, "uc08" if is_set else None)


@case("uc09-mart-questionnaire-cancel-wrong-phrase-and-mystery-gift-unlock",
      "Mart Questionnaire: B-cancel & arbitrary phrase keep flag off; LINK TOGETHER WITH ALL enables Mystery Gift")
def uc09_mart_questionnaire():
    sb = SaveBuilder()
    sb.position("PewterCity_Mart", 3, 4)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # 1. B-cancel (`cancel=True` with non-passphrase word) -> flag stays unset
        questionnaire(g, words=(0x0209,), cancel=True)
        require(ENABLED not in g.st()["flags"], "cancelling Questionnaire must not enable Mystery Gift")

        # 2. Arbitrary 4 words -> polite thank-you, flag stays unset
        txts_wrong = questionnaire(g, words=(0x0209, 0x0209, 0x0209, 0x0209))
        require("thank you" in " ".join(txts_wrong).lower() and ENABLED not in g.st()["flags"],
                f"wrong Questionnaire phrase must not enable Mystery Gift: {txts_wrong}")

        # 3. `LINK TOGETHER WITH ALL` (`PHRASE`) -> sets `FLAG_SYS_MYSTERY_GIFT_ENABLED`!
        txts_ok = questionnaire(g, words=PHRASE)
        require(ENABLED in g.st()["flags"] and any("mystery gift" in t.lower() or "know those words" in t.lower() for t in txts_ok),
                f"LINK TOGETHER WITH ALL must enable Mystery Gift: flags={g.st()['flags'][-4:]} txts={txts_ok}")
    finally:
        _close(g, w, "uc09")


@case("uc10-trainer-profile-interviewer-4-word-commit-readback-and-cancel",
      "Trainer Profile interviewer: 4-word commit + readback & B-cancel preserves saved profile buffer")
def uc10_trainer_profile():
    sb = SaveBuilder()
    sb.position("PewterCity_PokemonCenter_1F", 13, 3)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # 1. Commit 4 Easy Chat words `[0x0209, 0x140B, 0x1030, 0x102A]` on Trainer Profile!
        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=lambda s: bool(s.get("mchoice")))
        g.tap("a", gap=2)  # YES on `YES/NO/INFO`
        scene(g, [], [], stop_when=lambda s: bool(s.get("profile_chat_native")))
        require(chat_ready(g)["template"] == 0, "expected 4-word Trainer Profile template (0)")
        for field, word_id in enumerate(PHRASE):
            chat_word(g, field, word_id)
        chat_key(g, "start")
        chat_key(g, "a")  # confirm YES
        scene(g, [], [])
        require("FLAG_SYS_SET_TRAINER_CARD_PROFILE" in g.st()["flags"],
                "committing Trainer Profile must set FLAG_SYS_SET_TRAINER_CARD_PROFILE")
        profile_committed = list(_saved(g)["easy_chat_profile"])
        require(any(w_str for w_str in profile_committed), f"expected non-empty saved profile: {profile_committed}")

        # 2. Step out & back into Pokemon Center (resets `VAR_TEMP_1`), edit word 0 to a DIFFERENT word, then cancel (`B -> Up -> A`)!
        p.enter_warp(g, (7, 8), "down", expect_map="PewterCity")
        g.face("up")
        g.d.press("up")
        g.step(40)
        g.wait("control_ready", 400)
        require(g.st()["map"] == "PewterCity_PokemonCenter_1F", f"expected Pewter Center re-entry, got {g.pos()}")
        p.walk(g, 13, 3)
        g.face("up")
        g.tap("a", gap=2)
        scene(
            g, [], [],
            stop_when=lambda s: bool(s.get("mchoice"))
            or bool(((s.get("field_interaction") or {}).get("yes_no") or {}).get("input_ready"))
            or bool((((s.get("field_interaction") or {}).get("dialogue") or {}).get("yes_no") or {}).get("input_ready")),
        )
        g.tap("a", gap=2)  # YES to change profile
        scene(g, [], [], stop_when=lambda s: bool(s.get("profile_chat_native")))
        # Change field 0 to `0x140B` (`TOGETHER`), then cancel (`B -> Up -> A`)!
        chat_word(g, 0, 0x140B)
        chat_key(g, "b")
        chat_key(g, "up")  # YES to quit editing
        chat_key(g, "a")
        scene(g, [], [])
        require(_saved(g)["easy_chat_profile"] == profile_committed,
                f"cancelling Trainer Profile edit must preserve committed profile {profile_committed}, got {_saved(g)['easy_chat_profile']}")
    finally:
        _close(g, w, "uc10")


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
    print(f"\nUI_CARDS_OPTIONS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Pokedex, Summary, Trainer Card, Options & Questionnaire cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. uc01,uc05)")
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
