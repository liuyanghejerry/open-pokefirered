#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Battle Tutorials, Early Loss Divergence, Trainer AI & Catch/Learn Flows Suite (`bt01`–`bt10`).

Verifies controller-driven Oak's Lab First Rival tutorial (`FIRST_BATTLE`), Early Rival loss
divergence (`RIVAL_BATTLE_HEAL_AFTER` vs `Route22` whiteout), Viridian Old Man catching tutorial
isolation, wild lead faint `"Use next POKéMON?"` (`Reason::UseNext`), Single & Double Battle
Trainer AI item usage (`ShouldUseItem` budget rule), voluntary AI switch + `SPIKES` entry hazard,
single-battle `PURSUIT` `2x` intercept on voluntary switch, first-time catch `dex_info` ->
`caught_naming` -> `BOX2` rollover, and mid-battle level-up move-learn + post-battle evolution:

  bt01  Oak's Lab First Rival Tutorial (`FIRST_BATTLE`): `RUN` warning (0 PP spent) & `oak_page` explanations
  bt02  Early Rival Loss Divergence: Oak's Lab heals in-place (`whiteouts=0`, `¥3000`) vs Route 22 whiteout (`whiteouts=1`)
  bt03  Viridian Old Man Catching Tutorial: `old_man` sprite/male Bag (even for Leaf), `WEEDLE` excluded from Dex, & `TEACHY_TV`
  bt04  Wild Lead Faint `"Use next POKéMON?"`: `YES` mandatory replacement, `NO` fast escape, & `NO` slow `"Can't escape!"`
  bt05  Single-Battle Trainer AI Medicine & Party-Size Budget (`LEADER_MISTY` `SUPER_POTION` & `LEADER_LT_SURGE` `FULL_HEAL` `<=2` mons)
  bt06  Double-Battle Trainer AI Items (`COOL_COUPLE_LEX_NYA` `double_trainer_items`: `FULL_RESTORE` `2 -> 1`)
  bt07  Smart Trainer AI Voluntary Switch (`enemy_perish == 1`) into Grounded Bench Mon Taking `SPIKES` Entry Damage
  bt08  Single-Battle Player `PURSUIT` Intercepting Enemy Voluntary Switch Before Recall at `2x` Base Power
  bt09  First-Time Catch (`dex_info` -> `caught_naming` -> `BOX1` full `BOX2` rollover) vs Repeat Catch (`dex_info` skipped)
  bt10  Multi-Opponent Mid-Battle Level-Up Move-Learn (Usable Against 2nd Foe!) & Post-Battle Evolution Deferral
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from double_battle_regression import RING_E0, _pick_slot_move, _resolve_double_round
from field_text_snapshot import decode_field_text
from frlg import Game, ensure_binary, new_run_dir, require
import playthrough_frlg as p
from save_builder import SaveBuilder

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, Callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn: Callable):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = False) -> tuple[Game, Path]:
    work = new_run_dir("frlg-bt-")
    sav = work / "save.json"
    sb.data["text_speed"] = 2
    sb.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=automatic_repels)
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


def _wait_battle_menu(g: Game, max_steps: int = 800) -> list[str]:
    """Advance pre-battle dialogue and battle intro pages until `battle.phase == 'menu'`."""
    seen: list[str] = []
    fought = False
    for _ in range(max_steps):
        st = g.st()
        b = st.get("battle")
        if b:
            fought = True
            msg = _norm(b.get("msg") or "")
            if msg and (not seen or seen[-1] != msg):
                seen.append(msg)
            pr = b.get("printer") or {}
            if pr.get("raw") is not None:
                ptxt = _norm(decode_field_text(pr["raw"]))
                if ptxt and (not seen or seen[-1] != ptxt):
                    seen.append(ptxt)
            if b.get("phase") == "menu":
                return seen
        elif fought and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return seen
        g.tap("a", gap=2)
    raise AssertionError(f"Timed out waiting for battle menu: {g.st().get('battle')}")


def _use_single_move(g: Game, move_idx: int, *, collect_oak: list[dict] | None = None) -> list[str]:
    """From `phase == 'menu'`, choose `FIGHT -> move_idx` and advance until next `menu` or `overworld`."""
    _wait_battle_menu(g)
    g.battle_action("FIGHT")
    g.battle_move_to(move_idx)
    g.tap("a", gap=2)
    seen: list[str] = []
    for _ in range(1200):
        st = g.st()
        b = st.get("battle")
        if b:
            if collect_oak is not None and b.get("oak_page") is not None:
                collect_oak.append(dict(b["oak_page"]))
            msg = _norm(b.get("msg") or "")
            if msg and (not seen or seen[-1] != msg):
                seen.append(msg)
            pr = b.get("printer") or {}
            if pr.get("raw") is not None:
                ptxt = _norm(decode_field_text(pr["raw"]))
                if ptxt and (not seen or seen[-1] != ptxt):
                    seen.append(ptxt)
            if b.get("phase") == "menu":
                return seen
        elif st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return seen
        g.tap("a", gap=2)
    raise AssertionError(f"Single turn did not finish: {g.st().get('battle')}")


@case("bt01-oaks-lab-first-rival-tutorial-run-warning-and-oak-pages",
      "Oak's Lab First Rival Tutorial (FIRST_BATTLE): RUN warning (0 PP spent) & oak_page explanations")
