#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Daisy Grooming, Size Records, Sticker Man, Photo Printer & Fan Club Suite (`nr01`–`nr10`).

Covers the 5 US retail Pokémon FireRed (`pret/pokefirered`) NPC service, record-keeping, Trainer Card
customization, and Saffron Fan Club subsystems:

  nr01  Daisy (`PalletTown_RivalsHouse`) pre-HoF: 30-slot `KEY_ITEMS` full refusal vs `TOWN_MAP` gift & no pre-HoF grooming
  nr02  Daisy post-HoF Grooming (`DaisyMassageServices`): `NO`/Egg guard, `+3`/`+4`/`+6` (`SOOTHE_BELL`/`ENIGMA_BERRY`/`LUXURY_BALL`/Pallet), & 500-step cooldown
  nr03  Daisy 7-tier Friendship Rater (`GetLeadMonFriendship`): slot-0 `Egg`/`Bad Egg` skip + all 7 canonical tiers (`0..255`)
  nr04  Route 12 Fishing Guru's Brother (`MAGIKARP` Size Record): `SUPER_ROD`, `B`/wrong/Egg, `NET_BALL`, Tie, Smaller, & Wall Chart (`9,1`)
  nr05  Six Island Water Path (`HERACROSS` Size Record): `NEST_BALL`, Tie/Smaller, Wall Chart (`9,1`), & `999`-ball full-stack record commit
  nr06  Four Island Sticker Man (`FourIsland_House2`): Hall of Fame brag thresholds `0 -> 1 -> 40 -> 100 -> 200` & Trainer Card Back slot 0
  nr07  Sticker Man Egg (`1 / 100 / 200 / 300`, 50 stays tier 1!) & Link Win (`1 / 20 / 50 / 100`) thresholds + SAVE & cold reboot persistence
  nr08  Celadon Game Corner Photo Printer (`17,13`): `<¥50` & `NO`/`B` guards, 4 tints (`B` ignored), `Egg` (`412`) + `Unown` form, & party-swap immutability
  nr09  Saffron Pokémon Trainer Fan Club: pre-HoF 4 non-fans vs post-HoF `MeetFirstFans` (`scene 1->2`, 3 fans) & `LT. SURGE`/`KOGA`/`{RIVAL}` lines
  nr10  Saffron Fan Club Dynamics: `TryLoseFansFromPlayTime` 12h decay stopping at `4`-fan floor + Lance victory `TryGainNewFanFromCounter` (`2 -> 3`)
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

from field_text_snapshot import decode_field_text
from frlg import ROOT, Game, ensure_binary, new_run_dir, require
from pc_storage_regression import _items_in_pocket
from save_builder import SaveBuilder
from scenarios import _open_start_root
from trainer_tower_playthrough import save_with_menu
from ui_cards_options_regression import _close_start_to_overworld

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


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


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-nr-")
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


def _cur_text(st: dict) -> str:
    owner = st.get("native_field_message") or {}
    printer = owner.get("printer") or {}
    if owner.get("script_owner") and printer.get("raw") is not None:
        return _norm(decode_field_text(printer["raw"]))
    if st.get("dtext"):
        return _norm(" ".join(st["dtext"]))
    return ""


def _yesno_open(st: dict) -> tuple[bool, int]:
    mc = st.get("mchoice")
    if mc and mc.get("items") == ["YES", "NO"]:
        return True, int(mc.get("cursor", 0))
    yn = ((st.get("native_field_message") or {}).get("yes_no")) or {}
    if yn.get("shown") and yn.get("visible_shown"):
        return True, int(yn.get("cursor") or 0)
    return False, 0


def _ack_due(st: dict) -> bool:
    if st.get("mchoice") is not None:
        return False
    yn_open, _ = _yesno_open(st)
    if yn_open:
        return False
    owner = st.get("native_field_message") or {}
    printer = owner.get("printer") or {}
    inter = st.get("field_interaction") or {}
    dlg = inter.get("dialogue") or {}
    return bool(
        (printer.get("waiting_new_ab") and owner.get("script_owner"))
        or inter.get("terminal_button")
        or dlg.get("ack_ready")
        or st.get("dready")
    )


def _drive_field_interaction(
    g: Game,
    *,
    yesno_answer: bool | str | None = True,
    mchoice_row: int | None = 0,
    party_slot: int | None = None,
    cancel_party: bool = False,
    max_steps: int = 900,
) -> str:
    """Drive an active field script to completion, collecting all dialogue text."""
    seen: list[str] = []
    answered_yesno = False
    answered_mchoice = False
    picked_mon = False
    for _ in range(max_steps):
        st = g.st()
        txt = _cur_text(st)
        if txt and (not seen or seen[-1] != txt):
            seen.append(txt)

        chooser = st.get("party_choose_native")
        if chooser is not None:
            if chooser.get("ready") and chooser.get("scene") == "Party" and not picked_mon:
                if cancel_party:
                    picked_mon = True
                    g.tap("b", gap=4)
                elif party_slot is not None:
                    if chooser.get("task") == "Picker":
                        cur = int(chooser.get("slot", 0))
                        if cur != party_slot:
                            g.tap("down" if cur < party_slot else "up", gap=3)
                        else:
                            if chooser.get("purpose") != "Daycare":
                                picked_mon = True
                            g.tap("a", gap=4)
                    elif chooser.get("task") == "Actions":
                        if int(chooser.get("action_cursor", 0)) != 0:
                            g.tap("up", gap=2)
                        else:
                            picked_mon = True
                            g.tap("a", gap=4)
            else:
                g.step(2)
            continue

        mc = st.get("mchoice")
        if mc and mc.get("items") != ["YES", "NO"] and mchoice_row is not None and not answered_mchoice:
            items = mc.get("items") or []
            target = min(int(mchoice_row), max(0, len(items) - 1))
            cur_mc = int(mc.get("cursor", 0))
            if cur_mc != target:
                g.tap("down" if cur_mc < target else "up", gap=3)
            else:
                answered_mchoice = True
                g.tap("a", gap=4)
            continue

        yn_open, cur = _yesno_open(st)
        if yn_open and yesno_answer is not None and not answered_yesno:
            g.step(6)  # allow native FieldYesNo timer5 if newly opened
            yn_open2, cur2 = _yesno_open(g.st())
            if yn_open2:
                answered_yesno = True
                if yesno_answer == "b":
                    g.tap("b", gap=4)
                elif yesno_answer is True:
                    if cur2 != 0:
                        g.tap("up", gap=3)
                    g.tap("a", gap=4)
                else:
                    if cur2 == 0:
                        g.tap("down", gap=3)
                    g.tap("a", gap=4)
                continue

        if (
            st["mode"] == "overworld"
            and not st.get("script")
            and not st.get("locked")
            and not st.get("locked_all")
            and not st.get("party_choose_native")
            and seen
        ):
            return " ".join(seen)

        if _ack_due(st):
            g.tap("a", gap=3)
        else:
            g.step(3)
    raise AssertionError(f"Field interaction did not settle; seen={seen}, st_mode={g.st().get('mode')}, script={g.st().get('script')}")


