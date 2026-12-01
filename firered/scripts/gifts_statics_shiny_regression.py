#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Gift Pokémon, Static/Legendary Encounters, Wild Held Items & Shiny Suite (`gs01`–`gs10`).

Verifies controller-driven gift Pokémon, fossil revivals, capacity rollover/refusal guards, overworld
static & legendary encounter scripts (`RUN` vs `KO` vs `CAUGHT` flag matrix), wild held item theft &
capture, and Gen 3 shiny personality/OT XOR `< 8` formula + rendering + persistence against
`pret/pokefirered`:

  gs01  Route 4 Magikarp Salesman: `< ¥500` & `NO` refusals, `YES` (`-¥500`, Lv5 `MAGIKARP` in `POKE_BALL`), & `FLAG_BOUGHT_MAGIKARP`
  gs02  Celadon Roof `EEVEE` (Lv25 Poké Ball) & Silph Co. 7F `LAPRAS` (Lv25 employee gift + repeat guard)
  gs03  Saffron Fighting Dojo: defeat Karate Master Koichi -> mutually exclusive Lv25 `HITMONLEE` vs `HITMONCHAN` (`"Don't be greedy!"`)
  gs04  Cinnabar Island Lab Fossil Revival: `HELIX_FOSSIL` (`OMANYTE` Lv5), `DOME_FOSSIL` (`KABUTO` Lv5), & `OLD_AMBER` (`AERODACTYL` Lv5)
  gs05  Gift Capacity Routing: 6 party + full `BOX1` -> `BOX2` rollover message (`sPCBoxToSendMon`) & `426/426` full Fossil/Prize refusals
  gs06  Overworld Static Encounters: `POKE_FLUTE` `SNORLAX` (`RUN` permanent removal vs `CAUGHT` with `CHESTO_BERRY`) & Power Plant `ELECTRODE`
  gs07  Kanto Legendaries (`ARTICUNO`, `ZAPDOS`, `MOLTRES` Lv50 & `MEWTWO` Lv70): `RUN` respawns on map re-entry vs `KO`/`CAUGHT` permanent clear
  gs08  Event Legendaries (`DEOXYS` Lv30 triangle step-cap reset + 11-step solve, `HO_OH` & `LUGIA` Lv70): `RUN` vs `FLEW_AWAY` vs `FOUGHT`
  gs09  Wild Held Items (`MtMoon_B1F` 100% wild `PARAS` mushrooms): mid-battle `THIEF` steal & capture item preservation
  gs10  Gen 3 Shiny Formula (`xor < 8`: `xor=7` shiny vs `xor=8` normal), battle shiny recolor frame diff, Box transfer, `SAVE`, & cold reboot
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

from event_island_playthrough import (
    revisit_completed_event,
    start_event_battle,
    triangle_touch,
    verify_event_outcome,
    walk_exit,
)
from field_text_snapshot import decode_field_text
from frlg import Game, ensure_binary, new_run_dir, require
from game_corner_regression import MON_PRIZE_ROWS, _prize_clerk_redeem
from item_use_regression import use_field_bag_direct
from pc_storage_regression import (
    close_storage_all,
    enter_storage_option,
    idle_storage,
    select_party_slot,
    storage_popup_action,
    _wait_for,
)
import playthrough_frlg as p
from save_builder import SaveBuilder
from sidequests import drive_interaction, talk_npc
from trainer_tower_playthrough import save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, Callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn: Callable):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-gs-")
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
    return " ".join((s or "").replace("\u2019", "'").replace("\u2018", "'").replace("\u2025", "...").replace("…", "...").split())


def _all_flags(st: dict) -> set[str]:
    return set(st.get("flags") or []) | set(st.get("native_flags") or [])


def _flee_to_overworld(g: Game) -> str:
    """Select `RUN` in a wild/static battle and collect any post-battle overworld dialogue."""
    for _ in range(120):
        if (g.battle_state() or {}).get("phase") == "menu":
            break
        g.tap("a", gap=2)
    g.battle_action("RUN")
    texts: list[str] = []
    for _ in range(360):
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
        if not g.in_battle_chain(st) and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return " ".join(texts)
        g.tap("a", gap=3)
    raise AssertionError(f"Failed to flee static battle to overworld: {g.st()}")


def _ko_to_overworld(g: Game, move_idx: int = 0):
    """Defeat the wild/static foe using `move_idx` and settle back to `overworld`."""
    for _ in range(800):
        st = g.st()
        if g.in_battle_chain(st):
            bs = st.get("battle") or {}
            if bs.get("phase") == "menu":
                g.battle_action("FIGHT")
                g.battle_move_to(move_idx)
                g.tap("a", gap=2)
            else:
                g.tap("a", gap=3)
        elif st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return
        else:
            g.tap("a", gap=3)
    raise AssertionError(f"Static KO did not return to overworld: {g.st()}")


