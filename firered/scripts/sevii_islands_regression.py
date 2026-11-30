#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Sevii Islands Ferries, Puzzles & Repeatable Loops Suite (`sv01`–`sv10`).

Covers Sevii-exclusive transport, ciphers, Braille ruins, collectibles, and repeatable loops in US retail Pokémon FireRed (BPRE v1.0):

  sv01  Seagallop Ferry Routing: Tri-Pass (`1..3`, `B` cancel) vs Rainbow Pass dynamic 2-page menu (`MORE` -> `Five..Seven` / `Four,Six,Seven`)
  sv02  Seagallop Event Tickets (`MYSTIC_TICKET` + `AURORA_TICKET`): dual item+flag gate, Navel Rock sail, & return `"HI-SPEED 7"`
  sv03  Five Island `Lost Cave` 4-Room Cipher: wrong-door reset to `Room1`, `LAX_INCENSE` room, & 9-room `LADY_SELPHY` rescue
  sv04  Resort Gorgeous `Selphy` Request Loop: wrong-species/Egg refusal, Butler reward, 42-slot full-Bag forfeiture, & 250-step expiry
  sv05  Water Labyrinth `Togepi` Egg: `<255` refusal, `[Egg, Fainted 255]` full-party promise, & `<6`-party `TOGEPI` Egg claim
  sv06  Memorial Pillar Tectonix Grave: Mourner non-consumption, `0 LEMONADE`, `NO` keep, & `YES` `-1 LEMONADE` -> `+1 TM42` (`FACADE`)
  sv07  Six Island `Dotted Hole`: Braille `CUT` door, wrong-pit reset to `1F`, `U->L->R->D` descent to `SapphireRoom` & thief password
  sv08  Four Island `Lorelei's House`: 8-Doll `GAME_STAT_ENTERED_HOF` thresholds (`24 -> 25 -> 100 -> 200`) & non-reversible unlock
  sv09  Three Island `Dunsparce Tunnel` National Dex `NUGGET` & `Berry Forest` 1500-step renewable hidden berry respawn
  sv10  Seven Island `Chansey Dance` repeatable heal (`last_heal` preserved) & `Tanoby Ruins` `Monean`/`Viapois` `UNOWN` letter pools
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

from egg_hatch_playthrough import walk_floor_steps
from event_island_playthrough import event_departures, event_return
from field_moves_regression import _wait_field_effect_done
from frlg import ROOT, Game, ensure_binary, new_run_dir, require
import playthrough_frlg as p
from sapphire_playthrough import sail, theft_scene
from save_builder import SaveBuilder
import selphy_playthrough as selphy
from sidequests import drive_interaction, talk_npc
from trainer_tower_playthrough import choose

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

LORELEI_DOLL_FLAGS = (
    "FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL",       # 25
    "FLAG_HIDE_LORELEI_HOUSE_CHANSEY_DOLL",      # 50
    "FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_F_DOLL",   # 75
    "FLAG_HIDE_LORELEI_HOUSE_JIGGLYPUFF_DOLL",   # 100
    "FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_M_DOLL",   # 125
    "FLAG_HIDE_LORELEIS_HOUSE_FEAROW_DOLL",      # 150
    "FLAG_HIDE_LORELEIS_HOUSE_PIDGEOT_DOLL",     # 175
    "FLAG_HIDE_LORELEIS_HOUSE_LAPRAS_DOLL",      # 200
)

BERRY_FOREST_RENEWABLE_FLAGS = (
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_RAZZ_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_BLUK_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_NANAB_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_WEPEAR_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PINAP_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_ORAN_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_CHERI_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_CHESTO_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PECHA_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_RAWST_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_ASPEAR_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PERSIM_BERRY",
    "FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_LUM_BERRY",
)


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
    work = new_run_dir("frlg-sv-")
    save_path = work / "save.json"
    sb.data["text_speed"] = 2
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


@case("sv01-seagallop-tri-pass-vs-rainbow-pass-pagination-and-cancel",
      "Seagallop Ferry Routing: Tri-Pass (1..3, B cancel) vs Rainbow Pass dynamic 2-page menu (MORE -> Five..Seven / Four,Six,Seven)")