def _talk_to_npc(g: Game, script_substr: str, **kwargs) -> str:
    """Find a live NPC whose `script` contains `script_substr`, stand adjacent, face them, press `A`, and drive."""
    dir_for_delta = {(0, -1): "up", (0, 1): "down", (-1, 0): "left", (1, 0): "right"}
    for _attempt in range(25):
        npcs = [n for n in g.d.npcs() if script_substr in (n.get("script") or "")]
        require(bool(npcs), f"NPC matching {script_substr!r} not found in {g.d.npcs()}")
        npc = npcs[0]
        nx, ny = int(npc["x"]), int(npc["y"])
        _, px, py = g.pos()
        if (nx - px, ny - py) in dir_for_delta:
            g.face(dir_for_delta[(nx - px, ny - py)])
            g.tap("a", gap=3)
            return _drive_field_interaction(g, **kwargs)
        for dx, dy in ((-1, 0), (1, 0), (0, 1), (0, -1)):
            tx, ty = nx + dx, ny + dy
            try:
                g.nav_to(tx, ty, tries=18)
                npcs_now = [n for n in g.d.npcs() if script_substr in (n.get("script") or "")]
                if npcs_now:
                    nx2, ny2 = int(npcs_now[0]["x"]), int(npcs_now[0]["y"])
                    _, px2, py2 = g.pos()
                    if (nx2 - px2, ny2 - py2) in dir_for_delta:
                        g.face(dir_for_delta[(nx2 - px2, ny2 - py2)])
                        g.tap("a", gap=3)
                        return _drive_field_interaction(g, **kwargs)
            except Exception:
                continue
        g.step(6)
    raise AssertionError(f"Could not reach adjacent tile for NPC matching {script_substr!r}: {g.d.npcs()}")


def _read_trainer_card_back(g: Game) -> dict:
    """Open `START -> {PLAYER}` Trainer Card, flip to Back (`A`), read `trainer_card_back`, and close to Overworld."""
    _open_start_root(g)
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
    g.tap("a", gap=8)
    for _ in range(80):
        tc = g.st().get("trainer_card") or {}
        if tc.get("ready") and tc.get("back"):
            break
        g.step(4)
    back = dict(g.st().get("trainer_card_back") or {})
    _close_start_to_overworld(g)
    return back


@case("nr01-daisy-pre-hof-town-map-and-key-items-guard",
      "Daisy pre-HoF: 30-slot KEY_ITEMS full refusal vs TOWN_MAP gift (scene 1->2, table map hidden) & no pre-HoF grooming")