def bt01_oaks_lab_first_rival_tutorial():
    sb = SaveBuilder()
    sb.position("PalletTown_ProfessorOaksLab", 6, 7, facing=1)
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 3)
    sb.var("VAR_STARTER_MON", 0)  # BULBASAUR -> Rival has CHARMANDER Lv5
    sb.party_add("BULBASAUR", 8, moves=["TACKLE", "GROWL"])
    g, work = _boot_builder(sb)
    try:
        # Step south onto `(6, 8)` -> `PalletTown_ProfessorOaksLab_EventScript_RivalBattleTriggerMid`!
        g.face("down")
        g.cmd(cmd="press_sequence", buttons=["down", "down"])
        oak_pages: list[dict] = []
        for _ in range(900):
            st = g.st()
            b = st.get("battle") or {}
            if b.get("oak_page") is not None:
                oak_pages.append(dict(b["oak_page"]))
            if b.get("phase") == "menu":
                break
            g.tap("a", gap=2)
        require((g.battle_state() or {}).get("phase") == "menu", "First Rival battle must reach menu")

        # 1. Selecting `RUN` triggers Oak's warning without spending PP or advancing turn!
        pp_before = list(g.battle_state()["pp"])
        g.battle_action("RUN")
        run_msgs: list[str] = []
        for _ in range(120):
            b = g.battle_state() or {}
            m = _norm(b.get("msg") or "")
            if m and (not run_msgs or run_msgs[-1] != m):
                run_msgs.append(m)
            pr = b.get("printer") or {}
            if pr.get("raw") is not None:
                pt = _norm(decode_field_text(pr["raw"]))
                if pt and (not run_msgs or run_msgs[-1] != pt):
                    run_msgs.append(pt)
            if b.get("phase") == "menu" and run_msgs:
                break
            g.tap("a", gap=2)
        require(g.battle_state()["pp"] == pp_before,
                f"RUN refusal in First Rival battle must spend 0 PP: before={pp_before} after={g.battle_state()['pp']}")

        # 2. Attack (`TACKLE`) & finish the battle, capturing `oak_page` tutorial explanations!
        for _ in range(12):
            if g.st()["mode"] == "overworld" and not g.st().get("script") and not g.st().get("locked"):
                break
            if (g.battle_state() or {}).get("phase") == "menu":
                _use_single_move(g, 0, collect_oak=oak_pages)
            else:
                if (g.battle_state() or {}).get("oak_page") is not None:
                    oak_pages.append(dict(g.battle_state()["oak_page"]))
                g.tap("a", gap=2)
        require(len(oak_pages) >= 1, f"Oak's Lab First Rival battle must display oak_page tutorial box: {oak_pages}")
    finally:
        _close(g, work, "bt01")


@case("bt02-early-rival-loss-divergence-oaks-lab-heal-vs-route22-whiteout",
      "Early Rival Loss Divergence: Oak's Lab heals in-place (whiteouts=0, ¥3000) vs Route 22 whiteout (whiteouts=1)")