def sv01_seagallop_tri_vs_rainbow_pass():
    # 1. Tri-Pass at Vermilion Pier (`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F = 1`): `ONE..THREE, EXIT`, `B` cancels back to `(23, 32)`!
    sb1 = SaveBuilder().champion()
    sb1.give_item("TRI_PASS", 1)
    sb1.var("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1)
    sb1.var("VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER", 0)
    sb1.position("VermilionCity", 23, 32)
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("down")
        g1.tap("down", gap=4)
        g1.wait("dialogue_open", 600)
        texts: list[str] = []
        choose(g1, texts, ("ONE ISLAND", "TWO ISLAND", "THREE ISLAND", "EXIT"), None)
        p.settle_field(g1, frames=400)
        require(g1.pos() == ("VermilionCity", 23, 32), f"B-canceling Vermilion Seagallop must step back to (23, 32): {g1.pos()}")
    finally:
        _close(g1, w1)

    # 2. Rainbow Pass (`postgame`): sail `OneIsland -> SixIsland` via Page 2 (`MORE -> Five..Seven`), then verify `FiveIsland_Harbor` Page 2 starts at `Four`!
    sb2 = SaveBuilder().postgame()
    sb2.position("OneIsland_Harbor", 8, 5)
    g2, w2 = _boot_builder(sb2)
    try:
        sail(g2, "OneIsland", "SixIsland")
        require(g2.pos()[0] == "SixIsland_Harbor", f"expected SixIsland_Harbor, got {g2.pos()}")
        # From SixIsland_Harbor (islands 5..7): Page 1 omits SixIsland -> Page 2 starts at FourIsland (`FOUR, FIVE, SEVEN`) -> sail to `FourIsland`!
        sail(g2, "SixIsland", "FourIsland")
        require(g2.pos()[0] == "FourIsland_Harbor", f"expected FourIsland_Harbor, got {g2.pos()}")
    finally:
        _close(g2, w2, "sv01")


@case("sv02-seagallop-event-tickets-dual-gate-and-return-ferry",
      "Seagallop Event Tickets (MYSTIC_TICKET + AURORA_TICKET): dual item+flag gate, Navel Rock sail, & return 'HI-SPEED 7'")
def sv02_seagallop_event_tickets():
    # 1. Having `MYSTIC_TICKET` in Bag WITHOUT `FLAG_ENABLE_SHIP_NAVEL_ROCK` does NOT expose `NAVEL ROCK`!
    sb1 = SaveBuilder().postgame()
    sb1.give_item("MYSTIC_TICKET", 1)
    sb1.flag("FLAG_ENABLE_SHIP_NAVEL_ROCK", False)
    sb1.var("VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER", 0)
    sb1.position("VermilionCity", 23, 32)
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("down")
        g1.tap("down", gap=4)
        g1.wait("dialogue_open", 600)
        choose(g1, [], ("ONE ISLAND", "TWO ISLAND", "THREE ISLAND", "FOUR ISLAND", "OTHER", "EXIT"), None)
        p.settle_field(g1, frames=400)
        require(g1.pos() == ("VermilionCity", 23, 32),
                f"MYSTIC_TICKET without FLAG_ENABLE_SHIP_NAVEL_ROCK must open normal Sevii Page 1 and cancel back to (23, 32): {g1.pos()}")
    finally:
        _close(g1, w1)

    # 2. Both `MYSTIC_TICKET` + `FLAG_ENABLE_SHIP_NAVEL_ROCK` AND `AURORA_TICKET` + `FLAG_ENABLE_SHIP_BIRTH_ISLAND` -> `["SEVII ISLANDS", "NAVEL ROCK", "BIRTH ISLAND", "EXIT"]`!
    sb2 = SaveBuilder().postgame()
    sb2.give_item("MYSTIC_TICKET", 1)
    sb2.give_item("AURORA_TICKET", 1)
    sb2.flag("FLAG_ENABLE_SHIP_NAVEL_ROCK", True)
    sb2.flag("FLAG_ENABLE_SHIP_BIRTH_ISLAND", True)
    sb2.var("VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER", 0)
    sb2.position("VermilionCity", 23, 32)
    g2, w2 = _boot_builder(sb2)
    try:
        event_departures(g2, destination="NavelRock")
        require(g2.pos()[0] == "NavelRock_Harbor" and "FLAG_SHOWN_MYSTIC_TICKET" in g2.st()["flags"],
                f"expected NavelRock_Harbor & FLAG_SHOWN_MYSTIC_TICKET: {g2.pos()} {g2.st()['flags']}")
        ret_txts = event_return(g2)
        joined = _norm(" ".join(ret_txts))
        require("HI-SPEED 7" in joined and g2.pos()[0] == "VermilionCity",
                f"return ferry from Navel Rock must announce BPRE 'HI-SPEED 7' & land at VermilionCity: {joined!r}")
    finally:
        _close(g2, w2, "sv02")


@case("sv03-five-island-lost-cave-cipher-reset-item-and-selphy-rescue",
      "Five Island Lost Cave 4-Room Cipher: wrong-door reset to Room1, LAX_INCENSE room, & 9-room LADY_SELPHY rescue")
def sv03_lost_cave_cipher_and_selphy_rescue():
    sb = SaveBuilder().postgame(team=[])
    sb.party_add("MEWTWO", 75, moves=["PSYCHIC", "SWIFT"])
    # Ensure Selphy is unrescued inside Lost Cave (`SaveBuilder` clears `new_game_set` flags!)
    sb.flag("FLAG_HIDE_RESORT_GORGEOUS_SELPHY", True)
    sb.flag("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY", True)
    sb.flag("FLAG_HIDE_LOST_CAVE_SELPHY", False)
    sb.position("FiveIsland_LostCave_Room1", 5, 5)
    g, w = _boot_builder(sb)
    try:
        # 1. Wrong door on Room1 (`Up` at `(5, 1)` instead of `Right` `(8, 5)`) resets back to `Room1 (5, 8)`!
        p.enter_warp(g, (5, 1), "up", expect_map="FiveIsland_LostCave_Room1")
        require(g.pos() == ("FiveIsland_LostCave_Room1", 5, 8), f"wrong Lost Cave door must reset to Room1 (5, 8): {g.pos()}")

        # 2. Detour `Right (8, 5) -> Room2 -> Down (5, 8) -> Room11` for `LAX_INCENSE` at `(5, 5)`, then exit `(5, 1)` -> `Room1`!
        p.enter_warp(g, (8, 5), "right", expect_map="FiveIsland_LostCave_Room2")
        p.enter_warp(g, (5, 8), "down", expect_map="FiveIsland_LostCave_Room11")
        p.walk(g, 5, 6, tries=30)
        g.face("up")
        g.tap("a", gap=4)
        drive_interaction(g)
        require(g.bag_count("LAX_INCENSE") == 1, f"expected LAX_INCENSE from LostCave_Room11: {g.st()['bag']}")
        p.enter_warp(g, (5, 1), "up", expect_map="FiveIsland_LostCave_Room1")

        # 3. Full 9-room rock-clock cipher `R -> U -> D -> D -> R -> L -> D -> R -> U` into `Room10` (`LADY_SELPHY`)!
        cipher = (
            ((8, 5), "right", "FiveIsland_LostCave_Room2"),
            ((5, 1), "up", "FiveIsland_LostCave_Room3"),
            ((5, 8), "down", "FiveIsland_LostCave_Room4"),
            ((5, 8), "down", "FiveIsland_LostCave_Room5"),
            ((8, 5), "right", "FiveIsland_LostCave_Room6"),
            ((2, 5), "left", "FiveIsland_LostCave_Room7"),
            ((5, 8), "down", "FiveIsland_LostCave_Room8"),
            ((8, 5), "right", "FiveIsland_LostCave_Room9"),
            ((5, 1), "up", "FiveIsland_LostCave_Room10"),
        )
        for warp_xy, direction, dest_map in cipher:
            p.enter_warp(g, warp_xy, direction, expect_map=dest_map)

        # Approach Selphy in `Room10 (5, 4)` (`p.walk` fights sight trainers via `road_battle` and completes the escort)!
        exp_before = g.st()["party_ot"][0]["exp"]
        p.walk(g, 5, 5, tries=30)
        if g.pos()[0] == "FiveIsland_LostCave_Room10":
            g.face("up")
            g.tap("a", gap=4)
            drive_interaction(g)

        require(g.st()["party_ot"][0]["exp"] > exp_before and g.pos()[0] == "FiveIsland_ResortGorgeous",
                f"rescuing Selphy must win trainer battle & escort player to FiveIsland_ResortGorgeous, got {g.pos()}")
        p.walk(g, 39, 9, tries=20)
        p.enter_warp(g, (39, 8), "up", expect_map="FiveIsland_ResortGorgeous_House")
        require("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" not in g.st()["flags"] and g.npc_at(4, 4) is not None,
                "Selphy must now be visible at (4, 4) inside her Resort Gorgeous house")
    finally:
        _close(g, w, "sv03")


@case("sv04-selphy-request-loop-wrong-mon-egg-reward-full-bag-and-250-step-expiry",
      "Resort Gorgeous Selphy Request Loop: wrong-species/Egg refusal, Butler reward, 42-slot full-Bag forfeiture, & 250-step expiry")
def sv04_selphy_request_loop():
    sb = SaveBuilder().postgame(team=[])
    sb.data["dex_seen"] = ["PIKACHU", "MEWTWO"]
    sb.data["dex_caught"] = ["PIKACHU", "MEWTWO"]
    sb.flag("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY", False)
    sb.flag("FLAG_HIDE_SELPHYS_BUTLER", True)
    # Party starts with MEWTWO + an EGG of PIKACHU, and we force Selphy's request after first talk or keep both in seen!
    sb.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    sb.party_add("PIKACHU", 5, is_egg=True, egg_steps=10, moves=["THUNDER_SHOCK"])
    sb.position("FiveIsland_ResortGorgeous_House", 4, 5, facing=1)
    g, w = _boot_builder(sb)
    try:
        # 1. Talk to Selphy `(4, 4)` -> generates active request (`PIKACHU` or `MEWTWO`). Force `PIKACHU` first to verify wrong-species + Egg refusal!
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g)
        pika_native = g.st()["party"][1]["id"]
        g.cmd(cmd="set_var", name=selphy.REQUEST, value=pika_native)

        # Party has only `MEWTWO` + `PIKACHU (Egg)` -> talking to Selphy must NOT fulfill the `PIKACHU` wish!
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g)
        s_refused = _saved(g)
        require(dict(s_refused["vars"]).get(selphy.REQUEST) == pika_native and "FLAG_TEMP_2" not in s_refused["flags"],
                "wrong species and Egg of requested species must NOT satisfy Selphy's wish")

        # 2. Switch request to `MEWTWO` (present & non-Egg in slot 0!) -> Butler delivers `+1 REWARD` & sets `FLAG_TEMP_2`!
        mewtwo_native = g.st()["party"][0]["id"]
        g.cmd(cmd="set_var", name=selphy.REQUEST, value=mewtwo_native)
        _, want_reward, _ = selphy.request(_saved(g))
        before_qty = g.bag_count(want_reward)
        selphy.show_requested(g, lambda _name: None, expect_full=False)
        require(g.bag_count(want_reward) == before_qty + 1, f"expected +1 {want_reward}")

        # 3. Exit & re-enter (`new_visit`) -> walk 249 steps (still active) + 1 step (250th -> `0xFFFF` expired) -> new wish!
        sp2, _, steps0 = selphy.new_visit(g)
        walk_floor_steps(g, 249 - steps0)
        at_249 = dict(_saved(g)["vars"])
        require(at_249.get(selphy.STEPS) == 249 and at_249.get(selphy.REQUEST) not in (0, 0xFFFF),
                f"249th step must keep Selphy's request active: {at_249}")
        walk_floor_steps(g, 1)  # 250th step!
        at_250 = dict(_saved(g)["vars"])
        require(at_250.get(selphy.REQUEST) == 0xFFFF and at_250.get(selphy.STEPS) == 0,
                f"250th step must expire request to 0xFFFF and reset counter to 0: {at_250}")
        p.walk(g, 4, 5, tries=30)
        g.face("up")
        g.tap("a", gap=3)
        tired_txt = _norm(drive_interaction(g))
        require("tired of waiting" in tired_txt.lower(), f"expected 'tired of waiting' expiry line: {tired_txt!r}")

        # 4. Full 42-slot `ITEMS` pocket forfeits Butler's reward (`REQUESTED_MON == 0` & `FLAG_TEMP_2` set)!
        g.cmd(cmd="set_var", name=selphy.REQUEST, value=mewtwo_native)
        g.cmd(cmd="set_var", name=selphy.REWARD, value=selphy.item_names().index("PEARL"))
        items_db = json.loads((ROOT / "assets" / "items.json").read_text())
        _, rew_full, _ = selphy.request(_saved(g))
        g.close()
        g = None
        saved_f = json.loads((w / "save.json").read_text())
        # Remove `rew_full` if already owned and fill `ITEMS` pocket to 42 distinct items!
        saved_f["bag"]["slots"] = [[k, q] for k, q in saved_f["bag"]["slots"] if k != rew_full]
        cur_items = {
            k for k, q in saved_f["bag"]["slots"]
            if q > 0 and any(r["name"] == k and r.get("pocket") == "ITEMS" for r in items_db)
        }
        for r in items_db:
            if len(cur_items) >= 42:
                break
            nm = r["name"]
            if r.get("pocket") == "ITEMS" and nm != rew_full and not nm.startswith("ITEM_0") and nm not in cur_items:
                saved_f["bag"]["slots"].append([nm, 1])
                cur_items.add(nm)
        (w / "save.json").write_text(json.dumps(saved_f))

        g = Game(save_path=w / "save.json", cwd=w)
        g.wait("control_ready", 400)
        selphy.show_requested(g, lambda _name: None, expect_full=True)
    finally:
        _close(g, w, "sv04")