def _catch_master_to_overworld(g: Game):
    res = g.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
    require(res == "caught", f"expected MASTER_BALL catch, got {res!r}")
    for _ in range(200):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("caught_naming"):
            return
        g.tap("b", gap=4)


@case("gs01-route4-magikarp-salesman-broke-no-yes-and-one-time-flag",
      "Route 4 Magikarp Salesman: < ¥500 & NO refusals, YES (-¥500, Lv5 MAGIKARP in POKE_BALL), & FLAG_BOUGHT_MAGIKARP")
def gs01_route4_magikarp_salesman():
    # 1. Insufficient money (`¥400 < ¥500`) -> refuses without taking money
    sb1 = SaveBuilder()
    sb1.money(400)
    sb1.position("Route4_PokemonCenter_1F", 1, 4, facing=2)
    sb1.party_add("PIKACHU", 20, moves=["THUNDER_SHOCK"])
    g1, w1 = _boot_builder(sb1)
    try:
        txt_broke = _norm(talk_npc(g1, "MagikarpSalesman", yes_no_answers=[True]))
        require("more money" in txt_broke.lower() or "don't have enough" in txt_broke.lower(),
                f"¥400 must refuse ¥500 Magikarp: {txt_broke!r}")
        require(g1.st()["money"] == 400 and len(g1.st()["party"]) == 1 and "FLAG_BOUGHT_MAGIKARP" not in _all_flags(g1.st()),
                "broke refusal must preserve ¥400 and leave FLAG_BOUGHT_MAGIKARP unset")
    finally:
        _close(g1, w1)

    # 2. `NO` refusal -> `YES` purchase (`-¥500`, Lv5 `MAGIKARP` in `POKE_BALL`) -> repeat talk `"no refunds"`
    sb2 = SaveBuilder()
    sb2.money(1000)
    sb2.position("Route4_PokemonCenter_1F", 1, 4, facing=2)
    sb2.party_add("PIKACHU", 20, moves=["THUNDER_SHOCK"])
    g2, w2 = _boot_builder(sb2)
    try:
        talk_npc(g2, "MagikarpSalesman", yes_no_answers=[False])
        require(g2.st()["money"] == 1000 and len(g2.st()["party"]) == 1, "NO must not purchase Magikarp")

        talk_npc(g2, "MagikarpSalesman", yes_no_answers=[True, False])
        st2 = g2.st()
        magi = st2["party"][1]
        require(
            st2["money"] == 500
            and magi["sp"] == "MAGIKARP"
            and magi["lv"] == 5
            and magi["pokeball"] == 4
            and "FLAG_BOUGHT_MAGIKARP" in _all_flags(st2),
            f"Magikarp purchase mismatch: money={st2['money']} magi={magi}",
        )

        txt_repeat = _norm(talk_npc(g2, "MagikarpSalesman"))
        require("refund" in txt_repeat.lower() and len(g2.st()["party"]) == 2 and g2.st()["money"] == 500,
                f"Repeat Magikarp talk must say no refunds without selling again: {txt_repeat!r}")
    finally:
        _close(g2, w2, "gs01")


@case("gs02-celadon-roof-eevee-and-silph-7f-lapras-gifts",
      "Celadon Roof EEVEE (Lv25 Poké Ball) & Silph Co. 7F LAPRAS (Lv25 employee gift + repeat guard)")
def gs02_celadon_eevee_and_silph_lapras():
    # 1. Celadon Condominiums Roof Room `EEVEE` Poké Ball at `(7, 3)`
    sb1 = SaveBuilder()
    sb1.position("CeladonCity_Condominiums_RoofRoom", 7, 4, facing=2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1)
    try:
        talk_npc(g1, "EeveeBall", yes_no_answers=[False])
        st1 = g1.st()
        eev = st1["party"][1]
        require(
            eev["sp"] == "EEVEE"
            and eev["lv"] == 25
            and "FLAG_GOT_EEVEE" in _all_flags(st1)
            and g1.npc_at(7, 3) is None,
            f"Celadon Roof EeveeBall must grant Lv25 EEVEE and hide ball: eev={eev}",
        )
    finally:
        _close(g1, w1)

    # 2. Silph Co. 7F Employee `LaprasGuy` at `(0, 7)` (from `(1, 7)` facing `left`)
    sb2 = SaveBuilder()
    sb2.position("SilphCo_7F", 1, 7, facing=3)
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.flag("FLAG_HIDE_SILPH_RIVAL", True)
    sb2.var("VAR_MAP_SCENE_SILPH_CO_7F", 1)
    sb2.party_add("PIKACHU", 35, moves=["THUNDERBOLT"])
    g2, w2 = _boot_builder(sb2)
    try:
        talk_npc(g2, "LaprasGuy", yes_no_answers=[False])
        st2 = g2.st()
        lap = st2["party"][1]
        require(
            lap["sp"] == "LAPRAS"
            and lap["lv"] == 25
            and "FLAG_GOT_LAPRAS_FROM_SILPH" in _all_flags(st2),
            f"Silph 7F LaprasGuy must grant Lv25 LAPRAS: {lap}",
        )
        talk_npc(g2, "LaprasGuy")
        require(len(g2.st()["party"]) == 2, "Repeat LaprasGuy talk must not grant a 2nd LAPRAS")
    finally:
        _close(g2, w2, "gs02")