def bt02_early_rival_loss_divergence():
    # 1. Losing Oak's Lab First Rival (`RIVAL_BATTLE_HEAL_AFTER`): heals party in-place, `whiteouts == 0`, `money == 3000`!
    sb1 = SaveBuilder()
    sb1.money(3000)
    sb1.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
    sb1.position("PalletTown_ProfessorOaksLab", 6, 7, facing=1)
    sb1.flag("FLAG_SYS_POKEMON_GET", True)
    sb1.var("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 3)
    sb1.var("VAR_STARTER_MON", 0)
    sb1.party_add("BULBASAUR", 2, hp=1, moves=["GROWL"])
    g1, w1 = _boot_builder(sb1)
    try:
        p.walk(g1, 6, 8, tries=10)
        fought1 = False
        for _ in range(1800):
            st = g1.st()
            if g1.in_battle_chain(st):
                fought1 = True
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                g1.battle_action("FIGHT")
                g1.battle_move_to(0)
                g1.tap("a", gap=2)
            elif fought1 and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            else:
                g1.tap("a", gap=3)
        st1 = g1.st()
        require(
            fought1
            and st1["map"] == "PalletTown_ProfessorOaksLab"
            and st1["whiteouts"] == 0
            and st1["money"] == 3000
            and st1["party"][0]["hp"] == st1["party"][0]["max"]
            and p.saved_var(g1, "VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") >= 4,
            f"Losing Oak's Lab rival must heal in-place with whiteouts=0 & ¥3000: {st1}",
        )
    finally:
        _close(g1, w1)

    # 2. Losing Route 22 Early Rival (`VAR_MAP_SCENE_ROUTE22 == 1` at `(33, 5)`): normal whiteout (`whiteouts == 1`, money lost)!
    sb2 = SaveBuilder()
    sb2.money(3000)
    sb2.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
    sb2.position("Route22", 34, 5, facing=2)
    sb2.flag("FLAG_SYS_POKEMON_GET", True)
    sb2.var("VAR_MAP_SCENE_ROUTE22", 1)
    sb2.var("VAR_STARTER_MON", 0)
    sb2.party_add("BULBASAUR", 5, hp=1, moves=["GROWL"])
    g2, w2 = _boot_builder(sb2)
    try:
        p.walk(g2, 33, 5, tries=10)
        fought2 = False
        for _ in range(1800):
            st = g2.st()
            if g2.in_battle_chain(st):
                fought2 = True
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                g2.battle_action("FIGHT")
                g2.battle_move_to(0)
                g2.tap("a", gap=2)
            elif fought2 and st["mode"] == "overworld" and st["map"] == "PalletTown_PlayersHouse_1F" and not st.get("script") and not st.get("locked"):
                break
            else:
                g2.tap("a", gap=3)
        st2 = g2.st()
        require(
            st2["map"] == "PalletTown_PlayersHouse_1F"
            and st2["whiteouts"] == 1
            and st2["money"] < 3000,
            f"Losing Route 22 Early Rival must trigger normal whiteout (whiteouts=1, money<3000): {st2}",
        )
    finally:
        _close(g2, w2, "bt02")


@case("bt03-viridian-old-man-tutorial-sprite-dex-isolation-and-teachy-tv",
      "Viridian Old Man Catching Tutorial: old_man sprite/male Bag (even for Leaf), WEEDLE excluded from Dex, & TEACHY_TV")
def bt03_viridian_old_man_catching_tutorial():
    sb = SaveBuilder()
    sb.data["player_female"] = True
    sb.data["player_name"] = "LEAF"
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 1)
    sb.position("ViridianCity", 20, 9, facing=2)
    sb.party_add("PIKACHU", 15, moves=["THUNDER_SHOCK"])
    sb.data["bag"]["slots"] = [row for row in sb.data["bag"]["slots"] if row[0] != "TEACHY_TV"]
    sb.give_item("POTION", 3)
    sb.give_item("POKE_BALL", 5)
    g, work = _boot_builder(sb)
    try:
        dex_before = list(g.st()["dex"])
        p.walk(g, 20, 8, tries=20)
        saw_old_man_ui = False
        for _ in range(1800):
            st = g.st()
            b_ui = (st.get("gender_ui") or {}).get("battle")
            if b_ui is not None:
                require(b_ui["old_man"] is True and b_ui["bag_female"] is False,
                        f"Old Man tutorial must force old_man=True & male Bag even for Leaf: {b_ui}")
                saw_old_man_ui = True
            if saw_old_man_ui and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            g.tap("a", gap=3)
        require(saw_old_man_ui, "Old Man tutorial battle never ran")
        st_end = g.st()
        g.save()
        saved = json.loads((work / "save.json").read_text())
        require(
            "WEEDLE" not in saved.get("dex_seen", [])
            and "WEEDLE" not in saved.get("dex_caught", [])
            and st_end["dex"] == dex_before,
            f"Tutorial WEEDLE must NOT mark dex_seen or dex_caught: dex={st_end['dex']} saved_seen={saved.get('dex_seen')}",
        )
        require(
            len(st_end["party"]) == 1
            and sum(st_end["boxed"]) == 0
            and g.bag_count("POTION") == 3
            and g.bag_count("POKE_BALL") == 5
            and g.bag_count("TEACHY_TV") == 1
            and p.saved_var(g, "VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN") == 2,
            f"Old Man tutorial must preserve player party/PC/Bag and award TEACHY_TV: bag={st_end['bag']}",
        )
    finally:
        _close(g, work, "bt03")


@case("bt04-wild-lead-faint-use-next-pokemon-yes-fast-escape-and-cant-escape",
      "Wild Lead Faint 'Use next POKéMON?': YES mandatory replacement, NO fast escape, & NO slow 'Can't escape!'")