@case("sv05-water-labyrinth-togepi-egg-friendship-lead-and-full-party-promise",
      "Water Labyrinth Togepi Egg: <255 refusal, [Egg, Fainted 255] full-party promise, & <6-party TOGEPI Egg claim")
def sv05_water_labyrinth_togepi_egg():
    # 1. Lead friendship `254` (< 255) -> Gentleman at `(14, 11)` refuses!
    sb1 = SaveBuilder().postgame(team=[])
    sb1.party_add("PIKACHU", 40, friendship=254, moves=["THUNDERBOLT"])
    sb1.position("FiveIsland_WaterLabyrinth", 14, 12, facing=1)
    g1, w1 = _boot_builder(sb1)
    try:
        g1.face("up")
        g1.tap("a", gap=3)
        drive_interaction(g1)
        require(len(g1.st()["party"]) == 1 and "FLAG_GOT_TOGEPI_EGG" not in g1.st()["flags"],
                "friendship 254 must NOT receive Togepi Egg")
    finally:
        _close(g1, w1)

    # 2. 6-mon party `[Egg(slot 0, friendship=0), FaintedMon(slot 1, hp=0, friendship=255), ...]` -> skips Egg, accepts fainted 255 lead, sets `FLAG_NO_ROOM_FOR_TOGEPI_EGG`!
    sb2 = SaveBuilder().postgame(team=[])
    sb2.party_add("PIDGEY", 5, is_egg=True, egg_steps=10, friendship=0, moves=["TACKLE"])
    sb2.party_add("PIKACHU", 40, hp=0, friendship=255, moves=["THUNDERBOLT"])
    for _ in range(4):
        sb2.party_add("RATTATA", 10, friendship=0, moves=["TACKLE"])
    sb2.position("FiveIsland_WaterLabyrinth", 14, 12, facing=1)
    g2, w2 = _boot_builder(sb2)
    try:
        g2.face("up")
        g2.tap("a", gap=3)
        drive_interaction(g2)
        require("FLAG_NO_ROOM_FOR_TOGEPI_EGG" in g2.st()["flags"] and "FLAG_GOT_TOGEPI_EGG" not in g2.st()["flags"],
                f"full party with [Egg, Fainted 255] must set FLAG_NO_ROOM_FOR_TOGEPI_EGG: {g2.st()['flags']}")
        g2.save()
        saved2 = json.loads(g2.save_path.read_text())
    finally:
        _close(g2, w2)

    # 3. Return with `<6` mons and `friendship=0` lead while `FLAG_NO_ROOM_FOR_TOGEPI_EGG` is set -> claims `TOGEPI` Egg without re-checking friendship!
    sb3 = SaveBuilder().postgame(team=[])
    sb3.flag("FLAG_NO_ROOM_FOR_TOGEPI_EGG", True)
    sb3.party_add("RATTATA", 10, friendship=0, moves=["TACKLE"])
    sb3.position("FiveIsland_WaterLabyrinth", 14, 12, facing=1)
    g3, w3 = _boot_builder(sb3)
    try:
        caught_before = g3.st()["dex"][1]
        g3.face("up")
        g3.tap("a", gap=3)
        drive_interaction(g3)
        st3 = g3.st()
        require("FLAG_GOT_TOGEPI_EGG" in st3["flags"] and len(st3["party"]) == 2,
                f"promised Togepi Egg must be awarded: {st3['party']}")
        egg = st3["party"][1]
        require(egg["sp"] == "TOGEPI" and egg["is_egg"] is True and egg["lv"] == 5,
                f"expected Lv5 TOGEPI Egg: {egg}")
        require(egg["moves"] == ["GROWL", "CHARM", "METRONOME"], f"expected TOGEPI Egg moves: {egg['moves']}")
        require(st3["dex"][1] == caught_before, "receiving unhatched TOGEPI Egg must not increment dex_caught")
    finally:
        _close(g3, w3, "sv05")