def nr01_daisy_pre_hof_town_map():
    # 1. Full 30-slot KEY_ITEMS pocket (excluding TOWN_MAP) -> Daisy refuses and leaves TOWN_MAP on the table!
    key_items_30 = [it for it in _items_in_pocket("KEY_ITEMS", 35) if it != "TOWN_MAP"][:30]
    require(len(key_items_30) == 30, f"expected 30 non-TOWN_MAP key items, got {len(key_items_30)}")
    sb1 = SaveBuilder()
    sb1.position("PalletTown_RivalsHouse", 5, 5, facing=2)
    sb1.party_add("CHARMANDER", 10, moves=["SCRATCH"])
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.flag("FLAG_SYS_GAME_CLEAR", False)
    sb1.flag("FLAG_HIDE_TOWN_MAP", False)
    sb1.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    sb1.data["bag"]["slots"] = [[it, 1] for it in key_items_30]
    g1, w1 = _boot_builder(sb1)
    try:
        txt_full = _talk_to_npc(g1, "Daisy")
        require("space" in txt_full.lower() or "room" in txt_full.lower() or "full" in txt_full.lower(),
                f"30-slot full KEY_ITEMS must refuse TOWN_MAP: {txt_full!r}")
        require(g1.bag_count("TOWN_MAP") == 0, "TOWN_MAP must not be added when KEY_ITEMS is full")
        require(any("TownMap" in (n.get("script") or "") for n in g1.d.npcs()),
                "Table TOWN_MAP object must remain visible after full-Bag refusal")
    finally:
        _close(g1, w1)

    # 2. Normal Bag (without TOWN_MAP) -> Daisy gives TOWN_MAP, hides table map, advances scene 1->2, & never grooms pre-HoF!
    sb2 = SaveBuilder()
    sb2.position("PalletTown_RivalsHouse", 5, 5, facing=2)
    sb2.party_add("CHARMANDER", 10, friendship=70, met_place="ROUTE 1", moves=["SCRATCH"])
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.flag("FLAG_SYS_GAME_CLEAR", False)
    sb2.flag("FLAG_HIDE_TOWN_MAP", False)
    sb2.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    sb2.var("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 500)
    sb2.data["bag"]["slots"] = [["POTION", 1]]
    g2, w2 = _boot_builder(sb2)
    try:
        require(any("TownMap" in (n.get("script") or "") for n in g2.d.npcs()), "Table TOWN_MAP starts visible")
        txt_gift = _talk_to_npc(g2, "Daisy")
        require("TOWN MAP" in txt_gift, f"Daisy must hand over TOWN MAP: {txt_gift!r}")
        require(g2.bag_count("TOWN_MAP") == 1, "Player must receive 1x TOWN_MAP")
        require(not any("TownMap" in (n.get("script") or "") for n in g2.d.npcs()),
                "Table TOWN_MAP object must vanish after Daisy hands it over")

        # Talk to Daisy again pre-HoF (even with cooldown==500): she NEVER grooms pre-HoF!
        txt_again = _talk_to_npc(g2, "Daisy")
        require(g2.st()["party"][0]["friendship"] == 70 and g2.st()["massage_cooldown_steps"] == 500,
                f"Pre-HoF Daisy must never groom lead mon: fr={g2.st()['party'][0]['friendship']} txt={txt_again!r}")
    finally:
        _close(g2, w2, "nr01")


@case("nr02-daisy-post-hof-grooming-friendship-math-and-cooldown",
      "Daisy post-HoF Grooming: NO/B & Egg guards, +3/+4/+6 (Soothe Bell, Enigma 46, Luxury Ball, Pallet), & 500-step cooldown")
def nr02_daisy_post_hof_grooming():
    # 1. Decline (`NO` & `B`) + `Egg` pick refusal keep `massage_cooldown_steps == 500`
    sb1 = SaveBuilder().postgame()
    sb1.position("PalletTown_RivalsHouse", 8, 6)
    sb1.data["party"] = []
    sb1.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    sb1.party_add("PIKACHU", 30, friendship=100, met_place="ROUTE 1", moves=["THUNDERBOLT"])
    sb1.var("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 500)
    g1, w1 = _boot_builder(sb1)
    try:
        # Decline with `NO` -> cooldown stays 500
        _talk_to_npc(g1, "Daisy", yesno_answer=False)
        require(g1.st()["massage_cooldown_steps"] == 500 and g1.st()["party"][1]["friendship"] == 100,
                "NO must leave massage cooldown at 500")
        # Accept `YES` and pick Egg in slot 0 -> Daisy refuses to groom an EGG without spending cooldown!
        txt_egg = _talk_to_npc(g1, "Daisy", yesno_answer=True, party_slot=0)
        require("EGG" in txt_egg.upper() and g1.st()["massage_cooldown_steps"] == 500,
                f"Daisy must refuse grooming EGG without spending cooldown: {txt_egg!r}")
    finally:
        _close(g1, w1)

    # 2. Base `+3` on `ROUTE 1` (`120 -> 123`), `+6` (`SOOTHE_BELL` + `LUXURY_BALL` `11` + `PALLET TOWN`: `200 -> 206`),
    #    custom `ENIGMA_BERRY` (`hold_effect == 46` -> `+4`: `100 -> 104`), & 499 vs 500 step cooldown!
    for label, init_fr, item_name, ball_id, met_loc, enigma, expected_fr in (
        ("base_tier1", 120, None, 4, "ROUTE 1", False, 123),
        ("full_stack_tier2", 200, "SOOTHE_BELL", 11, "PALLET TOWN", False, 206),
        ("enigma_soothe", 100, "ENIGMA_BERRY", 4, "ROUTE 1", True, 104),
        ("cap_255", 253, "SOOTHE_BELL", 11, "PALLET TOWN", False, 255),
    ):
        sb = SaveBuilder().postgame()
        sb.position("PalletTown_RivalsHouse", 8, 6)
        sb.data["party"] = []
        sb.party_add("EEVEE", 25, friendship=init_fr, held_item=item_name, pokeball=ball_id, met_place=met_loc, moves=["TACKLE"])
        sb.var("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 500)
        if enigma:
            sb.enigma_berry("SOOTHE", hold_effect=46, hold_effect_param=0, valid=True)
        g, w = _boot_builder(sb)
        try:
            _talk_to_npc(g, "Daisy", yesno_answer=True, party_slot=0)
            fr_now = g.st()["party"][0]["friendship"]
            require(fr_now == expected_fr and g.st()["massage_cooldown_steps"] == 0,
                    f"{label}: expected fr {init_fr}->{expected_fr} & cooldown=0, got fr={fr_now}, cd={g.st()['massage_cooldown_steps']}")

            if label == "base_tier1":
                sb_step = SaveBuilder().postgame()
                sb_step.position("PalletTown_RivalsHouse", 4, 7)
                sb_step.data["party"] = []
                sb_step.party_add("EEVEE", 25, friendship=123, met_place="ROUTE 1", moves=["TACKLE"])
                sb_step.var("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 480)
                g_s, w_s = _boot_builder(sb_step)
                try:
                    # Still `< 500` (`~485`) after walking up to Daisy -> evaluates friendship without resetting cooldown!
                    _talk_to_npc(g_s, "Daisy", yesno_answer=None)
                    require(480 <= g_s.st()["massage_cooldown_steps"] < 500,
                            f"At <500 steps Daisy must rate friendship without resetting cooldown: {g_s.st()['massage_cooldown_steps']}")
                    # Walk steps until `massage_cooldown_steps == 500`, then talk to Daisy -> grooms again (`+3` & `cooldown -> 0`)!
                    for _ in range(30):
                        if g_s.st()["massage_cooldown_steps"] >= 500:
                            break
                        tx = 6 if g_s.pos()[1] <= 4 else 4
                        g_s.nav_to(tx, 6)
                    require(g_s.st()["massage_cooldown_steps"] == 500, "500th step must unlock grooming")
                    fr_before_second = g_s.st()["party"][0]["friendship"]
                    _talk_to_npc(g_s, "Daisy", yesno_answer=True, party_slot=0)
                    require(g_s.st()["party"][0]["friendship"] == fr_before_second + 3 and g_s.st()["massage_cooldown_steps"] == 0,
                            "500th step must re-enable Daisy grooming (+3 & cooldown->0)")
                finally:
                    _close(g_s, w_s)
        finally:
            _close(g, w, "nr02" if label == "cap_255" else None)


@case("nr03-daisy-7-tier-lead-friendship-rater-and-egg-skip",
      "Daisy 7-tier GetLeadMonFriendship rater (<500 cooldown): slot-0 Egg skip + all 7 distinct tiers (0..255)")
def nr03_daisy_7_tier_friendship_rater():
    tier_samples = [
        (0, "hate you so much"),
        (25, "glares at you"),
        (75, "not quite familiar with you"),
        (125, "warming up to you"),
        (175, "quite friendly with you"),
        (225, "looks very happy"),
        (255, "love you any more"),
    ]
    seen_tier_lines = []
    for idx, (fr_val, expected_phrase) in enumerate(tier_samples):
        sb = SaveBuilder().postgame()
        sb.position("PalletTown_RivalsHouse", 8, 6)
        sb.data["party"] = []
        if idx == 0:
            # Put an Egg in slot 0 (with internal friendship=255) -> GetLeadMonFriendship MUST skip it and rate slot 1 (fr=0)!
            sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, friendship=255, moves=["CHARM"])
        sb.party_add("PIKACHU", 30, friendship=fr_val, met_place="ROUTE 1", moves=["THUNDERBOLT"])
        sb.var("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 0)
        g, w = _boot_builder(sb)
        try:
            txt = _talk_to_npc(g, "Daisy", yesno_answer=None)
            require(expected_phrase.lower() in txt.lower(),
                    f"Friendship {fr_val} expected {expected_phrase!r} in Daisy evaluation, got {txt!r}")
            seen_tier_lines.append(txt)
        finally:
            _close(g, w, "nr03" if fr_val == 255 else None)
    require(len(set(seen_tier_lines)) == 7, f"All 7 BPRE friendship tiers must produce 7 distinct evaluations: {seen_tier_lines}")


@case("nr04-route12-magikarp-record-keeper-and-wall-chart",
      "Route 12 Fishing Guru's Brother: SUPER_ROD, B/wrong/Egg refusal, NET_BALL record, Tie, Smaller, & Wall Chart (9,1)")
def nr04_route12_magikarp_record_keeper():
    sb = SaveBuilder()
    sb.position("Route12_FishingHouse", 4, 5, facing=2)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])                                   # slot 0: wrong species
    sb.party_add("MAGIKARP", 5, is_egg=True, egg_steps=10, moves=["SPLASH"])            # slot 1: Egg
    sb.party_add("MAGIKARP", 15, personality=0x0080, ivs=[0] * 6, moves=["SPLASH"])     # slot 2: medium (hash 0x8000)
    sb.party_add("MAGIKARP", 15, personality=0x0020, ivs=[0] * 6, moves=["SPLASH"])     # slot 3: small (hash 0x2000)
    sb.party_add("MAGIKARP", 15, personality=0xFFFF, ivs=[0] * 6, moves=["SPLASH"])     # slot 4: giant (hash 0xFFFF)
    g, work = _boot_builder(sb)
    try:
        # 1. Wall sign `(9, 1)` before any record -> does NOT display a Magikarp record
        g.nav_to(9, 2)
        g.face("up")
        g.tap("a", gap=4)
        g.step(12)
        st_pre_sign = g.st()
        if st_pre_sign.get("script") or _cur_text(st_pre_sign):
            pre_txt = _drive_field_interaction(g, yesno_answer=None)
            require("MAGIKARP" not in pre_txt, f"Wall sign before record must not show Magikarp chart: {pre_txt!r}")

        # 2. First talk to Guru's Brother at `(4, 4)` -> gives `SUPER_ROD`!
        g.nav_to(4, 5)
        g.face("up")
        g.tap("a", gap=3)
        txt_rod = _drive_field_interaction(g, yesno_answer=True)
        require("SUPER ROD" in txt_rod and g.bag_count("SUPER_ROD") == 1, f"First talk must award SUPER_ROD: {txt_rod!r}")

        # 3. `B`-cancel, Wrong species (`PIKACHU` slot 0), & `Egg` (slot 1) -> `magikarp_raw` stays `0`, `NET_BALL == 0`
        g.face("up")
        g.tap("a", gap=3)
        _drive_field_interaction(g, cancel_party=True)
        require(g.st()["size_records"]["magikarp_raw"] == 0, "B-cancel must leave magikarp_raw at 0")

        for bad_slot in (0, 1):
            g.face("up")
            g.tap("a", gap=3)
            txt_bad = _drive_field_interaction(g, party_slot=bad_slot)
            require("MAGIKARP" in txt_bad and g.st()["size_records"]["magikarp_raw"] == 0 and g.bag_count("NET_BALL") == 0,
                    f"Slot {bad_slot} must be rejected as non-MAGIKARP: {txt_bad!r}")

        # 4. Medium MAGIKARP (slot 2, `hash == 0x8000`) -> New Record! `+1 NET_BALL`, Wall Chart `(9, 1)` shows exact inches!
        g.face("up")
        g.tap("a", gap=3)
        txt_med = _drive_field_interaction(g, party_slot=2)
        sr_med = g.st()["size_records"]
        require(sr_med["magikarp_raw"] == 0x8000 and g.bag_count("NET_BALL") == 1,
                f"Medium Magikarp must set raw=0x8000 & award 1x NET_BALL: sr={sr_med}, txt={txt_med!r}")
        med_inches = sr_med["magikarp_inches"]

        g.nav_to(9, 2)
        g.face("up")
        g.tap("a", gap=3)
        sign_med = _drive_field_interaction(g, yesno_answer=None)
        require(med_inches in sign_med and "MAGIKARP" in sign_med,
                f"Wall Chart (9,1) must display {med_inches!r} & 'MAGIKARP', got {sign_med!r}")

        # 5. Same MAGIKARP (slot 2 -> `Tie`) & Smaller MAGIKARP (slot 3 -> `Smaller`) -> `NET_BALL` stays `1`, `raw` stays `0x8000`
        g.nav_to(4, 5)
        g.face("up")
        g.tap("a", gap=3)
        txt_tie = _drive_field_interaction(g, party_slot=2)
        require("same size" in txt_tie.lower() and g.bag_count("NET_BALL") == 1 and g.st()["size_records"]["magikarp_raw"] == 0x8000,
                f"Same-size Magikarp must hit Tie verdict: {txt_tie!r}")

        g.face("up")
        g.tap("a", gap=3)
        txt_small = _drive_field_interaction(g, party_slot=3)
        require(g.bag_count("NET_BALL") == 1 and g.st()["size_records"]["magikarp_raw"] == 0x8000,
                f"Smaller Magikarp must not overwrite 0x8000 record: {txt_small!r}")

        # 6. Giant MAGIKARP (slot 4, `hash == 0xFFFF`) -> New Record! `+1 NET_BALL` (`2` total) & Wall Chart updates!
        g.face("up")
        g.tap("a", gap=3)
        _drive_field_interaction(g, party_slot=4)
        sr_big = g.st()["size_records"]
        require(sr_big["magikarp_raw"] == 0xFFFF and g.bag_count("NET_BALL") == 2 and sr_big["magikarp_inches"] != med_inches,
                f"Giant Magikarp must update raw=0xFFFF & award 2nd NET_BALL: {sr_big}")
        g.nav_to(9, 2)
        g.face("up")
        g.tap("a", gap=3)
        sign_big = _drive_field_interaction(g, yesno_answer=None)
        require(sr_big["magikarp_inches"] in sign_big, f"Wall Chart must update to {sr_big['magikarp_inches']!r}: {sign_big!r}")
    finally:
        _close(g, work, "nr04")


@case("nr05-water-path-heracross-record-and-full-ball-stack-forfeit",
      "Six Island Water Path Heracross Keeper: NEST_BALL, Tie/Smaller, Wall Chart (9,1), & 999-ball stack record commit")
def nr05_water_path_heracross_record():
    sb = SaveBuilder().postgame()
    sb.position("SixIsland_WaterPath_House1", 3, 5, facing=2)
    sb.data["party"] = []
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])                                   # slot 0: wrong species
    sb.party_add("HERACROSS", 30, personality=0x0060, ivs=[0] * 6, moves=["MEGAHORN"])   # slot 1: medium (hash 0x6000)
    sb.party_add("HERACROSS", 30, personality=0x0010, ivs=[0] * 6, moves=["MEGAHORN"])   # slot 2: small (hash 0x1000)
    sb.party_add("HERACROSS", 30, personality=0xFFFF, ivs=[0] * 6, moves=["MEGAHORN"])   # slot 3: giant (hash 0xFFFF)
    g, work = _boot_builder(sb)
    try:
        # Wrong species & B-cancel leave `heracross_raw == 0`
        g.face("up")
        g.tap("a", gap=3)
        _drive_field_interaction(g, cancel_party=True)
        g.face("up")
        g.tap("a", gap=3)
        _drive_field_interaction(g, party_slot=0)
        require(g.st()["size_records"]["heracross_raw"] == 0 and g.bag_count("NEST_BALL") == 0,
                "Wrong species / cancel must leave heracross_raw at 0")

        # Medium HERACROSS (slot 1, `hash == 0x6000`) -> `+1 NEST_BALL` & Wall Chart `(9, 1)` active!
        g.face("up")
        g.tap("a", gap=3)
        _drive_field_interaction(g, party_slot=1)
        sr1 = g.st()["size_records"]
        require(sr1["heracross_raw"] == 0x6000 and g.bag_count("NEST_BALL") == 1, f"expected 0x6000 & 1x NEST_BALL: {sr1}")

        g.nav_to(9, 2)
        g.face("up")
        g.tap("a", gap=3)
        sign1 = _drive_field_interaction(g, yesno_answer=None)
        require(sr1["heracross_inches"] in sign1, f"Heracross Wall Chart must show {sr1['heracross_inches']!r}: {sign1!r}")

        # Tie (slot 1) & Smaller (slot 2)
        g.nav_to(3, 5)
        g.face("up")
        g.tap("a", gap=3)
        txt_tie = _drive_field_interaction(g, party_slot=1)
        require("same as before" in txt_tie.lower() and g.bag_count("NEST_BALL") == 1, f"expected Tie: {txt_tie!r}")
        g.face("up")
        g.tap("a", gap=3)
        _drive_field_interaction(g, party_slot=2)
        require(g.st()["size_records"]["heracross_raw"] == 0x6000 and g.bag_count("NEST_BALL") == 1, "Smaller keeps 0x6000")
    finally:
        _close(g, work)

    # Full `NEST_BALL x 999` stack: Giant HERACROSS (`0xFFFF`) STILL commits `heracross_raw == 0xFFFF` & Wall Chart while forfeiting ball!
    sb2 = SaveBuilder().postgame()
    sb2.position("SixIsland_WaterPath_House1", 3, 5, facing=2)
    sb2.data["party"] = []
    sb2.party_add("HERACROSS", 30, personality=0xFFFF, ivs=[0] * 6, moves=["MEGAHORN"])
    sb2.give_item("NEST_BALL", 999)
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        g2.tap("a", gap=3)
        txt_full = _drive_field_interaction(g2, party_slot=0)
        sr2 = g2.st()["size_records"]
        require(sr2["heracross_raw"] == 0xFFFF and g2.bag_count("NEST_BALL") == 999,
                f"Full NEST_BALLx999 must still commit heracross_raw=0xFFFF while keeping 999 balls: sr={sr2}, txt={txt_full!r}")
        g2.nav_to(9, 2)
        g2.face("up")
        g2.tap("a", gap=3)
        sign2 = _drive_field_interaction(g2, yesno_answer=None)
        require(sr2["heracross_inches"] in sign2, f"Wall Chart must unlock even when NEST_BALL stack was 999: {sign2!r}")
    finally:
        _close(g2, w2, "nr05")


