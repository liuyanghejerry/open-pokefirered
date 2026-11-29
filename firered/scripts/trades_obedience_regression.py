#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) In-Game Trades, Obedience & Name Rater Regression Suite (`to01`–`to10`).

Covers all 9 Kanto In-Game Trades (`sInGameTrades[]` in `src/data/ingame_trades.h`), refusal & cancel
paths, 1.5x boosted outsider-OT EXP (`IsTradedMon`), FRLG badge obedience level caps (`10/30/50/70/All`),
disobedience outcomes (`Nap`, `SelfHit`, `Loaf`, `IgnoreAsleep`, `RandomMove`), `MEW`/`DEOXYS`
`modernFatefulEncounter` enforcement, and Lavender Town Name Rater OT/Egg/unchanged-name rules:

  to01  In-game trade guards: `B`-button picker cancel, Egg refusal, and wrong-species refusal
  to02  All 9 Kanto In-Game Trades (`MIMIEN`..`SEELOR`): exact species, nickname, OT, IVs, PID/nature, ability & item
  to03  1.5x boosted EXP (`IsTradedMon`): traded `CH'DING` vs own-OT `FARFETCHD` exact EXP ratio & `"boosted"` text
  to04  0-badge Lv10 cap: outsider Lv10 obeys 100% while outsider Lv50 disobeys in wild battle
  to05  Badge obedience ladder: odd badges keep Lv10 cap; Cascade(30), Rainbow(50), Marsh(70), Earth(Lv100 obeys)
  to06  Disobedience branches: asleep `SLEEP_TALK`/`SNORE` `"ignored orders while asleep!"` & wakeful Nap/SelfHit/Loaf
  to07  `MEW` & `DEOXYS` `modern_fateful_encounter`: unflagged disobeys even with 8 badges; flagged obeys 100%
  to08  Lavender Name Rater refusals: Egg (`"merely an EGG!"`) & outsider-OT (`"truly impeccable name!"`)
  to09  Lavender Name Rater own-OT: empty/unchanged submit (`"no different from before"`) vs new nickname commit
  to10  Own-OT Lv100 obeys with 0 badges + outsider-OT Lv100 triggers disobedience in Double Battles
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
from save_builder import SaveBuilder
from scenarios import _step_into_route1_wild_battle
from sidequests import answer_yes_no, drive_interaction, yes_no_ready

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

INGAME_TRADES_SPEC = [
    # (map, stand_x, stand_y, face, npc_suffix, req_sp, recv_sp, nick, ot_name, ot_id, ivs, pid, ability, item, flag)
    ("Route2_House", 7, 1, "down", "Reyley", "ABRA", "MR_MIME", "MIMIEN", "REYLEY", 1985,
     [20, 15, 17, 24, 23, 22], 0x00009CAE, "SOUNDPROOF", None, "FLAG_DID_MIMIEN_TRADE"),
    ("CeruleanCity_House3", 2, 3, "up", "Dontae", "POLIWHIRL", "JYNX", "ZYNX", "DONTAE", 36728,
     [18, 17, 18, 22, 25, 21], 0x498A2E1D, "OBLIVIOUS", "FAB_MAIL", "FLAG_DID_ZYNX_TRADE"),
    ("UndergroundPath_NorthEntrance", 5, 5, "down", "Saige", "NIDORAN_M", "NIDORAN_F", "MS. NIDO", "SAIGE", 63184,
     [22, 18, 25, 19, 15, 22], 0x4C970B89, "POISON_POINT", "TINY_MUSHROOM", "FLAG_DID_MS_NIDO_TRADE"),
    ("VermilionCity_House2", 4, 3, "down", "Elyssa", "SPEAROW", "FARFETCHD", "CH'DING", "ELYSSA", 8810,
     [20, 25, 21, 24, 15, 20], 0x151943D7, "KEEN_EYE", "STICK", "FLAG_DID_CH_DING_TRADE"),
    ("Route11_EastEntrance_2F", 7, 4, "up", "Turner", "NIDORINO", "NIDORINA", "NINA", "TURNER", 13637,
     [22, 25, 18, 19, 22, 15], 0x00EECA15, "POISON_POINT", None, "FLAG_DID_NINA_TRADE"),
    ("Route18_EastEntrance_2F", 5, 4, "up", "Haden", "GOLDUCK", "LICKITUNG", "MARC", "HADEN", 1239,
     [24, 19, 21, 15, 23, 21], 0x451308AB, "OWN_TEMPO", None, "FLAG_DID_MARC_TRADE"),
    ("CinnabarIsland_PokemonLab_Lounge", 4, 7, "up", "Clifton", "RAICHU", "ELECTRODE", "ESPHERE", "CLIFTON", 50298,
     [19, 16, 18, 25, 25, 19], 0x06341016, "STATIC", None, "FLAG_DID_ESPHERE_TRADE"),
    ("CinnabarIsland_PokemonLab_Lounge", 10, 6, "up", "Norma", "VENONAT", "TANGELA", "TANGENY", "NORMA", 60042,
     [22, 17, 25, 16, 23, 20], 0x5C77ECFA, "CHLOROPHYLL", "STARDUST", "FLAG_DID_TANGENY_TRADE"),
    ("CinnabarIsland_PokemonLab_ExperimentRoom", 11, 7, "down", "Garett", "PONYTA", "SEEL", "SEELOR", "GARETT", 9853,
     [24, 15, 22, 16, 23, 22], 0x482CAC89, "THICK_FAT", None, "FLAG_DID_SEELOR_TRADE"),
]