def bt04_wild_lead_faint_use_next_pokemon():
    def _wait_use_next_ready(g: Game):
        for _ in range(1400):
            b = g.battle_state() or {}
            rep = b.get("replacement") or {}
            dec = rep.get("decision") or {}
            if rep.get("reason") == "UseNext" and b.get("message") == ["Use next POKéMON?"] and dec:
                # Step a few frames so the YES/NO box finishes opening and accepts A/B!
                g.step(20)
                return
            if b.get("phase") == "menu":
                g.battle_action("FIGHT")
                g.battle_move_to(0)  # SPLASH
                g.tap("a", gap=2)
            else:
                g.tap("a", gap=2)
        raise AssertionError(f"Lead never reached ready UseNext prompt: {g.battle_state()}")

    def _trigger_wild_and_faint_lead(g: Game):
        for _ in range(60):
            if g.in_battle_chain():
                break
            d = "right" if g.pos()[1] == 10 else "left"
            g.cmd(cmd="press_sequence", buttons=[d, d])
            g.step(18)
        g.wait("battle", 600)
        _wait_use_next_ready(g)

    # 1. `YES` (`A`) -> opens mandatory `party_menu` (`B` cannot cancel!) -> send out bench `PIKACHU` -> continues battle!
    sb1 = SaveBuilder()
    sb1.position("Route1", 10, 6)
    sb1.party_add("MAGIKARP", 2, hp=1, moves=["SPLASH"])
    sb1.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        _trigger_wild_and_faint_lead(g1)
        for _ in range(120):
            pm = (g1.battle_state() or {}).get("party_menu") or {}
            if pm.get("phase") == "Picking":
                break
            g1.tap("a", gap=3)  # Confirm YES on UseNext
        require(((g1.battle_state() or {}).get("party_menu") or {}).get("phase") == "Picking",
                f"Answering YES to UseNext must open mandatory party_menu: {g1.battle_state()}")
        # Pressing `B` on mandatory replacement must NOT exit the party screen!
        g1.tap("b", gap=4)
        require(((g1.battle_state() or {}).get("party_menu") or {}).get("phase") == "Picking",
                "Pressing B on mandatory faint replacement must not close party_menu")
        g1.tap("right", gap=3)
        g1.tap("a", gap=3)
        g1.tap("a", gap=3)  # SHIFT
        _wait_battle_menu(g1)
        require(g1.battle_state()["player_species"] == "PIKACHU", f"expected PIKACHU sent out: {g1.battle_state()}")
        g1.battle_action("RUN")
        for _ in range(200):
            if g1.st()["mode"] == "overworld" and not g1.st().get("locked"):
                break
            g1.tap("a", gap=3)
    finally:
        _close(g1, w1)

    # 2. `NO` (`B`) with fast Lv80 `ELECTRODE` (`1 HP`) vs Lv3 `Route1` mon -> escapes cleanly (`whiteouts == 0`)!
    sb2 = SaveBuilder()
    sb2.position("Route1", 10, 6)
    sb2.party_add("ELECTRODE", 80, hp=1, moves=["SPLASH"])
    sb2.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    g2, w2 = _boot_builder(sb2)
    try:
        _trigger_wild_and_faint_lead(g2)
        g2.tap("b", gap=3)  # NO -> attempt flee!
        for _ in range(240):
            if g2.st()["mode"] == "overworld" and not g2.st().get("locked"):
                break
            g2.tap("a", gap=3)
        require(g2.st()["mode"] == "overworld" and g2.st()["whiteouts"] == 0,
                f"Fast fainted lead answering NO to UseNext must escape cleanly: {g2.st()}")
    finally:
        _close(g2, w2)

    # 3. `NO` (`B`) with slow Lv2 `SHUCKLE` (`1 HP`) vs Lv70 `MEWTWO` -> `"Can't escape!"` forces mandatory `party_menu`!
    sb3 = SaveBuilder().postgame()
    sb3.data["party"] = []
    sb3.flag("FLAG_HIDE_MEWTWO", False)
    sb3.flag("FLAG_FOUGHT_MEWTWO", False)
    sb3.position("CeruleanCave_B1F", 7, 13, facing=1)
    sb3.party_add("SHUCKLE", 2, hp=1, moves=["SPLASH"])
    sb3.party_add("RAYQUAZA", 90, moves=["EXTREME_SPEED"])
    g3, w3 = _boot_builder(sb3)
    try:
        g3.face("up")
        g3.tap("a", gap=2)
        for _ in range(200):
            if g3.in_battle_chain():
                break
            g3.tap("a", gap=2)
        g3.wait("battle", 600)
        _wait_use_next_ready(g3)
        g3.tap("b", gap=3)  # NO -> escape roll fails (`1`-speed SHUCKLE vs Lv70 MEWTWO)!
        saw_cant_escape = False
        forced_party = False
        for _ in range(300):
            b = g3.battle_state() or {}
            msg = _norm(b.get("msg") or "")
            pr = b.get("printer") or {}
            ptxt = _norm(decode_field_text(pr["raw"])) if pr.get("raw") is not None else ""
            if "can't escape" in msg.lower() or "can't escape" in ptxt.lower():
                saw_cant_escape = True
            if (b.get("party_menu") or {}).get("phase") == "Picking":
                forced_party = True
                break
            g3.tap("a", gap=2)
        require(saw_cant_escape and forced_party,
                f"Failed UseNext escape vs Lv70 MEWTWO must show 'Can't escape!' and force party_menu: cant={saw_cant_escape} party={forced_party}")
    finally:
        _close(g3, w3, "bt04")


@case("bt05-single-trainer-ai-medicine-and-party-size-budget-misty-and-surge",
      "Single-Battle Trainer AI Medicine & Party-Size Budget (LEADER_MISTY SUPER_POTION & LEADER_LT_SURGE FULL_HEAL <=2 mons)")