@case("gs03-saffron-dojo-master-koichi-and-hitmonlee-vs-hitmonchan-exclusivity",
      "Saffron Fighting Dojo: defeat Karate Master Koichi -> mutually exclusive Lv25 HITMONLEE vs HITMONCHAN ('Don't be greedy!')")
def gs03_saffron_dojo_hitmon_exclusivity():
    for pick_ball, other_ball, want_sp, want_ball_xy in (
        ("HitmonleeBall", "HitmonchanBall", "HITMONLEE", (5, 3)),
        ("HitmonchanBall", "HitmonleeBall", "HITMONCHAN", (7, 3)),
    ):
        sb = SaveBuilder()
        sb.data["battle_style_set"] = True
        sb.position("SaffronCity_Dojo", 5, 6, facing=2)
        sb.party_add("MEWTWO", 70, moves=["PSYCHIC"])
        g, w = _boot_builder(sb)
        try:
            # Stepping onto `(5, 5)` (`VAR_MAP_SCENE_SAFFRON_CITY_DOJO == 0`) intercepts the player with Master Koichi's battle!
            g.face("up")
            for _ in range(80):
                if g.in_battle_chain():
                    break
                if g.st()["mode"] == "overworld" and not g.st().get("script") and not g.st().get("locked"):
                    g.cmd(cmd="press_sequence", buttons=["up", "up"])
                    g.step(16)
                else:
                    g.tap("a", gap=2)
            require(g.in_battle_chain(), "Stepping onto (5, 5) before beating Koichi must intercept with Master Koichi battle")
            _ko_to_overworld(g, move_idx=0)
            require(p.saved_var(g, "VAR_MAP_SCENE_SAFFRON_CITY_DOJO") == 1, "MasterKoichi victory must set dojo var=1")

            # Claim chosen Hitmon -> Lv25, ball disappears, and the other ball refuses ("Better not get greedy...")!
            talk_npc(g, pick_ball, yes_no_answers=[True, False])
            st = g.st()
            require(
                st["party"][1]["sp"] == want_sp
                and st["party"][1]["lv"] == 25
                and "FLAG_GOT_HITMON_FROM_DOJO" in _all_flags(st)
                and g.npc_at(*want_ball_xy) is None,
                f"Expected Lv25 {want_sp} & hidden ball {want_ball_xy}: {st['party']}",
            )
            greedy_txt = _norm(talk_npc(g, other_ball))
            require("greedy" in greedy_txt.lower() and len(g.st()["party"]) == 2,
                    f"Other dojo ball must refuse with 'greedy': {greedy_txt!r}")
        finally:
            _close(g, w, "gs03" if want_sp == "HITMONCHAN" else None)


@case("gs04-cinnabar-lab-revive-helix-dome-and-old-amber",
      "Cinnabar Island Lab Fossil Revival: HELIX_FOSSIL (OMANYTE Lv5), DOME_FOSSIL (KABUTO Lv5), & OLD_AMBER (AERODACTYL Lv5)")
def gs04_cinnabar_fossil_revival_all_three():
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_GOT_HELIX_FOSSIL", True)
    sb.flag("FLAG_GOT_DOME_FOSSIL", True)
    sb.flag("FLAG_GOT_OLD_AMBER", True)
    sb.position("CinnabarIsland_PokemonLab_ExperimentRoom", 12, 4, facing=2)
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    sb.give_item("HELIX_FOSSIL", 1)
    sb.give_item("DOME_FOSSIL", 1)
    sb.give_item("OLD_AMBER", 1)
    g, work = _boot_builder(sb)
    try:
        for fossil, want_sp, want_flag in (
            ("HELIX_FOSSIL", "OMANYTE", "FLAG_REVIVED_HELIX"),
            ("DOME_FOSSIL", "KABUTO", "FLAG_REVIVED_DOME"),
            ("OLD_AMBER", "AERODACTYL", "FLAG_REVIVED_AMBER"),
        ):
            p.cinnabar_revive_fossil(g, fossil)
            st = g.st()
            require(
                want_flag in _all_flags(st)
                and any(m["sp"] == want_sp and m["lv"] == 5 for m in st["party"])
                and g.bag_count(fossil) == 0,
                f"Reviving {fossil} must deliver Lv5 {want_sp} & set {want_flag}: party={st['party']}",
            )
    finally:
        _close(g, work, "gs04")


@case("gs05-gift-capacity-box1-full-rollover-and-426-full-fossil-prize-guards",
      "Gift Capacity Routing: 6 party + full BOX1 -> BOX2 rollover message (sPCBoxToSendMon) & 426/426 full Fossil/Prize refusals")
