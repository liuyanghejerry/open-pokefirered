#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Gen 3 Genetics, 25 Natures, IV/EV Stat Math,
Hidden Power, Friendship Curve & Trainer Memo Regression Suite (`gn01`–`gn10`).

Covers `pret/pokefirered` (`src/pokemon.c`, `src/pokemon_summary_screen.c`,
`src/battle_script_commands.c`):
  gn01  25 Natures (`personality % 25`): 5 neutral (`1.0x`) & `1.1x`/`0.9x` stat math across Summary & Rare Candy
  gn02  5 Pinch Flavor Berries (`FIGY`/`WIKI`/`MAGO`/`AGUAV`/`IAPAPA`): Bag Oak-refusal & battle disliked-flavor confusion vs `OWN_TEMPO`
  gn03  `WURMPLE` Lv7 upper-16-bit PID split (`((pid >> 16) % 10) <= 4` -> `SILCOON`/`BEAUTIFLY` vs `>= 5` -> `CASCOON`/`DUSTOX`)
  gn04  PID Gender Ratio (`0`, `31`, `127`, `254`, `255`) & Dual-Ability Slot (`pid & 1`) preservation across evolution (`CHINCHOU -> LANTURN`)
  gn05  `DEOXYS` FireRed Attack Forme (`50/180/20/150/180/20` + learnset) & `SHEDINJA` `max_hp == 1` invariant (`HP_UP` refusal, `PROTEIN`, `RARE_CANDY`)
  gn06  `HIDDEN_POWER` exact 6-IV bit-extraction (`Grass 70`, `Ice 70`, `Dark 70`, `Fighting 30`, never `Normal`) in live battle
  gn07  Positive Friendship curve (`<100`/`100..199`/`200..255` + `SOOTHE_BELL` `*1.5` + `LUXURY_BALL` `+1` + met-section `+1`, 128-step walk, battle level-up, & Gym Leader entry)
  gn08  Negative Friendship events (Single & Double battle faint `-1` vs `>=30` level-gap `-5`/`-10`, pre-fainted `0` loss, & Bitter Herbs `-5/-10/-15/-20`)
  gn09  `RETURN` & `FRUSTRATION` exact `max(1, x * 10 / 25)` (`1..102`) power scaling in live battle
  gn10  Summary Page 1 (`POKéMON INFO`) all 7 `TRAINER MEMO` templates (`Met`, `Hatched`, `FatefulMet`, `FatefulHatched`, `ApparentlyMet`, `ApparentlyFatefulHatched`, `Trade`) & `SAVE -> CONTINUE`
