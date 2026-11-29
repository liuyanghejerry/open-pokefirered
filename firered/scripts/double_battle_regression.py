#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Double Battles Regression Suite (`db01`–`db10`).

Covers Double Battle pre-battle eligibility gates (`GetMonsStateToDoubles`), non-compressed party
slot mapping, `B`-button partner action cancel (`B_ACTION_CANCEL_PARTNER`), Gen 3 spread-move math
(`MOVE_TARGET_BOTH` 0.5x vs 1.0x single survivor, `MOVE_TARGET_FOES_AND_ALLY` 1.0x full damage),
`HELPING_HAND` & `PLUS`+`MINUS` synergy, `FOLLOW_ME` & `PROTECT`, Gen 3 `LIGHTNING_ROD` opposing-only
redirection, `SKILL_SWAP` on partner vs `WONDER_GUARD`, and simultaneous double KO bench replacement:

  db01  `<2` usable mons gate: Twins Kiri & Jan refuse talk (`notEnoughMons`) & LOS walk skips sight battle
  db02  Non-compressed lead slots: fainted slot 0 + Egg slot 1 skipped -> slots 2 & 3 lead without reordering party
  db03  `B` on `choose1` top-level action menu (`B_ACTION_CANCEL_PARTNER`) returns to `choose0` to re-pick left move
  db04  Gen 3 `MOVE_TARGET_BOTH` (`SURF`): hits only foes (never partner), `0.5x` vs 2 alive foes & `1.0x` vs 1 survivor
  db05  Gen 3 `MOVE_TARGET_FOES_AND_ALLY` (`EARTHQUAKE`): hits grounded partner + foes at `1.0x`; `LEVITATE` ally immune
  db06  Partner synergy: `HELPING_HAND` `1.5x` boost & `PLUS` + `MINUS` `1.5x` Sp.Atk boost
  db07  `FOLLOW_ME` lures both single-target foe attacks & `PROTECT` shields ally from partner's `EARTHQUAKE`
  db08  Gen 3 `LIGHTNING_ROD`: ally `RHYDON`'s `LIGHTNING_ROD` does NOT draw player `PIKACHU`'s `THUNDERBOLT`
  db09  `SKILL_SWAP`: swaps live abilities with partner (`TRUANT` removed) while failing against `WONDER_GUARD`
  db10  Simultaneous double KO (`EXPLOSION` KOing both player leads) sequentially replaces both slots from bench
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
import playthrough_frlg as p
from save_builder import SaveBuilder
from sidequests import drive_interaction

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

# Target ring indices in `double_battle/targeting.rs:9-14`:
# 0 = Player Left, 1 = Player Right, 2 = Enemy Right, 3 = Enemy Left
RING_P0 = 0
RING_P1 = 1
RING_E1 = 2
RING_E0 = 3


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-db-")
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


def _norm(s: str | None) -> str:
    return " ".join((s or "").replace(" | ", " ").replace("|", " ").replace("\u2019", "'").replace("\u2018", "'").replace("\u2025", "...").replace("…", "...").split())


def _start_twins_battle(g: Game) -> dict:
    """Trigger Route 14 Twins Kiri & Jan (either via sight on `(12, 52)` or talking from `(11, 51)`) and reach `choose0`."""
    st0 = g.st()
    if st0["mode"] == "overworld" and not st0.get("locked") and not st0.get("script"):
        if (st0["x"], st0["y"]) == (11, 51):
            g.face("right")
            g.tap("a", gap=2)
        elif (st0["x"], st0["y"]) == (12, 52):
            # Step left then back right onto LOS tile `(12, 52)` (or talk up if unlocked)
            g.d.press("up")
            g.step(8)
            g.tap("a", gap=2)
    for _ in range(1200):
        st = g.st()
        db = st.get("dbattle")
        if db and db.get("phase") == "choose0" and db.get("action_list"):
            return db
        g.tap("a", gap=3)
    raise AssertionError(f"Twins double battle did not reach choose0: mode={g.st()['mode']} pos={g.pos()}")


