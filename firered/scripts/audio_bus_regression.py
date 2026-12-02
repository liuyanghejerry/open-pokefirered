#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Live Audio / Cry / SFX / Fanfare Parity Suite (`ab01`–`ab10`).

Verifies live sound-bus (`SfxBus`), `m4a` player priority/occupancy, BGM pause/resume,
cry ducking (`85/256` -> `256/256` at exact natural WAV end), `PlayFanfare` (`Task_Fanfare`)
vs `PlayFanfareByFanfareNum` (`WaitFanfare(FALSE)`), Pokédex `128/256` + `PlayCry_NormalNoDucking`
(`125` volume, preserving `128` until `256` exit restore), Summary rapid mon-switch cry preemption,
`OPTION -> SOUND` (`MONO` vs `STEREO`) persistence, `L/R` Help System task suspension, and matched
mGBA BPRE v1.0 IWRAM sound-bus probing:

  ab01  Poké Center `MUS_HEAL` (`PlayFanfare` + `Task_Fanfare` 160-frame BGM pause & auto-resume)
  ab02  Rare Candy `MUS_LEVEL_UP` (`play_polled_fanfare` holds BGM >200 idle frames until `WaitFanfare`)
  ab03  Wild battle `MUS_VS_WILD`, panned sendout cries (`85 -> 256` duck), panned move SE, & faint cry
  ab04  Summary rapid `Down` mon-switch cry preemption (`DIGLETT -> PIKACHU -> CHARIZARD -> JYNX`)
  ab05  Pokédex `128/256` BGM control + `Mon`/`START` `cry-no-ducking-rs` (`vol=125`) + `Area` & `256` exit restore
  ab06  `OPTION` `SOUND: MONO <-> STEREO` deferred commit, `SAVE`, and cold-process `CONTINUE`
  ab07  Overworld Fan Club `Pikachu` & `Seel` `playmoncry` + `waitmoncry` (`ScriptCry`) ducking & release
  ab08  `L/R` Help System overlay suspends active `Task_Fanfare` (`MUS_HEAL`) countdown and resumes cleanly
  ab09  Fan Club Chairman `MUS_OBTAIN_KEY_ITEM` fanfare & `PalletTown -> Route1` `MapMusicMain` transition
  ab10  mGBA BPRE v1.0 IWRAM sound-bus probe (`gMPlayInfo_BGM`/`SE1`/`SE2` + `gPokemonCryBGMDuckingCounter`)

Usage:
    python3 firered/scripts/audio_bus_regression.py --list
    SDL_AUDIODRIVER=dummy python3 -B firered/scripts/audio_bus_regression.py [--only ab01,ab02] [--artifacts DIR]