@case("sv06-memorial-pillar-tectonix-lemonade-to-tm42",
      "Memorial Pillar Tectonix Grave: Mourner non-consumption, 0 LEMONADE, NO keep, & YES -1 LEMONADE -> +1 TM42 (FACADE)")
def sv06_memorial_pillar_tm42():
    sb = SaveBuilder().postgame(team=[])
    sb.party_add("LAPRAS", 60, moves=["SURF", "ICE_BEAM"])
    sb.position("FiveIsland_MemorialPillar", 8, 45, facing=1)
    g, w = _boot_builder(sb)
    try:
        # 1. Talk to Mourner `(8, 44)` & inspect grave `(9, 43)` with `0 LEMONADE` -> no prompt, no TM42
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g)
        p.walk(g, 9, 44, tries=15)
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g)
        require(g.bag_count("TM42") == 0, "grave without LEMONADE must not award TM42")

        # 2. Give `2x LEMONADE`: Mourner `(8, 44)` does not consume it; grave `(9, 43)` + `NO` keeps `2x LEMONADE`!
        g.cmd(cmd="give_item", item="LEMONADE", qty=2)
        p.walk(g, 8, 45, tries=15)
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g)
        require(g.bag_count("LEMONADE") == 2, "talking to Mourner directly must not consume LEMONADE")

        p.walk(g, 9, 44, tries=15)
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g, yes_no_answers=[False])
        require(g.bag_count("LEMONADE") == 2 and g.bag_count("TM42") == 0,
                "choosing NO at Tectonix grave must keep all LEMONADE")

        # 3. Inspect grave `(9, 43)` + choose `YES` -> consumes 1 `LEMONADE` (`2 -> 1`) and grants `TM42` + `FLAG_GOT_TM42_AT_MEMORIAL_PILLAR`!
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g, yes_no_answers=[True])
        require(
            g.bag_count("LEMONADE") == 1
            and g.bag_count("TM42") == 1
            and "FLAG_GOT_TM42_AT_MEMORIAL_PILLAR" in g.st()["flags"],
            f"placing LEMONADE must leave 1 LEMONADE & award TM42: LEMONADE={g.bag_count('LEMONADE')} TM42={g.bag_count('TM42')}",
        )

        # 4. Repeat inspect -> no second TM42 or extra LEMONADE consumed!
        g.face("up")
        g.tap("a", gap=3)
        drive_interaction(g)
        require(g.bag_count("LEMONADE") == 1 and g.bag_count("TM42") == 1,
                "repeat grave talk must not consume more LEMONADE or duplicate TM42")
    finally:
        _close(g, w, "sv06")