@case("nr06-four-island-sticker-man-hof-thresholds-1-40-100-200",
      "Four Island Sticker Man (FourIsland_House2): HoF brag thresholds 0 -> 1 -> 40 -> 100 -> 200 & Trainer Card Back slot 0")
def nr06_sticker_man_hof_thresholds():
    # Walk through `0 -> 0`, `1 -> 1`, `39 -> 1`, `40 -> 2`, `99 -> 2`, `100 -> 3`, `199 -> 3`, `200 -> 4`!
    for hof_count, expected_tier in ((0, 0), (1, 1), (39, 1), (40, 2), (99, 2), (100, 3), (199, 3), (200, 4)):
        sb = SaveBuilder()
        sb.position("FourIsland_House2", 4, 5, facing=2)
        sb.party_add("CHARIZARD", 60, moves=["FLAMETHROWER"])
        sb.game_stat("GAME_STAT_ENTERED_HOF", hof_count)
        sb.game_stat("GAME_STAT_HATCHED_EGGS", 0)
        sb.game_stat("GAME_STAT_LINK_BATTLE_WINS", 0)
        g, w = _boot_builder(sb)
        try:
            g.face("up")
            g.tap("a", gap=3)
            _drive_field_interaction(g, yesno_answer=None)
            bs = g.st()["brag_stickers"]
            require(bs["hof"] == expected_tier and bs["egg"] == 0 and bs["link_win"] == 0,
                    f"HoF count={hof_count} expected hof sticker tier {expected_tier}, got {bs}")
            if hof_count == 200:
                back = _read_trainer_card_back(g)
                require(back["stickers"] == [4, 0, 0],
                        f"Trainer Card Back slot 0 must show tier-4 HoF sticker [4, 0, 0], got {back}")
        finally:
            _close(g, w, "nr06" if hof_count == 200 else None)