def gs05_gift_capacity_rollover_and_426_full():
    # 1. 6 party mons + full 30/30 `BOX 1` + empty `BOX 2`: gift `EEVEE` transfers to `BOX 2` & prints `"BOX1 was full... BOX2"`!
    sb1 = SaveBuilder()
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb1.position("CeladonCity_Condominiums_RoofRoom", 7, 4, facing=2)
    for _ in range(6):
        sb1.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    filler = sb1._build_mon("PIDGEY", 5, moves=["TACKLE"])
    sb1.data["pc_boxes"][0]["mons"] = [dict(filler) for _ in range(30)]
    g1, w1 = _boot_builder(sb1)
    try:
        txt_rollover = _norm(talk_npc(g1, "EeveeBall", yes_no_answers=[False]))
        st1 = g1.st()
        require(
            st1["boxed"][0] == 30 and st1["boxed"][1] == 1 and st1["pc"][1] == 0,
            f"Gift with full BOX1 must route into BOX2 while keeping pc_box_cursor==0: boxed={st1['boxed']} pc={st1['pc']}",
        )
        require("was full" in txt_rollover.lower() and "box2" in txt_rollover.replace(" ", "").lower(),
                f"Gift rollover must report 'BOX1 was full... BOX2' (sPCBoxToSendMon): {txt_rollover!r}")
    finally:
        _close(g1, w1)

    # 2. All 426 slots full (6 party + 14*30 PC): Cinnabar Fossil retains `REVIVE_STATE == 2` & Celadon Prize keeps Coins!
    sb2 = SaveBuilder()
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.flag("FLAG_GOT_COIN_CASE", True)
    sb2.give_item("COIN_CASE", 1)
    sb2.coins(3000)
    sb2.position("CinnabarIsland_PokemonLab_ExperimentRoom", 12, 4, facing=2)
    sb2.var("VAR_MAP_SCENE_CINNABAR_ISLAND_POKEMON_LAB_EXPERIMENT_ROOM_REVIVE_STATE", 2)
    sb2.var("VAR_MAP_SCENE_CINNABAR_ISLAND_POKEMON_LAB_EXPERIMENT_ROOM_WHICH_FOSSIL", 1)  # HELIX -> OMANYTE
    for _ in range(6):
        sb2.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    for b_idx in range(14):
        sb2.data["pc_boxes"][b_idx]["mons"] = [dict(filler) for _ in range(30)]
    g2, w2 = _boot_builder(sb2)
    try:
        txt_f = _norm(talk_npc(g2, "FossilScientist"))
        require(
            "room" in txt_f.lower()
            and p.saved_var(g2, "VAR_MAP_SCENE_CINNABAR_ISLAND_POKEMON_LAB_EXPERIMENT_ROOM_REVIVE_STATE") == 2
            and "FLAG_REVIVED_HELIX" not in _all_flags(g2.st()),
            f"426-full fossil claim must refuse without losing REVIVE_STATE==2: {txt_f!r}",
        )
        g2.cmd(cmd="warp", map="CeladonCity_GameCorner_PrizeRoom", x=4, y=4)
        g2.step(2)
        g2.wait("control_ready", 200)
        txt_p = _prize_clerk_redeem(g2, 4, MON_PRIZE_ROWS, 0, is_mon=True, expect_success=False)
        require("no more room" in txt_p.lower() and g2.st()["coins"] == 3000,
                f"426-full Prize Clerk must refuse ABRA with 0 coin loss: {txt_p!r}, coins={g2.st()['coins']}")
    finally:
        _close(g2, w2, "gs05")


@case("gs06-overworld-snorlax-run-vs-catch-chesto-berry-and-power-plant-electrode",
      "Overworld Static Encounters: POKE_FLUTE SNORLAX (RUN permanent removal vs CAUGHT with CHESTO_BERRY) & Power Plant ELECTRODE")