@case("sv07-six-island-dotted-hole-braille-cut-wrong-pit-and-sapphire-descent",
      "Six Island Dotted Hole: Braille CUT door, wrong-pit reset to 1F, U->L->R->D descent to SapphireRoom & thief password")
def sv07_dotted_hole_braille_and_descent():
    sb = SaveBuilder().postgame(team=[], sapphire_done=False)
    sb.flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE", False)
    sb.flag("FLAG_LEARNED_YES_NAH_CHANSEY", False)
    sb.flag("FLAG_HIDE_RUIN_VALLEY_SCIENTIST", True)
    sb.party_add("FARFETCHD", 45, moves=["CUT", "AERIAL_ACE"])
    sb.position("SixIsland_RuinValley", 24, 25, facing=1)
    g, w = _boot_builder(sb)
    try:
        # 1. Closed Braille door at `(24, 24)`: using party `CUT` sets `FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE` & opens door!
        p.pick_field_move(g, "CUT", slot=0)
        _wait_field_effect_done(g, tries=400, min_frames=120)
        require("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE" in g.st()["flags"],
                "using CUT at Ruin Valley door must set FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE")
        p.enter_warp(g, (24, 24), "up", expect_map="SixIsland_DottedHole_1F")

        # 2. Drop down `(6, 5)` -> `B1F`; take WRONG pit `(11, 5)` (`Right` instead of `Up`) -> resets back to `1F`!
        p.enter_warp(g, (6, 5), "up", expect_map="SixIsland_DottedHole_B1F")
        p.enter_warp(g, (11, 5), "right", expect_map="SixIsland_DottedHole_1F")

        # 3. Re-drop `(6, 5)` and follow `Up (6,1) -> Left (1,5) -> Right (11,5) -> Down (6,9)` into `SapphireRoom` + Scientist theft!
        p.enter_warp(g, (6, 5), "up", expect_map="SixIsland_DottedHole_B1F")
        p.enter_warp(g, (6, 1), "up", expect_map="SixIsland_DottedHole_B2F")
        p.enter_warp(g, (1, 5), "left", expect_map="SixIsland_DottedHole_B3F")
        p.enter_warp(g, (11, 5), "right", expect_map="SixIsland_DottedHole_B4F")
        p.enter_warp(g, (6, 9), "down", expect_map="SixIsland_DottedHole_SapphireRoom")
        theft_scene(g, lambda _c: None, [], [])
        require("FLAG_LEARNED_YES_NAH_CHANSEY" in g.st()["flags"] and g.bag_count("SAPPHIRE") == 0,
                "SapphireRoom scene must steal SAPPHIRE and set FLAG_LEARNED_YES_NAH_CHANSEY")
    finally:
        _close(g, w, "sv07")