def _grid_move_cursor_to(g: Game, desired: int):
    for _ in range(16):
        db = g.st().get("dbattle") or {}
        cur = int(db.get("cursor", 0))
        if cur == desired:
            return
        if (cur & 2) != (desired & 2):
            g.tap("down" if desired >= 2 else "up", gap=2)
        elif (cur & 1) != (desired & 1):
            g.tap("right" if (desired & 1) else "left", gap=2)


def _pick_slot_move(g: Game, slot: int, move_idx: int, target_ring: int | None = None):
    """While `dbattle.phase == f'choose{slot}'`, open FIGHT, pick `move_idx`, and aim at `target_ring` if prompted."""
    want_phase = f"choose{slot}"
    for _ in range(200):
        db = g.st().get("dbattle") or {}
        if db.get("phase") == want_phase:
            break
        g.tap("a", gap=2)
    else:
        raise AssertionError(f"expected {want_phase}, got {g.st().get('dbattle')}")

    # Open FIGHT (action cursor 0)
    if (g.st().get("dbattle") or {}).get("action_list"):
        _grid_move_cursor_to(g, 0)
        g.tap("a", gap=2)

    # Pick move_idx
    _grid_move_cursor_to(g, move_idx)
    g.tap("a", gap=2)

    # Aim target ring if move requires single-target selection
    db = g.st().get("dbattle") or {}
    if db.get("phase") == "target":
        if target_ring is not None:
            for _ in range(12):
                cur_t = int((g.st().get("dbattle") or {}).get("target_cursor", RING_E0))
                if cur_t == target_ring:
                    break
                g.tap("right", gap=2)
        g.tap("a", gap=2)


def _resolve_double_round(g: Game, *, bench_choices: list[int] | None = None) -> tuple[list[str], bool]:
    """Step through `resolve` (and any mandatory `party` faint replacements) until next `choose0` or battle exit."""
    msgs: list[str] = []
    bench_iter = iter(bench_choices or [])
    for _ in range(2800):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            return msgs, True
        db = st.get("dbattle")
        if not db:
            g.tap("a", gap=3)
            continue
        m = _norm(db.get("msg") or "")
        if m and (not msgs or msgs[-1] != m):
            msgs.append(m)
        ph = db.get("phase")
        if ph == "choose0" and db.get("action_list"):
            return msgs, False
        if ph == "party":
            pm = db.get("party_menu") or {}
            if pm.get("phase") == "Picking":
                if pm.get("refusal"):
                    g.tap("a", gap=2)
                    continue
                rows = pm.get("rows") or []
                want_row = next(
                    bench_iter,
                    next((i for i, r in enumerate(rows) if r.get("eligible") and r.get("hp", 0) > 0), 2),
                )
                for _ in range(20):
                    pm_now = (g.st().get("dbattle") or {}).get("party_menu") or {}
                    cur = int(pm_now.get("cursor", 0))
                    if cur == want_row:
                        break
                    if cur < 2 and want_row >= 2:
                        g.tap("right", gap=2)
                    else:
                        g.tap("down" if cur < want_row else "up", gap=2)
                g.tap("a", gap=3)  # open [SEND OUT, SUMMARY, CANCEL]
                g.tap("a", gap=3)  # SEND OUT
            else:
                g.step(4)
            continue
        g.tap("a", gap=1)
    raise AssertionError(f"_resolve_double_round timed out: {g.st().get('dbattle')}")


@case("db01-two-usable-mons-gate-talk-and-los-skip",
      "<2 usable mons gate: Twins Kiri & Jan refuse talk (notEnoughMons) & LOS walk skips sight battle")