"""

from __future__ import annotations

import argparse
import csv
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

from frlg import (  # noqa: E402
    ROOT,
    Game,
    ensure_binary,
    ensure_mgba,
    find_firered_rom,
    new_run_dir,
    require,
    script_dialogue_active,
)
from item_use_regression import choose_bag_context_action, close_to_overworld, select_field_bag_item  # noqa: E402
import playthrough_frlg as p  # noqa: E402
from sapphire_playthrough import scene  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402
from scenarios import _open_start_root, _step_into_route1_wild_battle  # noqa: E402
from trainer_tower_playthrough import save_with_menu  # noqa: E402
from ui_cards_options_regression import (  # noqa: E402
    _close_start_to_overworld,
    _dex_screen,
    _dex_top_cursor,
    _open_options_menu,
    _open_party_summary,
)
import visual_oracle as vo  # noqa: E402

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-ab-")
    sb.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
    save_path = work / "save.json"
    sb.write(save_path)
    g = Game(save_path=save_path, cwd=work, automatic_repels=automatic_repels)
    g.wait("control_ready", 400)
    g.step(2)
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


def _new_sfx(g: Game, seen_total: int) -> tuple[list[dict], int]:
    st = g.st()
    total = int(st.get("sfx_total", 0))
    added = total - seen_total
    events = list(st.get("sfx") or [])
    if added <= 0:
        return [], total
    return events[-min(added, len(events)):], total


@case("ab01-pokecenter-mus-heal-task-fanfare-pause-and-auto-resume",
      "Poké Center MUS_HEAL PlayFanfare pauses BGM for 160 Task_Fanfare frames and auto-resumes MUS_POKE_CENTER")
def ab01_pokecenter_mus_heal():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    sb.party_add("CHARMANDER", 12, hp=4, moves=["SCRATCH", "EMBER"])
    sb.party_add("PIKACHU", 10, hp=6, status="Paralysis", moves=["THUNDER_SHOCK"])
    g, work = _boot_builder(sb)
    try:
        m0 = g.st()["music"]
        require(m0["current_name"] == "MUS_POKE_CENTER" and m0["active"] and not m0["paused"],
                f"expected active MUS_POKE_CENTER before Nurse Joy, got {m0}")
        seen = g.st()["sfx_total"]

        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=lambda st: bool(st.get("mchoice")))
        g.tap("a", gap=2)  # YES

        saw_fanfare = False
        fanfare_frames = 0
        resumed_after_fanfare = False
        for tick in range(700):
            g.step(1)
            ev, seen = _new_sfx(g, seen)
            st = g.st()
            mus = st["music"]
            if any(e["name"] == "MUS_HEAL" and e["source"] == "play-fanfare" and e["started"] for e in ev):
                saw_fanfare = True
            if mus["fanfare_active"]:
                fanfare_frames += 1
                require(mus["paused"] and not mus["active"],
                        f"BGM must be paused while Task_Fanfare runs: {mus}")
                require(mus.get("polled_fanfare_counter") is None,
                        f"PlayFanfare(MUS_HEAL) must not set polled counter: {mus}")
            elif saw_fanfare and not resumed_after_fanfare:
                require(not mus["paused"] and mus["active"] and mus["current_name"] == "MUS_POKE_CENTER",
                        f"MUS_POKE_CENTER must auto-resume when Task_Fanfare expires: {mus}")
                resumed_after_fanfare = True
                break
            if script_dialogue_active(st) and not st.get("healing_native") and not mus["fanfare_active"] and tick % 6 == 0:
                g.cmd(cmd="input_frame", buttons=["a"])

        scene(g, [], [])
        require(saw_fanfare and resumed_after_fanfare, "did not observe full MUS_HEAL fanfare -> auto-resume cycle")
        require(155 <= fanfare_frames <= 162, f"expected ~160 Task_Fanfare frames for MUS_HEAL, got {fanfare_frames}")
        require(all(m["hp"] == m["max"] and m["status"] == "None" for m in g.st()["party"]),
                f"party must be healed after MUS_HEAL: {g.st()['party']}")
    finally:
        _close(g, work, "ab01")


@case("ab02-rare-candy-polled-mus-level-up-holds-bgm-until-wait-fanfare",
      "Rare Candy polled MUS_LEVEL_UP keeps BGM paused across >200 idle frames until WaitFanfare(FALSE) completes")
def ab02_rare_candy_polled_fanfare():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("PIKACHU", 10, moves=["THUNDER_SHOCK", "GROWL"])
    sb.give_item("RARE_CANDY", 1)
    g, work = _boot_builder(sb)
    try:
        require(g.st()["music"]["current_name"] == "MUS_PALLET" and g.st()["music"]["active"],
                f"expected active MUS_PALLET, got {g.st()['music']}")
        seen = g.st()["sfx_total"]
        select_field_bag_item(g, "RARE_CANDY")
        choose_bag_context_action(g, "USE")

        chose_slot = False
        saw_level_up = False
        for tick in range(600):
            st = g.st()
            ev, seen = _new_sfx(g, seen)
            if any(e["name"] == "MUS_LEVEL_UP" and e["source"] == "play-fanfare" and e["started"] for e in ev):
                saw_level_up = True
                break
            host = st.get("native_party_bag_parent") or {}
            med = host.get("medicine") or {}
            stage = med.get("stage")
            if not chose_slot and stage == "Party" and med.get("task") == "Choose" and host.get("ready"):
                g.cmd(cmd="input_frame", buttons=["a"])
                chose_slot = True
            elif stage == "Movie":
                normal = ((med.get("movie") or {}).get("normal")) or {}
                if normal.get("state") in (8, 12) and tick % 4 == 0:
                    g.cmd(cmd="input_frame", buttons=["a"])
                else:
                    g.step(1)
            else:
                g.step(1)

        require(saw_level_up, "RARE_CANDY did not trigger MUS_LEVEL_UP fanfare")
        mus = g.st()["music"]
        require(not mus["fanfare_active"], f"polled MUS_LEVEL_UP must NOT create Task_Fanfare: {mus}")
        require(mus["paused"] and not mus["active"], f"polled MUS_LEVEL_UP must pause BGM: {mus}")
        cnt0 = mus.get("polled_fanfare_counter")
        require(cnt0 is not None and 70 <= cnt0 <= 80, f"expected polled_fanfare_counter near 80, got {mus}")

        # Hold idle for 220 frames (>2.5x the 80-frame fanfare!) BEFORE pressing A on the message box:
        # BGM must remain paused the entire time while `polled_fanfare_counter` > 0!
        resumed_early = False
        for _ in range(220):
            g.step(1)
            m_now = g.st()["music"]
            p_cnt = m_now.get("polled_fanfare_counter")
            if p_cnt is not None and p_cnt > 0 and (not m_now["paused"] or m_now["active"]):
                resumed_early = True
        require(not resumed_early, "BGM resumed prematurely while polled_fanfare_counter > 0!")

        # Finish dismissing Rare Candy stat boxes & return to overworld
        for _ in range(300):
            st = g.st()
            host = st.get("native_party_bag_parent") or {}
            if not host.get("medicine"):
                break
            g.tap("a", gap=3)
        close_to_overworld(g)
        m_end = g.st()["music"]
        require(g.st()["party"][0]["lv"] == 11, f"expected Lv11 Pikachu, got {g.st()['party'][0]}")
        require(not m_end["paused"] and m_end["active"] and m_end["current_name"] == "MUS_PALLET"
                and m_end.get("polled_fanfare_counter") is None,
                f"expected MUS_PALLET cleanly resumed after Rare Candy, got {m_end}")
    finally:
        _close(g, work, "ab02")


@case("ab03-wild-battle-sendout-cry-panned-move-se-and-faint-cry",
      "Wild battle MUS_VS_WILD, panned encounter/sendout cries with natural-end ducking, panned move SE, & faint cry")
def ab03_wild_battle_audio():
    sb = SaveBuilder()
    sb.position("Route1", 12, 20)
    sb.party_add("CHARIZARD", 45, moves=["FLAMETHROWER", "SLASH", "TACKLE", "GROWL"])
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        seen = g.st()["sfx_total"]
        collected: list[dict] = []
        duck_samples: list[int] = []

        _step_into_route1_wild_battle(g)
        ev, seen = _new_sfx(g, seen)
        collected.extend(ev)

        for _ in range(420):
            st = g.st()
            ev, seen = _new_sfx(g, seen)
            collected.extend(ev)
            duck_samples.append(int((st.get("help_audio") or {}).get("bgm_volume", 256)))
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                break
            if b.get("waiting") or st.get("dialogue"):
                g.tap("a", gap=2)
            else:
                g.step(1)

        require(g.st()["music"]["current_name"] == "MUS_VS_WILD" and g.st()["music"]["active"],
                f"expected MUS_VS_WILD at battle menu, got {g.st()['music']}")
        require(85 in duck_samples and duck_samples[-1] == 256,
                f"sendout cries must duck BGM to 85 and restore to 256 before action menu: {duck_samples[-10:]}")

        g.battle_action("FIGHT")
        g.tap("a", gap=4)  # FLAMETHROWER
        faint_duck_frames = 0
        saw_faint_cry = False
        for _ in range(800):
            g.step(1)
            st = g.st()
            ev, seen = _new_sfx(g, seen)
            collected.extend(ev)
            if any(e.get("source") == "cry" and e.get("cry_mode") == "faint" for e in ev):
                saw_faint_cry = True
            if saw_faint_cry and int((st.get("help_audio") or {}).get("bgm_volume", 256)) == 85:
                faint_duck_frames += 1
            if st["mode"] == "overworld" and not st.get("battle"):
                break
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                g.battle_action("FIGHT")
                g.tap("a", gap=4)
            elif b.get("phase") == "moves":
                g.tap("a", gap=4)
            elif not saw_faint_cry or faint_duck_frames == 0 or int((st.get("help_audio") or {}).get("bgm_volume", 256)) == 256:
                if b.get("waiting") or (b.get("msg") and not b.get("anim")):
                    g.cmd(cmd="input_frame", buttons=["a"])

        cries = [e for e in collected if e.get("source") == "cry"]
        panned_ses = [
            e for e in collected
            if e.get("source") in ("battle", "move-anim", "se-panpot", "panned-se") and e.get("pan", 0) != 0
        ]
        require(any(c.get("pan", 0) > 0 for c in cries) and any(c.get("pan", 0) < 0 for c in cries),
                f"expected positive-pan foe cry and negative-pan player cry, got {cries}")
        require(saw_faint_cry and 0 < faint_duck_frames < 100,
                f"expected faint cry with natural (<100f, not 140f) ducking window, got saw={saw_faint_cry} frames={faint_duck_frames}")
        require(len(panned_ses) >= 2, f"expected panned move/hit SE events during battle turn, got {collected}")
        require(any(e.get("name") == "MUS_VICTORY_WILD" for e in collected),
                "expected MUS_VICTORY_WILD on wild KO")
    finally:
        _close(g, work, "ab03")


@case("ab04-summary-rapid-mon-switch-cry-preemption-and-duck-restore",
      "Summary rapid Down mon-switch cry preemption across 4 species maintains 85/256 duck and restores cleanly")
def ab04_summary_rapid_cry_preemption():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("DIGLETT", 15, moves=["SCRATCH"])
    sb.party_add("PIKACHU", 20, moves=["THUNDER_SHOCK"])
    sb.party_add("CHARIZARD", 40, moves=["FLAMETHROWER"])
    sb.party_add("JYNX", 35, moves=["ICE_PUNCH"])
    g, work = _boot_builder(sb)
    try:
        seen = g.st()["sfx_total"]
        _open_party_summary(g, slot=0)
        ev0, seen = _new_sfx(g, seen)
        require(any(e.get("source") == "cry" and e.get("name") == "DIGLETT" for e in ev0),
                f"opening Summary on slot 0 must play DIGLETT cry: {ev0}")

        switch_events: list[dict] = []
        for target_slot in (1, 2, 3):
            g.tap("down", gap=4)
            for _ in range(30):
                ev, seen = _new_sfx(g, seen)
                switch_events.extend(ev)
                m = g.st().get("menu") or {}
                if m.get("party_cursor") == target_slot and not m.get("summary_flow"):
                    break
                g.step(1)

        cry_names = [e["name"] for e in switch_events if e.get("source") == "cry"]
        stop_clears = [e for e in switch_events if e.get("name") == "CRY_STOP_CLEAR"]
        require(cry_names == ["PIKACHU", "CHARIZARD", "JYNX"],
                f"expected sequential cries ['PIKACHU', 'CHARIZARD', 'JYNX'], got {cry_names}")
        require(len(stop_clears) >= 2, f"expected StopCryAndClearCrySongs on rapid Summary switches: {switch_events}")
        require(g.st()["help_audio"]["bgm_volume"] == 85,
                f"BGM must remain ducked at 85 while JYNX cry is active: {g.st()['help_audio']}")

        restored_at = None
        for f in range(1, 160):
            g.step(1)
            if g.st()["help_audio"]["bgm_volume"] == 256:
                restored_at = f
                break
        require(restored_at is not None and 80 <= restored_at <= 145,
                f"expected JYNX long cry to restore BGM volume in 80..145 frames, got {restored_at}")

        _close_start_to_overworld(g)
        require(g.st()["help_audio"]["bgm_volume"] == 256 and g.st()["music"]["active"],
                f"expected clean overworld BGM after closing Summary: {g.st()['help_audio']}")
    finally:
        _close(g, work, "ab04")


@case("ab05-pokedex-bgm-volume-128-no-duck-cry-125-and-256-exit-restore",
      "Summary cry ducks 85 -> 256; Pokédex sets 128/256, plays CryNoDuckingRs (vol=125) keeping 128, & restores 256 on exit")
def ab05_pokedex_volume_and_cry_duck():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("BULBASAUR", 12, moves=["TACKLE"])
    sb.dex_caught(["BULBASAUR", "PIKACHU", "DIGLETT"])
    g, work = _boot_builder(sb)
    try:
        require(g.st()["help_audio"]["bgm_volume"] == 256, "overworld starts at 256/256 BGM volume")
        _open_party_summary(g, slot=0)
        summary_duck_rem = 0
        while g.st()["help_audio"]["bgm_volume"] == 85 and summary_duck_rem < 90:
            g.step(1)
            summary_duck_rem += 1
        require(g.st()["help_audio"]["bgm_volume"] == 256 and summary_duck_rem < 70,
                f"BULBASAUR Summary cry must restore 85 -> 256 in <70 frames, got {summary_duck_rem}")
        _close_start_to_overworld(g)

        _open_start_root(g)
        g.menu_action_to("POKéDEX")
        g.tap("a", gap=8)
        for _ in range(120):
            pd = _dex_screen(g)
            if pd.get("main") == "Top" and pd.get("input_ready"):
                break
            g.step(2)
        ha_top = g.st()["help_audio"]
        require(ha_top["bgm_volume"] == 128 and ha_top["volume_reduction_disabled"] is True,
                f"Pokédex Top must set BGM volume to 128 and disable HELP reduction: {ha_top}")

        while _dex_top_cursor(_dex_screen(g)) < 1:
            g.tap("down", gap=4)
        g.tap("a", gap=8)
        for _ in range(100):
            pd = _dex_screen(g)
            if pd.get("main") == "Numerical" and pd.get("input_ready"):
                break
            g.step(2)

        seen = g.st()["sfx_total"]
        g.tap("a", gap=8)
        entry_events: list[dict] = []
        for _ in range(120):
            g.step(2)
            ev, seen = _new_sfx(g, seen)
            entry_events.extend(ev)
            require(g.st()["help_audio"]["bgm_volume"] == 128,
                    f"Pokédex PlayCry_NormalNoDucking must preserve 128/256 BGM volume: {g.st()['help_audio']}")
            pd = _dex_screen(g)
            if pd.get("main") == "Mon" and pd.get("input_ready"):
                break
        dex_cries = [e for e in entry_events if e.get("name") == "BULBASAUR" and e.get("volume") == 125]
        require(len(dex_cries) >= 1, f"expected PlayCry_NormalNoDucking (volume=125) on Mon page open, got {entry_events}")

        g.tap("start", gap=8)
        ev_start, seen = _new_sfx(g, seen)
        require(any(e.get("name") == "BULBASAUR" and e.get("volume") == 125 for e in ev_start),
                f"START on Mon page must trigger PlayCry_NormalNoDucking (vol=125): {ev_start}")
        require(g.st()["help_audio"]["bgm_volume"] == 128, "START cry in Pokédex must preserve 128/256 volume")

        g.tap("a", gap=8)
        for _ in range(100):
            pd = _dex_screen(g)
            if pd.get("main") == "Mon" and pd.get("state") == 9 and pd.get("input_ready"):
                break
            g.step(2)
        require(_dex_screen(g).get("state") == 9, "expected Pokédex Area view")
        _close_start_to_overworld(g)
        ha_end = g.st()["help_audio"]
        require(ha_end["bgm_volume"] == 256 and ha_end["volume_reduction_disabled"] is False
                and g.st()["music"]["current_name"] == "MUS_PALLET" and g.st()["music"]["active"],
                f"exiting Pokédex must restore 256 volume and HELP reduction flag: {ha_end}")
    finally:
        _close(g, work, "ab05")


@case("ab06-options-mono-vs-stereo-commit-save-and-cold-reboot",
      "OPTION SOUND (MONO <-> STEREO) commits on exit, saves to flash, and persists across cold-process reboot")
def ab06_options_mono_stereo_persistence():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])
    g1, work = _boot_builder(sb)
    g2 = None
    try:
        require(g1.st()["options"]["sound_stereo"] is False, "fresh save defaults to MONO (sound_stereo=False)")
        _open_options_menu(g1)
        for _ in range(3):
            g1.tap("down", gap=4)
        g1.tap("right", gap=4)
        require(g1.st()["options"]["sound_stereo"] is False,
                "Option menu must defer committing sound_stereo until CloseAndSaveOptionMenu")
        g1.tap("b", gap=24)
        _close_start_to_overworld(g1)
        require(g1.st()["options"]["sound_stereo"] is True, "closing Option menu must commit STEREO (True)")

        save_with_menu(g1)
        saved_path = g1.save_path
        g1.close()
        g1 = None

        reboot_dir = work / "reboot"
        reboot_dir.mkdir(parents=True, exist_ok=True)
        reboot_save = reboot_dir / "save.json"
        shutil.copyfile(saved_path, reboot_save)
        g2 = Game(save_path=reboot_save, cwd=reboot_dir, automatic_repels=False)
        g2.wait("control_ready", 400)
        g2.step(2)
        require(g2.st()["options"]["sound_stereo"] is True,
                f"STEREO must persist across cold reboot: {g2.st()['options']}")

        _open_options_menu(g2)
        for _ in range(3):
            g2.tap("down", gap=4)
        g2.tap("left", gap=4)
        g2.tap("b", gap=24)
        _close_start_to_overworld(g2)
        require(g2.st()["options"]["sound_stereo"] is False, "expected MONO (False) after toggling back")
        save_with_menu(g2)
        raw = json.loads(reboot_save.read_text())
        require(raw.get("sound_stereo") is False, f"saved JSON must record sound_stereo=False: {raw.get('sound_stereo')}")
    finally:
        if g2 is not None:
            _close(g2, work, "ab06")
        else:
            _close(g1, work, "ab06")


@case("ab07-script-cry-waitmoncry-fan-club-pikachu-and-seel",
      "Overworld Fan Club Pikachu & Seel playmoncry + waitmoncry duck BGM 85/256 and hold script until natural end")
def ab07_script_cry_waitmoncry():
    sb = SaveBuilder()
    sb.position("VermilionCity_PokemonFanClub", 7, 7)
    sb.party_add("CHARMANDER", 15, moves=["EMBER"])
    g, work = _boot_builder(sb)
    try:
        require(g.st()["music"]["current_name"] == "MUS_VERMILLION" and g.st()["music"]["active"],
                f"expected MUS_VERMILLION, got {g.st()['music']}")
        for stand, face, species in [((7, 7), "up", "PIKACHU"), ((4, 7), "up", "SEEL")]:
            p.walk(g, stand[0], stand[1], tries=200)
            g.face(face)
            g.wait("control_ready", 60)
            seen = g.st()["sfx_total"]
            g.tap("a", gap=1)
            saw_cry = False
            duck_frames = 0
            restored = False
            for tick in range(300):
                g.step(1)
                ev, seen = _new_sfx(g, seen)
                if any(e.get("source") == "cry" and e.get("name") == species for e in ev):
                    saw_cry = True
                vol = g.st()["help_audio"]["bgm_volume"]
                if vol == 85:
                    duck_frames += 1
                elif saw_cry and duck_frames > 0 and vol == 256:
                    restored = True
                st = g.st()
                if saw_cry and not st.get("script") and not script_dialogue_active(st):
                    break
                if script_dialogue_active(st) and restored and tick % 6 == 0:
                    g.cmd(cmd="input_frame", buttons=["a"])
            require(saw_cry and restored and 25 <= duck_frames <= 95,
                    f"{species} playmoncry/waitmoncry failed: saw={saw_cry}, restored={restored}, duck_frames={duck_frames}")
    finally:
        _close(g, work, "ab07")


@case("ab08-help-system-lr-overlay-suspends-fanfare-countdown-and-resumes",
      "Opening L/R HELP overlay mid-MUS_HEAL suspends Task_Fanfare countdown without losing remaining frames")
def ab08_help_overlay_suspends_fanfare():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    sb.party_add("BULBASAUR", 12, hp=5, moves=["TACKLE"])
    sb.data["button_mode"] = 0  # HELP mode (0): L/R opens Help System!
    g, work = _boot_builder(sb)
    try:
        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=lambda st: bool(st.get("mchoice")))
        g.tap("a", gap=2)  # YES

        for _ in range(400):
            g.step(1)
            if g.st()["music"]["fanfare_active"]:
                break
        require(g.st()["music"]["fanfare_active"], "MUS_HEAL fanfare did not start")

        g.step(40)
        require(g.st()["music"]["fanfare_active"], "fanfare must still be active at frame 40")
        g.tap("l", gap=6)
        for _ in range(40):
            if g.st()["help_audio"]["tasks_suspended"]:
                break
            g.step(1)
        require(g.st()["help_audio"]["tasks_suspended"] is True, "L must open HELP and suspend tasks")

        # Spend 150 frames inside HELP (longer than remaining 120 MUS_HEAL frames!)
        g.step(150)
        require(g.st()["music"]["fanfare_active"] and g.st()["music"]["paused"],
                f"Task_Fanfare must stay suspended while HELP owns callbacks: {g.st()['music']}")

        for _ in range(40):
            if not g.st()["help_audio"]["tasks_suspended"]:
                break
            g.tap("b", gap=4)
        require(not g.st()["help_audio"]["tasks_suspended"], "B must exit HELP")

        rem = 0
        while g.st()["music"]["fanfare_active"] and rem < 220:
            g.step(1)
            rem += 1
        require(95 <= rem <= 130, f"expected ~115 remaining MUS_HEAL frames after closing HELP, got {rem}")
        require(not g.st()["music"]["paused"] and g.st()["music"]["active"],
                f"MUS_POKE_CENTER must resume cleanly after suspended fanfare finishes: {g.st()['music']}")
        scene(g, [], [])
    finally:
        _close(g, work, "ab08")


@case("ab09-fan-club-key-item-fanfare-and-map-music-transition",
      "Chairman MUS_OBTAIN_KEY_ITEM fanfare pause/resume + PalletTown -> Route1 MapMusicMain transition")
def ab09_key_item_fanfare_and_map_music():
    sb = SaveBuilder()
    sb.data["text_speed"] = 2
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_OAK", 1)
    sb.flag("FLAG_HIDE_OAK_IN_PALLET_TOWN", True)
    sb.position("VermilionCity_PokemonFanClub", 5, 5)
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])
    g, work = _boot_builder(sb)
    try:
        seen = g.st()["sfx_total"]
        g.face("up")
        g.tap("a", gap=2)

        saw_key_fanfare = False
        fanfare_ticks = 0
        for tick in range(3000):
            g.step(1)
            ev, seen = _new_sfx(g, seen)
            if any(e["name"] == "MUS_OBTAIN_KEY_ITEM" and e["source"] == "play-fanfare" and e["started"] for e in ev):
                saw_key_fanfare = True
            mus = g.st()["music"]
            if mus["fanfare_active"]:
                fanfare_ticks += 1
                require(mus["paused"] and not mus["active"], "BGM must pause during MUS_OBTAIN_KEY_ITEM")
            st = g.st()
            if saw_key_fanfare and not mus["fanfare_active"] and not st.get("locked") and not st.get("script") and not script_dialogue_active(st):
                break
            if not mus["fanfare_active"] and (st.get("locked") or script_dialogue_active(st)) and tick % 6 == 0:
                g.cmd(cmd="input_frame", buttons=["a"])

        require(saw_key_fanfare and 165 <= fanfare_ticks <= 175,
                f"expected MUS_OBTAIN_KEY_ITEM (~170f), got saw={saw_key_fanfare} ticks={fanfare_ticks}")
        require(g.bag_count("BIKE_VOUCHER") == 1 and g.st()["music"]["active"],
                "BIKE_VOUCHER received and MUS_VERMILLION resumed")

        # MapMusicMain cross-map transition: PalletTown (MUS_PALLET) -> Route1 (MUS_ROUTE1)
        g.cmd(cmd="warp", map="PalletTown", x=12, y=1)
        g.wait("control_ready", 200)
        g.step(2)
        require(g.st()["music"]["current_name"] == "MUS_PALLET" and g.st()["music"]["active"],
                f"expected MUS_PALLET, got {g.st()['music']}")
        for _ in range(220):
            g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] == "PalletTown" else [])
            if g.st()["map"] == "Route1" and g.st()["music"]["current_name"] == "MUS_ROUTE1" and g.st()["music"]["active"]:
                break
        require(g.st()["map"] == "Route1" and g.st()["music"]["current_name"] == "MUS_ROUTE1"
                and g.st()["music"]["active"] and not g.st()["music"]["paused"],
                f"expected active MUS_ROUTE1 after crossing into Route1, got {g.st()['music']}")
    finally:
        _close(g, work, "ab09")


@case("ab10-mgba-bpre-sound-bus-probe-parity",
      "mGBA BPRE v1.0 IWRAM sound-bus probe (SE_WIN_OPEN / SE_SELECT / BGM volX) vs firered-app (or clean [SKIP] if ROM absent)")
def ab10_mgba_sound_bus_probe():
    rom = find_firered_rom()
    if not rom.is_file():
        print(f"  [SKIP] ab10: local BPRE v1.0 ROM not present at {rom}")
        return

    mgba = ensure_mgba()
    work = new_run_dir("frlg-ab10-")
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 6, 7)
    sb.party_add("CHARMANDER", 5, moves=["SCRATCH", "GROWL"])
    g = None
    try:
        shutil.copyfile(rom, work / "rom.gba")
        cached_bedroom = ROOT.parent / "tmp" / "vo-setup" / "states" / "bedroom.ss1"
        if cached_bedroom.is_file():
            bedroom_ss1 = cached_bedroom
        else:
            setup_dir = work / "vo-setup"
            setup_dir.mkdir(parents=True, exist_ok=True)
            vo.build_rom_states(setup_dir, mgba)
            bedroom_ss1 = setup_dir / "states" / "bedroom.ss1"

        probe_tsv = work / "rom_sound.tsv"
        lines = [
            f"load {bedroom_ss1}",
            f"soundprobe {probe_tsv} 60 START 5 2 DOWN 20 2 DOWN 32 2 B 44 2",
        ]
        vo.run_rom_script(work, lines, "ab10_sound", mgba)
        with probe_tsv.open() as fh:
            rom_rows = list(csv.DictReader(fh, delimiter="\t"))
        require(len(rom_rows) == 60, f"expected 60 mGBA soundprobe rows, got {len(rom_rows)}")

        rom_se_events: list[tuple[int, int]] = []
        prev_se1 = (int(rom_rows[0]["se1_song"]), int(rom_rows[0]["se1_clock"]))
        prev_se2 = (int(rom_rows[0]["se2_song"]), int(rom_rows[0]["se2_clock"]))
        for r in rom_rows[1:]:
            s1, c1 = int(r["se1_song"]), int(r["se1_clock"])
            s2, c2 = int(r["se2_song"]), int(r["se2_clock"])
            if s1 > 0 and (s1 != prev_se1[0] or c1 < prev_se1[1]):
                rom_se_events.append((1, s1))
            if s2 > 0 and (s2 != prev_se2[0] or c2 < prev_se2[1]):
                rom_se_events.append((2, s2))
            prev_se1 = (s1, c1)
            prev_se2 = (s2, c2)

        port_dir = work / "port"
        port_dir.mkdir(parents=True, exist_ok=True)
        save_path = port_dir / "save.json"
        sb.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
        sb.write(save_path)
        g = Game(save_path=save_path, cwd=port_dir, automatic_repels=False)
        g.wait("control_ready", 400)
        g.step(2)
        seen = g.st()["sfx_total"]
        port_events: list[dict] = []
        for f_idx in range(60):
            btns: list[str] = []
            if 5 <= f_idx < 7:
                btns = ["start"]
            elif 20 <= f_idx < 22 or 32 <= f_idx < 34:
                btns = ["down"]
            elif 44 <= f_idx < 46:
                btns = ["b"]
            g.cmd(cmd="input_frame", buttons=btns)
            ev, seen = _new_sfx(g, seen)
            port_events.extend(ev)

        port_se_ids = [
            e["id"] for e in port_events
            if e.get("started") and e.get("id", 0) > 0
            and e.get("source") not in ("play-bgm", "play-fanfare", "cry", "cry-no-ducking-rs", "bgm-pause", "bgm-resume")
        ]
        rom_se_ids = [sid for (_pl, sid) in rom_se_events]
        require(rom_se_ids == port_se_ids and len(rom_se_ids) == 4,
                f"mGBA vs port SE sequence mismatch: rom={rom_se_events} vs port={port_events}")
        require(all(int(r["bgm_paused"]) == 0 and int(r["bgm_volx"]) == 64 for r in rom_rows),
                "START menu navigation must keep BGM unpaused at volX=64 (256/256)")
    finally:
        _close(g, work, "ab10")


def run_selected(only: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    ARTIFACTS_DIR = artifacts
    ensure_binary()
    wanted = None
    if only:
        wanted = {tok.strip() for tok in only.split(",") if tok.strip()}

    passed = 0
    failed = 0
    for cid, desc, fn in CASES:
        short = cid.split("-", 1)[0]
        if wanted is not None and cid not in wanted and short not in wanted:
            continue
        t0 = time.monotonic()
        try:
            fn()
            dt = time.monotonic() - t0
            print(f"[PASS] {cid} ({dt:.2f}s) — {desc}", flush=True)
            passed += 1
        except Exception as exc:
            dt = time.monotonic() - t0
            print(f"[FAIL] {cid} ({dt:.2f}s) — {exc}", flush=True)
            failed += 1
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--list", action="store_true", help="list all audio bus regression cases")
    ap.add_argument("--only", type=str, default=None, help="comma-separated case IDs or short prefixes (e.g. ab01,ab02)")
    ap.add_argument("--artifacts", type=Path, default=None, help="optional directory for end-of-case screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}\t{desc}")
        return 0

    ensure_binary()
    t0 = time.monotonic()
    passed, failed = run_selected(args.only, args.artifacts)
    total = passed + failed
    print(f"\naudio_bus_regression: {passed}/{total} PASS, {failed} FAIL ({time.monotonic() - t0:.1f}s)", flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