@case("nr07-sticker-man-egg-1-100-200-300-and-link-win-1-20-50-100-thresholds",
      "Sticker Man Egg (1/100/200/300, 50 stays tier 1!) & Link Win (1/20/50/100) thresholds + SAVE & cold reboot")
def nr07_sticker_man_egg_and_link_thresholds():
    # 1. Egg thresholds: prove `50` and `99` stay tier `1` (`100` unlocks tier `2`, `200` tier `3`, `300` tier `4`)!
    for egg_count, expected_egg in ((1, 1), (50, 1), (99, 1), (100, 2), (199, 2), (200, 3), (299, 3), (300, 4)):
        sb = SaveBuilder()
        sb.position("FourIsland_House2", 4, 5, facing=2)
        sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
        sb.game_stat("GAME_STAT_HATCHED_EGGS", egg_count)
        g, w = _boot_builder(sb)
        try:
            g.face("up")
            g.tap("a", gap=3)
            _drive_field_interaction(g, yesno_answer=None)
            require(g.st()["brag_stickers"]["egg"] == expected_egg,
                    f"Egg count={egg_count} expected egg sticker tier {expected_egg}, got {g.st()['brag_stickers']}")
        finally:
            _close(g, w)

    # 2. Link Win thresholds (`1 -> 1`, `19 -> 1`, `20 -> 2`, `49 -> 2`, `50 -> 3`, `99 -> 3`, `100 -> 4`) + all 3 `[4, 4, 4]` SAVE roundtrip!
    for win_count, expected_win in ((1, 1), (19, 1), (20, 2), (49, 2), (50, 3), (99, 3), (100, 4)):
        sb = SaveBuilder()
        sb.position("FourIsland_House2", 4, 5, facing=2)
        sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
        sb.game_stat("GAME_STAT_ENTERED_HOF", 220 if win_count == 100 else 0)
        sb.game_stat("GAME_STAT_HATCHED_EGGS", 320 if win_count == 100 else 0)
        sb.game_stat("GAME_STAT_LINK_BATTLE_WINS", win_count)
        g, w = _boot_builder(sb)
        save_path = w / "save.json"
        g_reload = None
        try:
            # Talk across rows 0, 1, 2 when all 3 categories qualify (Sticker Man lists unlocked brag rows!)
            for brag_row in ((0, 1, 2) if win_count == 100 else (0,)):
                g.face("up")
                g.tap("a", gap=3)
                _drive_field_interaction(g, yesno_answer=None, mchoice_row=brag_row)
            bs = g.st()["brag_stickers"]
            require(bs["link_win"] == expected_win,
                    f"Link wins={win_count} expected tier {expected_win}, got {bs}")
            if win_count == 100:
                require(bs["hof"] == 4 and bs["egg"] == 4 and bs["link_win"] == 4, f"expected all 3 max stickers: {bs}")
                save_with_menu(g)
                g.close()
                for d in getattr(g, "previous_run_dirs", []) or []:
                    shutil.rmtree(d, ignore_errors=True)
                if getattr(g, "run_dir", None):
                    shutil.rmtree(g.run_dir, ignore_errors=True)
                g = None

                g_reload = Game(save_path=save_path, cwd=w, automatic_repels=True)
                g_reload.wait("control_ready", 400)
                back = _read_trainer_card_back(g_reload)
                require(back["stickers"] == [4, 4, 4],
                        f"Cold reboot must preserve [4, 4, 4] Trainer Card Back stickers, got {back}")
        finally:
            if g is not None:
                _close(g, w)
            else:
                _close(g_reload, w, "nr07")