def gs06_snorlax_and_electrode_statics():
    # 1. `Route12` Snorlax at `(14, 70)` (`(14, 71)` facing `up`): `RUN` permanently removes Snorlax (`"returned to the mountains"`)!
    sb1 = SaveBuilder()
    sb1.position("Route12", 14, 71, facing=2)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.flag("FLAG_GOT_POKE_FLUTE", True)
    sb1.flag("FLAG_HIDE_ROUTE_12_SNORLAX", False)
    sb1.give_item("POKE_FLUTE", 1)
    sb1.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1, automatic_repels=False)
    try:
        g1.face("up")
        g1.tap("a", gap=2)
        for _ in range(360):
            if g1.in_battle_chain():
                break
            g1.tap("a", gap=3)
        g1.wait("battle", 900)
        require(g1.battle_state()["foe"] == "SNORLAX" and g1.battle_state()["foe_lv"] == 30,
                f"expected Lv30 SNORLAX: {g1.battle_state()}")
        after_txt = _flee_to_overworld(g1)
        require(
            "mountains" in after_txt.lower()
            and "FLAG_HIDE_ROUTE_12_SNORLAX" in _all_flags(g1.st())
            and g1.npc_at(14, 70) is None,
            f"Running from SNORLAX must play 'returned to the mountains' and permanently remove it: {after_txt!r}",
        )
    finally:
        _close(g1, w1)

    # 2. Catching `SNORLAX` (`MASTER_BALL`) delivers Lv30 `SNORLAX` holding `100% CHESTO_BERRY`, & fleeing `ELECTRODE` removes it!
    sb2 = SaveBuilder()
    sb2.position("Route12", 14, 71, facing=2)
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.flag("FLAG_GOT_POKE_FLUTE", True)
    sb2.flag("FLAG_HIDE_ROUTE_12_SNORLAX", False)
    sb2.flag("FLAG_HIDE_POWER_PLANT_ELECTRODE_1", False)
    sb2.give_item("POKE_FLUTE", 1)
    sb2.give_item("MASTER_BALL", 1)
    sb2.party_add("ZAPDOS", 80, moves=["THUNDERBOLT"])
    g2, w2 = _boot_builder(sb2, automatic_repels=False)
    try:
        g2.face("up")
        g2.tap("a", gap=2)
        for _ in range(360):
            if g2.in_battle_chain():
                break
            g2.tap("a", gap=3)
        g2.wait("battle", 900)
        _catch_master_to_overworld(g2)
        snor = g2.st()["party"][1]
        require(snor["sp"] == "SNORLAX" and snor["lv"] == 30 and snor["item"] == "CHESTO_BERRY",
                f"Caught SNORLAX must be Lv30 holding 100% CHESTO_BERRY: {snor}")

        # Power Plant `Electrode1` at `(30, 38)` (from `(30, 39)` facing `up`): `RUN` permanently removes it!
        g2.cmd(cmd="warp", map="PowerPlant", x=30, y=39)
        g2.step(2)
        g2.wait("control_ready", 200)
        g2.face("up")
        g2.tap("a", gap=2)
        g2.wait("battle", 900)
        require(g2.battle_state()["foe"] == "ELECTRODE" and g2.battle_state()["foe_lv"] == 34,
                f"expected Lv34 ELECTRODE: {g2.battle_state()}")
        _flee_to_overworld(g2)
        require("FLAG_HIDE_POWER_PLANT_ELECTRODE_1" in _all_flags(g2.st()) and g2.npc_at(30, 38) is None,
                "Running from Power Plant ELECTRODE must permanently remove disguise ball")
    finally:
        _close(g2, w2, "gs06")


@case("gs07-kanto-legendaries-birds-and-mewtwo-run-respawn-vs-ko-catch-clear",
      "Kanto Legendaries (ARTICUNO, ZAPDOS, MOLTRES Lv50 & MEWTWO Lv70): RUN respawns on map re-entry vs KO/CAUGHT permanent clear")