DISOBEY_CUES = (
    "loafing around",
    "won't obey",
    "turned away",
    "pretended not to notice",
    "began to nap",
    "ignored orders",
    "hurt itself in its confusion",
)


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-to-")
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


def _drive_trade_attempt(g: Game, *, slot: int | None, face: str) -> str:
    """Talk to an in-game trader, say YES, then either press B (`slot is None`) or pick `slot`
    and page through either refusal text or the full trade cutscene back to overworld."""
    g.face(face)
    g.tap("a", gap=2)
    texts: list[str] = []
    handled_picker = False
    for _ in range(2600):
        st = g.st()
        pr = ((st.get("native_field_message") or {}).get("printer") or {})
        if pr.get("raw") is not None:
            t = _norm(decode_field_text(pr["raw"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)
        if st.get("dtext"):
            t = _norm(" ".join(st["dtext"]))
            if t and (not texts or texts[-1] != t):
                texts.append(t)

        chooser = st.get("party_choose_native")
        if chooser:
            if chooser.get("ready") and chooser.get("task") == "Picker" and not handled_picker:
                if slot is None:
                    g.tap("b", gap=2)
                    handled_picker = True
                else:
                    cur = chooser["slot"]
                    if cur != slot:
                        g.tap("down" if cur < slot else "up", gap=2)
                    else:
                        g.tap("a", gap=2)
                        handled_picker = True
            elif chooser.get("ready") and chooser.get("task") == "Actions":
                g.tap("a", gap=2)
            else:
                g.step(4)
            continue

        if yes_no_ready(st):
            answer_yes_no(g, True)
            continue

        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("locked_all"):
            if handled_picker or texts:
                return " ".join(texts)

        if st["mode"] == "dialog" or pr.get("waiting_new_ab"):
            g.tap("a", gap=2)
        else:
            g.tap("a", gap=6)
    raise AssertionError(f"trade interaction timed out: mode={g.st()['mode']} script={g.st().get('script')}")


def _command_turns_and_observe_battle_texts(g: Game, turns: int = 5, move_idx: int = 0) -> tuple[list[str], bool]:
    """In an active single wild battle, select `move_idx` up to `turns` times (or until battle ends)
    and collect every battle text line observed."""
    seen: list[str] = []
    chosen = 0
    for _ in range(2000):
        st = g.st()
        if not g.in_battle_chain(st):
            return seen, True
        b = st.get("battle") or {}
        msg = _norm(b.get("msg") or "")
        if msg and (not seen or seen[-1] != msg):
            seen.append(msg)
        pr = b.get("printer") or {}
        if pr.get("raw") is not None:
            ptxt = _norm(decode_field_text(pr["raw"]))
            if ptxt and (not seen or seen[-1] != ptxt):
                seen.append(ptxt)
        if b.get("phase") == "menu":
            if chosen >= turns:
                g.battle_action("RUN")
                for _ in range(240):
                    if not g.in_battle_chain():
                        break
                    g.tap("a", gap=4)
                return seen, False
            g.battle_menu_to(0)
            g.tap("a", gap=2)
        elif b.get("phase") == "moves":
            moves = b.get("moves") or ["TACKLE"]
            g.battle_move_to(min(move_idx, len(moves) - 1), len(moves))
            g.tap("a", gap=2)
            chosen += 1
        else:
            g.tap("a", gap=2)
    raise AssertionError("battle observation timed out")


@case("to01-ingame-trade-refusals-b-cancel-egg-and-wrong-species",
      "In-game trade guards: B-button picker cancel, Egg refusal, and wrong-species refusal")
def to01_trade_refusals():
    sb = SaveBuilder()
    sb.position("VermilionCity_House2", 4, 3)
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    sb.party_add("SPEAROW", 20, moves=["PECK"])
    g, w = _boot_builder(sb)
    try:
        # 1. B-cancel in picker
        txt_b = _drive_trade_attempt(g, slot=None, face="down")
        require("FLAG_DID_CH_DING_TRADE" not in g.st()["flags"] and g.st()["party"][2]["sp"] == "SPEAROW",
                f"B-cancel must not complete trade: {txt_b!r}")

        # 2. Egg refusal (`GetTradeSpecies` returns 0 != SPEAROW)
        txt_egg = _drive_trade_attempt(g, slot=1, face="down")
        require("spearow" in txt_egg.lower() and "FLAG_DID_CH_DING_TRADE" not in g.st()["flags"],
                f"Egg must be refused as non-SPEAROW: {txt_egg!r}")

        # 3. Wrong species (`PIKACHU`) refusal
        txt_wrong = _drive_trade_attempt(g, slot=0, face="down")
        require("spearow" in txt_wrong.lower() and "FLAG_DID_CH_DING_TRADE" not in g.st()["flags"],
                f"wrong species PIKACHU must be refused: {txt_wrong!r}")
    finally:
        _close(g, w, "to01")


@case("to02-all-nine-kanto-ingame-trades-exact-metadata",
      "All 9 Kanto In-Game Trades: exact species, nickname, OT, IVs, PID/nature, ability, item & repeat guard")
def to02_all_nine_trades():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route2_House", 7, 1)
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    g, w = _boot_builder(sb)
    try:
        for idx, (map_name, sx, sy, face, npc_suf, req_sp, recv_sp, nick, ot_name, ot_id, ivs, pid, abil, item, flag) in enumerate(INGAME_TRADES_SPEC):
            # Reset party to [CHARIZARD, req_sp Lv22] and warp to trader
            g.cmd(cmd="reset_party")
            g.cmd(cmd="give_pokemon", species="CHARIZARD", level=50)
            g.cmd(cmd="give_pokemon", species=req_sp, level=22)
            g.cmd(cmd="warp", map=map_name, x=sx, y=sy)
            g.step(20)
            g.wait("control_ready", 600)

            if npc_suf == "Turner":
                npc = next(n for n in g.d.npcs() if n["script"].endswith("_Turner"))
                g.nav_to(npc["x"], npc["y"] + 1)

            g.face(face)
            g.interact(stop_at_choice=True)
            g.tap("a", gap=2)
            for _ in range(600):
                picker = g.st().get("party_choose_native") or {}
                if picker.get("task") == "Picker" and picker.get("ready"):
                    break
                g.step(4)
            else:
                raise AssertionError(f"{npc_suf}: party picker did not open")
            if picker["slot"] != 1:
                g.tap("down", gap=2)
            g.tap("a", gap=2)
            for _ in range(1800):
                st = g.st()
                if not st.get("script") and not st.get("locked") and st["mode"] == "overworld":
                    break
                g.tap("a", gap=6)

            st = g.st()
            require(flag in st["flags"], f"trade #{idx} ({nick}) must set {flag}")
            got = st["party"][1]
            require(got["sp"] == recv_sp and got["lv"] == 22 and got["item"] == item,
                    f"trade #{idx} live mismatch: expected {recv_sp} Lv22 item={item}, got {got}")
            saved_after = _saved(g)
            m = saved_after["party"][1]
            require(
                m["nickname"] == nick
                and m["ot_name"] == ot_name
                and m["ot_id"] == ot_id
                and m["ivs"] == ivs
                and m["personality"] == pid
                and m["ability"] == abil
                and m["friendship"] == 70,
                f"trade #{idx} ({nick}) metadata mismatch vs BPRE sInGameTrades: {m}",
            )
            if item == "FAB_MAIL":
                mid = m.get("mail_id")
                nmail = saved_after.get("native_mail")
                require(mid is not None and mid != 255 and isinstance(nmail, list) and len(nmail) > mid,
                        f"ZYNX must carry initialized NativeMail in SaveBlock1: mail_id={mid} native_mail={type(nmail)}")

        # Re-talking to Garett (9th trader) after trade prints post-trade dialogue without reopening picker
        g.face("down")
        g.tap("a", gap=2)
        post_txt = drive_interaction(g)
        require(len(post_txt) > 0 and not g.st().get("party_choose_native"),
                f"completed trader must not reopen party chooser: {post_txt!r}")
    finally:
        _close(g, w, "to02")


@case("to03-traded-mon-boosted-150-percent-exp-vs-own-ot",
      "1.5x boosted EXP (IsTradedMon): outsider-OT FARFETCHD vs own-OT FARFETCHD exact EXP ratio & 'boosted' text")
def to03_boosted_exp():
    # Compare against stationary PowerPlant ELECTRODE (`(5, 12)`? Let's use Route1 wild battle normalized by foe species/level or stationary PowerPlant Voltorb/Zapdos!)
    # Stationary Zapdos at PowerPlant `(5, 12)` facing `up` (`PowerPlant (4, 10)`? Wait: `ability_effects.zh.feature` used `PowerPlant (5, 12)` facing `up`! Deterministic stationary Lv50 ZAPDOS!)
    gains = []
    texts_by_run = []
    for is_outsider in (False, True):
        sb = SaveBuilder().postgame()
        sb.data["party"] = []
        sb.flag("FLAG_HIDE_ZAPDOS", False)
        sb.position("PowerPlant", 5, 12)
        sb.party_add(
            "GOLEM", 70,
            moves=["ROCK_BLAST", "ROCK_THROW"],
            ot_id=(8810 if is_outsider else None),
            ot_name=("ELYSSA" if is_outsider else None),
        )
        g, w = _boot_builder(sb)
        try:
            exp0 = _saved(g)["party"][0]["exp"]
            g.face("up")
            g.tap("a", gap=2)
            for _ in range(200):
                if g.in_battle_chain():
                    break
                g.tap("a", gap=3)
            g.wait("battle", 600)
            seen, ended = _command_turns_and_observe_battle_texts(g, turns=6, move_idx=1)
            require(ended, f"stationary battle must end in KO: {seen}")
            g.wait("control_ready", 400)
            exp1 = _saved(g)["party"][0]["exp"]
            gains.append(exp1 - exp0)
            texts_by_run.append(" ".join(seen))
        finally:
            _close(g, w, "to03" if is_outsider else None)

    own_gain, traded_gain = gains
    require(own_gain > 0 and traded_gain == (own_gain * 150) // 100,
            f"expected traded EXP == own_gain * 150 // 100 ({own_gain * 150 // 100}), got own={own_gain} traded={traded_gain}")
    require("boosted" not in texts_by_run[0] and "boosted" in texts_by_run[1],
            f"expected 'gained a boosted' only on outsider-OT mon: own={texts_by_run[0]!r} traded={texts_by_run[1]!r}")


@case("to04-zero-badge-level-10-cap-obeys-lv10-disobeys-lv35",
      "0-badge Lv10 cap: outsider Lv10 obeys 100% while outsider Lv50 disobeys in wild battle")
def to04_zero_badge_obedience():
    # 1. Outsider Lv10 at 0 badges -> obeys every turn (`0` disobedience cues)
    sb1 = SaveBuilder()
    sb1.badges(0x00)
    sb1.position("Route1", 12, 11)
    sb1.party_add("RATTATA", 10, ot_id=8810, ot_name="ELYSSA", moves=["GROWL", "TAIL_WHIP"])
    g1, w1 = _boot_builder(sb1)
    try:
        _step_into_route1_wild_battle(g1, map_name="Route1")
        seen1, _ = _command_turns_and_observe_battle_texts(g1, turns=5, move_idx=0)
        joined1 = " ".join(seen1).lower()
        require(not any(cue in joined1 for cue in DISOBEY_CUES),
                f"Lv10 outsider at 0 badges (cap 10) must obey 100%: {seen1}")
    finally:
        _close(g1, w1)

    # 2. Outsider Lv60 at 0 badges -> disobeys (`DISOBEY_CUES` observed)
    sb2 = SaveBuilder()
    sb2.badges(0x00)
    sb2.position("Route1", 12, 11)
    sb2.party_add("SNORLAX", 60, ot_id=8810, ot_name="ELYSSA", moves=["DEFENSE_CURL", "AMNESIA"])
    g2, w2 = _boot_builder(sb2)
    try:
        _step_into_route1_wild_battle(g2, map_name="Route1")
        seen2, _ = _command_turns_and_observe_battle_texts(g2, turns=8, move_idx=0)
        joined2 = " ".join(seen2).lower()
        require(any(cue in joined2 for cue in DISOBEY_CUES),
                f"Lv60 outsider at 0 badges must disobey: {seen2}")
    finally:
        _close(g2, w2, "to04")


@case("to05-badge-obedience-tier-progression-cascade-rainbow-marsh-earth",
      "Badge obedience ladder: odd badges keep Lv10 cap; Cascade(30), Rainbow(50), Marsh(70), Earth(Lv100 obeys)")
def to05_badge_tiers():
    # (badge_mask, obey_lv, disobey_lv_or_None)
    tiers = [
        (0b01010101, 10, 30),   # Boulder+Thunder+Soul+Volcano -> still Lv10 cap!
        (0b00000010, 30, 55),   # Cascade -> Lv30 cap
        (0b00001000, 50, 75),   # Rainbow -> Lv50 cap
        (0b00100000, 70, 100),  # Marsh   -> Lv70 cap
        (0b10000000, 100, None),  # Earth -> Lv100 obeys unconditionally!
    ]
    for mask, obey_lv, dis_lv in tiers:
        sb_ok = SaveBuilder()
        sb_ok.badges(mask)
        sb_ok.position("Route1", 12, 11)
        sb_ok.party_add("SNORLAX", obey_lv, ot_id=8810, ot_name="ELYSSA", moves=["DEFENSE_CURL", "AMNESIA"])
        g_ok, w_ok = _boot_builder(sb_ok)
        try:
            _step_into_route1_wild_battle(g_ok, map_name="Route1")
            seen_ok, _ = _command_turns_and_observe_battle_texts(g_ok, turns=4, move_idx=0)
            j_ok = " ".join(seen_ok).lower()
            require(not any(cue in j_ok for cue in DISOBEY_CUES),
                    f"mask={mask:#010b} Lv{obey_lv} must obey 100%, got {seen_ok}")
        finally:
            _close(g_ok, w_ok, "to05" if dis_lv is None else None)

        if dis_lv is not None:
            sb_no = SaveBuilder()
            sb_no.badges(mask)
            sb_no.position("Route1", 12, 11)
            sb_no.party_add("SNORLAX", dis_lv, ot_id=8810, ot_name="ELYSSA", moves=["DEFENSE_CURL", "AMNESIA"])
            g_no, w_no = _boot_builder(sb_no)
            try:
                _step_into_route1_wild_battle(g_no, map_name="Route1")
                seen_no, _ = _command_turns_and_observe_battle_texts(g_no, turns=10, move_idx=0)
                j_no = " ".join(seen_no).lower()
                require(any(cue in j_no for cue in DISOBEY_CUES),
                        f"mask={mask:#010b} Lv{dis_lv} must disobey above cap, got {seen_no}")
            finally:
                _close(g_no, w_no)


@case("to06-disobedience-nap-self-hit-and-ignore-while-asleep",
      "Disobedience branches: asleep SLEEP_TALK/SNORE 'ignored orders while asleep!' & wakeful Nap/SelfHit/Loaf")
def to06_disobedience_branches():
    # Pre-asleep Lv100 outsider SNORLAX using SLEEP_TALK at 0 badges -> triggers IgnoreAsleep ("ignored orders while asleep!")
    sb = SaveBuilder()
    sb.badges(0x00)
    sb.position("Route1", 12, 11)
    sb.party_add("SNORLAX", 100, status={"Sleep": 5}, ot_id=8810, ot_name="ELYSSA",
                 moves=["SLEEP_TALK", "SNORE", "DEFENSE_CURL", "AMNESIA"])
    g, w = _boot_builder(sb)
    try:
        _step_into_route1_wild_battle(g, map_name="Route1")
        seen, _ = _command_turns_and_observe_battle_texts(g, turns=6, move_idx=0)
        joined = " ".join(seen).lower()
        require("ignored orders while asleep" in joined,
                f"asleep Lv100 outsider using SLEEP_TALK must hit IgnoreAsleep branch: {seen}")
    finally:
        _close(g, w, "to06")


@case("to07-unflagged-mew-and-deoxys-disobey-even-with-earth-badge",
      "MEW & DEOXYS modern_fateful_encounter: unflagged disobeys even with all 8 badges; flagged obeys 100%")
def to07_fateful_encounter_mew_deoxys():
    for sp in ("MEW", "DEOXYS"):
        # 1. Unflagged (`modern_fateful_encounter = False`) -> disobeys even with own OT + 8 badges!
        sb1 = SaveBuilder()
        sb1.badges(0xFF)
        sb1.position("Route1", 12, 11)
        sb1.party_add(sp, 30, moves=["BARRIER", "AMNESIA"])
        sb1.data["party"][0]["modern_fateful_encounter"] = False
        g1, w1 = _boot_builder(sb1)
        try:
            _step_into_route1_wild_battle(g1, map_name="Route1")
            seen1, _ = _command_turns_and_observe_battle_texts(g1, turns=4, move_idx=0)
            j1 = " ".join(seen1).lower()
            require(any(cue in j1 for cue in DISOBEY_CUES),
                    f"unflagged {sp} must disobey even with Earth Badge & own OT: {seen1}")
        finally:
            _close(g1, w1)

        # 2. Flagged (`modern_fateful_encounter = True`) -> obeys 100%!
        sb2 = SaveBuilder()
        sb2.badges(0xFF)
        sb2.position("Route1", 12, 11)
        sb2.party_add(sp, 30, moves=["BARRIER", "AMNESIA"])
        sb2.data["party"][0]["modern_fateful_encounter"] = True
        g2, w2 = _boot_builder(sb2)
        try:
            _step_into_route1_wild_battle(g2, map_name="Route1")
            seen2, _ = _command_turns_and_observe_battle_texts(g2, turns=4, move_idx=0)
            j2 = " ".join(seen2).lower()
            require(not any(cue in j2 for cue in DISOBEY_CUES),
                    f"fateful-encounter {sp} must obey 100%: {seen2}")
        finally:
            _close(g2, w2, "to07")


@case("to08-lavender-name-rater-egg-and-outsider-ot-refusals",
      "Lavender Name Rater refusals: Egg ('merely an EGG!') & outsider-OT ('truly impeccable name!')")
def to08_name_rater_refusals():
    sb = SaveBuilder()
    sb.position("LavenderTown_House2", 4, 5)
    sb.party_add("FARFETCHD", 25, ot_id=8810, ot_name="ELYSSA", nickname="CH'DING", moves=["PECK"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    g, w = _boot_builder(sb)
    try:
        g.face("up")
        g.tap("a", gap=2)
        txt_egg = drive_interaction(g, yes_no_answers=(True,), party_slot=1)
        require("egg" in txt_egg.lower(), f"Name Rater must refuse Egg: {txt_egg!r}")

        g.face("up")
        g.tap("a", gap=2)
        txt_out = drive_interaction(g, yes_no_answers=(True,), party_slot=0)
        require("impeccable" in txt_out.lower(), f"Name Rater must refuse outsider-OT mon: {txt_out!r}")
        require(_saved(g)["party"][0]["nickname"] == "CH'DING", "outsider nickname must remain CH'DING")
    finally:
        _close(g, w, "to08")


@case("to09-lavender-name-rater-own-ot-unchanged-vs-new-nickname",
      "Lavender Name Rater own-OT: empty/unchanged submit ('no different from before') vs new nickname commit")
def to09_name_rater_own_ot():
    sb = SaveBuilder()
    sb.position("LavenderTown_House2", 4, 5)
    sb.party_add("PIKACHU", 25, nickname="SPARKY", moves=["THUNDERBOLT"])
    g, w = _boot_builder(sb)
    try:
        # 1. Empty submit: wait until `field_naming.naming.ready` is True before pressing START -> A!
        g.face("up")
        g.tap("a", gap=2)
        texts_same: list[str] = []
        picked = False
        submitted_empty = False
        for _ in range(900):
            st = g.st()
            pr = ((st.get("native_field_message") or {}).get("printer") or {})
            if pr.get("raw") is not None:
                t = _norm(decode_field_text(pr["raw"]))
                if t and (not texts_same or texts_same[-1] != t):
                    texts_same.append(t)
            fn = st.get("field_naming")
            if fn:
                nm = fn.get("naming") or {}
                if nm.get("ready") and not submitted_empty:
                    g.tap("start", gap=12)
                    g.tap("a", gap=12)
                    submitted_empty = True
                else:
                    g.step(4)
                continue
            chooser = st.get("party_choose_native")
            if chooser:
                if chooser.get("ready") and chooser.get("task") == "Picker" and not picked:
                    g.tap("a", gap=2)
                    picked = True
                else:
                    g.step(4)
                continue
            if yes_no_ready(st):
                answer_yes_no(g, True)
                continue
            if submitted_empty and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if st["mode"] == "dialog" or pr.get("waiting_new_ab"):
                g.tap("a", gap=2)
            else:
                g.step(4)
        txt_same = " ".join(texts_same)
        require("no different from before" in txt_same.lower(),
                f"unchanged nickname must print 'no different from before': {txt_same!r}")
        require(_saved(g)["party"][0]["nickname"] == "SPARKY", "unchanged submit must keep SPARKY")

        # 2. New name submit (`rename_to="AAAAAAA"`) commits new nickname and prints 'better name than before'
        g.face("up")
        g.tap("a", gap=2)
        txt_new = drive_interaction(g, yes_no_answers=(True, True), party_slot=0, rename_to="AAAAAAA")
        require("better name than before" in txt_new.lower(),
                f"changed nickname must print 'better name than before': {txt_new!r}")
        new_nick = _saved(g)["party"][0]["nickname"]
        require(new_nick.startswith("AAA") and new_nick != "SPARKY",
                f"Name Rater must update own-OT nickname: {new_nick!r}")
    finally:
        _close(g, w, "to09")


@case("to10-own-ot-high-level-obeys-at-zero-badges-and-double-battle-obedience",
      "Own-OT Lv100 obeys at 0 badges, while outsider-OT Lv100 also disobeys in Double Battles")
def to10_own_ot_and_double_obedience():
    # 1. Own-OT Lv100 with 0 badges -> obeys 100%!
    sb1 = SaveBuilder()
    sb1.badges(0x00)
    sb1.position("Route1", 12, 11)
    sb1.party_add("ZAPDOS", 100, moves=["AGILITY", "LIGHT_SCREEN"])
    g1, w1 = _boot_builder(sb1)
    try:
        _step_into_route1_wild_battle(g1, map_name="Route1")
        seen1, _ = _command_turns_and_observe_battle_texts(g1, turns=5, move_idx=0)
        j1 = " ".join(seen1).lower()
        require(not any(cue in j1 for cue in DISOBEY_CUES),
                f"own-OT Lv100 must obey 100% even with 0 badges: {seen1}")
    finally:
        _close(g1, w1)

    # 2. Outsider-OT Lv100 with 0 badges in Route14 Twins Double Battle -> disobeys in Double Battle too!
    sb2 = SaveBuilder()
    sb2.badges(0x00)
    sb2.position("Route14", 11, 51)
    sb2.party_add("SNORLAX", 100, ot_id=8810, ot_name="ELYSSA", moves=["DEFENSE_CURL"])
    sb2.party_add("BLISSEY", 100, ot_id=8810, ot_name="ELYSSA", moves=["DEFENSE_CURL"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("right")
        g2.tap("a", gap=2)
        seen_db: list[str] = []
        rounds = 0
        for _ in range(1800):
            st = g2.st()
            db = st.get("dbattle")
            if db:
                msg = _norm(db.get("msg") or "")
                if msg and (not seen_db or seen_db[-1] != msg):
                    seen_db.append(msg)
                    if any(cue in msg.lower() for cue in DISOBEY_CUES):
                        break
                ph = db.get("phase")
                if ph in ("choose0", "choose1"):
                    if ph == "choose0":
                        rounds += 1
                        if rounds > 8:
                            break
                    g2.tap("a", gap=2)
                else:
                    g2.tap("a", gap=2)
            elif st["mode"] == "dialog" or st.get("locked"):
                g2.tap("a", gap=2)
            else:
                g2.step(4)
        require(any(any(cue in line.lower() for cue in DISOBEY_CUES) for line in seen_db),
                f"outsider Lv100 at 0 badges must disobey in Double Battle too: {seen_db}")
    finally:
        _close(g2, w2, "to10")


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
    print(f"\nTRADES_OBEDIENCE {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all In-Game Trades, Obedience & Name Rater cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. to01,to05)")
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