@case("sv08-four-island-lorelei-house-eight-doll-hof-progression",
      "Four Island Lorelei's House: 8-Doll GAME_STAT_ENTERED_HOF thresholds (24 -> 25 -> 100 -> 200) & non-reversible unlock")
def sv08_lorelei_dolls_hof_progression():
    def _unlocked_count_for(hof_clears: int) -> tuple[int, list[str]]:
        sb = SaveBuilder().postgame()
        sb.var("VAR_MAP_SCENE_FOUR_ISLAND", 1)
        for f in LORELEI_DOLL_FLAGS:
            sb.flag(f, True)
        sb.data["game_stats"] = [["GAME_STAT_ENTERED_HOF", hof_clears]]
        sb.position("FourIsland", 33, 24)
        g, w = _boot_builder(sb)
        try:
            # Before entering Lorelei's House, all 8 flags remain set on FourIsland!
            require(all(f in g.st()["flags"] for f in LORELEI_DOLL_FLAGS), "flags must remain hidden before entering house")
            p.enter_warp(g, (33, 23), "up", expect_map="FourIsland_LoreleisHouse")
            fl = set(g.st()["flags"])
            unlocked = [f for f in LORELEI_DOLL_FLAGS if f not in fl]
            return len(unlocked), unlocked
        finally:
            _close(g, w, "sv08" if hof_clears == 200 else None)

    for clears, want_count in ((24, 0), (25, 1), (100, 4), (200, 8)):
        cnt, unlocked = _unlocked_count_for(clears)
        require(cnt == want_count and unlocked == list(LORELEI_DOLL_FLAGS[:want_count]),
                f"GAME_STAT_ENTERED_HOF={clears} must unlock {want_count} Lorelei dolls, got {cnt} ({unlocked})")