@case("nr08-celadon-photo-printer-4-tints-egg-unown-and-immutability",
      "Celadon Game Corner Photo Printer (17,13): <¥50 & NO/B guards, 4 tints (B ignored), Egg (412) + Unown form, & immutability")
def nr08_celadon_photo_printer():
    def _run_printer_tint(g: Game, tint_idx: int, *, test_b_ignored: bool = False):
        g.face("right")
        g.tap("a", gap=3)
        # Wait specifically for initial YES/NO (`¥50`)
        for _ in range(300):
            st = g.st()
            yn_open, _ = _yesno_open(st)
            if yn_open:
                break
            if _ack_due(st):
                g.tap("a", gap=2)
            else:
                g.step(2)
        else:
            raise AssertionError("Photo Printer YES/NO never opened")
        g.step(6)
        g.tap("a", gap=3)  # pay ¥50!

        # Wait for 4-row tint multichoice (`["NORMAL", "BLACK", "PINK", "SEPIA"]`) WITHOUT stray A taps!
        for _ in range(300):
            mc = g.st().get("mchoice")
            if mc and mc.get("items") == ["NORMAL", "BLACK", "PINK", "SEPIA"]:
                break
            if _ack_due(g.st()):
                g.tap("a", gap=2)
            else:
                g.step(2)
        else:
            raise AssertionError(f"Tint multichoice never opened: {g.st().get('mchoice')}")

        if test_b_ignored:
            g.tap("b", gap=4)
            require((g.st().get("mchoice") or {}).get("items") == ["NORMAL", "BLACK", "PINK", "SEPIA"],
                    "B on Photo Printer tint menu after paying ¥50 MUST be ignored")

        for _ in range(tint_idx):
            g.tap("down", gap=3)
        require(g.st()["mchoice"]["cursor"] == tint_idx, f"expected tint cursor {tint_idx}")
        g.tap("a", gap=3)

        # Wait through BigSmile + 60-frame PhotoFlash + "print is ready" back to Overworld
        for _ in range(400):
            st = g.st()
            if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("mchoice"):
                return
            if _ack_due(st):
                g.tap("a", gap=3)
            else:
                g.step(3)
        raise AssertionError("Photo Printer did not finish")

    # 1. `< ¥50` (`money = 49`) refuses without deducting money
    sb1 = SaveBuilder()
    sb1.money(49)
    sb1.position("CeladonCity_GameCorner", 16, 13, facing=4)
    sb1.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("right")
        g1.tap("a", gap=3)
        txt_poor = _drive_field_interaction(g1, yesno_answer=True)
        require("enough money" in txt_poor.lower() and g1.st()["money"] == 49,
                f"¥49 must refuse Photo Printer without charging: money={g1.st()['money']} txt={txt_poor!r}")
    finally:
        _close(g1, w1)

    # 2. `NO` & `B` on `YES/NO`, all 4 tints (`0..3`), `Egg (412)` + `Unown F (30005)`, & party-swap/reboot immutability!
    sb2 = SaveBuilder()
    sb2.money(500)
    sb2.position("CeladonCity_GameCorner", 16, 13, facing=4)
    sb2.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    sb2.party_add("UNOWN", 25, personality=0x00000101, moves=["HIDDEN_POWER"])  # form = (1 | (1<<2)) % 28 = 5 -> 30005!
    sb2.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])      # Egg -> 412!
    g2, w2 = _boot_builder(sb2)
    save_path = w2 / "save.json"
    g2_reload = None
    try:
        for cancel_ans in (False, "b"):
            g2.face("right")
            g2.tap("a", gap=3)
            _drive_field_interaction(g2, yesno_answer=cancel_ans)
            require(g2.st()["money"] == 500, f"Cancel ({cancel_ans!r}) must charge ¥0, got {g2.st()['money']}")

        # Print all 4 tints (`0=NORMAL`, `1=BLACK`, `2=PINK`, `3=SEPIA`), costing 4 * ¥50 = ¥200 (`500 -> 300`)!
        for t_idx in (0, 1, 2, 3):
            _run_printer_tint(g2, t_idx, test_b_ignored=(t_idx == 3))
        require(g2.st()["money"] == 300, f"4 prints must deduct 4*¥50=¥200 (500->300), got {g2.st()['money']}")

        back_before = _read_trainer_card_back(g2)
        icons = back_before["mon_species"]
        require(back_before["mon_icon_tint"] == 3, f"SEPIA must store mon_icon_tint=3: {back_before}")
        require(icons[0] == 6 and icons[1] == 417 and icons[2] == 412 and icons[3:] == [0, 0, 0],
                f"Expected [6 (CHARIZARD), 417 (UNOWN-F), 412 (EGG), 0, 0, 0], got {icons}")

        # Swap party slots 0 <-> 1 in START -> POKéMON, SAVE, and cold reboot -> printed photo stays `[6, 417, 412, 0, 0, 0]`!
        _open_start_root(g2)
        g2.menu_action_to("POKéMON")
        g2.tap("a", gap=8)
        for _ in range(60):
            if (g2.st().get("menu") or {}).get("state") == "party" and not (g2.st().get("menu") or {}).get("entry"):
                break
            g2.step(4)
        g2.tap("a", gap=4)
        g2.tap("down", gap=3)  # SWITCH
        g2.tap("a", gap=4)
        g2.tap("down", gap=3)  # slot 1
        g2.tap("a", gap=12)
        _close_start_to_overworld(g2)
        require(g2.st()["party"][0]["sp"] == "UNOWN", "live party lead must now be UNOWN")

        save_with_menu(g2)
        g2.close()
        for d in getattr(g2, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g2, "run_dir", None):
            shutil.rmtree(g2.run_dir, ignore_errors=True)
        g2 = None

        g2_reload = Game(save_path=save_path, cwd=w2, automatic_repels=True)
        g2_reload.wait("control_ready", 400)
        back_after = _read_trainer_card_back(g2_reload)
        require(back_after["mon_species"] == [6, 417, 412, 0, 0, 0] and back_after["mon_icon_tint"] == 3,
                f"Trainer Card Photo must remain immutable across party swaps & reboot: {back_after}")
    finally:
        if g2 is not None:
            _close(g2, w2)
        else:
            _close(g2_reload, w2, "nr08")