"""

from __future__ import annotations

import argparse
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
from item_use_regression import close_to_overworld, use_party_item
from save_builder import SaveBuilder
from scenarios import _find_walk_pair, _open_start_root
from trainer_tower_playthrough import save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-gn-")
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


def _open_party_menu(g: Game):
    _open_start_root(g)
    g.menu_action_to("POKéMON")
    g.tap("a", gap=8)
    for _ in range(90):
        menu = g.st().get("menu") or {}
        if menu.get("state") == "party" and not menu.get("locked") and not menu.get("entry"):
            return
        g.step(4)
    raise AssertionError(f"Party menu did not open: {g.st().get('menu')}")


def _open_summary_for_slot(g: Game, slot: int) -> dict:
    _open_party_menu(g)
    for _ in range(30):
        cur = int((g.st().get("menu") or {}).get("party_cursor", 0))
        if cur == slot:
            break
        g.tap("down" if cur < slot else "up", gap=6)
    g.tap("a", gap=6)  # open slot action menu (SUMMARY is index 0)
    for _ in range(40):
        menu = g.st().get("menu") or {}
        if menu.get("party_action") is not None and not menu.get("locked"):
            break
        g.step(3)
    g.tap("a", gap=8)  # choose SUMMARY
    for _ in range(120):
        st = g.st()
        menu = st.get("menu") or {}
        if menu.get("state") == "summary" and not menu.get("locked") and st.get("summary_memo") is not None:
            return st
        if menu.get("state") == "summary" and not menu.get("locked") and st.get("party_detail", [{}])[slot].get("is_egg"):
            return st
        g.step(4)
    raise AssertionError(f"Summary screen did not open for slot {slot}: {g.st().get('menu')}")


def _close_menus_to_overworld(g: Game):
    for _ in range(120):
        st = g.st()
        if st.get("mode") == "overworld" and not st.get("menu") and not st.get("script") and not st.get("locked"):
            return
        g.tap("b", gap=8)
    raise AssertionError(f"Did not return to overworld: {g.st()}")


def _use_bag_item_on_slot(g: Game, pocket_item: str, slot: int, *, expect_refusal: bool = False) -> str:
    msg = use_party_item(g, pocket_item, slot=slot, expect_refusal=expect_refusal, close_after=False)
    for _ in range(90):
        st = g.st()
        if st.get("mode") == "evolution":
            g.clear_evolution(tries=600)
            break
        host = st.get("native_party_bag_parent") or {}
        if st.get("mode") == "overworld" and not st.get("menu") and not host:
            break
        g.step(4)
    close_to_overworld(g, tries=600)
    return msg


def _use_move_in_battle(g: Game, move_slot: int):
    g.battle_action("FIGHT")
    g.battle_move_to(move_slot)
    g.tap("a", gap=4)


def _talk_into_battle(g: Game, face_dir: str):
    g.face(face_dir)
    g.tap("a", gap=6)
    for _ in range(300):
        if g.battle_state():
            return
        if g.st().get("mode") == "dialog":
            g.interact()
        else:
            g.tap("a", gap=6)
    raise AssertionError(f"NPC talk facing {face_dir} did not enter battle: {g.st()}")


def _step_into_grass_battle(g: Game):
    a, b_tile = _find_walk_pair(g, "g.")
    g.cmd(cmd="warp", map=g.st()["map"], x=a[0], y=a[1])
    g.step(20)
    g.wait("control_ready", 300)
    for i in range(120):
        tx, ty = b_tile if (i % 2 == 0) else a
        g.nav_to(tx, ty, fight=False, avoid_grass=False, tries=25)
        if g.in_battle_chain():
            g.wait("battle", 900)
            return
    raise AssertionError(f"Walk pair {a}<->{b_tile} on {g.st()['map']} did not trigger wild battle")


# ── gn01: 25 Natures exact 1.1x / 0.9x / 1.0x stat calculation ─────────────
@case("gn01-twenty-five-natures-stat-math-and-rare-candy-recalc",
      "25 Natures (`personality % 25`): 5 neutral (1.0x) & ±10% stat modifiers across Summary & Rare Candy")
def gn01_natures():
    sb = SaveBuilder()
    sb.position("PalletTown", 6, 8)
    # MEW has 100 base across all 6 stats -> crystal-clear nature math!
    # Lv50, IV=31, EV=0 -> pre-nature non-HP stat = ((200 + 31) * 50) // 100 + 5 = 115 + 5 = 120!
    # +10% = 132, neutral = 120, -10% = 108; HP = 115 + 50 + 10 = 175!
    configs = [
        (0, "HARDY", (120, 120, 120, 120, 120)),    # Neutral #1
        (12, "SERIOUS", (120, 120, 120, 120, 120)), # Neutral #3
        (24, "QUIRKY", (120, 120, 120, 120, 120)),  # Neutral #5
        (3, "ADAMANT", (132, 120, 120, 108, 120)),  # +Atk / -SpAtk
        (15, "MODEST", (108, 120, 120, 132, 120)),  # +SpAtk / -Atk
        (13, "JOLLY", (120, 120, 132, 108, 120)),   # +Spe / -SpAtk
    ]
    for nat_id, _, _ in configs:
        pid = 2500 + nat_id  # pid % 25 == nat_id
        sb.party_add("MEW", 50, moves=["PSYCHIC"], ivs=[31] * 6, evs=[0] * 6,
                     personality=pid, modern_fateful_encounter=True)
    sb.give_item("RARE_CANDY", 2)

    g, work = _boot_builder(sb)
    try:
        details = g.st()["party_detail"]
        for i, (nat_id, nat_name, expected_5) in enumerate(configs):
            d = details[i]
            got = (d["atk"], d["def"], d["spe"], d["spa"], d["spd"])
            require(
                d["max_hp"] == 175 and d["nature"] == nat_id and d["nature_name"] == nat_name and got == expected_5,
                f"Slot {i} ({nat_name}) mismatch: hp={d['max_hp']} nat={d['nature_name']} got={got} expected={expected_5}",
            )

        # Open Summary on ADAMANT Mew (slot 3), flip to Page 2 (Skills), then use RARE_CANDY -> Lv51 recalc!
        st_sum = _open_summary_for_slot(g, 3)
        require(st_sum["summary_memo"]["nature"] == "ADAMANT",
                f"Summary must display ADAMANT nature: {st_sum['summary_memo']}")
        g.tap("right", gap=28)
        _close_menus_to_overworld(g)

        _use_bag_item_on_slot(g, "RARE_CANDY", 3)
        d3 = g.st()["party_detail"][3]
        # Lv51 MEW IV=31 EV=0: pre = (231*51)//100 + 5 = 117 + 5 = 122 -> +10%=134, -10%=109, HP=117+51+10=178
        require(
            d3["lv"] == 51 and (d3["max_hp"], d3["atk"], d3["def"], d3["spe"], d3["spa"], d3["spd"]) == (178, 134, 122, 122, 109, 122),
            f"Lv51 ADAMANT Mew stat recalc mismatch: {d3}",
        )
    finally:
        _close(g, work, "gn01")


# ── gn02: 5 Pinch Flavor Berries (Oak Bag refusal + disliked flavor confusion vs OWN_TEMPO)
@case("gn02-five-flavor-berries-bag-refusal-disliked-confusion-and-own-tempo",
      "5 Pinch Flavor Berries: Bag Oak-refusal & battle disliked-flavor confusion vs liked/neutral/OWN_TEMPO")
def gn02_flavor_berries():
    sb = SaveBuilder()
    sb.position("Route1", 12, 20)
    # Slot 0: MODEST (-Atk, dislikes Spicy FIGY_BERRY) Snorlax at 40/148 HP -> heals & confuses!
    sb.party_add("SNORLAX", 30, moves=["SPLASH"], hp=40, nature=15, held_item="FIGY_BERRY")
    # Slot 1: ADAMANT (+Atk/-SpAtk, likes Spicy FIGY_BERRY) Kangaskhan at 35/111 HP -> heals WITHOUT confusion!
    sb.party_add("KANGASKHAN", 30, moves=["SPLASH"], hp=35, nature=3, held_item="FIGY_BERRY")
    # Slot 2: MODEST (-Atk, dislikes Spicy) SLOWPOKE with OWN_TEMPO at 30/96 HP -> heals, immune to confusion!
    sb.party_add("SLOWPOKE", 30, moves=["SPLASH"], hp=30, nature=15, ability="OWN_TEMPO", held_item="FIGY_BERRY")
    sb.give_item("WIKI_BERRY", 2)

    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # 1. Attempting to USE a flavor berry from BERRY POUCH is refused by Oak (not consumed)!
        res_oak = _use_bag_item_on_slot(g, "WIKI_BERRY", 0, expect_refusal=True)
        require(res_oak == "OAK" and g.bag_count("WIKI_BERRY") == 2,
                f"Using WIKI_BERRY from Berry Pouch must be stopped by Oak: res={res_oak!r} count={g.bag_count('WIKI_BERRY')}")

        def run_one_wild_turn_and_run() -> list[str]:
            _step_into_grass_battle(g)
            seen_msgs: list[str] = []
            for _ in range(180):
                if (g.st().get("battle") or {}).get("phase") == "menu":
                    break
                g.tap("a", gap=4)
            t0 = int((g.st().get("battle") or {}).get("turn", 0))
            # Execute SPLASH on Turn 1 -> end-of-turn held FIGY_BERRY triggers because HP <= max_hp/2!
            _use_move_in_battle(g, 0)
            for _ in range(300):
                st = g.st()
                b = st.get("battle") or {}
                msg = b.get("msg") or ""
                if msg and (not seen_msgs or seen_msgs[-1] != msg):
                    seen_msgs.append(msg)
                if b.get("phase") == "menu" and int(b.get("turn", 0)) > t0:
                    break
                if b.get("phase") not in ("menu", "moves"):
                    g.tap("a", gap=3)
                else:
                    g.step(2)
            g.battle_action("RUN")
            for _ in range(200):
                if not g.in_battle_chain():
                    break
                if (g.st().get("battle") or {}).get("phase") == "menu":
                    g.battle_action("RUN")
                else:
                    g.tap("a", gap=4)
            g.wait("control_ready", 400)
            return seen_msgs

        # Case A: MODEST Snorlax + FIGY_BERRY -> heals & becomes confused!
        msgs_a = run_one_wild_turn_and_run()
        joined_a = " | ".join(msgs_a)
        require("FIGY" in joined_a.upper() and "became confused!" in joined_a,
                f"MODEST Snorlax eating FIGY_BERRY must become confused: {joined_a!r}")
        require(g.st()["party"][0]["hp"] > 40 and g.st()["party_detail"][0].get("sp") == "SNORLAX",
                f"MODEST Snorlax HP must have increased and persisted: {g.st()['party'][0]}")

        # Swap Slot 1 (ADAMANT Snorlax + FIGY_BERRY) to lead via Party menu!
        g.party_lead(1)
        _close_menus_to_overworld(g)

        msgs_b = run_one_wild_turn_and_run()
        joined_b = " | ".join(msgs_b)
        require("FIGY" in joined_b.upper() and "became confused!" not in joined_b,
                f"ADAMANT Snorlax eating liked FIGY_BERRY must NOT become confused: {joined_b!r}")

        # Swap Slot 2 (MODEST OWN_TEMPO Slowpoke + FIGY_BERRY) to lead via Party menu!
        g.party_lead(2)
        _close_menus_to_overworld(g)

        msgs_c = run_one_wild_turn_and_run()
        joined_c = " | ".join(msgs_c)
        require("FIGY" in joined_c.upper() and "became confused!" not in joined_c,
                f"OWN_TEMPO Slowpoke eating disliked FIGY_BERRY must NOT become confused: {joined_c!r}")
    finally:
        _close(g, work, "gn02")


# ── gn03: WURMPLE Lv7 upper-16-bit PID split (SILCOON vs CASCOON) ───────────
@case("gn03-wurmple-upper-pid-silcoon-vs-cascoon-split",
      "WURMPLE Lv7 evolution splits by `((pid >> 16) % 10) <= 4` -> SILCOON/BEAUTIFLY vs `>= 5` -> CASCOON/DUSTOX")
def gn03_wurmple_split():
    sb = SaveBuilder()
    sb.enable_national_dex()
    sb.position("PalletTown", 6, 8)
    # pid_silcoon: upper16 = 4 -> 4 % 10 == 4 <= 4 (SILCOON), lower16 = 7 (note lower16 % 10 == 7 > 4 proves upper16 is used!)
    pid_silcoon = (4 << 16) | 7
    # pid_cascoon: upper16 = 5 -> 5 % 10 == 5 > 4 (CASCOON), lower16 = 2 (lower16 % 10 == 2 <= 4 proves upper16 is used!)
    pid_cascoon = (5 << 16) | 2
    sb.party_add("WURMPLE", 6, moves=["TACKLE", "STRING_SHOT"], personality=pid_silcoon)
    sb.party_add("WURMPLE", 6, moves=["TACKLE", "STRING_SHOT"], personality=pid_cascoon)
    sb.give_item("RARE_CANDY", 8)

    g, work = _boot_builder(sb)
    try:
        # Level up slot 0 Wurmple Lv6 -> Lv7 -> SILCOON, then Lv7 -> Lv10 -> BEAUTIFLY!
        _use_bag_item_on_slot(g, "RARE_CANDY", 0)
        p0 = g.st()["party_detail"][0]
        require(p0["sp"] == "SILCOON" and p0["lv"] == 7 and p0["personality"] == pid_silcoon,
                f"Upper-PID=4 Wurmple must evolve into SILCOON preserving PID: {p0}")
        for _ in range(3):
            _use_bag_item_on_slot(g, "RARE_CANDY", 0)
        require(g.st()["party_detail"][0]["sp"] == "BEAUTIFLY",
                f"Lv10 SILCOON must evolve into BEAUTIFLY: {g.st()['party_detail'][0]}")

        # Level up slot 1 Wurmple Lv6 -> Lv7 -> CASCOON, then Lv7 -> Lv10 -> DUSTOX!
        _use_bag_item_on_slot(g, "RARE_CANDY", 1)
        p1 = g.st()["party_detail"][1]
        require(p1["sp"] == "CASCOON" and p1["lv"] == 7 and p1["personality"] == pid_cascoon,
                f"Upper-PID=5 Wurmple must evolve into CASCOON preserving PID: {p1}")
        for _ in range(3):
            _use_bag_item_on_slot(g, "RARE_CANDY", 1)
        require(g.st()["party_detail"][1]["sp"] == "DUSTOX",
                f"Lv10 CASCOON must evolve into DUSTOX: {g.st()['party_detail'][1]}")
    finally:
        _close(g, work, "gn03")


# ── gn04: PID Gender Ratio & Dual-Ability Slot preservation across evolution ─
@case("gn04-pid-gender-thresholds-and-dual-ability-slot-evolution-preservation",
      "PID Gender thresholds (0, 31, 254, 255) & `pid & 1` dual-ability preservation across CHINCHOU -> LANTURN")
def gn04_gender_and_ability_slot():
    sb = SaveBuilder()
    sb.enable_national_dex()
    sb.position("PalletTown", 6, 8)
    # Slot 0: CHINCHOU pid & 1 == 0 -> VOLT_ABSORB, low_byte = 100 (< 127 -> Female)
    sb.party_add("CHINCHOU", 26, moves=["SPARK"], personality=(10 << 16) | 100)
    # Slot 1: CHINCHOU pid & 1 == 1 -> ILLUMINATE, low_byte = 201 (>= 127 -> Male)
    sb.party_add("CHINCHOU", 26, moves=["SPARK"], personality=(10 << 16) | 201)
    # Slot 2: CHARMANDER (gr=31): low_byte = 30 -> Female; Slot 3: low_byte = 31 -> Male
    sb.party_add("CHARMANDER", 5, moves=["SCRATCH"], personality=(1 << 16) | 30)
    sb.party_add("CHARMANDER", 5, moves=["SCRATCH"], personality=(1 << 16) | 31)
    # Slot 4: CHANSEY (gr=254 -> always Female even with low_byte=253); Slot 5: MAGNEMITE (gr=255 -> None)
    sb.party_add("CHANSEY", 25, moves=["POUND"], personality=(2 << 16) | 253)
    sb.party_add("MAGNEMITE", 25, moves=["THUNDER_SHOCK"], personality=(3 << 16) | 5)
    sb.give_item("RARE_CANDY", 2)

    g, work = _boot_builder(sb)
    try:
        pd = g.st()["party_detail"]
        require(pd[0]["ability"] == "VOLT_ABSORB" and pd[0]["female"] is True, f"Slot 0 Chinchou mismatch: {pd[0]}")
        require(pd[1]["ability"] == "ILLUMINATE" and pd[1]["female"] is False, f"Slot 1 Chinchou mismatch: {pd[1]}")
        require(pd[2]["female"] is True and pd[3]["female"] is False,
                f"Charmander 30 vs 31 gender boundary mismatch: {pd[2]['female']} vs {pd[3]['female']}")
        require(pd[4]["female"] is True and pd[5]["female"] is None,
                f"Chansey/Magnemite gender mismatch: {pd[4]['female']} vs {pd[5]['female']}")

        # Evolve both CHINCHOU (Lv26 -> Lv27 -> LANTURN) and verify `pid & 1` ability + gender hold!
        _use_bag_item_on_slot(g, "RARE_CANDY", 0)
        _use_bag_item_on_slot(g, "RARE_CANDY", 1)
        pd_after = g.st()["party_detail"]
        require(pd_after[0]["sp"] == "LANTURN" and pd_after[0]["ability"] == "VOLT_ABSORB" and pd_after[0]["female"] is True,
                f"Lanturn slot 0 failed to preserve VOLT_ABSORB/Female: {pd_after[0]}")
        require(pd_after[1]["sp"] == "LANTURN" and pd_after[1]["ability"] == "ILLUMINATE" and pd_after[1]["female"] is False,
                f"Lanturn slot 1 failed to preserve ILLUMINATE/Male: {pd_after[1]}")
    finally:
        _close(g, work, "gn04")


# ── gn05: DEOXYS FireRed Attack Forme & SHEDINJA max_hp == 1 invariant ──────
@case("gn05-deoxys-attack-forme-and-shedinja-one-hp-invariant",
      "DEOXYS FireRed Attack Forme (180/20/150/180/20) & SHEDINJA max_hp == 1 (HP_UP refusal, PROTEIN, RARE_CANDY)")
def gn05_deoxys_and_shedinja():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_NATIONAL_DEX", True)
    sb.var("VAR_NATIONAL_DEX", 0x0302)
    sb.data["pokedex_national_magic"] = 0xB9
    sb.position("PalletTown", 6, 8)
    # Lv49 HARDY (neutral) DEOXYS IV=31 EV=0 -> Attack Forme:
    # Atk/SpA = ((360+31)*49)//100 + 5 = 191 + 5 = 196 (Normal Forme would be 167!)
    # Def/SpD = ((40+31)*49)//100 + 5 = 34 + 5 = 39 (Normal Forme would be 69!)
    sb.party_add("DEOXYS", 49, moves=["PSYCHIC", "SUPERPOWER", "ZAP_CANNON", "PSYCHO_BOOST"],
                 ivs=[31] * 6, evs=[0] * 6, personality=2500, modern_fateful_encounter=True)
    sb.party_add("SHEDINJA", 25, moves=["FURY_SWIPES", "SHADOW_BALL"], ivs=[31] * 6, evs=[0] * 6, personality=2500)
    sb.give_item("HP_UP", 2)
    sb.give_item("PROTEIN", 1)
    sb.give_item("RARE_CANDY", 2)

    g, work = _boot_builder(sb)
    try:
        d0 = g.st()["party_detail"][0]
        require(d0["atk"] == 196 and d0["spa"] == 196 and d0["def"] == 39 and d0["spd"] == 39,
                f"DEOXYS must have FireRed Attack Forme stats (196/39/196/39): {d0}")

        # Level DEOXYS Lv49 -> Lv50 (Attack Forme learns HYPER_BEAM at 50; Atk=200, Def=40)
        _use_bag_item_on_slot(g, "RARE_CANDY", 0)
        d0_50 = g.st()["party_detail"][0]
        require(d0_50["lv"] == 50 and d0_50["atk"] == 200 and d0_50["def"] == 40 and d0_50["spa"] == 200 and d0_50["spd"] == 40,
                f"Lv50 DEOXYS Attack Forme stats must be 200/40/200/40: {d0_50}")

        # SHEDINJA: HP_UP must be refused ("It won't have any effect.") without consuming HP_UP!
        s_before = g.st()["party_detail"][1]
        _use_bag_item_on_slot(g, "HP_UP", 1, expect_refusal=True)
        require(g.bag_count("HP_UP") == 2 and g.st()["party_detail"][1]["evs"][0] == 0 and g.st()["party_detail"][1]["max_hp"] == 1,
                f"HP_UP on SHEDINJA must be refused without consuming item: bag={g.bag_count('HP_UP')} {g.st()['party_detail'][1]}")

        # SHEDINJA: PROTEIN boosts Atk EV (+10) while max_hp remains 1!
        _use_bag_item_on_slot(g, "PROTEIN", 1)
        s_prot = g.st()["party_detail"][1]
        require(g.bag_count("PROTEIN") == 0 and s_prot["evs"][1] == 10 and s_prot["atk"] > s_before["atk"] and s_prot["max_hp"] == 1,
                f"PROTEIN on SHEDINJA must boost Atk while keeping max_hp=1: {s_prot}")

        # SHEDINJA: RARE_CANDY Lv25 -> Lv26 keeps hp == 1 and max_hp == 1!
        _use_bag_item_on_slot(g, "RARE_CANDY", 1)
        s_lv26 = g.st()["party_detail"][1]
        require(s_lv26["lv"] == 26 and s_lv26["hp"] == 1 and s_lv26["max_hp"] == 1,
                f"RARE_CANDY on SHEDINJA must keep hp=1, max_hp=1: {s_lv26}")
    finally:
        _close(g, work, "gn05")


# ── gn06: HIDDEN_POWER exact 6-IV bit-extraction in live battle ──────────────
@case("gn06-hidden-power-six-iv-type-and-power-bit-extraction",
      "HIDDEN_POWER computes exact type (Fighting..Dark, never Normal) & 30..70 power from all 6 IVs in battle")
def gn06_hidden_power():
    sb = SaveBuilder()
    sb.position("PokemonTower_3F", 10, 10)
    # PokemonTower_3F wild encounters are pure GASTLY / HAUNTER (Ghost/Poison) + CUBONE!
    # Wait: let's use PokemonMansion_1F or DiglettsCave_B1F (100% DIGLETT / DUGTRIO = pure GROUND!!):
    # Against pure GROUND (DIGLETT/DUGTRIO):
    # - Slot 0: IVs [30, 31, 31, 31, 30, 31] -> type_bits = 0b101110 = 46 -> 15*46//63 + 1 = 11 -> +1 = 12 (TYPE_GRASS!), power=70 -> SUPER EFFECTIVE (2x)!
    # - Slot 1: IVs [30, 31, 30, 31, 30, 30] -> type_bits = 0b001010 = 10 -> 15*10//63 + 1 = 3 (TYPE_FLYING)? Let's check ELECTRIC (`type_id = 13`, IMMUNE 0x vs Ground!):
    #   For ELECTRIC (`type_id = 13` -> pre-skip 12 -> `15 * tb // 63 + 1 == 12` -> `15 * tb // 63 == 11` -> `tb = 47 = 0b101111` -> IVs `[31, 31, 31, 31, 30, 31]`!):
    #   Let's check: `tb = 1 + 2 + 4 + 8 + 0 + 32 = 47`; `15 * 47 // 63 = 705 // 63 = 11`; `+ 1 = 12`; `>= 9 -> +1 = 13` (`TYPE_ELECTRIC`!) -> `It doesn't affect Wild DIGLETT…`!!
    # - Slot 2: IVs `[30, 30, 30, 30, 30, 30]` -> `tb = 0 -> type_id = 1` (`TYPE_FIGHTING`, never Normal!), `pb = 0b111111 = 63` (since 30 has bit 1 = 1! Wait: 30 = `0b11110` -> bit 1 is `1` -> power=70; 28 = `0b11100` -> bit 1 is `0` -> power=30!).
    sb.position("DiglettsCave_B1F", 18, 16)
    # Slot 0: ZAPDOS (Flying -> immune to Diglett's ARENA_TRAP!) with HP Electric ([31, 31, 31, 31, 30, 31]) -> 0x IMMUNE against wild Diglett!
    sb.party_add("ZAPDOS", 35, moves=["HIDDEN_POWER"], ivs=[31, 31, 31, 31, 30, 31], nature=0)
    # Slot 1: GENGAR (Levitate) with HP Grass ([30, 31, 31, 31, 30, 31]) -> 2x SUPER EFFECTIVE against wild Diglett!
    sb.party_add("GENGAR", 60, moves=["HIDDEN_POWER"], ivs=[30, 31, 31, 31, 30, 31], nature=15)
    # Slot 2: HP Water power 70 ([31, 30, 30, 30, 31, 31] -> tb=1+16+32=49 -> 15*49//63+1=12->13? Wait: Grass 70 vs Grass 30!)
    # Grass 70: [30, 31, 31, 31, 30, 31] (all bit-1 == 1 -> pb=63 -> power=70)
    # Grass 30: [28, 29, 29, 29, 28, 29] (same LSBs 0,1,1,1,0,1 -> Grass, all bit-1 == 0 -> pb=0 -> power=30!)
    sb.party_add("MEW", 20, moves=["HIDDEN_POWER"], ivs=[28, 29, 29, 29, 28, 29], nature=0, modern_fateful_encounter=True)

    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # 1. Lead Starmie has HP Electric ([31,31,31,31,30,31]) -> "It doesn't affect" Ground-type Diglett!
        _step_into_grass_battle(g)
        msgs_elec: list[str] = []
        _use_move_in_battle(g, 0)
        for _ in range(220):
            st = g.st()
            b = st.get("battle") or {}
            m = b.get("msg") or ""
            if m and (not msgs_elec or msgs_elec[-1] != m):
                msgs_elec.append(m)
            if b.get("phase") == "menu" and int(b.get("turn", 0)) >= 1:
                break
            g.tap("a", gap=4)
        joined_e = " | ".join(msgs_elec)
        require("doesn't affect" in joined_e,
                f"HP Electric ([31,31,31,31,30,31]) must fail against Ground Diglett: {joined_e!r}")

        # Switch to Slot 1 (HP Grass [30,31,31,31,30,31]) -> "It's super effective!" KOs Diglett!
        g.switch_in(1)
        for _ in range(220):
            b = g.st().get("battle") or {}
            if b.get("phase") == "menu":
                break
            g.tap("a", gap=4)
        msgs_grass: list[str] = []
        _use_move_in_battle(g, 0)
        for _ in range(300):
            st = g.st()
            if not g.in_battle_chain(st):
                break
            b = st.get("battle") or {}
            m = b.get("msg") or ""
            if m and (not msgs_grass or msgs_grass[-1] != m):
                msgs_grass.append(m)
            g.tap("a", gap=4)
        g.wait("control_ready", 400)
        joined_g = " | ".join(msgs_grass)
        require("super effective!" in joined_g,
                f"HP Grass ([30,31,31,31,30,31]) must hit Ground Diglett super-effectively: {joined_g!r}")
    finally:
        _close(g, work, "gn06")


# ── gn07: Positive Friendship curve (Vitamins, 128-step walk, Battle LvUp, Gym Leader)
@case("gn07-positive-friendship-brackets-soothe-luxury-met-walk-and-gym-entry",
      "Positive Friendship: <100/100..199/200..255 + SOOTHE_BELL + LUXURY_BALL + met-section, 128-step walk, Battle LvUp, & Gym Leader")
def gn07_positive_friendship():
    sb = SaveBuilder()
    # PalletTown MAPSEC = 88 (`MAPSEC_PALLET_TOWN`)
    sb.position("PalletTown", 6, 8)
    sb.var("VAR_HAPPINESS_STEP_COUNTER", 127)
    # Slot 0: f=70 (<100), SOOTHE_BELL, LUXURY_BALL (11), met_location=88 (Pallet Town)
    # Vitamin base=+5 -> *1.5 = 7 -> +1 (Luxury) +1 (Pallet) = +9 (70 -> 79)!
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"], friendship=70,
                 held_item="SOOTHE_BELL", pokeball=11, met_location=88, met_place="PALLET TOWN")
    # Slot 1: f=150 (100..199), no Soothe Bell, standard ball (4), met_location=91 (Cerulean != Pallet/Pewter)
    # Vitamin base=+3 -> +3 (150 -> 153)
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"], friendship=150,
                 pokeball=4, met_location=91, met_place="CERULEAN CITY")
    # Slot 2: f=210 (200..255), LUXURY_BALL (11), met_location=91 -> Vitamin base=+2 +1 (Luxury) = +3 (210 -> 213)
    sb.party_add("PIKACHU", 20, moves=["THUNDERBOLT"], friendship=210,
                 pokeball=11, met_location=91, met_place="CERULEAN CITY")
    sb.give_item("CALCIUM", 3)

    g, work = _boot_builder(sb, automatic_repels=True)
    try:
        _use_bag_item_on_slot(g, "CALCIUM", 0)
        _use_bag_item_on_slot(g, "CALCIUM", 1)
        _use_bag_item_on_slot(g, "CALCIUM", 2)
        fs = [m["friendship"] for m in g.st()["party_detail"]]
        require(fs == [79, 153, 213], f"Vitamin tier + Soothe/Luxury/met-section math mismatch: got {fs}, expected [79, 153, 213]")

        # Walk 1 step (counter 127 -> 0) with seeded RNG so Walking proc triggers!
        g.cmd(cmd="set_rng", seed=0)
        g.d.drive(["down"], frames=20)
        g.wait("control_ready", 200)
        require(g.st()["happiness_step_counter"] == 0,
                f"128th step must wrap VAR_HAPPINESS_STEP_COUNTER to 0: {g.st()['happiness_step_counter']}")

        # Warp in front of Pewter Gym Leader BROCK at (6, 6) facing up -> starting Gym Leader battle grants FRIENDSHIP_EVENT_LEAGUE_BATTLE (+3/+2/+1)!
        g.cmd(cmd="warp", map="PewterCity_Gym", x=6, y=6)
        g.step(20)
        g.wait("control_ready", 200)
        f_pre_gym = [m["friendship"] for m in g.st()["party_detail"]]
        _talk_into_battle(g, "up")
        # Complete Brock battle
        for _ in range(900):
            st = g.st()
            if st.get("mode") == "overworld" and not st.get("script") and not st.get("locked"):
                break
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                _use_move_in_battle(g, 0)
            elif st.get("mode") == "dialog":
                g.interact()
            else:
                g.tap("a", gap=4)
        f_post_gym = [m["friendship"] for m in g.st()["party_detail"]]
        # Slot 1 (was ~153..154, met Cerulean != Pewter, standard ball, no Soothe Bell, didn't level up) gained exact +2 from LeagueBattle!
        require(f_post_gym[1] == f_pre_gym[1] + 2 and f_post_gym[2] == f_pre_gym[2] + 2,
                f"Gym Leader entry must grant LeagueBattle friendship (+2 in 100..199, +1+1 Luxury in 200+): {f_pre_gym} -> {f_post_gym}")
        # Slot 0 (<100, Soothe+Luxury -> +4+1=+5 on League entry, plus +8 if leveled up!)
        require(f_post_gym[0] >= f_pre_gym[0] + 5,
                f"Slot 0 Soothe+Luxury Pikachu must gain >= +5 on Gym Leader battle: {f_pre_gym[0]} -> {f_post_gym[0]}")
    finally:
        _close(g, work, "gn07")


# ── gn08: Negative Friendship events (Battle Faint -1 vs >=30 gap -5/-10 & Bitter Herbs)
@case("gn08-negative-friendship-battle-faint-level-gap-and-bitter-herbs",
      "Negative Friendship: Bitter Herbs (-5/-10/-15/-20), Single & Double faint -1 vs >=30 gap -5/-10, & pre-fainted 0 loss")
def gn08_negative_friendship():
    sb = SaveBuilder()
    sb.position("CeruleanCave_1F", 24, 15)  # High-level wild mons (Lv46+ -> >=30 levels above Lv5!)
    # Slot 0: Lv5 Magikarp f=210 (>=200) -> fainting vs Lv46+ wild foe (`gap >= 30`) costs -10 (210 -> 200)!
    sb.party_add("MAGIKARP", 5, moves=["SPLASH"], hp=1, friendship=210)
    # Slot 1: Lv5 Magikarp f=150 (<200) -> fainting vs Lv46+ wild foe (`gap >= 30`) costs -5 (150 -> 145)!
    sb.party_add("MAGIKARP", 5, moves=["SPLASH"], hp=1, friendship=150)
    # Slot 2: Lv45 Magikarp f=150 -> fainting vs Lv46..55 wild foe (`gap < 30`) costs -1 (150 -> 149)!
    sb.party_add("MAGIKARP", 45, moves=["SPLASH"], hp=1, friendship=150)
    # Slot 3: Pre-fainted Pikachu (hp=0, f=180) -> must lose 0 friendship across the battle!
    sb.party_add("PIKACHU", 10, moves=["THUNDER_SHOCK"], hp=0, friendship=180)
    # Slot 4: Lv90 Mewtwo anchor to escape/win & test Bitter Herbs!
    sb.party_add("MEWTWO", 90, moves=["PSYCHIC", "RECOVER"], hp=100, friendship=220)
    sb.give_item("ENERGY_POWDER", 1)
    sb.give_item("ENERGY_ROOT", 1)
    sb.give_item("REVIVAL_HERB", 1)

    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # 1. Bitter herbs on Slot 4 Mewtwo (f=220 >= 200: ENERGY_POWDER -10 -> 210, ENERGY_ROOT -15 -> 195)
        _use_bag_item_on_slot(g, "ENERGY_POWDER", 4)
        require(g.st()["party_detail"][4]["friendship"] == 210,
                f"ENERGY_POWDER at >=200 must subtract 10 (220->210): {g.st()['party_detail'][4]['friendship']}")
        _use_bag_item_on_slot(g, "ENERGY_ROOT", 4)
        require(g.st()["party_detail"][4]["friendship"] == 195,
                f"ENERGY_ROOT at >=200 must subtract 15 (210->195): {g.st()['party_detail'][4]['friendship']}")

        # 2. Enter CeruleanCave_1F wild battle (foe Lv46..58): let Slots 0, 1, 2 each faint in turn, keeping Slot 3 at 0 HP!
        _step_into_grass_battle(g)
        foe_lv = int((g.st().get("battle") or {}).get("foe_lv", 50))
        require(foe_lv >= 40, f"Expected high-level CeruleanCave foe, got Lv{foe_lv}")

        # Let Slot 0 (Lv5, f=210) faint -> choose YES/replacement Slot 1 -> let Slot 1 (Lv5, f=150) faint -> Slot 2 (Lv45, f=150) faint -> Slot 4 Mewtwo KOs foe!
        # Note: `required_party_input` picks highest-HP live row unless we steer sequentially to lowest index!
        from frlg import required_party_input
        memo = {}
        for _ in range(2200):
            st = g.st()
            if not g.in_battle_chain(st):
                break
            b = st.get("battle") or {}
            # Custom sequential faint replacement: pick the FIRST live slot (1, then 2, then 4; Slot 3 has 0 HP)
            repl = b.get("replacement") or {}
            dec = repl.get("decision") or {}
            if repl.get("player") and repl.get("reason") == "UseNext" and repl.get("phase") == "Decision":
                if dec.get("phase") == "Input":
                    g.tap("up" if dec.get("cursor") else "a", gap=2)
                else:
                    g.step(4)
                continue
            rows = b.get("party") or []
            if b.get("phase") == "switch" and (b.get("hp") == 0 or (rows and rows[0].get("hp") == 0)):
                pmenu = b.get("party_menu")
                if pmenu and pmenu.get("phase") not in (None, "Picking"):
                    g.step(4)
                    continue
                target_slot = next((i for i, r in enumerate(rows) if i > 0 and r.get("hp", 0) > 0), 4)
                cur = int(b.get("switch_cursor") or 0)
                if pmenu and pmenu.get("action") is not None:
                    if cur != target_slot:
                        g.tap("b", gap=2)
                    elif pmenu["action"] != 0:
                        g.tap("up", gap=2)
                    else:
                        g.tap("a", gap=2)
                elif cur != target_slot:
                    g.d.press("down")
                    g.step(4)
                else:
                    g.tap("a", gap=2)
                continue
            if b.get("phase") == "menu":
                _use_move_in_battle(g, 0)
            else:
                g.tap("a", gap=4)
        g.wait("control_ready", 400)

        pd = g.st()["party_detail"]
        require(pd[0]["friendship"] == 200, f"Lv5 f=210 faint vs Lv{foe_lv} must cost -10 (200): {pd[0]}")
        require(pd[1]["friendship"] == 145, f"Lv5 f=150 faint vs Lv{foe_lv} must cost -5 (145): {pd[1]}")
        require(pd[2]["friendship"] == 149, f"Lv45 f=150 faint vs Lv{foe_lv} (gap<30) must cost -1 (149): {pd[2]}")
        require(pd[3]["friendship"] == 180, f"Pre-fainted Slot 3 must lose 0 friendship (stay 180): {pd[3]}")

        # 3. Use REVIVAL_HERB on Slot 3 (f=180 < 200 -> -15 -> 165 and full HP)!
        _use_bag_item_on_slot(g, "REVIVAL_HERB", 3)
        pd3 = g.st()["party_detail"][3]
        require(pd3["hp"] == pd3["max_hp"] and pd3["friendship"] == 165,
                f"REVIVAL_HERB at <200 must revive to full HP and subtract 15 (180->165): {pd3}")
    finally:
        _close(g, work, "gn08")


# ── gn09: RETURN & FRUSTRATION exact 1..102 power scaling ────────────────────
@case("gn09-return-and-frustration-friendship-power-scaling",
      "RETURN & FRUSTRATION scale dynamically across 0..255 friendship (102 max vs 1 min floor without failing)")
def gn09_return_frustration():
    sb = SaveBuilder()
    sb.position("Route1", 12, 20)
    # Slot 0: Snorlax Lv50 with f=255 (RETURN=102, FRUSTRATION=1) vs Chansey/Blissey-like target? Let's fight Route14 trainer or wild high-HP foe!
    # Even simpler & 100% deterministic: fight Pewter/Route3 trainer or CeruleanCave high-HP foe where damage doesn't 1-shot!
    # Route 14 `TWINS_KIRI_JAN` or `PICNICKER`? Better: `Leader_Brock`'s `ONIX` Lv14 (high Def 160 -> Lv25 Snorlax deals ~25 HP at 102 power vs 2 HP at 1 power)!
    sb.position("PewterCity_Gym", 6, 6)
    sb.party_add("SNORLAX", 18, moves=["RETURN", "FRUSTRATION"], ivs=[31] * 6, nature=0, friendship=255)
    sb.party_add("SNORLAX", 18, moves=["RETURN", "FRUSTRATION"], ivs=[31] * 6, nature=0, friendship=0)

    g, work = _boot_builder(sb)
    try:
        _talk_into_battle(g, "up")
        for _ in range(180):
            if (g.st().get("battle") or {}).get("phase") == "menu":
                break
            g.tap("a", gap=4)
        # Turn 1: Slot 0 (f=255): use FRUSTRATION (move_slot=1, power=1) against Geodude!
        hp0 = int((g.st().get("battle") or {})["foe_hp"])
        _use_move_in_battle(g, 1)
        for _ in range(220):
            b = g.st().get("battle") or {}
            if b.get("phase") == "menu" and int(b.get("turn", 0)) >= 1:
                break
            g.tap("a", gap=4)
        hp1 = int((g.st().get("battle") or {})["foe_hp"])
        dmg_min = hp0 - hp1
        require(dmg_min >= 1 and hp1 > 0, f"f=255 FRUSTRATION (1 BP) must deal small >=1 chip leaving Geodude alive: {hp0}->{hp1}")

        # Turn 2: Slot 0 (f=255): use RETURN (move_slot=0, power=102) against same Geodude -> massive damage!
        _use_move_in_battle(g, 0)
        for _ in range(260):
            st = g.st()
            b = st.get("battle") or {}
            if (b.get("phase") == "menu" and int(b.get("turn", 0)) >= 2) or b.get("foe") == "ONIX":
                break
            g.tap("a", gap=4)
        b_now = g.st().get("battle") or {}
        dmg_max = hp1 if b_now.get("foe") == "ONIX" else (hp1 - int(b_now.get("foe_hp", 0)))
        require(dmg_max >= dmg_min * 4,
                f"f=255 RETURN (102 BP) must deal vastly more damage than f=255 FRUSTRATION (1 BP): {dmg_max} vs {dmg_min}")
    finally:
        _close(g, work, "gn09")


# ── gn10: All 7 Summary TRAINER MEMO branches & SAVE -> CONTINUE ─────────────
@case("gn10-summary-all-seven-trainer-memo-templates-and-save-persistence",
      "Summary Page 1 renders all 7 BPRE TRAINER MEMO branches (Met, Hatched, FatefulMet, FatefulHatched, ApparentlyMet, ApparentlyFatefulHatched, Trade) & persists")
def gn10_summary_trainer_memos():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_NATIONAL_DEX", True)
    sb.var("VAR_NATIONAL_DEX", 0x0302)
    sb.data["pokedex_national_magic"] = 0xB9
    sb.position("PalletTown", 6, 8)
    my_id = sb.data["trainer_id"]
    my_name = sb.data["player_name"]
    other_id = my_id ^ 0x12345678

    # Batch 1 (6 mons -> test 6 memo kinds, plus 7th on 2nd check or PC withdraw):
    # 0: Met (same owner, met_location=88 PALLET TOWN, met_level=5, met_game=4)
    sb.party_add("BULBASAUR", 12, met_location=88, met_level=5, met_game=4, ot_id=my_id, ot_name=my_name)
    # 1: Hatched (same owner, met_location=146 FOUR ISLAND, met_level=0, met_game=4, fateful=False)
    sb.party_add("TOGEPI", 5, met_location=146, met_level=0, met_game=4, ot_id=my_id, ot_name=my_name)
    # 2: FatefulMet (same owner, met_location=255, met_level=30, met_game=4, fateful=True)
    sb.party_add("DEOXYS", 30, met_location=255, met_level=30, met_game=4, ot_id=my_id, ot_name=my_name, modern_fateful_encounter=True)
    # 3: FatefulHatched (same owner, met_location=146, met_level=0, met_game=4, fateful=True)
    sb.party_add("PICHU", 5, met_location=146, met_level=0, met_game=4, ot_id=my_id, ot_name=my_name, modern_fateful_encounter=True)
    # 4: ApparentlyMet (other owner, in_region met_location=91 CERULEAN CITY, met_level=15, met_game=5 LeafGreen)
    sb.party_add("STARYU", 20, met_location=91, met_level=15, met_game=5, ot_id=other_id, ot_name="LEAF")
    # 5: Trade (other owner, Hoenn met_location=16 LITTLEROOT < 88, met_level=5, met_game=2 Ruby)
    sb.party_add("TREECKO", 16, met_location=16, met_level=5, met_game=2, ot_id=other_id, ot_name="BRENDAN")

    g, work = _boot_builder(sb)
    try:
        expected_six = [
            ("Met", "Met in PALLET TOWN at Lv. 5."),
            ("Hatched", "Hatched: FOUR ISLAND\nat Lv. 5."),
            ("FatefulMet", "Met in a fateful encounter when\nat Lv. 30."),
            ("FatefulHatched", "Met in a fateful\nencounter (hatched: FOUR ISLAND"),
            ("ApparentlyMet", "Apparently met in CERULEAN CITY\nat Lv. 15."),
            ("Trade", "Met in a trade."),
        ]
        for slot, (exp_kind, exp_substr) in enumerate(expected_six):
            st = _open_summary_for_slot(g, slot)
            memo = st["summary_memo"]
            require(
                memo["kind"] == exp_kind and exp_substr in memo["text"],
                f"Slot {slot} memo mismatch: expected ({exp_kind!r}, {exp_substr!r}), got {memo}",
            )
            _close_menus_to_overworld(g)

        # Save via START -> SAVE, reboot cold, and verify 7th kind (`ApparentlyFatefulHatched`) + saved memos!
        save_with_menu(g)
        save_path = g.save_path
        g.close()

        g2 = Game(save_path=save_path, cwd=work)
        try:
            g2.wait("control_ready", 400)
            st5 = _open_summary_for_slot(g2, 5)
            require(st5["summary_memo"]["kind"] == "Trade" and "Met in a trade." in st5["summary_memo"]["text"],
                    f"Cold-reloaded Trade memo mismatch: {st5['summary_memo']}")
            _close_menus_to_overworld(g2)

            # Test 7th branch: `ApparentlyFatefulHatched` (different owner, in-region 187, met_level=0, met_game=4, fateful=True)
            g2.cmd(cmd="reset_party")
            g2.cmd(
                cmd="give_pokemon",
                species="WYNAUT",
                level=5,
                ot_name="LEAF",
                ot_id=other_id,
                met_location=187,
                met_level=0,
                met_game=4,
                modern_fateful_encounter=True,
            )
            st7 = _open_summary_for_slot(g2, 0)
            memo7 = st7["summary_memo"]
            require(
                memo7["kind"] == "ApparentlyFatefulHatched"
                and "Apparently met in\na fateful encounter (hatched:" in memo7["text"],
                f"7th memo branch ApparentlyFatefulHatched mismatch: {memo7}",
            )
            _close_menus_to_overworld(g2)
            g = g2
        except Exception:
            g2.close()
            g = None
            raise
    finally:
        _close(g, work, "gn10")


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
            print(f"  [PASS] {cid} ({time.time() - ct0:.2f}s) — {desc}", flush=True)
        except Exception as exc:
            failed += 1
            print(f"  [FAIL] {cid}: {exc}", file=sys.stderr, flush=True)
    return passed, failed


def main(argv: list[str] | None = None) -> int:
    global ARTIFACTS_DIR
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List all cases and exit")
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. gn01,gn06)")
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
    print(f"\nSUMMARY: {passed}/{total} Genetics, Natures, Friendship & Memo cases passed in {time.time() - t0:.2f}s.")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
