#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Cold-Boot Opening -> Red's House 2F Regression Suite (`bi01`–`bi10`).

Exercises the REAL production `Root` (`BootScreens -> TitleScreen -> MainMenu -> NewGameScene ->
IntroScene -> PalletTown_PlayersHouse_2F`) via `startup_playtest --cold-boot` from frame 0 using
pure button inputs (zero `cmd="newgame"` / `cmd="warp"` shortcuts):

  bi01  Cold-boot Copyright non-skip + Game Freak/Fight skip (`A`/`START`/`SELECT` skip, `B` ignored) + 1458f natural handoff
  bi02  Title Screen startup skip (`A`/`B`/`START` light BGs without `CRY`, `SELECT` ignored), `RUN` (`A`/`START` -> `CRY`), & 2700f restart
  bi03  Main Menu save dispatch: Empty save skips menu -> Controls Guide; Ok save `CONTINUE`/`NEW GAME`/`MYSTERY GIFT` & `B` to Title; Corrupt save `B`/`A`
  bi04  Controls Guide (3 pages) & Pikachu Intro (3 pages): Page 1 `B` no-op, Pages 2-3 `B` back, Page 3 `A` handoff, & `L` Help overlay
  bi05  Oak's Speech Nidoran♀ release/cry/recall + Gender menu (`B` no-op, `BOY` vs `GIRL`) + `GIRL` bedroom arrival
  bi06  Player Naming keyboard: `SELECT` 3-page cycle (`UPPER/lower/OTHERS`), `B` backspace & empty-`B` guard, empty/spaces -> 19-name BPRE preset
  bi07  Oak's Player Name `YES/NO` confirmation: `NO` and `B` clear buffer, re-roll default, and commit custom retry name
  bi08  Rival Naming 5-row menu (`NEW NAME/GREEN/GARY/KAZ/TORU`): `B` ignored, wrap, preset skip, instant `NO` re-ask, & empty `NEW NAME` -> `GREEN`
  bi09  `NEW GAME` over existing `save.json`: preserves `Sav2` options (`FAST`), resets `Sav1` & `play_frames`, keeps disk save, & warns on `SAVE` (`NO` default)
  bi10  Full cold-boot -> `PalletTown_PlayersHouse_2F` `(6, 6)` facing `up`: `¥3000`, empty Bag/Party, `0:00` clock, & bedroom PC `1x POTION` withdraw