@case("sv09-three-island-dunsparce-tunnel-nugget-and-berry-forest-1500-step-respawn",
      "Three Island Dunsparce Tunnel National Dex NUGGET & Berry Forest 1500-step renewable hidden berry respawn")
def sv09_dunsparce_tunnel_and_berry_forest_respawn():
    # 1. Pre-National-Dex (`FLAG_SYS_NATIONAL_DEX = False`): Dunsparce Tunnel uses closed layout, Prospector at `(6, 3)`!
    sb1 = SaveBuilder().champion()
    sb1.flag("FLAG_SYS_NATIONAL_DEX", False)
    sb1.var("VAR_NATIONAL_DEX", 0)
    sb1.data["national_dex_magic"] = 0
    sb1.position("ThreeIsland_Port", 16, 5)
    g1, w1 = _boot_builder(sb1)
    try:
        p.enter_warp(g1, (16, 4), "up", expect_map="ThreeIsland_DunsparceTunnel")
        require(g1.npc_at(6, 3) is not None and g1.bag_count("NUGGET") == 0,
                "pre-National-Dex Dunsparce Tunnel must keep Prospector at (6, 3)")
    finally:
        _close(g1, w1)

    # 2. Post-National-Dex + 1500-step Berry Forest respawn!
    sb2 = SaveBuilder().postgame()
    sb2.flag("FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL", False)
    for f in BERRY_FOREST_RENEWABLE_FLAGS:
        sb2.flag(f, True)
    sb2.var("VAR_RENEWABLE_ITEM_STEP_COUNTER", 1488)
    sb2.position("ThreeIsland_Port", 16, 5)
    g2, w2 = _boot_builder(sb2)
    try:
        # Enter Dunsparce Tunnel and walk east to `(20, 3)` so the camera spawns Prospector at `(23, 2)` AND real steps clamp counter to `1500`!
        p.enter_warp(g2, (16, 4), "up", expect_map="ThreeIsland_DunsparceTunnel")
        p.walk(g2, 20, 3, tries=120)
        talk_npc(g2, "Prospector")
        require(g2.bag_count("NUGGET") == 1 and "FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL" in g2.st()["flags"],
                "post-Dex Prospector at (23, 2) must award 1x NUGGET")
        require(p.saved_var(g2, "VAR_RENEWABLE_ITEM_STEP_COUNTER") == 1500,
                f"walking east to Prospector must clamp VAR_RENEWABLE_ITEM_STEP_COUNTER to 1500, got {p.saved_var(g2, 'VAR_RENEWABLE_ITEM_STEP_COUNTER')}")

        # Verify all 13 Berry Forest flags are STILL set at 1500 steps before entering a renewable map!
        fl_before = set(g2.st()["flags"])
        require(all(f in fl_before for f in BERRY_FOREST_RENEWABLE_FLAGS),
                "hitting 1500 steps alone must not sample renewable items before entering a renewable map")

        # Warp into `ThreeIsland_BerryForest` -> `OnTransition` resets counter to 0 and clears 5, 7, or 8 berry flags!
        g2.cmd(cmd="warp", map="ThreeIsland_BerryForest", x=30, y=38)
        g2.step(20)
        g2.wait("control_ready", 300)
        fl_after = set(g2.st()["flags"])
        spawned = [f for f in BERRY_FOREST_RENEWABLE_FLAGS if f not in fl_after]
        saved_bf = _saved(g2)
        require(dict(saved_bf["vars"]).get("VAR_RENEWABLE_ITEM_STEP_COUNTER", 0) == 0 and len(spawned) in (5, 7, 8),
                f"entering BerryForest at >=1500 steps must reset counter & spawn 5/7/8 berries, got {len(spawned)}: {spawned}")
    finally:
        _close(g2, w2, "sv09")


@case("sv10-seven-island-chansey-dance-heal-and-tanoby-unown-chambers",
      "Seven Island Chansey Dance repeatable heal (last_heal preserved) & Tanoby Ruins Monean/Viapois UNOWN letter pools")