def gs07_kanto_legendary_birds_and_mewtwo():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.party_add("RAYQUAZA", 95, moves=["THUNDERBOLT", "FLAMETHROWER", "EXTREME_SPEED"])
    sb.give_item("MASTER_BALL", 2)
    for fl in ("FLAG_HIDE_ZAPDOS", "FLAG_FOUGHT_ZAPDOS", "FLAG_HIDE_ARTICUNO", "FLAG_FOUGHT_ARTICUNO",
               "FLAG_HIDE_MOLTRES", "FLAG_FOUGHT_MOLTRES", "FLAG_HIDE_MEWTWO", "FLAG_FOUGHT_MEWTWO"):
        sb.flag(fl, False)
    sb.position("PowerPlant", 5, 12, facing=2)
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # 1. `ZAPDOS` (`PowerPlant (5, 11)`): `RUN` leaves `FLAG_FOUGHT_ZAPDOS` unset -> re-entering map respawns `ZAPDOS`!
        g.face("up")
        g.tap("a", gap=2)
        for _ in range(200):
            if g.in_battle_chain():
                break
            g.tap("a", gap=2)
        g.wait("battle", 600)
        require(g.battle_state()["foe"] == "ZAPDOS" and g.battle_state()["foe_lv"] == 50, "expected Lv50 ZAPDOS")
        _flee_to_overworld(g)
        require("FLAG_FOUGHT_ZAPDOS" not in _all_flags(g.st()), "RUN must NOT set FLAG_FOUGHT_ZAPDOS")
        # Step out & re-enter PowerPlant -> ZAPDOS at `(5, 11)` respawns!
        g.cmd(cmd="warp", map="Route10", x=8, y=20)
        g.step(2)
        g.cmd(cmd="warp", map="PowerPlant", x=5, y=12)
        g.step(2)
        g.wait("control_ready", 200)
        require(g.npc_at(5, 11) is not None, "ZAPDOS must respawn upon re-entering PowerPlant after RUN")

        # 2. `ARTICUNO` (`SeafoamIslands_B4F (9, 2)`): `KO` sets `FLAG_FOUGHT_ARTICUNO` -> stays absent on re-entry!
        g.cmd(cmd="warp", map="SeafoamIslands_B4F", x=9, y=3)
        g.step(2)
        g.wait("control_ready", 200)
        g.face("up")
        g.tap("a", gap=2)
        for _ in range(200):
            if g.in_battle_chain():
                break
            g.tap("a", gap=2)
        g.wait("battle", 600)
        _ko_to_overworld(g, move_idx=0)
        require("FLAG_FOUGHT_ARTICUNO" in _all_flags(g.st()) and g.npc_at(9, 2) is None,
                "KOing ARTICUNO must set FLAG_FOUGHT_ARTICUNO")

        # 3. `MOLTRES` (`MtEmber_Summit (9, 6)`) & `MEWTWO` (`CeruleanCave_B1F (7, 12)`): `RUN` on MEWTWO respawns, then `MASTER_BALL` catches both!
        g.cmd(cmd="warp", map="MtEmber_Summit", x=9, y=7)
        g.step(2)
        g.wait("control_ready", 200)
        g.face("up")
        g.tap("a", gap=2)
        for _ in range(200):
            if g.in_battle_chain():
                break
            g.tap("a", gap=2)
        g.wait("battle", 600)
        _catch_master_to_overworld(g)
        require("FLAG_FOUGHT_MOLTRES" in _all_flags(g.st()) and any(m["sp"] == "MOLTRES" and m["lv"] == 50 for m in g.st()["party"]),
                "Catching MOLTRES must set FLAG_FOUGHT_MOLTRES & add Lv50 MOLTRES")

        g.cmd(cmd="warp", map="CeruleanCave_B1F", x=7, y=13)
        g.step(2)
        g.wait("control_ready", 200)
        g.face("up")
        g.tap("a", gap=2)
        for _ in range(200):
            if g.in_battle_chain():
                break
            g.tap("a", gap=2)
        g.wait("battle", 600)
        require(g.battle_state()["foe"] == "MEWTWO" and g.battle_state()["foe_lv"] == 70, "expected Lv70 MEWTWO")
        _flee_to_overworld(g)
        require("FLAG_FOUGHT_MEWTWO" not in _all_flags(g.st()), "RUN must NOT set FLAG_FOUGHT_MEWTWO")
        g.cmd(cmd="warp", map="CeruleanCave_2F", x=10, y=10)
        g.step(2)
        g.cmd(cmd="warp", map="CeruleanCave_B1F", x=7, y=13)
        g.step(2)
        g.wait("control_ready", 200)
        require(g.npc_at(7, 12) is not None, "MEWTWO must respawn on re-entry after RUN")
        g.face("up")
        g.tap("a", gap=2)
        for _ in range(200):
            if g.in_battle_chain():
                break
            g.tap("a", gap=2)
        g.wait("battle", 600)
        _catch_master_to_overworld(g)
        require("FLAG_FOUGHT_MEWTWO" in _all_flags(g.st()) and any(m["sp"] == "MEWTWO" and m["lv"] == 70 for m in g.st()["party"]),
                "Catching MEWTWO must set FLAG_FOUGHT_MEWTWO & add Lv70 MEWTWO")
    finally:
        _close(g, work, "gs07")


@case("gs08-event-legendaries-deoxys-triangle-and-hooh-lugia-outcomes",
      "Event Legendaries (DEOXYS Lv30 triangle step-cap reset + 11-step solve, HO_OH & LUGIA Lv70): RUN vs FLEW_AWAY vs FOUGHT")