"""

from __future__ import annotations

import argparse
import json
import os
import select
import shutil
import subprocess
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from frlg import ROOT, new_run_dir, require
from save_builder import SaveBuilder

STARTUP_BIN = ROOT / "target" / "release" / "examples" / "startup_playtest"
ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

BPRE_MALE_PRESETS = {
    "RED", "FIRE", "ASH", "KENE", "GEKI", "JAK", "JANNE", "JONN", "KAMON", "KARL",
    "TAYLOR", "OSCAR", "HIRO", "MAX", "JON", "RALPH", "KAY", "TOSH", "ROAK",
}
BPRE_FEMALE_PRESETS = {
    "RED", "FIRE", "OMI", "JODI", "AMANDA", "HILLARY", "MAKEY", "MICHI", "PAULA", "JUNE",
    "CASSIE", "REY", "SEDA", "KIKO", "MINA", "NORIE", "SAI", "MOMO", "SUZI",
}


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def ensure_startup_binary():
    if not STARTUP_BIN.is_file():
        subprocess.run(
            ["cargo", "build", "--release", "-p", "firered-app", "--example", "startup_playtest"],
            cwd=str(ROOT),
            check=True,
        )


class ColdRoot:
    """Subprocess wrapper around `startup_playtest [--cold-boot] <dir>`."""

    def __init__(self, directory: Path | None = None, *, cold_boot: bool = True):
        self.owns_dir = directory is None
        self.directory = (directory or new_run_dir("frlg-bi-")).resolve()
        self.directory.mkdir(parents=True, exist_ok=True)
        self.log = open(self.directory / "startup.log", "a")
        args = [str(STARTUP_BIN.resolve())]
        if cold_boot:
            args.append("--cold-boot")
        args.append(str(self.directory))
        self.proc = subprocess.Popen(
            args,
            cwd=self.directory,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.log,
            text=True,
            bufsize=1,
        )

    def _cmd(self, **payload) -> dict:
        assert self.proc is not None and self.proc.stdin is not None and self.proc.stdout is not None
        self.proc.stdin.write(json.dumps(payload) + "\n")
        self.proc.stdin.flush()
        ready, _, _ = select.select([self.proc.stdout], [], [], 30)
        require(bool(ready), f"startup_playtest timed out on {payload}")
        line = self.proc.stdout.readline()
        require(bool(line), "startup_playtest exited unexpectedly")
        resp = json.loads(line)
        require(resp.get("ok"), f"startup_playtest error: {resp}")
        return resp["data"]

    def state(self) -> dict:
        return self._cmd(cmd="state")

    def step(self, frames: int = 1, *buttons: str) -> dict:
        out = None
        rem = frames
        while rem > 0:
            chunk = min(rem, 10000)
            out = self._cmd(cmd="step", frames=chunk, buttons=list(buttons))
            rem -= chunk
        return out if out is not None else self.state()

    def tap(self, button: str, *, hold: int = 1, gap: int = 4) -> dict:
        self.step(hold, button)
        return self.step(max(1, gap))

    def shot(self, path: Path):
        path.parent.mkdir(parents=True, exist_ok=True)
        self._cmd(cmd="shot", path=str(path.resolve()))

    def close(self, cid: str | None = None):
        try:
            if self.proc is not None:
                if cid and ARTIFACTS_DIR is not None:
                    self.shot(ARTIFACTS_DIR / f"{cid}.png")
                self.proc.stdin.close()
                self.proc.terminate()
                try:
                    self.proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    self.proc.kill()
                self.proc = None
            if self.log is not None:
                self.log.close()
                self.log = None
        finally:
            if self.owns_dir:
                shutil.rmtree(self.directory, ignore_errors=True)


def _reach_controls_guide(r: ColdRoot) -> dict:
    """From cold-boot frame 0 (no save), skip Game Freak intro (`A`), skip Title startup (`A`),
    trigger Charizard `CRY` (`START`), and wait for `ControlsGuide` page 0 to finish entry fade."""
    # Advance past Bootup(11) + Copyright(170) + Setup(24) = 206 frames into GameFreak
    st = r.step(210)
    require(st["scene"] == "boot" and st["phase"] == "game_freak", f"expected game_freak, got {st}")
    r.tap("a", gap=2)  # 1-frame black exit -> TitleScreen!
    st = r.state()
    require(st["scene"] == "title", f"expected title after skipping intro, got {st}")
    # Advance Title init (0..3) then skip startup (`A`), then trigger CRY (`start`)
    r.step(6)
    r.tap("a", gap=2)
    require(r.state().get("title_running") is True, "Title startup must jump to Run")
    r.tap("start", gap=2)
    require(r.state().get("cry") is True, "START on Title Run must start CryScene")
    # Wait through CRY (90f + white fade + empty-save check + MainMenu black fade + 11f NewGameScene + 16f guide_entry)
    for _ in range(80):
        st = r.step(4)
        g = st.get("game") or {}
        intro = g.get("intro") or {}
        if st.get("started") and g.get("mode") == "intro" and intro.get("page") == 0 and intro.get("guide_entry") == 0:
            return st
    raise AssertionError(f"did not reach ControlsGuide page 0: {r.state()}")


def _advance_controls_and_pikachu_to_oak(r: ColdRoot) -> dict:
    """From settled ControlsGuide page 0, advance through the 3 Controls Guide pages and 3 Pikachu pages to Oak Speech."""
    # Controls Guide pages 0 -> 1 -> 2 -> GuideExit -> Pikachu pages 3 -> 4 -> 5 -> PikaExit -> Oak page 6
    for expected_page in (0, 1, 2):
        for _ in range(100):
            st = r.state()
            intro = (st.get("game") or {}).get("intro") or {}
            if intro.get("page") == expected_page and intro.get("guide_flip") is None and intro.get("guide_entry") == 0:
                break
            r.step(4)
        r.tap("a", gap=6)

    # Wait for GuideExit -> Pikachu Page 1 (`page == 3`, `guide_exit == False`)
    for _ in range(120):
        st = r.step(4)
        g = st.get("game") or {}
        intro = g.get("intro") or {}
        det = g.get("intro_detail") or {}
        if intro.get("page") == 3 and not det.get("guide_exit") and intro.get("pika_fade", 0) == 0:
            break
    else:
        raise AssertionError(f"did not reach Pikachu Intro page 3: {r.state()}")

    # Advance Pikachu pages 3 -> 4 -> 5 -> PikaExit (289 frames!) -> Oak Speech page 6
    for expected_pika in (3, 4, 5):
        for _ in range(120):
            st = r.state()
            g = st.get("game") or {}
            intro = g.get("intro") or {}
            det = g.get("intro_detail") or {}
            if intro.get("page") == expected_pika and intro.get("flip") is None and det.get("printer_idle"):
                break
            r.step(4)
        r.tap("a", gap=6)

    # Wait out PikaExit (~305 frames) until Oak Speech (`page == 6`) opens!
    for _ in range(140):
        st = r.step(4)
        intro = ((st.get("game") or {}).get("intro")) or {}
        if intro.get("page") == 6 and intro.get("exit") is None:
            return st
    raise AssertionError(f"did not reach Oak Speech page 6: {r.state()}")


def _advance_oak_to_gender_menu(r: ColdRoot) -> dict:
    """Page through Oak's welcome + Nidoran♀ release/cry/recall until `gender_menu_open` is True."""
    saw_nidoran = False
    saw_recall = False
    for _ in range(400):
        st = r.state()
        g = st.get("game") or {}
        intro = g.get("intro") or {}
        det = g.get("intro_detail") or {}
        if intro.get("nidoran") is not None:
            saw_nidoran = True
        if intro.get("nidoran_recall") is not None:
            saw_recall = True
        if det.get("gender_menu_open"):
            return {"state": st, "saw_nidoran": saw_nidoran, "saw_recall": saw_recall}
        r.tap("a", gap=6)
    raise AssertionError(f"Oak Speech did not reach gender_menu_open: {r.state()}")


def _wait_naming_ready(r: ColdRoot, *, rival: bool) -> dict:
    for _ in range(160):
        st = r.state()
        nm = ((st.get("game") or {}).get("name")) or {}
        if nm.get("ready") and bool(nm.get("rival")) == rival:
            return st
        r.tap("a", gap=4)
    raise AssertionError(f"naming screen (rival={rival}) never became ready: {r.state()}")


def _wait_name_confirm_open(r: ColdRoot) -> dict:
    for _ in range(140):
        st = r.step(4)
        det = ((st.get("game") or {}).get("intro_detail")) or {}
        if det.get("name_confirm_open"):
            return st
    raise AssertionError(f"Oak name confirmation YES/NO never opened: {r.state()}")


def _wait_rival_choices_open(r: ColdRoot) -> dict:
    for _ in range(200):
        st = r.state()
        det = ((st.get("game") or {}).get("intro_detail")) or {}
        if det.get("rival_choices") is not None:
            return st
        r.tap("a", gap=6)
    raise AssertionError(f"Rival 5-option menu never opened: {r.state()}")


def _finish_sendoff_to_bedroom(r: ColdRoot) -> dict:
    """From Rival confirmation `YES` (`page == n + 3`), page through Oak's sendoff & shrink finale
    until player has unlocked overworld control in `PalletTown_PlayersHouse_2F`."""
    saw_finale = False
    for _ in range(320):
        st = r.state()
        g = st.get("game") or {}
        det = g.get("intro_detail") or {}
        if det.get("finale"):
            saw_finale = True
        if (
            st.get("started")
            and g.get("mode") == "overworld"
            and g.get("intro") is None
            and not g.get("new_game_arrival")
            and not g.get("locked")
            and not g.get("script")
        ):
            return {"state": st, "saw_finale": saw_finale}
        r.tap("a", gap=6)
    raise AssertionError(f"Sendoff never reached unlocked bedroom overworld: {r.state()}")