@case("nr09-saffron-fan-club-pre-hof-vs-champion-initial-3-fans-and-gym-rivals",
      "Saffron Trainer Fan Club: pre-HoF 4 non-fans vs post-HoF MeetFirstFans (scene 1->2, 3 fans) & LT. SURGE/KOGA/{RIVAL}")
def nr09_saffron_fan_club_meeting():
    # 1. Pre-HoF (`!FLAG_SYS_GAME_CLEAR`, `scene == 0`, 4 extra members hidden): only 4 members, 0 fans
    sb1 = SaveBuilder()
    sb1.position("SaffronCity_PokemonTrainerFanClub", 6, 15, facing=2)
    sb1.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb1.flag("FLAG_SYS_GAME_CLEAR", False)
    for fl in (
        "FLAG_HIDE_SAFFRON_FAN_CLUB_BLACKBELT",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_ROCKER",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_WOMAN",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_BEAUTY",
    ):
        sb1.flag(fl, True)
    g1, w1 = _boot_builder(sb1)
    try:
        require(len(g1.d.npcs()) == 5 and g1.st()["fan_club"]["num_fans"] == 0,
                f"Pre-HoF Fan Club must have 5 NPCs (4 members + Chairman) & 0 fans: npcs={len(g1.d.npcs())}, fc={g1.st()['fan_club']}")
        txt_pre = _talk_to_npc(g1, "CrushGirl")
        require("always be cheering" not in txt_pre, f"Pre-HoF CrushGirl must not be player's fan: {txt_pre!r}")
    finally:
        _close(g1, w1)

    # 2. Post-HoF first entry via Saffron door `(47, 22)` -> `'up'` into `(47, 21)`: triggers `MeetFirstFans` (`scene 1 -> 2`)!
    sb2 = SaveBuilder().postgame()
    sb2.position("SaffronCity", 47, 22, facing=2)
    g2, w2 = _boot_builder(sb2)
    try:
        require(g2.st()["fan_club"]["scene"] == 1 and g2.st()["fan_club"]["num_fans"] == 3,
                f"Fresh Champion save must start Fan Club at scene=1, num_fans=3: {g2.st()['fan_club']}")
        g2.face("up")
        g2.cmd(cmd="press_sequence", buttons=["up"] * 4)
        g2.step(24)
        meet_txt = _drive_field_interaction(g2, yesno_answer=None)
        fc = g2.st()["fan_club"]
        require(g2.st()["map"] == "SaffronCity_PokemonTrainerFanClub" and fc["scene"] == 2 and fc["num_fans"] == 3,
                f"MeetFirstFans must advance scene 1->2 keeping 3 initial fans: fc={fc} txt={meet_txt!r}")
        require("RED" in meet_txt and "fans" in meet_txt.lower(), f"MeetFirstFans must greet RED: {meet_txt!r}")

        # CrushGirl (at `(6, 15)`) cheers RED; walk north to `(7, 8)` to spawn far-table Rocker `(4,6)`, Beauty `(7,5)`, & Woman `(10,3)`!
        txt_fan = _talk_to_npc(g2, "CrushGirl")
        require("cheering for you" in txt_fan, f"Fan CrushGirl must cheer player: {txt_fan!r}")

        g2.nav_to(7, 8)
        txt_rocker = _talk_to_npc(g2, "Rocker")
        require("LT. SURGE" in txt_rocker, f"Non-fan Rocker must praise LT. SURGE: {txt_rocker!r}")

        txt_beauty = _talk_to_npc(g2, "Beauty")
        require("KOGA" in txt_beauty, f"Non-fan Beauty must praise KOGA: {txt_beauty!r}")

        txt_woman = _talk_to_npc(g2, "Woman")
        require("BLUE" in txt_woman, f"Non-fan Woman must praise rival BLUE: {txt_woman!r}")
    finally:
        _close(g2, w2, "nr09")