def gs08_event_legendaries_deoxys_hooh_lugia():
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.party_add("RAYQUAZA", 95, moves=["THUNDERBOLT", "SURF", "EXTREME_SPEED"])
    sb.give_item("MASTER_BALL", 2)
    sb.position("BirthIsland_Harbor", 8, 5, facing=2)
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        walk_exit(g, "BirthIsland_Exterior")
        # 1. Birth Island Triangle: touch stage 0 -> stage 1, then exceed step budget -> resets `VAR_DEOXYS_INTERACTION_NUM == 0` at `(15, 12)`!
        triangle_touch(g, 0)
        # Walk extra wasted steps before touching stage 1 at `(11, 14)` -> slow 60f return to `(15, 12)`!
        for _ in range(4):
            g.nav_to(16, 13)
            g.nav_to(12, 14)
        g.face("left")
        g.tap("a", gap=2)
        g.step(90)
        g.wait("control_ready", 200)
        require(p.saved_var(g, "VAR_DEOXYS_INTERACTION_NUM") == 0 and g.npc_at(15, 12) is not None,
                "Exceeding Birth Island step cap must reset triangle to stage 0 at (15, 12)")

        # Solve stages `0..9`, then `start_event_battle` for stage `10` -> Lv30 `DEOXYS`:
        #   - First `RUN` -> `verify_event_outcome(..., 'ran')`, exit & re-enter `BirthIsland_Exterior` -> respawns!
        #   - Re-solve & `MASTER_BALL` catch -> `FLAG_FOUGHT_DEOXYS` set (`FLEW_AWAY` unset) & stays absent on revisit!
        for stg in range(10):
            triangle_touch(g, stg)
        start_event_battle(g, "DEOXYS")
        _flee_to_overworld(g)
        verify_event_outcome(g, "DEOXYS", "ran")
        walk_exit(g, "BirthIsland_Harbor")
        walk_exit(g, "BirthIsland_Exterior")
        p.walk(g, 15, 14)
        require(g.npc_at(15, 12) is not None, "DEOXYS triangle must respawn after RUN + re-entry")

        for stg in range(10):
            triangle_touch(g, stg)
        start_event_battle(g, "DEOXYS")
        _catch_master_to_overworld(g)
        verify_event_outcome(g, "DEOXYS", "caught")
        revisit_completed_event(g, "DEOXYS")

        # 2. `HO_OH` (`NavelRock_Summit` Lv70): `KO` sets `FLAG_HO_OH_FLEW_AWAY` (not `FLAG_FOUGHT_HO_OH`) & stays absent on revisit!
        g.cmd(cmd="warp", map="NavelRock_Summit", x=9, y=13)
        g.step(2)
        g.wait("control_ready", 200)
        start_event_battle(g, "HO_OH")
        _ko_to_overworld(g, move_idx=0)
        verify_event_outcome(g, "HO_OH", "won")
        revisit_completed_event(g, "HO_OH")

        # 3. `LUGIA` (`NavelRock_Base` Lv70): `MASTER_BALL` catch sets `FLAG_FOUGHT_LUGIA` & stays absent on revisit!
        g.cmd(cmd="warp", map="NavelRock_Base", x=10, y=16)
        g.step(2)
        g.wait("control_ready", 200)
        start_event_battle(g, "LUGIA")
        _catch_master_to_overworld(g)
        verify_event_outcome(g, "LUGIA", "caught")
        revisit_completed_event(g, "LUGIA")
    finally:
        _close(g, work, "gs08")


@case("gs09-wild-held-items-mtmoon-b1f-paras-thief-and-capture",
      "Wild Held Items (MtMoon_B1F 100% wild PARAS mushrooms): mid-battle THIEF steal & capture item preservation")
def gs09_wild_held_items_paras_mushrooms():
    # MtMoon_B1F is 100% wild PARAS, each with 50% TINY_MUSHROOM + 5% BIG_MUSHROOM (55% held mushroom rate per encounter!).
    sb = SaveBuilder()
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.position("MtMoon_B1F", 20, 20)
    sb.party_add("STARMIE", 65, ability="ILLUMINATE", moves=["THIEF", "SURF"])
    sb.give_item("MASTER_BALL", 8)
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        from scenarios import _find_walk_pair
        tile_a, tile_b = _find_walk_pair(g, "g.")
        g.cmd(cmd="warp", map="MtMoon_B1F", x=tile_a[0], y=tile_a[1])
        g.step(2)
        g.wait("control_ready", 200)

        def _encounter_mtmoon_paras():
            for i in range(80):
                if g.in_battle_chain():
                    break
                dst = tile_b if (g.pos()[1], g.pos()[2]) == tile_a else tile_a
                g.nav_to(dst[0], dst[1], fight=False, avoid_grass=False, tries=10)
            g.wait("battle", 600)

        # 1. Steal mushroom via `THIEF` onto itemless lead `STARMIE`!
        stole_mushroom = False
        for _ in range(14):
            _encounter_mtmoon_paras()
            require(g.battle_state()["foe"] == "PARAS", f"MtMoon_B1F must be 100% PARAS, got {g.battle_state()['foe']}")
            _ko_to_overworld(g, move_idx=0)  # THIEF
            held_now = g.st()["party"][0]["item"]
            if held_now in ("TINY_MUSHROOM", "BIG_MUSHROOM"):
                stole_mushroom = True
                break
        require(stole_mushroom, f"Expected THIEF to steal TINY_MUSHROOM or BIG_MUSHROOM from wild PARAS: {g.st()['party'][0]}")

        # 2. Catch wild `PARAS` until a captured `PARAS` brings its wild-held mushroom into `party`!
        caught_with_mushroom = False
        for _ in range(5):
            _encounter_mtmoon_paras()
            _catch_master_to_overworld(g)
            if g.st()["party"][-1]["item"] in ("TINY_MUSHROOM", "BIG_MUSHROOM"):
                caught_with_mushroom = True
                break
        if not caught_with_mushroom:
            for _ in range(4):
                _encounter_mtmoon_paras()
                _catch_master_to_overworld(g)
                if any(m.get("item") in ("TINY_MUSHROOM", "BIG_MUSHROOM") for m in (g.st().get("pc_box_current_mons") or [])):
                    caught_with_mushroom = True
                    break
        require(caught_with_mushroom, "Captured wild PARAS must preserve its wild-held mushroom")
    finally:
        _close(g, work, "gs09")


@case("gs10-gen3-shiny-xor-threshold-palette-render-and-save-persistence",
      "Gen 3 Shiny Formula (xor < 8: xor=7 shiny vs xor=8 normal), battle shiny recolor frame diff, Box transfer, SAVE, & cold reboot")