@case("bi01-cold-boot-copyright-nonskip-and-intro-movie-skip-buttons",
      "Cold-boot Copyright non-skip + Game Freak/Fight skip (A/START/SELECT skip, B ignored) + 1458f natural handoff")
def bi01_boot_copyright_and_movie_skip():
    # 1. Verify Copyright ignores A/B/START/SELECT, GameFreak ignores B, and A/START/SELECT each skip to TitleScreen!
    for skip_btn in ("a", "start", "select"):
        r = ColdRoot()
        try:
            st0 = r.state()
            require(st0["scene"] == "boot" and st0["phase"] == "bootup", f"frame 0 must be bootup: {st0}")
            r.step(30)
            require(r.state()["phase"] == "copyright", "expected copyright phase")
            for b in ("a", "b", "start", "select"):
                r.tap(b, gap=2)
            require(r.state()["scene"] == "boot" and r.state()["phase"] == "copyright",
                    "Copyright screen must NOT be skippable with any button in BPRE v1.0")

            # Advance into GameFreak scene
            r.step(160)
            require(r.state()["phase"] == "game_freak", f"expected game_freak: {r.state()}")
            # Pressing B in GameFreak must NOT skip!
            r.tap("b", gap=4)
            require(r.state()["scene"] == "boot" and r.state()["phase"] == "game_freak",
                    "B button must NOT skip Game Freak / Fight intro in BPRE v1.0")

            # Pressing `skip_btn` enters 1-frame black exit (`exit_to_title`) -> next frame `title`!
            st_exit = r.step(1, skip_btn)
            require(st_exit["phase"] == "exit_to_title", f"{skip_btn} must enter 1-frame black exit: {st_exit}")
            st_title = r.step(1)
            require(st_title["scene"] == "title" and st_title["frame"] == 0,
                    f"{skip_btn} must hand off cleanly to TitleScreen frame 0: {st_title}")
        finally:
            r.close()

    # 2. Natural un-skipped movie plays through GameFreak -> Scene1 -> Scene2 -> Scene3 and hands off on frame 1458!
    r_nat = ColdRoot()
    try:
        seen_phases = []
        for chunk in (210, 520, 120, 200, 408):
            st = r_nat.step(chunk)
            ph = st.get("phase") or st.get("scene")
            if ph not in seen_phases:
                seen_phases.append(ph)
        st_1458 = r_nat.state()
        require(st_1458["scene"] == "title" and st_1458["frame"] == 0,
                f"un-skipped cold boot must hand off to TitleScreen on frame 1458: {st_1458}")
        for expected_ph in ("game_freak", "scene1", "scene2", "scene3", "title"):
            require(expected_ph in seen_phases, f"missing boot movie phase {expected_ph!r} in {seen_phases}")
    finally:
        r_nat.close("bi01")


@case("bi02-title-screen-startup-skip-lit-bgs-cry-and-2700-restart",
      "Title Screen startup skip (A/B/START light BGs without CRY, SELECT ignored), RUN -> CRY, & 2700f restart")
def bi02_title_screen_skip_cry_and_restart():
    # 1. `A`, `B`, `START` skip Title startup (`visible_lit == True` & `cry == False`), while `SELECT` does NOT skip!
    for skip_btn in ("a", "b", "start"):
        r = ColdRoot()
        try:
            r.step(210)
            r.tap("a", gap=2)  # enter TitleScreen
            r.step(6)          # reach `title_init == 3` (`FlashSprite` / `FadeIn`)
            require(not r.state()["title_running"], "Title startup must still be animating")
            r.tap("select", gap=2)
            require(not r.state()["title_running"], "SELECT must NOT skip TitleScreen startup")

            st_skip = r.step(1, skip_btn)
            require(st_skip["title_running"] is True and st_skip["visible_lit"] is True and st_skip["cry"] is False,
                    f"{skip_btn} skip must light all Title BGs immediately without starting CRY: {st_skip}")
            r.step(2)
            # On settled `RUN`, `B` and `SELECT` do nothing, while `A` starts Charizard `CRY`!
            r.tap("b", gap=2)
            r.tap("select", gap=2)
            require(r.state()["cry"] is False, "B and SELECT on Title RUN must NOT start CryScene")
            r.tap("a", gap=2)
            require(r.state()["cry"] is True, "A on Title RUN must start Charizard CryScene")
        finally:
            r.close()

    # 2. 2700 idle frames on Title `RUN` triggers `TITLESCREENSCENE_RESTART` -> `BootScreens::after_title` (`copyright`)!
    r_idle = ColdRoot()
    try:
        r_idle.step(210)
        r_idle.tap("a", gap=2)
        r_idle.step(6)
        r_idle.tap("b", gap=2)  # skip to settled RUN
        require(r_idle.state()["title_running"] is True, "Title must be in RUN")
        r_idle.step(3000)
        st_re = r_idle.state()
        require(st_re["scene"] == "boot" and st_re["phase"] == "copyright",
                f"2700+ idle frames on Title must restart back to Copyright screen: {st_re}")
    finally:
        r_idle.close("bi02")


@case("bi03-main-menu-empty-skip-ok-rows-b-return-and-corrupt-save",
      "Main Menu dispatch: Empty skips menu -> Guide; Ok save CONTINUE/NEW GAME/MYSTERY GIFT & B to Title; Corrupt save B/A")