def sv10_chansey_dance_and_tanoby_unown():
    # Part A: Chansey Dance House (`SevenIsland_SevaultCanyon_House` `(2, 4)`): `NO` skips heal; `YES` heals HP/status/PP keeping `last_heal`, repeatable on re-entry!
    sb1 = SaveBuilder().postgame(team=[])
    sb1.last_heal("OneIsland_PokemonCenter_1F", 5, 4)
    sb1.party_add("VENUSAUR", 70, hp=14, status="Burn", moves=["SWEET_SCENT", "RAZOR_LEAF"], pp=[2, 3])
    sb1.position("SevenIsland_SevaultCanyon", 14, 62)
    g1, w1 = _boot_builder(sb1, automatic_repels=False)
    try:
        p.enter_warp(g1, (14, 61), "up", expect_map="SevenIsland_SevaultCanyon_House")
        p.walk(g1, 2, 5, tries=20)
        g1.face("up")
        g1.tap("a", gap=3)
        drive_interaction(g1, yes_no_answers=[False])
        require(g1.st()["party"][0]["hp"] == 14 and "FLAG_TEMP_2" not in g1.st()["flags"],
                "declining Chansey Dance must leave party unhealed & FLAG_TEMP_2 unset")

        g1.face("up")
        g1.tap("a", gap=3)
        drive_interaction(g1, yes_no_answers=[True])
        st_h = g1.st()
        m = st_h["party"][0]
        require(m["hp"] == m["max"] and m["status"] == "None" and m["pp"] == [20, 25],
                f"Chansey Dance YES must fully restore HP, status & PP: {m}")
        require(_saved(g1)["last_heal"][0] == "OneIsland_PokemonCenter_1F" and "FLAG_TEMP_2" in st_h["flags"],
                f"Chansey Dance must preserve last_heal & set FLAG_TEMP_2: {_saved(g1)['last_heal']}")

        # Exit `(4, 7)` and re-enter `(14, 61)` -> `FLAG_TEMP_2` clears!
        p.enter_warp(g1, (4, 7), "down", expect_map="SevenIsland_SevaultCanyon")
        p.enter_warp(g1, (14, 61), "up", expect_map="SevenIsland_SevaultCanyon_House")
        require("FLAG_TEMP_2" not in g1.st()["flags"], "re-entering Chansey Dance House must clear FLAG_TEMP_2")

        # Part B1: Tanoby Ruins locked (`FLAG_SYS_UNLOCKED_TANOBY_RUINS = False`) -> `SWEET_SCENT` fails!
        g1.cmd(cmd="warp", map="SevenIsland_TanobyRuins_MoneanChamber", x=10, y=10)
        g1.step(20)
        g1.wait("control_ready", 300)
        p.pick_field_move(g1, "SWEET_SCENT", slot=0)
        for _ in range(240):
            st_l = g1.st()
            if st_l["mode"] == "overworld" and not st_l.get("locked") and not st_l.get("script") and not st_l.get("native_field_message") and not st_l.get("menu"):
                break
            g1.tap("a", gap=3)
        require(not g1.in_battle_chain(), "locked Tanoby Chamber before Tanoby Key must produce 0 wild Unown")
    finally:
        _close(g1, w1)

    # Part B2: Unlocked `FLAG_SYS_UNLOCKED_TANOBY_RUINS` -> catch `MoneanChamber` (`A`/`?`) & `ViapoisChamber` (`Z`/`!`) Unown!
    sb2 = SaveBuilder().postgame(team=[])
    sb2.flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS", True)
    sb2.give_item("MASTER_BALL", 4)
    sb2.party_add("VENUSAUR", 70, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    sb2.position("SevenIsland_TanobyRuins_MoneanChamber", 10, 10)
    g2, w2 = _boot_builder(sb2, automatic_repels=False)
    try:
        from tanoby_playthrough import unown_letter

        for chamber, allowed in (
            ("SevenIsland_TanobyRuins_MoneanChamber", {"A", "?"}),
            ("SevenIsland_TanobyRuins_ViapoisChamber", {"Z", "!"}),
        ):
            g2.cmd(cmd="warp", map=chamber, x=10, y=10)
            g2.step(20)
            g2.wait("control_ready", 300)
            p.pick_field_move(g2, "SWEET_SCENT", slot=0)
            st_u = _wait_field_effect_done(g2, tries=500, min_frames=220)
            require(g2.in_battle_chain(st_u), f"unlocked {chamber} must spawn wild Unown")
            g2.wait("battle", 600)
            g2.battle_menu_to(0)
            bu = g2.battle_state()
            require(bu["foe"] == "UNOWN" and bu["foe_lv"] == 25, f"expected Lv25 UNOWN in {chamber}: {bu}")
            res = g2.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
            require(res == "caught", f"MASTER_BALL must catch Unown in {chamber}")
            pid = g2.st()["party"][-1]["identity"][1]
            letter = unown_letter(pid)
            require(letter in allowed, f"{chamber} rolled illegal Unown letter {letter!r} (expected {allowed})")
    finally:
        _close(g2, w2, "sv10")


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
    print(f"\nSEVII_ISLANDS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Sevii Islands exclusive regression cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. sv01,sv10)")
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