def bt05_single_trainer_ai_medicine_and_budget():
    # 1. `LEADER_MISTY` (`['SUPER_POTION']`): stand at `(9, 6)` facing `left` (`(8, 6)` is Misty, avoiding Diana at `(4, 7)`)!
    sb1 = SaveBuilder()
    sb1.data["battle_style_set"] = True
    sb1.position("CeruleanCity_Gym", 9, 6, facing=2)
    sb1.party_add("SCYTHER", 75, moves=["FALSE_SWIPE", "SPLASH", "AERIAL_ACE"])
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("left")
        g1.tap("a", gap=2)
        _wait_battle_menu(g1)
        _use_single_move(g1, 0)  # FALSE_SWIPE -> STARYU at 1 HP
        require(g1.battle_state()["foe_hp"] == 1, f"expected 1 HP STARYU after FALSE_SWIPE, got {g1.battle_state()}")
        msgs_heal = _use_single_move(g1, 1)  # SPLASH -> Misty spends SUPER_POTION!
        require(
            g1.battle_state()["foe_hp"] > 1 and any("super potion" in m.lower() for m in msgs_heal),
            f"Misty must spend SUPER_POTION on 1-HP STARYU: foe_hp={g1.battle_state()['foe_hp']} msgs={msgs_heal}",
        )
    finally:
        _close(g1, w1)

    # 2. `LEADER_LT_SURGE` (`['SUPER_POTION', 'FULL_HEAL']`, 3 mons):
    #    - With 3 alive mons (`validMons=3 > (2-1)+1=2`), `SPORE` on full-HP `VOLTORB` does NOT trigger `FULL_HEAL`!
    #    - KO `VOLTORB` (`validMons=2 <= 2`), then `SPORE` on full-HP `PIKACHU` -> Surge spends `FULL_HEAL`!
    sb2 = SaveBuilder()
    sb2.data["battle_style_set"] = True
    sb2.flag("FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES", True)
    sb2.position("VermilionCity_Gym", 5, 3, facing=1)
    sb2.party_add("SMEARGLE", 80, moves=["SPORE", "SPLASH", "EARTHQUAKE"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        g2.tap("a", gap=2)
        _wait_battle_menu(g2)
        _use_single_move(g2, 0)  # SPORE on VOLTORB (3 alive mons)
        msgs_3mons = _use_single_move(g2, 1)  # SPLASH -> budget rule skips slot 1 (`FULL_HEAL`)!
        require(not any("full heal" in m.lower() for m in msgs_3mons),
                f"With 3 alive mons, ShouldUseItem budget rule must skip slot-1 FULL_HEAL: {msgs_3mons}")

        _use_single_move(g2, 2)  # EARTHQUAKE KOs VOLTORB -> PIKACHU enters (`validMons == 2 <= 2`)!
        require(g2.battle_state()["foe"] in ("PIKACHU", "RAICHU"), f"expected Surge's 2nd mon: {g2.battle_state()}")
        _use_single_move(g2, 0)  # SPORE on full-HP 2nd mon (`validMons == 2 <= 2`)
        msgs_2mons = _use_single_move(g2, 1)  # SPLASH -> Surge spends FULL_HEAL!
        require(any("full heal" in m.lower() for m in msgs_2mons),
                f"Once down to 2 alive mons, Surge must spend slot-1 FULL_HEAL: {msgs_2mons}")
    finally:
        _close(g2, w2, "bt05")


@case("bt06-double-battle-trainer-ai-items-cool-couple-full-restore",
      "Double-Battle Trainer AI Items (COOL_COUPLE_LEX_NYA double_trainer_items: FULL_RESTORE 2 -> 1)")
def bt06_double_battle_trainer_ai_items():
    from double_battle_regression import RING_E1
    sb = SaveBuilder().postgame()
    sb.data["battle_style_set"] = True
    sb.data["party"] = []
    sb.position("SevenIsland_SevaultCanyon", 13, 13, facing=3)
    # Two Lv100 CLEAR_BODY METAGROSS (immune to TAUROS Intimidate!) both hit TAUROS (`RING_E1`, no healing move) -> 1 HP!
    sb.party_add("METAGROSS", 100, ability="CLEAR_BODY", held_item="SILK_SCARF",
                 evs=[0, 252, 0, 252, 0, 0], moves=["FALSE_SWIPE", "METEOR_MASH"])
    sb.party_add("METAGROSS", 100, ability="CLEAR_BODY", held_item="SILK_SCARF",
                 evs=[0, 252, 0, 252, 0, 0], moves=["FALSE_SWIPE", "LIGHT_SCREEN"])
    g, work = _boot_builder(sb)
    try:
        g.face("right")
        g.tap("a", gap=2)
        for _ in range(1200):
            db = g.st().get("dbattle")
            if db and db.get("phase") == "choose0" and db.get("action_list"):
                break
            g.tap("a", gap=3)
        dti0 = g.st().get("double_trainer_items") or {}
        require(dti0.get("remaining") == 2 and dti0.get("initial") == 2,
                f"COOL_COUPLE_LEX_NYA must start with 2 FULL_RESTORE items: {dti0}")

        # Round 1: both CLEAR_BODY METAGROSS focus `FALSE_SWIPE` (`0`) onto `TAUROS` (`RING_E1`) -> guaranteed 1 HP!
        _pick_slot_move(g, 0, 0, target_ring=RING_E1)
        _pick_slot_move(g, 1, 0, target_ring=RING_E1)
        _resolve_double_round(g)

        # Wait 1–4 passive rounds (`FALSE_SWIPE` keeps TAUROS at 1 HP even if THRASH lasted 2–3 turns!) until AI spends FULL_RESTORE!
        all_msgs: list[str] = []
        for _ in range(4):
            _pick_slot_move(g, 0, 0, target_ring=RING_E1)
            _pick_slot_move(g, 1, 1)  # LIGHT_SCREEN
            msgs_r, _ = _resolve_double_round(g)
            all_msgs.extend(msgs_r)
            if (g.st().get("double_trainer_items") or {}).get("remaining", 2) <= 1:
                break
        dti_after = g.st().get("double_trainer_items") or {}
        require(
            dti_after.get("remaining", 2) <= 1 and any("full restore" in m.lower() for m in all_msgs),
            f"Double Battle AI must spend FULL_RESTORE (2 -> <=1): dti={dti_after} msgs={all_msgs}",
        )
    finally:
        _close(g, work, "bt06")


@case("bt07-smart-trainer-voluntary-switch-on-perish-1-into-spikes",
      "Smart Trainer AI Voluntary Switch (enemy_perish == 1) into Grounded Bench Mon Taking SPIKES Entry Damage")
def bt07_smart_trainer_voluntary_switch_into_spikes():
    sb = SaveBuilder()
    sb.data["battle_style_set"] = True
    sb.position("Route22", 34, 5, facing=2)
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.var("VAR_MAP_SCENE_ROUTE22", 1)
    sb.var("VAR_STARTER_MON", 2)  # Rival has PIDGEY Lv9 + grounded SQUIRTLE Lv9 (`ai_flags == 7`, `items == []`)
    sb.party_add("SMEARGLE", 65, moves=["SPIKES", "PERISH_SONG", "SPLASH", "SURF"])
    sb.party_add("BLISSEY", 65, moves=["SPLASH"])
    g, work = _boot_builder(sb)
    try:
        p.walk(g, 33, 5, tries=10)
        _wait_battle_menu(g)
        require(g.battle_state()["foe"] == "PIDGEY", f"expected Rival lead PIDGEY: {g.battle_state()}")

        # Turn 1: `SPIKES` (`0`)
        # Turn 2: `PERISH_SONG` (`1`) -> end of Turn 2: `perish == 3`
        # Turn 3: `SPIKES` (`0`) -> end of Turn 3: `perish == 2`
        # Turn 4: `SPIKES` (`0`, 3 layers = 1/4 HP!) -> end of Turn 4: `perish == 1`!
        _use_single_move(g, 0)
        _use_single_move(g, 1)
        _use_single_move(g, 0)
        _use_single_move(g, 0)
        require(g.battle_state()["foe"] == "PIDGEY", "PIDGEY must still be in at perish==1 before Turn 5")

        # Turn 5: Player uses `SPLASH` (`2`); Rival voluntarily switches out `PIDGEY` (`perish == 1`) -> `SQUIRTLE` takes `SPIKES`!
        msgs_t5 = _use_single_move(g, 2)
        bs5 = g.battle_state()
        require(
            bs5["foe"] == "SQUIRTLE"
            and bs5["foe_hp"] < bs5["foe_max"]
            and any("spikes" in m.lower() for m in msgs_t5),
            f"Rival must voluntarily switch PIDGEY -> SQUIRTLE into SPIKES damage: bs={bs5} msgs={msgs_t5}",
        )
    finally:
        _close(g, work, "bt07")


@case("bt08-single-battle-player-pursuit-intercepts-enemy-voluntary-switch-2x",
      "Single-Battle Player PURSUIT Intercepting Enemy Voluntary Switch Before Recall at 2x Base Power")
def bt08_single_player_pursuit_intercepts_voluntary_switch():
    sb = SaveBuilder()
    sb.data["battle_style_set"] = True
    sb.position("Route22", 34, 5, facing=2)
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.var("VAR_MAP_SCENE_ROUTE22", 1)
    sb.var("VAR_STARTER_MON", 2)  # PIDGEY Lv9 + SQUIRTLE Lv9
    sb.party_add("UMBREON", 45, moves=["PERISH_SONG", "SPLASH", "PURSUIT"])
    sb.party_add("BLISSEY", 65, moves=["SPLASH"])
    g, work = _boot_builder(sb)
    try:
        p.walk(g, 33, 5, tries=10)
        _wait_battle_menu(g)
        require(g.battle_state()["foe"] == "PIDGEY", "expected Rival lead PIDGEY")

        # Count `PERISH_SONG` down to `perish == 1` (Turn 1: PERISH_SONG -> 3, Turn 2: SPLASH -> 2, Turn 3: SPLASH -> 1)
        _use_single_move(g, 0)
        _use_single_move(g, 1)
        _use_single_move(g, 1)
        require(g.battle_state()["foe"] == "PIDGEY" and g.battle_state()["foe_hp"] == g.battle_state()["foe_max"],
                f"PIDGEY should be full HP at perish==1 before Turn 4: {g.battle_state()}")

        # Turn 4: Rival chooses voluntary switch (`perish == 1`); player chooses `PURSUIT` (`2`) ->
        # `PURSUIT` intercepts outgoing `PIDGEY` BEFORE recall at `2x` power (KOs `PIDGEY`!), leaving incoming `SQUIRTLE` at 100% HP!
        msgs_pursuit = _use_single_move(g, 2)
        bs_after = g.battle_state()
        require(
            bs_after["foe"] == "SQUIRTLE"
            and bs_after["foe_hp"] == bs_after["foe_max"]
            and any("pursuit" in m.lower() for m in msgs_pursuit),
            f"PURSUIT must intercept outgoing PIDGEY before recall and leave incoming SQUIRTLE unhurt: bs={bs_after} msgs={msgs_pursuit}",
        )
    finally:
        _close(g, work, "bt08")


@case("bt09-first-catch-dex-info-nickname-box2-rollover-vs-repeat-catch-skip",
      "First-Time Catch (dex_info -> caught_naming -> BOX1 full BOX2 rollover) vs Repeat Catch (dex_info skipped)")
def bt09_first_catch_vs_repeat_catch_flow():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.position("Route1", 10, 6)
    for _ in range(6):
        sb.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
    filler = sb._build_mon("MEOWTH", 5, moves=["SCRATCH"])
    sb.data["pc_boxes"][0]["mons"] = [dict(filler) for _ in range(30)]
    sb.give_item("MASTER_BALL", 2)
    g, work = _boot_builder(sb)
    try:
        def _catch_and_observe(give_nick: bool) -> tuple[bool, bool, str, str]:
            for _ in range(60):
                if g.in_battle_chain():
                    break
                d = "right" if g.pos()[1] == 10 else "left"
                g.cmd(cmd="press_sequence", buttons=[d, d])
                g.step(18)
            g.wait("battle", 600)
            _wait_battle_menu(g)
            foe_sp = g.battle_state()["foe"]
            g.battle_action("BAG")
            for _ in range(40):
                if (g.battle_state() or {}).get("phase") == "bag":
                    break
                g.step(2)
            g.bag_use("MASTER_BALL")

            saw_dex_reg = False
            saw_naming = False
            texts: list[str] = []
            answered_yesno = False
            for _ in range(1200):
                st = g.st()
                b = st.get("battle") or {}
                msg = _norm(b.get("msg") or "")
                if msg and (not texts or texts[-1] != msg):
                    texts.append(msg)
                pr = b.get("printer") or {}
                if pr.get("raw") is not None:
                    pt = _norm(decode_field_text(pr["raw"]))
                    if pt and (not texts or texts[-1] != pt):
                        texts.append(pt)
                if "added to the pokédex" in " ".join(texts[-2:]).lower() or "added to the pokedex" in " ".join(texts[-2:]).lower():
                    saw_dex_reg = True
                if st.get("caught_naming") is not None:
                    cn_scr = st["caught_naming"].get("screen") or {}
                    pcm = cn_scr.get("pc_message") or {}
                    if pcm.get("raw"):
                        pt_pc = _norm(decode_field_text(pcm["raw"]))
                        if pt_pc and (not texts or texts[-1] != pt_pc):
                            texts.append(pt_pc)
                    if not saw_naming:
                        saw_naming = True
                        g.step(24)
                        g.tap("start", gap=6)
                        g.tap("a", gap=2)
                    else:
                        g.tap("a", gap=2)
                    continue
                if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                    break
                # When `give_nick=True`, keep pressing `a` until `caught_naming` opens; when `False`, press `b` on the nickname prompt!
                if give_nick and not saw_naming:
                    g.tap("a", gap=2)
                else:
                    g.tap("b" if any("nickname" in t.lower() for t in texts[-2:]) else "a", gap=2)
            return saw_dex_reg, saw_naming, " ".join(texts), foe_sp

        # 1. First catch of an uncaught Route 1 species (`PIDGEY` or `RATTATA`):
        #    shows Pokédex registration (`dex_info`), opens `caught_naming` on `YES`, & rolls over full `BOX1 -> BOX2`!
        saw_dex1, saw_name1, txt1, caught_sp1 = _catch_and_observe(give_nick=True)
        require(saw_dex1 and saw_name1,
                f"Uncaught species {caught_sp1} must show Pokédex registration & caught_naming: dex={saw_dex1} name={saw_name1} txt={txt1!r}")
        require("was full" in txt1.lower() and g.st()["boxed"][0] == 30 and g.st()["boxed"][1] == 1,
                f"Full BOX1 catch must report rollover into BOX2: boxed={g.st()['boxed']} txt={txt1!r}")

        # Pre-mark both `PIDGEY` and `RATTATA` in `dex_caught` via a second catch of the SAME species (or pre-caught save):
        # 2. Already-caught species MUST skip `dex_info` directly to Nickname `YES/NO`, and `B` skips `caught_naming`!
        sb_rep = SaveBuilder()
        sb_rep.flag("FLAG_SYS_POKEDEX_GET", True)
        sb_rep.position("Route1", 10, 6)
        sb_rep.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
        sb_rep.dex_caught(["PIDGEY", "RATTATA"])
        sb_rep.give_item("MASTER_BALL", 1)
        g_rep, w_rep = _boot_builder(sb_rep)
        try:
            # Swap `g` binding temporarily for `_catch_and_observe`
            g_orig = g
            g = g_rep
            saw_dex2, saw_name2, txt2, _ = _catch_and_observe(give_nick=False)
            g = g_orig
            require(not saw_dex2 and not saw_name2,
                    f"Already-caught species with B on nickname must skip BOTH dex_info & caught_naming: dex={saw_dex2} name={saw_name2} txt={txt2!r}")
        finally:
            _close(g_rep, w_rep)
    finally:
        _close(g, work, "bt09")


@case("bt10-mid-battle-level-up-move-learn-usable-same-battle-and-post-battle-evo",
      "Multi-Opponent Mid-Battle Level-Up Move-Learn (Usable Against 2nd Foe!) & Post-Battle Evolution Deferral")
def bt10_mid_battle_move_learn_and_post_battle_evo():
    # 1. `CHARMANDER` Lv6 (`exp=235`, 1 EXP below Lv7 `EMBER`) with 4 moves `["CUT", "SCRATCH", "GROWL", "LEER"]`
    #    holding `CHOICE_BAND` / boosted stats vs `Route22` Early Rival (`PIDGEY` Lv9 + `BULBASAUR` Lv9):
    #    KOs `PIDGEY` -> levels up to Lv7 MID-BATTLE -> replaces slot 1 (`SCRATCH`) with `EMBER` ->
    #    uses newly learned `EMBER` against Rival's 2nd mon (`BULBASAUR`) in the SAME battle!
    sb1 = SaveBuilder()
    sb1.data["battle_style_set"] = True
    sb1.position("Route22", 34, 5, facing=3)
    sb1.flag("FLAG_SYS_POKEMON_GET", True)
    sb1.var("VAR_MAP_SCENE_ROUTE22", 1)
    sb1.var("VAR_STARTER_MON", 1)  # Rival has PIDGEY Lv9 + BULBASAUR Lv9
    # Give CHARMANDER max IVs/EVs + CHARCOAL so Lv6->7 easily beats Lv9 PIDGEY & Lv9 BULBASAUR!
    sb1.party_add("CHARMANDER", 6, held_item="CHARCOAL", evs=[252, 252, 0, 252, 252, 0],
                  moves=["CUT", "SCRATCH", "GROWL", "LEER"])
    sb1.data["party"][0]["exp"] = 235
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("left")
        g1.cmd(cmd="press_sequence", buttons=["left", "left"])
        replaced_with_ember = False
        used_ember_on_second_foe = False
        for _ in range(2400):
            st = g1.st()
            if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and used_ember_on_second_foe:
                break
            menu = st.get("menu") or {}
            if menu.get("state") == "summary" and (menu.get("move_select") or {}).get("purpose") == "Learn":
                sel = menu.get("summary_selection_task") or {}
                if sel.get("input_ready"):
                    cur = int(menu.get("summary_cursor", 0))
                    if cur != 1:
                        g1.tap("down" if cur < 1 else "up", gap=2)
                    else:
                        g1.tap("a", gap=2)
                        replaced_with_ember = True
                else:
                    g1.step(3)
                continue
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                moves_now = b.get("moves") or []
                if b.get("foe") == "BULBASAUR":
                    require("EMBER" in moves_now,
                            f"Newly learned EMBER must be live in battle.moves vs 2nd foe BULBASAUR: {moves_now}")
                    g1.battle_action("FIGHT")
                    g1.battle_move_to(moves_now.index("EMBER"))
                    g1.tap("a", gap=2)
                    used_ember_on_second_foe = True
                else:
                    g1.battle_action("FIGHT")
                    g1.battle_move_to(0)  # CUT vs PIDGEY
                    g1.tap("a", gap=2)
            else:
                g1.tap("a", gap=2)
        require(replaced_with_ember and used_ember_on_second_foe and g1.st()["party"][0]["moves"][1] == "EMBER",
                f"Mid-battle learned EMBER must be usable against Rival's 2nd mon: moves={g1.st()['party'][0]['moves']}")
    finally:
        _close(g1, w1)

    # 2. `CHARMANDER` Lv15 (`exp=2534`, 1 EXP below Lv16 `CHARMELEON`!) vs `Route22` Early Rival:
    #    levels up to Lv16 on Rival's 1st mon -> stays `CHARMANDER` against 2nd mon -> evolves to `CHARMELEON` AFTER victory!
    sb2 = SaveBuilder()
    sb2.data["battle_style_set"] = True
    sb2.position("Route22", 34, 5, facing=3)
    sb2.flag("FLAG_SYS_POKEMON_GET", True)
    sb2.var("VAR_MAP_SCENE_ROUTE22", 1)
    sb2.var("VAR_STARTER_MON", 1)
    sb2.party_add("CHARMANDER", 15, held_item="CHARCOAL", moves=["FLAMETHROWER", "SCRATCH"])
    sb2.data["party"][0]["exp"] = 2534
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("left")
        g2.cmd(cmd="press_sequence", buttons=["left", "left"])
        species_vs_second_foe: str | None = None
        saw_post_battle_evo = False
        for _ in range(2600):
            st = g2.st()
            if st.get("evo") is not None or st["mode"] == "evolution":
                saw_post_battle_evo = True
            b = st.get("battle") or {}
            if b.get("phase") == "menu":
                if b.get("foe") == "BULBASAUR":
                    species_vs_second_foe = b.get("player_species")
                g2.battle_action("FIGHT")
                g2.battle_move_to(0)
                g2.tap("a", gap=2)
            elif saw_post_battle_evo and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            else:
                g2.tap("a", gap=2)
        require(
            species_vs_second_foe == "CHARMANDER"
            and saw_post_battle_evo
            and g2.st()["party"][0]["sp"] == "CHARMELEON",
            f"Lv16 evolution must defer until AFTER multi-mon trainer victory: vs_2nd={species_vs_second_foe} evo={saw_post_battle_evo} party0={g2.st()['party'][0]}",
        )
    finally:
        _close(g2, w2, "bt10")


def run_selected(only_csv: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    ARTIFACTS_DIR = artifacts.resolve() if artifacts is not None else None
    ensure_binary()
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
    print(f"\nBATTLE_TUTORIALS_AI_FLOWS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Battle Tutorials/AI/Flows regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. bt01,bt08)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()
    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}\t{desc}")
        return 0
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