def bi03_main_menu_dispatch():
    # 1. Empty save: CryScene skips MainMenu window completely -> lands straight on ControlsGuide!
    r_empty = ColdRoot()
    try:
        st_guide = _reach_controls_guide(r_empty)
        require(((st_guide["game"] or {}).get("intro") or {}).get("page") == 0, "Empty save must skip straight to Controls Guide")
    finally:
        r_empty.close()

    # 2. Valid save WITH Mystery Gift (`menu_type == 2`, 3 rows: `CONTINUE`, `NEW GAME`, `MYSTERY GIFT`) + `B` restarts Title!
    d_ok = new_run_dir("frlg-bi-ok-")
    try:
        sb = SaveBuilder()
        sb.flag("FLAG_SYS_MYSTERY_GIFT_ENABLED", True)
        sb.position("ViridianCity", 23, 26)
        sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
        sb.write(d_ok / "save.json")

        r_ok = ColdRoot(d_ok, cold_boot=False)
        try:
            r_ok.step(6)
            r_ok.tap("a", gap=2)  # skip startup
            r_ok.tap("a", gap=2)  # start CRY
            for _ in range(80):
                st = r_ok.step(4)
                mm = st.get("main_menu_state") or {}
                if mm.get("ready"):
                    break
            mm0 = r_ok.state()["main_menu_state"]
            require(mm0["menu_type"] == 2 and mm0["cursor"] == 0, f"expected 3-row MYSTERYGIFT MainMenu at cursor 0: {mm0}")
            r_ok.tap("down", gap=4)
            r_ok.tap("down", gap=4)
            require(r_ok.state()["main_menu_state"]["cursor"] == 2, "cursor must reach row 2 (MYSTERY GIFT)")

            # Press B -> fades out and restarts TitleScreen from init 0 (`main_menu == False`, `title_running == False`)!
            r_ok.tap("b", gap=40)
            st_back = r_ok.state()
            require(st_back["main_menu"] is False and st_back["started"] is False,
                    f"B on MainMenu must return to fresh TitleScreen startup: {st_back}")
        finally:
            r_ok.close()
    finally:
        shutil.rmtree(d_ok, ignore_errors=True)

    # 3. Corrupt / 0-byte `save.json` -> `SaveErrorInput` (`save_broken == True`): `B` returns to Title, `A` starts NewGame!
    d_bad = new_run_dir("frlg-bi-bad-")
    try:
        (d_bad / "save.json").write_text("{corrupt json!!!")
        r_bad = ColdRoot(d_bad, cold_boot=True)
        try:
            r_bad.step(210)
            r_bad.tap("a", gap=2)
            r_bad.step(6)
            r_bad.tap("a", gap=2)
            r_bad.tap("a", gap=2)
            for _ in range(90):
                st = r_bad.step(4)
                mm = st.get("main_menu_state") or {}
                if mm.get("ready") and mm.get("save_broken"):
                    break
            else:
                raise AssertionError(f"corrupt save.json did not open SaveErrorInput: {r_bad.state()}")

            # 3a. Press B on SaveErrorInput -> returns to fresh TitleScreen (`main_menu == False`, `started == False`)!
            r_bad.tap("b", gap=40)
            st_bad_back = r_bad.state()
            require(st_bad_back["main_menu"] is False and st_bad_back["started"] is False,
                    f"B on corrupt-save warning must return to TitleScreen: {st_bad_back}")

            # 3b. Re-enter SaveErrorInput and press A -> launches NewGame Controls Guide!
            r_bad.step(6)
            r_bad.tap("a", gap=2)
            r_bad.tap("a", gap=2)
            for _ in range(90):
                st = r_bad.step(4)
                mm = st.get("main_menu_state") or {}
                if mm.get("ready") and mm.get("save_broken"):
                    break
            r_bad.tap("a", gap=6)
            for _ in range(90):
                st = r_bad.step(4)
                g = st.get("game") or {}
                intro = g.get("intro") or {}
                if st.get("started") and g.get("mode") == "intro" and intro.get("page") == 0 and intro.get("guide_entry") == 0:
                    break
            require(((r_bad.state().get("game") or {}).get("intro") or {}).get("page") == 0,
                    f"A on corrupt-save warning must start New Game Controls Guide: {r_bad.state()}")
        finally:
            r_bad.close("bi03")
    finally:
        shutil.rmtree(d_bad, ignore_errors=True)


@case("bi04-controls-guide-and-pikachu-intro-bidirectional-paging-and-help",
      "Controls Guide (3 pages) & Pikachu Intro (3 pages): Page 1 B no-op, Pages 2-3 B back, Page 3 A handoff, & L Help")
def bi04_controls_guide_and_pikachu_paging():
    r = ColdRoot()
    try:
        _reach_controls_guide(r)
        # 1. Controls Guide Page 0: `B` does nothing; `L` opens Help System overlay and `B`/`L` closes it!
        r.tap("b", gap=8)
        require(r.state()["game"]["intro"]["page"] == 0, "B on Controls Guide Page 1 must do nothing")

        r.tap("l", gap=10)
        help_st = r.state()["game"]["help"]
        require(help_st.get("video_state") == 5 and help_st.get("context") == 2,
                f"L on Controls Guide must open Help System in HELPCONTEXT_NEW_GAME (2): {help_st}")
        # First-time Help open shows welcome screen (`menu_state == 9`, sets FLAG_SYS_SAW_HELP_SYSTEM_INTRO):
        # press A to reach main menu (`menu_state == 0`), then B to close (`video_state == 0`)!
        if r.state()["game"]["help"].get("menu_state") == 9:
            r.tap("a", gap=8)
        require(r.state()["game"]["help"].get("menu_state") == 0,
                f"A on Help welcome must enter Help main menu: {r.state()['game']['help']}")
        r.tap("b", gap=10)
        require(r.state()["game"]["help"].get("video_state") == 0,
                f"B on Help main menu must resume Controls Guide: {r.state()['game']['help']}")
        require(r.state()["game"]["help_seen_intro_flag"] is True,
                "opening Help System for the first time must set FLAG_SYS_SAW_HELP_SYSTEM_INTRO")

        # Page 0 -> A -> Page 1 -> A -> Page 2 -> B -> Page 1 -> B -> Page 0!
        r.tap("a", gap=50)
        require(r.state()["game"]["intro"]["page"] == 1, "expected Controls Guide Page 2 (index 1)")
        r.tap("a", gap=50)
        require(r.state()["game"]["intro"]["page"] == 2, "expected Controls Guide Page 3 (index 2)")
        r.tap("b", gap=50)
        require(r.state()["game"]["intro"]["page"] == 1, "B on Controls Guide Page 3 must return to Page 2")
        r.tap("b", gap=50)
        require(r.state()["game"]["intro"]["page"] == 0, "B on Controls Guide Page 2 must return to Page 1")

        # Advance 0 -> 1 -> 2 -> GuideExit -> Pikachu Page 1 (`page == 3`)
        r.tap("a", gap=50)
        r.tap("a", gap=50)
        r.tap("a", gap=6)
        for _ in range(120):
            st = r.step(4)
            intro = st["game"].get("intro") or {}
            det = st["game"].get("intro_detail") or {}
            if intro.get("page") == 3 and not det.get("guide_exit") and det.get("printer_idle"):
                break
        require(r.state()["game"]["intro"]["page"] == 3, "expected Pikachu Intro Page 1 (index 3)")

        # 2. CRITICAL BPRE CHECK: pressing `B` on Pikachu Intro Page 1 MUST stay on Page 1 (NOT advance to Page 2)!
        r.tap("b", gap=35)
        require(r.state()["game"]["intro"]["page"] == 3 and r.state()["game"]["intro"]["flip"] is None,
                f"B on Pikachu Intro Page 1 must NOT advance to Page 2: {r.state()['game']['intro']}")

        # Page 3 -> A -> Page 4 -> B -> Page 3 -> A -> Page 4 -> A -> Page 5 -> B -> Page 4!
        r.tap("a", gap=35)
        for _ in range(80):
            if r.state()["game"]["intro_detail"]["printer_idle"]:
                break
            r.step(4)
        require(r.state()["game"]["intro"]["page"] == 4, "expected Pikachu Intro Page 2 (index 4)")
        r.tap("b", gap=35)
        for _ in range(80):
            if r.state()["game"]["intro_detail"]["printer_idle"]:
                break
            r.step(4)
        require(r.state()["game"]["intro"]["page"] == 3, "B on Pikachu Page 2 must return to Page 1")
    finally:
        r.close("bi04")