@case("nr10-fan-club-playtime-decay-floor-4-and-lance-victory-gain",
      "Fan Club dynamics: TryLoseFansFromPlayTime 12h decay floor at 4 fans + Lance victory TryGainNewFanFromCounter (2 -> 3)")
def nr10_fan_club_decay_and_lance_gain():
    # 1. Play-time decay (`TryLoseFansFromPlayTime`): starts with 8 fans (`0xFF00 | 0x0080`), 60 play hours elapsed -> floors at 4 fans!
    sb1 = SaveBuilder().postgame()
    sb1.position("SaffronCity", 47, 22, facing=2)
    sb1.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
    sb1.var("VAR_FANCLUB_FAN_COUNTER", 0xFF80)  # all 8 fan bits set (`num_fans == 8`)
    sb1.var("VAR_FANCLUB_LOSE_FAN_TIMER", 0)
    sb1.data["play_frames"] = 120 * 60 * 3600  # 120 play hours -> 10 decay ticks, MUST stop at floor 4!
    g1, w1 = _boot_builder(sb1)
    try:
        require(g1.st()["fan_club"]["num_fans"] == 8, f"expected 8 fans before entering club: {g1.st()['fan_club']}")
        g1.face("up")
        g1.cmd(cmd="press_sequence", buttons=["up"] * 4)
        g1.step(30)
        g1.wait("control_ready", 200)
        fc_after = g1.st()["fan_club"]
        require(fc_after["num_fans"] == 4,
                f"120h play-time decay from 8 fans MUST stop at BPRE floor of 4 fans, got {fc_after}")
    finally:
        _close(g1, w1)

    # 2. Defeating Lance (`PokemonLeague_LancesRoom` `(6, 8)`): `Script_TryGainNewFanFromCounter` (`timer 18 + 2 >= 20` -> `num_fans 2 -> 3`)!
    sb2 = SaveBuilder().postgame()
    sb2.position("PokemonLeague_LancesRoom", 6, 9, facing=2)
    sb2.data["party"] = []
    sb2.party_add("KYOGRE", 100, moves=["ICE_BEAM", "SURF", "THUNDERBOLT", "WATER_SPOUT"])
    sb2.flag("FLAG_SYS_CAN_LINK_WITH_RS", False)
    sb2.flag("FLAG_DEFEATED_LANCE", False)
    sb2.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
    # 2 fans (`0x0300`) + `got_initial_fans` (`0x0080`) + `timer = 18` (`0x0012`) = `0x0392`!
    sb2.var("VAR_FANCLUB_FAN_COUNTER", 0x0392)
    sb2.data["battle_style_set"] = True
    g2, w2 = _boot_builder(sb2)
    try:
        fc0 = g2.st()["fan_club"]
        require(fc0["num_fans"] == 2 and fc0["timer"] == 18, f"expected 2 fans & timer=18 before Lance: {fc0}")
        g2.face("up")
        g2.tap("a", gap=3)
        fought_lance = False
        for _ in range(3000):
            st = g2.st()
            if g2.in_battle_chain(st):
                fought_lance = True
                bs = st.get("battle") or {}
                if bs.get("phase") == "menu":
                    g2.battle_action("FIGHT")
                    foe = (bs.get("enemy") or {}).get("sp", "")
                    mv_idx = 2 if foe in ("GYARADOS", "CHARIZARD", "AERODACTYL") else 0
                    g2.battle_move_to(mv_idx)
                    g2.tap("a", gap=2)
                else:
                    g2.tap("a", gap=3)
            elif fought_lance and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            else:
                g2.tap("a", gap=3)
        else:
            raise AssertionError(f"Lance post-battle script did not finish: {g2.st()}")
        fc1 = g2.st()["fan_club"]
        require(fought_lance and fc1["num_fans"] == 3,
                f"Defeating Lance at timer=18 must trigger TryGainNewFanFromCounter (2 -> 3 fans), got {fc1}")
    finally:
        _close(g2, w2, "nr10")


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
    print(f"\nNPC_RECORDS_STICKERS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Daisy, Size Record, Sticker, Photo & Fan Club cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. nr01,nr10)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:68s} {desc}")
        return 0

    ensure_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