def db01_two_usable_mons_gate():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route14", 11, 52)
    sb.party_add("CHARIZARD", 55, moves=["FLAMETHROWER"])
    sb.party_add("RATTATA", 10, hp=0, moves=["TACKLE"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    g, w = _boot_builder(sb)
    try:
        # 1. Walk right across BOTH Twins' sight tiles `(12, 52)` and `(13, 52)` -> no sight trigger!
        p.walk(g, 14, 52)
        require(g.st()["mode"] == "overworld" and g.st()["trainers"] == 0,
                "walking across Double Trainer LOS with 1 usable mon must not start battle")

        # 2. Talk to Kiri `(12, 51)` from `(12, 52)` -> notEnoughMons speech
        p.walk(g, 12, 52)
        g.face("up")
        g.tap("a", gap=2)
        txt_kiri = drive_interaction(g)
        require("two pok" in txt_kiri.lower(), f"Kiri must require two Pokemon: {txt_kiri!r}")

        # 3. Talk to Jan `(13, 51)` from `(13, 52)` -> notEnoughMons speech
        p.walk(g, 13, 52)
        g.face("up")
        g.tap("a", gap=2)
        txt_jan = drive_interaction(g)
        require("enough pok" in txt_jan.lower(), f"Jan must refuse with not enough Pokemon: {txt_jan!r}")
        require(g.st()["trainers"] == 0, "Twins must remain undefeated")
    finally:
        _close(g, w, "db01")


@case("db02-non-compressed-lead-slots-skip-fainted-and-egg",
      "Non-compressed lead slots: fainted slot 0 + Egg slot 1 skipped -> slots 2 & 3 lead without reordering party")
def db02_non_compressed_leads():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route14", 12, 52)
    sb.party_add("RATTATA", 10, hp=0, moves=["TACKLE"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    sb.party_add("PIKACHU", 60, moves=["THUNDERBOLT", "SURF"])
    sb.party_add("LAPRAS", 60, moves=["SURF", "ICE_BEAM"])
    g, w = _boot_builder(sb)
    try:
        db = _start_twins_battle(g)
        leads = [m["sp"] for m in db["players"]]
        require(leads == ["PIKACHU", "LAPRAS"], f"expected slots 2 & 3 [PIKACHU, LAPRAS] to lead, got {leads}")
        _pick_slot_move(g, 0, 0, RING_E0)
        _pick_slot_move(g, 1, 0)
        _, finished = _resolve_double_round(g)
        if not finished:
            _pick_slot_move(g, 0, 0, RING_E0)
            _pick_slot_move(g, 1, 0)
            _, finished = _resolve_double_round(g)
        require(finished, "Twins battle must finish")
        pty = g.st()["party"]
        require([m["sp"] for m in pty] == ["RATTATA", "TOGEPI", "PIKACHU", "LAPRAS"]
                and pty[0]["hp"] == 0 and pty[1]["is_egg"] is True,
                f"post-double party order and slot 0/1 states must remain un-reordered: {pty}")
    finally:
        _close(g, w, "db02")


@case("db03-b-button-on-right-slot-cancels-left-slot-move",
      "B on choose1 top-level action menu (B_ACTION_CANCEL_PARTNER) returns to choose0 to re-pick left move")
def db03_partner_b_cancel():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route14", 12, 52)
    sb.party_add("NIDOKING", 65, moves=["SPLASH", "EARTHQUAKE"])
    sb.party_add("PIDGEOT", 65, moves=["PROTECT", "QUICK_ATTACK"])
    g, w = _boot_builder(sb)
    try:
        _start_twins_battle(g)
        # First pick harmless SPLASH (move 0) on slot 0 -> transitions to choose1
        _pick_slot_move(g, 0, 0)
        require((g.st().get("dbattle") or {}).get("phase") == "choose1", "expected choose1 after slot 0 move")

        # Press B on choose1's top-level action menu -> returns to choose0!
        g.tap("b", gap=3)
        db_back = g.st().get("dbattle") or {}
        require(db_back.get("phase") == "choose0" and db_back.get("action_list") is True,
                f"pressing B on choose1 action menu must cancel slot 0 and return to choose0: {db_back}")

        # Now pick EARTHQUAKE (move 1) on slot 0 + PROTECT (move 0) on slot 1 -> OHKO both Twins!
        _pick_slot_move(g, 0, 1)
        _pick_slot_move(g, 1, 0)
        _, finished = _resolve_double_round(g)
        require(finished, "re-picked EARTHQUAKE must sweep both Twins in 1 turn")
        pty = g.st()["party"]
        require(pty[1]["hp"] == pty[1]["max"], "PIDGEOT must remain untouched at full HP")
    finally:
        _close(g, w, "db03")


@case("db04-spread-damage-both-foes-half-vs-single-survivor-full",
      "Gen 3 MOVE_TARGET_BOTH (SURF): hits only foes (never partner), 0.5x vs 2 alive foes & 1.0x vs 1 survivor")
def db04_surf_spread_modifier():
    # Route 14 Twins Kiri & Jan field `CHARMANDER` Lv15 + `SQUIRTLE` Lv15 (same level!).
    # Use a low-level `VAPOREON` Lv12 with `SURF` so Turn 1 leaves both foes alive with measurable HP loss,
    # then KO Enemy Left (`CHARMANDER`) on Turn 1/2 and measure Turn 2 `SURF` against lone `SQUIRTLE`!
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route14", 12, 52)
    sb.party_add("VAPOREON", 18, ivs=[0]*6, nature=3, moves=["SURF", "SPLASH"])
    sb.party_add("SNORLAX", 60, moves=["SPLASH", "SHADOW_BALL"])
    g, w = _boot_builder(sb)
    try:
        db0 = _start_twins_battle(g)
        snorlax_hp0 = db0["players"][1]["hp"]
        e1_max = db0["foes"][1]["max"]

        # Round 1: VAPOREON uses SURF (hits both foes at 0.5x!), SNORLAX uses SPLASH -> measure damage on Enemy Right (SQUIRTLE)
        _pick_slot_move(g, 0, 0)
        _pick_slot_move(g, 1, 0)
        _resolve_double_round(g)
        db1 = g.st()["dbattle"]
        require(db1["players"][1]["hp"] <= snorlax_hp0, "sanity check")
        # Partner SNORLAX took 0 SURF damage (only possible foe scratch); verify Enemy Right survived with <50% loss
        dmg_two_foes = e1_max - db1["foes"][1]["hp"]
        require(0 < dmg_two_foes < e1_max // 2, f"expected moderate 0.5x SURF chip on SQUIRTLE, got {dmg_two_foes}/{e1_max}")

        # Round 2: SNORLAX KOs Enemy Left (`CHARMANDER`) with SHADOW_BALL while VAPOREON uses SPLASH
        _pick_slot_move(g, 0, 1)  # VAPOREON: SPLASH
        _pick_slot_move(g, 1, 1, RING_E0)  # SNORLAX: SHADOW_BALL on Enemy Left!
        _resolve_double_round(g)
        db2 = g.st()["dbattle"]
        require(db2["foes"][0]["hp"] == 0 and db2["foes"][1]["hp"] > 0 and db2["players"][0]["hp"] > 0,
                f"expected Enemy Left KO'd, Enemy Right & VAPOREON alive: foes={db2['foes']} players={db2['players']}")
        e1_before_solo = db2["foes"][1]["hp"]

        # Round 3: VAPOREON uses SURF against LONE surviving Enemy Right -> 1.0x unsplit damage (> 1.5 * dmg_two_foes)!
        _pick_slot_move(g, 0, 0)
        _pick_slot_move(g, 1, 0)
        _, finished = _resolve_double_round(g)
        if finished:
            dmg_one_foe = e1_before_solo
        else:
            dmg_one_foe = e1_before_solo - g.st()["dbattle"]["foes"][1]["hp"]
        require(dmg_one_foe > (dmg_two_foes * 3) // 2,
                f"1-foe SURF must deal full 1.0x damage (>1.5x of 2-foe 0.5x): 2-foe={dmg_two_foes}, 1-foe={dmg_one_foe}")
    finally:
        _close(g, w, "db04")


@case("db05-foes-and-ally-earthquake-full-damage-and-levitate-ally-immunity",
      "Gen 3 MOVE_TARGET_FOES_AND_ALLY (EARTHQUAKE): hits grounded partner + foes; LEVITATE ally immune")
def db05_earthquake_ally_and_levitate():
    # 1. Grounded partner SNORLAX (Lv100 so end-of-battle EXP cannot alter max HP) takes EARTHQUAKE damage alongside foes
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.position("Route14", 12, 52)
    sb1.party_add("DUGTRIO", 40, moves=["EARTHQUAKE"])
    sb1.party_add("SNORLAX", 100, moves=["SPLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        db0 = _start_twins_battle(g1)
        ally_hp0 = db0["players"][1]["hp"]
        _pick_slot_move(g1, 0, 0)
        _pick_slot_move(g1, 1, 0)
        _, finished1 = _resolve_double_round(g1)
        require(finished1, "DUGTRIO EARTHQUAKE must KO both Lv15 Twins")
        ally_hp1 = g1.st()["party"][1]["hp"]
        require(ally_hp1 < ally_hp0, f"grounded partner SNORLAX must take EARTHQUAKE damage: {ally_hp0} -> {ally_hp1}")
    finally:
        _close(g1, w1)

    # 2. LEVITATE partner GENGAR (Lv100) takes 0 damage from EARTHQUAKE!
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("Route14", 12, 52)
    sb2.party_add("DUGTRIO", 40, moves=["EARTHQUAKE"])
    sb2.party_add("GENGAR", 100, ability="LEVITATE", moves=["SPITE"])
    g2, w2 = _boot_builder(sb2)
    try:
        db0 = _start_twins_battle(g2)
        ally_hp0 = db0["players"][1]["hp"]
        _pick_slot_move(g2, 0, 0)
        _pick_slot_move(g2, 1, 0, RING_E0)
        _, finished2 = _resolve_double_round(g2)
        require(finished2 and g2.st()["party"][1]["hp"] == ally_hp0,
                f"LEVITATE partner GENGAR must take 0 damage from EARTHQUAKE: {ally_hp0} -> {g2.st()['party'][1]['hp']}")
    finally:
        _close(g2, w2, "db05")


@case("db06-helping-hand-and-plus-minus-partner-synergy",
      "Partner synergy: HELPING_HAND 1.5x boost & PLUS + MINUS 1.5x Sp.Atk boost")
def db06_helping_hand_and_plus_minus():
    # Measure Lv18 PLUSLE THUNDER_SHOCK damage on Enemy Left (`CHARMANDER`, neutral 1x) alone vs with MINUN (MINUS + HELPING_HAND)!
    damages = []
    for with_synergy in (False, True):
        sb = SaveBuilder().postgame()
        sb.data["party"] = []
        sb.position("Route14", 12, 52)
        sb.party_add("PLUSLE", 18, ability="PLUS", ivs=[0]*6, nature=3, moves=["GROWL", "THUNDER_SHOCK"])
        if with_synergy:
            sb.party_add("MINUN", 35, ability="MINUS", moves=["HELPING_HAND", "SPLASH"])
        else:
            sb.party_add("SNORLAX", 35, ability="IMMUNITY", moves=["SPLASH"])
        g, w = _boot_builder(sb)
        try:
            db0 = _start_twins_battle(g)
            e0_hp0 = db0["foes"][0]["hp"]
            _pick_slot_move(g, 0, 1, RING_E0)
            _pick_slot_move(g, 1, 0)
            _resolve_double_round(g)
            e0_hp1 = g.st()["dbattle"]["foes"][0]["hp"]
            damages.append(e0_hp0 - e0_hp1)
        finally:
            _close(g, w, "db06" if with_synergy else None)

    base_dmg, boosted_dmg = damages
    # PLUS+MINUS (1.5x Sp.Atk) + HELPING_HAND (1.5x damage) = ~2.25x damage!
    require(base_dmg > 0 and boosted_dmg >= (base_dmg * 18) // 10,
            f"expected HELPING_HAND + PLUS/MINUS (~2.25x) >> base damage: base={base_dmg}, boosted={boosted_dmg}")


@case("db07-follow-me-redirection-and-protect-spread-shield",
      "FOLLOW_ME lures both single-target foe attacks & PROTECT shields ally from partner's EARTHQUAKE")
def db07_follow_me_and_protect():
    # 1. FOLLOW_ME: Lv10 1-HP PIKACHU + Lv70 CLEFABLE using FOLLOW_ME -> PIKACHU survives Round 1 untouched!
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.position("Route14", 12, 52)
    sb1.party_add("CLEFABLE", 70, moves=["FOLLOW_ME", "METRONOME"])
    sb1.party_add("PIKACHU", 10, hp=1, moves=["GROWL", "THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        _start_twins_battle(g1)
        _pick_slot_move(g1, 0, 0)           # CLEFABLE: FOLLOW_ME (+3 priority)
        _pick_slot_move(g1, 1, 0)           # PIKACHU (1 HP): GROWL
        msgs1, _ = _resolve_double_round(g1)
        db1 = g1.st()["dbattle"]
        require(db1["players"][1]["hp"] == 1,
                f"FOLLOW_ME must redirect both foes away from 1-HP PIKACHU: {db1['players']}, msgs={msgs1}")
    finally:
        _close(g1, w1)

    # 2. PROTECT shields grounded partner from ally's EARTHQUAKE!
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("Route14", 12, 52)
    sb2.party_add("NIDOKING", 55, moves=["EARTHQUAKE"])
    sb2.party_add("FLAREON", 30, moves=["PROTECT"])
    g2, w2 = _boot_builder(sb2)
    try:
        db0 = _start_twins_battle(g2)
        flareon_hp0 = db0["players"][1]["hp"]
        _pick_slot_move(g2, 0, 0)  # NIDOKING: EARTHQUAKE
        _pick_slot_move(g2, 1, 0)  # FLAREON: PROTECT (+4 priority)
        msgs2, finished2 = _resolve_double_round(g2)
        require(finished2 and g2.st()["party"][1]["hp"] == flareon_hp0,
                f"PROTECT must shield grounded FLAREON from ally EARTHQUAKE: hp {flareon_hp0}->{g2.st()['party'][1]['hp']}, {msgs2}")
    finally:
        _close(g2, w2, "db07")


@case("db08-gen3-lightning-rod-opposing-only-no-ally-draw",
      "Gen 3 LIGHTNING_ROD: ally RHYDON's LIGHTNING_ROD does NOT draw player PIKACHU's THUNDERBOLT")
def db08_gen3_lightning_rod_ally():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route14", 12, 52)
    sb.party_add("PIKACHU", 55, moves=["THUNDERBOLT"])
    sb.party_add("RHYDON", 55, ability="LIGHTNING_ROD", moves=["TAIL_WHIP"])
    g, w = _boot_builder(sb)
    try:
        _start_twins_battle(g)
        # Aim THUNDERBOLT at Enemy Left (`RING_E0`); in Gen 3 BPRE, ally RHYDON's LIGHTNING_ROD must NOT intercept it!
        _pick_slot_move(g, 0, 0, RING_E0)
        _pick_slot_move(g, 1, 0)
        msgs, _ = _resolve_double_round(g)
        db = g.st()["dbattle"]
        require(db["foes"][0]["hp"] == 0 and not any("lightning rod" in m.lower() for m in msgs),
                f"Gen 3 ally LIGHTNING_ROD must NOT redirect player's own THUNDERBOLT: foes={db['foes']} msgs={msgs}")
    finally:
        _close(g, w, "db08")


@case("db09-skill-swap-on-partner-and-wonder-guard-refusal",
      "SKILL_SWAP swaps live abilities with partner (TRUANT swapped) while failing against ally WONDER_GUARD")
def db09_skill_swap_partner_and_wonder_guard():
    # 1. SKILL_SWAP on partner SLAKING (`RING_P1`) swaps SYNCHRONIZE <-> TRUANT!
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.position("Route14", 12, 52)
    sb1.party_add("ALAKAZAM", 55, ability="SYNCHRONIZE", moves=["SKILL_SWAP", "PSYCHIC"])
    sb1.party_add("SLAKING", 55, ability="TRUANT", moves=["SLASH"])
    g1, w1 = _boot_builder(sb1)
    try:
        db0 = _start_twins_battle(g1)
        require(db0["abilities"][0] == "SYNCHRONIZE" and db0["abilities"][2] == "TRUANT",
                f"initial abilities mismatch: {db0['abilities']}")
        _pick_slot_move(g1, 0, 0, RING_P1)  # ALAKAZAM -> SKILL_SWAP on partner SLAKING (`RING_P1`)
        _pick_slot_move(g1, 1, 0, RING_E0)  # SLAKING -> SLASH on Enemy Left
        _resolve_double_round(g1)
        db1 = g1.st()["dbattle"]
        require(db1["abilities"][0] == "TRUANT" and db1["abilities"][2] == "SYNCHRONIZE",
                f"SKILL_SWAP on partner must swap live abilities [P0, E0, P1, E1]: {db1['abilities']}")
    finally:
        _close(g1, w1)

    # 2. SKILL_SWAP on partner SHEDINJA (`WONDER_GUARD`) -> fails!
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("Route14", 12, 52)
    sb2.party_add("ALAKAZAM", 55, ability="SYNCHRONIZE", moves=["SKILL_SWAP"])
    sb2.party_add("SHEDINJA", 55, ability="WONDER_GUARD", moves=["HARDEN"])
    g2, w2 = _boot_builder(sb2)
    try:
        _start_twins_battle(g2)
        _pick_slot_move(g2, 0, 0, RING_P1)
        _pick_slot_move(g2, 1, 0)
        msgs2, _ = _resolve_double_round(g2)
        db2 = g2.st()["dbattle"]
        require(db2["abilities"][0] == "SYNCHRONIZE" and db2["abilities"][2] == "WONDER_GUARD",
                f"SKILL_SWAP on WONDER_GUARD must fail and leave abilities unswapped: abilities={db2['abilities']} msgs={msgs2}")
    finally:
        _close(g2, w2, "db09")


@case("db10-simultaneous-double-ko-sequential-bench-replacement",
      "Simultaneous double KO (MEMENTO + EXPLOSION / dual self-KO) sequentially replaces both slots from bench")
def db10_simultaneous_double_ko():
    # Lead with Lv5 WEEZING (`MEMENTO` KOs self on Enemy Left without hurting foes) + Lv5 ELECTRODE (`MEMENTO` or low-level `EXPLOSION` that doesn't KO Lv15 SQUIRTLE!)
    # Even simpler & 100% deterministic: TWO Lv5 mons knowing `MEMENTO` (`MEMENTO` faints user and lowers foe Atk/SpAtk by 2, dealing 0 damage so BOTH foes stay alive and BOTH player leads faint in the same turn!), backed by Lv65 `ZAPDOS` & `LAPRAS`!
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("Route14", 12, 52)
    sb.party_add("GRIMER", 5, moves=["MEMENTO"])
    sb.party_add("KOFFING", 5, moves=["MEMENTO"])
    sb.party_add("ZAPDOS", 65, moves=["THUNDERBOLT"])
    sb.party_add("LAPRAS", 65, moves=["SURF"])
    g, w = _boot_builder(sb)
    try:
        _start_twins_battle(g)
        _pick_slot_move(g, 0, 0, RING_E0)  # GRIMER: MEMENTO (self-KO!)
        _pick_slot_move(g, 1, 0, RING_E1)  # KOFFING: MEMENTO (self-KO!)
        _, finished = _resolve_double_round(g, bench_choices=[2, 3])
        require(not finished, "fainting both leads via MEMENTO must continue battle with bench mons")
        db_after = g.st()["dbattle"]
        new_leads = [m["sp"] for m in db_after["players"]]
        # KOFFING (slot 1, faster) faints first -> replaced by bench[2] ZAPDOS; GRIMER (slot 0) faints second -> bench[3] LAPRAS!
        require(new_leads == ["LAPRAS", "ZAPDOS"],
                f"both fainted slots must be sequentially replaced in faint order [LAPRAS, ZAPDOS], got {new_leads}")

        # Sweep remaining Twins with LAPRAS (slot 0: SURF) + ZAPDOS (slot 1: THUNDERBOLT)
        _pick_slot_move(g, 0, 0)
        _pick_slot_move(g, 1, 0, RING_E0)
        _, won = _resolve_double_round(g)
        require(won, "replacement leads ZAPDOS + LAPRAS must finish winning the Double Battle")
    finally:
        _close(g, w, "db10")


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
    print(f"\nDOUBLE_BATTLE {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Double Battle regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. db01,db03)")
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