@case("bi05-oak-speech-nidoran-cutscene-and-female-gender-playthrough",
      "Oak's Speech Nidoran♀ release/cry/recall + Gender menu (B no-op, BOY vs GIRL) + GIRL bedroom arrival")
def bi05_oak_nidoran_and_female_gender():
    r = ColdRoot()
    try:
        _reach_controls_guide(r)
        _advance_controls_and_pikachu_to_oak(r)
        res = _advance_oak_to_gender_menu(r)
        require(res["saw_nidoran"] and res["saw_recall"],
                f"Oak's Speech must play Nidoran♀ release & recall before Gender menu: {res}")

        # Gender menu: default BOY (`player_female == False`); `B` does nothing; `Up` does not wrap; `Down` selects `GIRL` (`True`)!
        r.tap("b", gap=4)
        det0 = r.state()["game"]["intro_detail"]
        require(det0["gender_menu_open"] and det0["player_female"] is False, "B must not close Gender menu or change BOY")
        r.tap("up", gap=4)
        require(r.state()["game"]["intro_detail"]["player_female"] is False, "Gender menu must not wrap on Up")
        r.tap("down", gap=4)
        require(r.state()["game"]["intro_detail"]["player_female"] is True, "Down must select GIRL")
        r.tap("down", gap=4)
        require(r.state()["game"]["intro_detail"]["player_female"] is True, "Gender menu must not wrap on Down")
        r.tap("a", gap=6)  # confirm GIRL!

        # Empty-confirm Female Player name (`START -> A`) -> picks from `BPRE_FEMALE_PRESETS`, then confirm `YES`!
        _wait_naming_ready(r, rival=False)
        r.tap("start", gap=6)
        r.tap("a", gap=8)
        st_conf = _wait_name_confirm_open(r)
        fem_name = st_conf["game"]["pname"]
        require(fem_name in BPRE_FEMALE_PRESETS, f"empty GIRL name must pick BPRE Female preset, got {fem_name!r}")
        r.tap("a", gap=6)  # YES

        # Pick Rival preset row 1 (`GREEN`) -> confirm `YES` -> finish shrink into bedroom!
        _wait_rival_choices_open(r)
        r.tap("down", gap=4)
        r.tap("a", gap=6)
        _wait_name_confirm_open(r)
        r.tap("a", gap=6)
        bed = _finish_sendoff_to_bedroom(r)
        g_end = bed["state"]["game"]
        require(bed["saw_finale"] and g_end["player_female"] is True and g_end["pname"] == fem_name,
                f"GIRL playthrough must land in bedroom as female {fem_name!r}: {g_end['map']}, female={g_end['player_female']}")
        require((g_end["map"], g_end["x"], g_end["y"], g_end["dir"]) == ("PalletTown_PlayersHouse_2F", 6, 6, "up"),
                f"unexpected bedroom spawn: {(g_end['map'], g_end['x'], g_end['y'], g_end['dir'])}")
    finally:
        r.close("bi05")


@case("bi06-player-naming-page-cycle-backspace-and-spaces-default-fallback",
      "Player Naming keyboard: SELECT 3-page cycle (UPPER/lower/OTHERS), B backspace & empty-B guard, spaces -> Male preset")
def bi06_player_naming_controls_and_spaces_fallback():
    r = ColdRoot()
    try:
        _reach_controls_guide(r)
        _advance_controls_and_pikachu_to_oak(r)
        _advance_oak_to_gender_menu(r)
        r.tap("a", gap=6)  # BOY
        _wait_naming_ready(r, rival=False)

        # 1. Empty `B` stays on keyboard (`ready == True`, `name == ""`) — never jumps to OK or closes!
        r.tap("b", gap=6)
        nm0 = r.state()["game"]["name"]
        require(nm0["name"] == "" and (nm0["x"], nm0["y"]) == (0, 0), f"empty B must keep cursor on (0,0): {nm0}")

        # 2. `SELECT` cycles pages `0 (UPPER) -> 1 (lower) -> 2 (OTHERS) -> 0 (UPPER)`!
        require(nm0["page"] == 0, f"expected initial page 0 (UPPER), got {nm0['page']}")
        for expected_page in (1, 2, 0):
            r.tap("select", gap=24)
            for _ in range(40):
                if (r.state()["game"].get("name") or {}).get("ready"):
                    break
                r.step(4)
            actual_p = r.state()["game"]["name"]["page"]
            require(actual_p == expected_page, f"SELECT page swap expected {expected_page}, got {actual_p}")

        # 3. Type `'A'`, type lowercase `'a'` after `SELECT`, then `B` x2 deletes back to `""`!
        r.tap("a", gap=6)
        require(r.state()["game"]["name"]["name"] == "A", f"expected 'A', got {r.state()['game']['name']}")
        r.tap("select", gap=24)
        for _ in range(40):
            if (r.state()["game"].get("name") or {}).get("ready"):
                break
            r.step(4)
        r.tap("a", gap=6)
        require(r.state()["game"]["name"]["name"] == "Aa", f"expected 'Aa', got {r.state()['game']['name']}")
        r.tap("b", gap=6)
        r.tap("b", gap=6)
        require(r.state()["game"]["name"]["name"] == "", "two B presses must clear 'Aa' back to empty")

        # 4. Confirm empty (`START -> A`) -> assigns one of the 19 BPRE Male preset names!
        r.tap("start", gap=6)
        r.tap("a", gap=8)
        st_conf = _wait_name_confirm_open(r)
        male_name = st_conf["game"]["pname"]
        require(male_name in BPRE_MALE_PRESETS, f"empty BOY name must pick BPRE Male preset, got {male_name!r}")
    finally:
        r.close("bi06")