def gs10_gen3_shiny_formula_render_and_persistence():
    tid = 0x12345678
    tid_xor = (tid & 0xFFFF) ^ (tid >> 16)  # 0x5678 ^ 0x1234 == 0x444C
    # Boundary PIDs: `pid_hi == 0x0001`, `pid_lo == 0x0001 ^ tid_xor ^ k` -> `(tid_lo ^ tid_hi ^ pid_lo ^ pid_hi) == k`!
    pid_xor_7 = (0x0001 << 16) | (0x0001 ^ tid_xor ^ 7)
    pid_xor_8 = (0x0001 << 16) | (0x0001 ^ tid_xor ^ 8)

    sb = SaveBuilder()
    sb.data["trainer_id"] = tid
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.position("Route1", 10, 6)
    sb.party_add("CHARIZARD", 50, shiny=True, moves=["FLAMETHROWER"])
    sb.party_add("CHARIZARD", 50, personality=pid_xor_7, ot_id=tid, moves=["FLAMETHROWER"])
    sb.party_add("CHARIZARD", 50, personality=pid_xor_8, ot_id=tid, moves=["FLAMETHROWER"])
    g, work = _boot_builder(sb, automatic_repels=False)
    g2: Game | None = None
    try:
        # 1. Exact Gen 3 `xor < 8` threshold: `shiny=True` -> True, `xor == 7` -> True, `xor == 8` -> False!
        require(g.st()["party_shiny"] == [True, True, False],
                f"Expected Gen 3 shiny threshold [True (shiny=True), True (xor=7), False (xor=8)], got {g.st()['party_shiny']}")

        # 2. Capture live Battle back-sprite frames for Shiny CHARIZARD (slot 0) vs Normal CHARIZARD (slot 2) -> pixels MUST differ!
        for _ in range(40):
            if g.in_battle_chain():
                break
            d = "right" if g.pos()[1] == 10 else "left"
            g.cmd(cmd="press_sequence", buttons=[d, d])
            g.step(18)
        g.wait("battle", 600)
        for _ in range(80):
            if (g.battle_state() or {}).get("phase") == "menu":
                break
            g.tap("a", gap=2)
        shiny_png = work / "charizard_shiny.png"
        normal_png = work / "charizard_normal.png"
        g.cmd(cmd="capture_frame", path=str(shiny_png))

        # Switch in slot 2 (Normal CHARIZARD, `xor == 8`) during the same wild battle and capture frame at `phase == "menu"`!
        g.battle_action("POKEMON")
        for _ in range(60):
            pm = (g.battle_state() or {}).get("party_menu") or {}
            if pm.get("phase") == "Picking":
                break
            g.step(2)
        g.tap("right", gap=3)
        g.tap("down", gap=3)
        g.tap("a", gap=3)  # open submenu on slot 2
        g.tap("a", gap=3)  # SHIFT
        for _ in range(240):
            if (g.battle_state() or {}).get("phase") == "menu":
                break
            g.tap("a", gap=3)
        g.cmd(cmd="capture_frame", path=str(normal_png))
        require(shiny_png.read_bytes() != normal_png.read_bytes(),
                "Shiny CHARIZARD battle back-sprite frame must differ visually from non-shiny CHARIZARD")
        _flee_to_overworld(g)

        # 3. Deposit `xor == 7` shiny CHARIZARD (`party[1]`) into `BOX 1` at `ViridianCity_PokemonCenter_1F`, `SAVE`, & cold-reboot!
        g.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=2)
        g.step(2)
        g.wait("control_ready", 200)
        enter_storage_option(g, 1)  # DEPOSIT
        select_party_slot(g, 1)
        storage_popup_action(g, 1, "CHARIZARD")
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("chooser") is not None, "Deposit chooser")
        g.tap("a", gap=2)  # BOX 1
        idle_storage(g)
        require(g.st()["pc_box_current_mons"][0]["shiny"] is True, "Deposited xor=7 CHARIZARD must remain shiny in BOX 1")
        close_storage_all(g)

        save_with_menu(g)
        g.close()
        for d in getattr(g, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g, "run_dir", None):
            shutil.rmtree(g.run_dir, ignore_errors=True)
        g = None

        g2 = Game(save_path=work / "save.json", cwd=work)
        g2.wait("control_ready", 400)
        require(
            g2.st()["party_shiny"] == [True, False]
            and g2.st()["pc_box_current_mons"][0]["shiny"] is True,
            f"Shiny flags must survive Box transfer + SAVE + cold reboot: party={g2.st()['party_shiny']}, box={g2.st()['pc_box_current_mons']}",
        )
    finally:
        if g2 is not None:
            _close(g2, work, "gs10")
        else:
            _close(g, work)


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
    print(f"\nGIFTS_STATICS_SHINY {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Gifts/Statics/Shiny regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. gs01,gs08)")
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