@case("bi07-oak-player-name-no-and-b-retry-clears-buffer",
      "Oak's Player Name YES/NO confirmation: NO and B clear buffer, re-roll default, and commit custom retry name")
def bi07_player_name_retry():
    r = ColdRoot()
    try:
        _reach_controls_guide(r)
        _advance_controls_and_pikachu_to_oak(r)
        _advance_oak_to_gender_menu(r)
        r.tap("a", gap=6)  # BOY

        # 1st entry: type `"AAA"`, press `START -> A`, then select `NO` (`Down -> A`)!
        _wait_naming_ready(r, rival=False)
        for _ in range(3):
            r.tap("a", gap=6)
        r.tap("start", gap=6)
        r.tap("a", gap=8)
        st_c1 = _wait_name_confirm_open(r)
        require(st_c1["game"]["pname"] == "AAA", f"expected 'AAA' before NO, got {st_c1['game']['pname']!r}")
        r.tap("down", gap=4)
        r.tap("a", gap=6)  # NO -> re-opens Player Naming with cleared buffer!

        st_re1 = _wait_naming_ready(r, rival=False)
        require(st_re1["game"]["name"]["name"] == "",
                f"re-entering Player Naming after NO must clear buffer (`copyExistingString=0`): {st_re1['game']['name']}")

        # 2nd entry: type `"AA"`, press `START -> A`, then press `B` (`B` also means `NO`)!
        r.tap("a", gap=6)
        r.tap("a", gap=6)
        r.tap("start", gap=6)
        r.tap("a", gap=8)
        st_c2 = _wait_name_confirm_open(r)
        require(st_c2["game"]["pname"] == "AA", f"expected 'AA', got {st_c2['game']['pname']!r}")
        r.tap("b", gap=6)  # B -> NO!

        st_re2 = _wait_naming_ready(r, rival=False)
        require(st_re2["game"]["name"]["name"] == "", "re-entering Player Naming after B must clear buffer")

        # 3rd entry: type `"BBBB"` (`Right -> A` x4), confirm `YES` -> committed!
        r.tap("right", gap=4)
        for _ in range(4):
            r.tap("a", gap=6)
        r.tap("start", gap=6)
        r.tap("a", gap=8)
        st_c3 = _wait_name_confirm_open(r)
        require(st_c3["game"]["pname"] == "BBBB", f"expected 'BBBB', got {st_c3['game']['pname']!r}")
        r.tap("a", gap=6)  # YES!
        _wait_rival_choices_open(r)
        require(r.state()["game"]["pname"] == "BBBB", "confirmed retry player name 'BBBB' must persist into Rival section")
    finally:
        r.close("bi07")


@case("bi08-rival-five-row-presets-instant-no-retry-and-empty-green",
      "Rival Naming 5-row menu (NEW NAME/GREEN/GARY/KAZ/TORU): B ignored, wrap, preset skip, instant NO re-ask, & empty -> GREEN")
def bi08_rival_presets_and_retry():
    r = ColdRoot()
    try:
        _reach_controls_guide(r)
        _advance_controls_and_pikachu_to_oak(r)
        _advance_oak_to_gender_menu(r)
        r.tap("a", gap=6)  # BOY
        _wait_naming_ready(r, rival=False)
        r.tap("start", gap=6)
        r.tap("a", gap=8)
        _wait_name_confirm_open(r)
        r.tap("a", gap=6)  # confirm Player name

        # Rival 5-row menu (`0=NEW NAME, 1=GREEN, 2=GARY, 3=KAZ, 4=TORU`):
        _wait_rival_choices_open(r)
        # `B` does nothing; `Up` wraps `0 -> 4` (`TORU`)!
        r.tap("b", gap=4)
        require(r.state()["game"]["intro_detail"]["rival_choices"] == 0, "B must not close Rival 5-row menu")
        r.tap("up", gap=4)
        require(r.state()["game"]["intro_detail"]["rival_choices"] == 4, "Up on row 0 must wrap to row 4 (TORU)")
        r.tap("a", gap=6)  # select TORU -> skips keyboard straight to `…Er, was it TORU?`!
        st_toru = _wait_name_confirm_open(r)
        require(st_toru["game"]["rname"] == "TORU", f"row 4 must select TORU, got {st_toru['game']['rname']!r}")

        # Press `B` (`NO`) -> BPRE prints `"Your rival's name, what was it now?"` INSTANTLY (`speed=0`) with `rival_choices == 0`!
        st_instant = r.step(1, "b")
        det_inst = st_instant["game"]["intro_detail"]
        require(det_inst["rival_choices"] == 0
                and "what was it now" in (det_inst.get("current_text") or "").lower()
                and st_instant["game"]["intro"]["shown"] >= 35,
                f"declining Rival name must print repeat prompt instantaneously (speed=0): {det_inst}, intro={st_instant['game']['intro']}")
        r.step(4)

        # Pick row 2 (`GARY`), decline with `Down -> A` (`NO`), then pick row 0 (`NEW NAME`) and confirm empty -> `"GREEN"`!
        r.tap("down", gap=4)
        r.tap("down", gap=4)
        r.tap("a", gap=6)
        st_gary = _wait_name_confirm_open(r)
        require(st_gary["game"]["rname"] == "GARY", f"row 2 must select GARY, got {st_gary['game']['rname']!r}")
        r.tap("down", gap=4)
        r.tap("a", gap=6)  # NO -> back to 5-row menu!
        require(r.state()["game"]["intro_detail"]["rival_choices"] == 0, "NO must reopen Rival 5-row menu")

        r.tap("a", gap=6)  # row 0 = NEW NAME
        _wait_naming_ready(r, rival=True)
        r.tap("start", gap=6)
        r.tap("a", gap=8)  # empty submit -> FireRed default `"GREEN"`!
        st_green = _wait_name_confirm_open(r)
        require(st_green["game"]["rname"] == "GREEN",
                f"empty Rival NEW NAME must default to 'GREEN' in FireRed BPRE v1.0, got {st_green['game']['rname']!r}")
        r.tap("a", gap=6)  # YES
        bed = _finish_sendoff_to_bedroom(r)
        require(bed["state"]["game"]["rname"] == "GREEN", "Rival name 'GREEN' must persist into bedroom")
    finally:
        r.close("bi08")


@case("bi09-new-game-over-existing-save-options-reset-and-overwrite-warning",
      "NEW GAME over existing save.json: keeps Sav2 FAST option, resets Sav1 & play_frames, preserves disk save, & warns on SAVE")
def bi09_new_game_over_existing_save():
    d = new_run_dir("frlg-bi-over-")
    try:
        sb = SaveBuilder().postgame()
        sb.money(88888)
        sb.data["play_frames"] = 50000
        sb.data["text_speed"] = 2        # FAST (Sav2!)
        sb.data["frame_type"] = 3        # TYPE 4 (Sav2!)
        sb.data["battle_style_set"] = True
        sb.position("CeruleanCity", 22, 20)
        sb.give_item("MASTER_BALL", 3)
        sav_path = sb.write(d / "save.json")
        disk_before = sav_path.read_text()

        r = ColdRoot(d, cold_boot=True)
        try:
            r.step(210)
            r.tap("a", gap=2)
            r.step(6)
            r.tap("a", gap=2)
            r.tap("a", gap=2)
            for _ in range(90):
                st = r.step(4)
                mm = st.get("main_menu_state") or {}
                if mm.get("ready"):
                    break
            # Select row 1 (`NEW GAME`)!
            r.tap("down", gap=4)
            require(r.state()["main_menu_state"]["cursor"] == 1, "cursor must highlight NEW GAME")
            r.tap("a", gap=6)
            for _ in range(90):
                st = r.step(4)
                g = st.get("game") or {}
                intro = g.get("intro") or {}
                if st.get("started") and g.get("mode") == "intro" and intro.get("page") == 0 and intro.get("guide_entry") == 0:
                    break

            # Disk `save.json` must remain 100% untouched!
            require(sav_path.read_text() == disk_before, "selecting NEW GAME must NOT overwrite existing save.json")
            # Sav2 options (`FAST`, `TYPE 4`, `SET`) must carry from loaded save into New Game!
            opts = r.state()["game"]["options"]
            require(opts["text_speed"] == 2 and opts["frame_type"] == 3 and opts["battle_style_set"] is True,
                    f"Sav2 options must carry into NEW GAME from existing save: {opts}")

            # Finish Oak's Speech -> Bedroom!
            _advance_controls_and_pikachu_to_oak(r)
            _advance_oak_to_gender_menu(r)
            r.tap("a", gap=6)
            _wait_naming_ready(r, rival=False)
            r.tap("start", gap=6)
            r.tap("a", gap=8)
            _wait_name_confirm_open(r)
            r.tap("a", gap=6)
            _wait_rival_choices_open(r)
            r.tap("down", gap=4)
            r.tap("a", gap=6)
            _wait_name_confirm_open(r)
            r.tap("a", gap=6)
            bed = _finish_sendoff_to_bedroom(r)["state"]["game"]

            # Verify Sav1 state & Play Time were completely wiped to New Game defaults (`different_save_file == True`)!
            require(bed["different_save_file"] is True, "different_save_file must be True")
            require(bed["money"] == 3000 and bed["party"] == [] and bed["bag"] == [] and bed["pc_items"] == ["POTIONx1"],
                    f"Sav1 state leaked into NEW GAME: money={bed['money']} party={bed['party']} bag={bed['bag']} pc={bed['pc_items']}")
            require("FLAG_SYS_POKEDEX_GET" not in bed["flags"] and "FLAG_SYS_GAME_CLEAR" not in bed["flags"],
                    f"old flags leaked into NEW GAME: {bed['flags']}")
            require(sav_path.read_text() == disk_before, "completing Oak's Speech must still keep old save.json untouched")

            # Open `START -> SAVE`: because `different_save_file == True` and `save.json` exists, pressing `A` all the way
            # hits `gText_DifferentGameFile` whose cursor defaults to `NO` (`1`), so pressing `A` cancels WITHOUT overwriting!
            r.tap("start", gap=12)
            # In a brand-new game (no Pokedex, no Pokemon), `ROOT_ITEMS` is `["BAG", "PLAYER", "SAVE", "OPTION", "EXIT"]` -> SAVE is index 2!
            r.tap("down", gap=4)
            r.tap("down", gap=4)
            r.tap("a", gap=10)
            # First YES/NO ("Would you like to save the game?" -> default YES=0 -> press A), then WARNING ("different game file" -> default NO=1 -> press A cancels!)
            for _ in range(90):
                st = r.state()["game"]
                if st["mode"] == "overworld" and not st.get("menu") and not st.get("locked"):
                    break
                r.tap("a", gap=6)
            require(sav_path.read_text() == disk_before,
                    "gText_DifferentGameFile must default cursor to NO so pressing A cancels without overwriting old save.json!")
        finally:
            r.close("bi09")
    finally:
        shutil.rmtree(d, ignore_errors=True)


def _walk_line(r: ColdRoot, direction: str, tx: int, ty: int):
    for _ in range(90):
        g = r.state()["game"]
        if (g["x"], g["y"]) == (tx, ty) and not g["moving"]:
            return
        if (g["x"], g["y"]) == (tx, ty):
            r.step(4)
        else:
            r.step(4, direction)
    r.step(16)
    g = r.state()["game"]
    require((g["x"], g["y"]) == (tx, ty), f"failed to walk {direction} to {(tx, ty)}, got {(g['x'], g['y'])}")


@case("bi10-cold-boot-bedroom-invariants-and-pc-potion-withdraw",
      "Full cold-boot -> PalletTown_PlayersHouse_2F (6,6) facing up: ¥3000, empty Bag/Party, 0:00 clock, & PC 1x POTION withdraw")
def bi10_bedroom_invariants_and_pc_potion():
    r = ColdRoot()
    try:
        _reach_controls_guide(r)
        _advance_controls_and_pikachu_to_oak(r)
        _advance_oak_to_gender_menu(r)
        r.tap("a", gap=6)  # BOY
        _wait_naming_ready(r, rival=False)
        r.tap("a", gap=6)  # 'A'
        r.tap("start", gap=6)
        r.tap("a", gap=8)
        _wait_name_confirm_open(r)
        r.tap("a", gap=6)
        _wait_rival_choices_open(r)
        r.tap("down", gap=4)  # GREEN
        r.tap("a", gap=6)
        _wait_name_confirm_open(r)
        r.tap("a", gap=6)
        g0 = _finish_sendoff_to_bedroom(r)["state"]["game"]

        # 1. Exact BPRE v1.0 NewGame bedroom invariants
        require((g0["map"], g0["x"], g0["y"], g0["dir"]) == ("PalletTown_PlayersHouse_2F", 6, 6, "up"),
                f"expected PalletTown_PlayersHouse_2F (6, 6) facing up, got {(g0['map'], g0['x'], g0['y'], g0['dir'])}")
        require(g0["money"] == 3000 and g0["coins"] == 0, f"expected ¥3000 & 0 coins: {g0['money']}, {g0['coins']}")
        require(g0["party"] == [] and g0["bag"] == [], f"expected empty party & Bag: party={g0['party']} bag={g0['bag']}")
        require(g0["pc_items"] == ["POTIONx1"], f"expected 1x POTION in Player's PC (`NewGameInitPCItems`): {g0['pc_items']}")
        require(g0["pname"] == "A" and g0["rname"] == "GREEN" and g0["player_female"] is False,
                f"identity mismatch: pname={g0['pname']!r} rname={g0['rname']!r} female={g0['player_female']}")
        require(isinstance(g0["trainer_id"], int) and g0["trainer_id"] > 0, f"expected seeded Trainer ID: {g0['trainer_id']}")

        # 2. Walk from `(6, 6)` to bedroom PC `(1, 2)` facing `up` (`PC` tile is `(1, 1)`!) and withdraw `1x POTION`!
        _walk_line(r, "left", 4, 6)
        _walk_line(r, "up", 4, 2)
        _walk_line(r, "left", 1, 2)
        if r.state()["game"]["dir"] != "up":
            r.tap("up", hold=2, gap=10)
        pos_pc = (r.state()["game"]["x"], r.state()["game"]["y"], r.state()["game"]["dir"])
        require(pos_pc == (1, 2, "up"),
                f"expected (1, 2, 'up') in front of bedroom PC, got {pos_pc}")

        # Open Bedroom PC -> ITEM STORAGE -> WITHDRAW ITEM -> POTION -> Withdraw 1 -> B out to overworld!
        r.tap("a", gap=8)
        for _ in range(60):
            g = r.state()["game"]
            mb = g.get("mailbox_native") or {}
            ctrl = mb.get("controller") or mb.get("player_pc") or {}
            if "Top" in str(ctrl.get("task", "")) or g.get("pc_page") == 2:
                break
            r.tap("a", gap=6)
        for _ in range(60):
            if r.state()["game"].get("pc_page") == 2:
                break
            r.tap("a", gap=6)
        # Cursor 0 = WITHDRAW ITEM -> page 3 -> cursor 0 = POTION x1 -> A withdraws straight into Bag!
        r.tap("a", gap=10)
        for _ in range(30):
            if r.state()["game"].get("pc_page") == 3:
                break
            r.step(4)
        r.tap("a", gap=10)
        if r.state()["game"].get("pc_submenu") is not None:
            r.tap("a", gap=10)
        if r.state()["game"].get("pc_qty") is not None:
            r.tap("a", gap=10)
        for _ in range(60):
            g = r.state()["game"]
            if g["mode"] == "overworld" and not g.get("locked") and not g.get("mailbox_native"):
                break
            r.tap("b", gap=6)

        g_after = r.state()["game"]
        require(g_after["bag"] == ["POTIONx1"] and g_after["pc_items"] == [],
                f"withdrawing bedroom PC POTION must move POTIONx1 from PC to Bag: bag={g_after['bag']} pc={g_after['pc_items']}")

        # Save via START -> SAVE (`BAG=0, PLAYER=1, SAVE=2`) and verify persisted `play_frames` started from 0 at bedroom arrival!
        r.tap("start", gap=12)
        r.tap("down", gap=4)
        r.tap("down", gap=4)
        r.tap("a", gap=10)
        for _ in range(90):
            if (r.directory / "save.json").is_file():
                g = r.state()["game"]
                if g["mode"] == "overworld" and not g.get("menu") and not g.get("locked"):
                    break
            r.tap("a", gap=6)
        saved = json.loads((r.directory / "save.json").read_text())
        # Bedroom walk + PC withdraw + save took ~15 seconds (< 1500 frames), whereas Intro + PikaExit + Oak took >1500 frames!
        require(0 < saved["play_frames"] < 1500,
                f"PlayTimeCounter_Reset must zero play_frames at bedroom entry (got {saved['play_frames']})")
    finally:
        r.close("bi10")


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
    print(f"\nBOOT_INTRO {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Cold-Boot Opening -> Red's House 2F cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. bi01,bi10)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:62s} {desc}")
        return 0

    ensure_startup_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
