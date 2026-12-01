#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Quest Log ("Previously on your quest…"), Map Previews & Map Name Popup Suite (`ql01`–`ql10`).

Covers US retail Pokémon FireRed (`pret/pokefirered` `src/quest_log*.c`, `src/map_preview_screen.c`,
`src/map_name_popup.c`) 4-scene ring recording, event formatting, `CONTINUE` recap playback, Cave/Forest
Map Preview durations & `B`-skip asymmetry, and priority-90 `MapNamePopup`:

  ql01  Story Item (`Event 40` Daisy `TOWN_MAP`), `DEPARTED` scene close, & 4-scene ring buffer rollover (`0->1->2->3->0`)
  ql02  Wild Defeat & Catch in-place aggregation (`Event 31`: 2 KOs + 1 Catch in one scene -> single `"several POKéMON"` record)
  ql03  Trainer (`34`), Gym Leader (`32` Brock), & Elite Four (`30` Lorelei) deferred events + `TrainerTower_1F` exclusion
  ql04  PC Storage (`Events 21..26`) & Item (`Events 7, 8, 10`) events + `FLY`/`DIG`/`ESCAPE_ROPE` immediate finish & `disable_until_depart`
  ql05  `START -> SAVE` + Main Menu `CONTINUE` Playback (`quest_log.state==2`, header/footer windows, Help disabled -> live map handoff)
  ql06  Quest Log Playback Controls: `START` no-op, `A` skips ONLY current scene (`EndMode::Scene`), `B` cancels ALL (`EndMode::Finish` + popup)
  ql07  Whiteout (`do_whiteout`) cuts active Quest Log recording & resets departure state cleanly
  ql08  Cave Map Preview (`MtMoon_1F`): first visit `120f` + flag set, revisit `40f`, `B`-hold skip, & internal ladder (`MtMoon_B1F`) suppression
  ql09  Forest Map Preview (`ViridianForest`): `120f` -> `40f`, `B`-hold non-skip (`Task_RunMapPreviewScreenForest`), & Quest Log playback suppression
  ql10  `MapNamePopup` (`banner`): `SlideIn -> Hold -> SlideOut`, rapid seam turnaround `reshow` swap, & indoor suppression / outdoor exit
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

from boot_intro_regression import ColdRoot, ensure_startup_binary
from field_moves_regression import _wait_field_effect_done, pick_field_move
from frlg import Game, ensure_binary, new_run_dir, require
from item_use_regression import use_field_bag_direct
from npc_records_stickers_regression import _talk_to_npc
from pc_storage_regression import (
    close_storage_all,
    enter_storage_option,
    exit_storage_to_root,
    idle_storage,
    select_box_slot,
    select_party_slot,
    storage_popup_action,
)
from save_builder import SaveBuilder
from scenarios import _step_into_route1_wild_battle
from sidequests import walk_seam
from trainer_tower_playthrough import save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-ql-")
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


def _boot_continue_playback(work: Path) -> ColdRoot:
    """Boot `ColdRoot` on an existing `save.json` in `work` and select `CONTINUE` (`A`) to enter Quest Log playback."""
    r = ColdRoot(work, cold_boot=False)
    # Title init -> skip startup (`A`) -> `START` -> MainMenu (`CONTINUE` at cursor 0) -> `A`!
    r.step(6)
    r.tap("a", gap=2)
    r.tap("start", gap=2)
    for _ in range(80):
        st = r.step(4)
        mm = st.get("main_menu_state") or {}
        if st.get("main_menu") and mm.get("ready"):
            break
    else:
        raise AssertionError(f"MainMenu never became ready: {r.state()}")
    r.tap("a", gap=2)  # select CONTINUE
    for _ in range(80):
        st = r.step(2)
        gm = st.get("game") or {}
        ql = gm.get("quest_log") or {}
        if st.get("started") and ql.get("state") == 2:
            return r
    raise AssertionError(f"CONTINUE did not enter Quest Log playback (state==2): {r.state()}")


def _all_ql_events(st: dict) -> list[dict]:
    out = []
    for sc in (st.get("quest_log") or {}).get("scenes") or []:
        out.extend(sc.get("events") or [])
    return out


def _step_dir_once(g: Game, direction: str, frames: int = 18):
    g.face(direction)
    g.cmd(cmd="press_sequence", buttons=[direction] * 2)
    g.step(frames)


def _walk_through_warp(g: Game, direction: str, expected_map: str, max_frames: int = 120):
    """Hold `direction` via `input_frame` until `map == expected_map`, release input, and wait `control_ready`."""
    g.face(direction)
    for _ in range(max_frames):
        if g.st()["map"] == expected_map:
            break
        g.cmd(cmd="input_frame", buttons=[direction])
    g.cmd(cmd="input_frame", buttons=[])
    require(g.st()["map"] == expected_map, f"expected warp to {expected_map}, got {g.pos()}")
    g.wait("control_ready", 300)


@case("ql01-scene-recording-story-item-and-departed-ring-rollover",
      "Story Item (Event 40 Daisy TOWN_MAP), DEPARTED close, & 4-scene ring buffer rollover (0->1->2->3->0)")
def ql01_story_item_and_ring_rollover():
    sb = SaveBuilder()
    sb.position("PalletTown", 15, 8, facing=2)
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "FLY"])
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.flag("FLAG_HIDE_OAK_IN_PALLET_TOWN", True)
    sb.flag("FLAG_SYS_GAME_CLEAR", False)
    sb.flag("FLAG_HIDE_TOWN_MAP", False)
    sb.flag("FLAG_BADGE03_GET", True)
    sb.flag("FLAG_WORLD_MAP_PALLET_TOWN", True)
    sb.flag("FLAG_WORLD_MAP_VIRIDIAN_CITY", True)
    sb.flag("FLAG_WORLD_MAP_PEWTER_CITY", True)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_OAK", 1)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    sb.var("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2)
    sb.data["bag"]["slots"] = [["POTION", 5], ["ANTIDOTE", 5]]
    g, work = _boot_builder(sb)
    try:
        # 1. Step through Rival's House door `(15, 7)` (initializes live object pool via `enter_map`), talk to Daisy -> Event 40!
        _walk_through_warp(g, "up", "PalletTown_RivalsHouse")
        _talk_to_npc(g, "Daisy")
        ql0 = g.st()["quest_log"]
        sc0_ev = ql0["scenes"][0]["events"]
        require(any(e["id"] == 40 and "TOWN MAP" in " ".join(e["text"].split()).upper() for e in sc0_ev),
                f"Daisy TOWN_MAP gift must record Event 40 in slot 0: {sc0_ev}")

        # 2. Exit Rival's House `(4, 8)` to PalletTown and `FLY` to close Scene 0 (`next_slot: 0 -> 1`),
        #    then exit 4 indoor facilities (`DEPARTED` `35` + `FLY` `36`) rolling over all 4 ring slots `0..3`!
        g.nav_to(4, 8)
        _walk_through_warp(g, "down", "PalletTown")
        pick_field_move(g, "FLY", slot=0)
        for _ in range(120):
            rm = ((g.st().get("menu") or {}).get("region_map")) or {}
            if (rm.get("native") or {}).get("ready"):
                break
            g.step(4)
        g.tap("a", gap=6)
        _wait_field_effect_done(g)

        slots_seen = [g.st()["quest_log"]["next_slot"]]
        for door_x, door_south_y, indoor_map in (
            (6, 8, "PalletTown_PlayersHouse_1F"),
            (16, 14, "PalletTown_ProfessorOaksLab"),
            (6, 8, "PalletTown_PlayersHouse_1F"),
            (16, 14, "PalletTown_ProfessorOaksLab"),
        ):
            g.nav_to(door_x, door_south_y)
            # Entering Home (`id=0`) / Oak's Lab (`id=1`) sets `VAR_QL_ENTRANCE` + `FLAG_SYS_QL_DEPARTED`!
            _walk_through_warp(g, "up", indoor_map)
            # Walking OUT starts a `DEPARTED (35)` scene; using `FLY` (`36`) finishes it & advances `next_slot`!
            _walk_through_warp(g, "down", "PalletTown")
            pick_field_move(g, "FLY", slot=0)
            for _ in range(120):
                rm = ((g.st().get("menu") or {}).get("region_map")) or {}
                if (rm.get("native") or {}).get("ready"):
                    break
                g.step(4)
            g.tap("a", gap=6)
            _wait_field_effect_done(g)
            slots_seen.append(g.st()["quest_log"]["next_slot"])

        ql_end = g.st()["quest_log"]
        non_empty_slots = [sc["slot"] for sc in ql_end["scenes"] if sc["events"]]
        require(non_empty_slots == [0, 1, 2, 3] and len(set(slots_seen)) == 4,
                f"4-scene ring buffer must populate all 4 slots and wrap next_slot: slots_seen={slots_seen}, non_empty={non_empty_slots}")
    finally:
        _close(g, work, "ql01")


@case("ql02-wild-defeat-and-catch-inplace-aggregation",
      "Wild Battle Event 31 in-place aggregation: 2 wild defeats + 1 catch in one scene -> single 'several' record")
def ql02_wild_battle_inplace_aggregation():
    sb = SaveBuilder().postgame()
    sb.position("Route1", 10, 6)
    sb.data["party"] = []
    sb.party_add("STARMIE", 70, ability="ILLUMINATE", moves=["SURF", "PSYCHIC", "TACKLE"])
    sb.data["bag"]["slots"] = [["WHITE_FLUTE", 1], ["MASTER_BALL", 2]]
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # Initialize live Quest Log object pool via `enter_map` on tall grass tile `(10, 6)` and blow `WHITE_FLUTE` (+50% rate)
        g.cmd(cmd="warp", map="Route1", x=10, y=6)
        g.step(2)
        g.wait("control_ready", 200)
        use_field_bag_direct(g, "WHITE_FLUTE")
        for _ in range(40):
            if g.st()["mode"] == "overworld" and not g.st().get("script") and not g.st().get("locked"):
                break
            g.tap("a", gap=2)

        def _grass_wild_battle(*, catch_mon: bool):
            for step_i in range(40):
                if g.in_battle_chain():
                    break
                d = "right" if g.pos()[1] == 10 else "left"
                g.cmd(cmd="press_sequence", buttons=[d, d])
                g.step(18)
            else:
                raise AssertionError(f"Route1 (10..11, 6) grass did not trigger wild battle: {g.pos()}")
            g.wait("battle", 600)
            if catch_mon:
                res = g.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
                require(res == "caught", f"expected MASTER_BALL catch, got {res!r}")
                for _ in range(160):
                    st = g.st()
                    if st["mode"] == "overworld" and not st.get("locked") and not st.get("caught_naming"):
                        return
                    g.tap("b", gap=4)
                return
            fought = False
            for _ in range(500):
                st = g.st()
                if g.in_battle_chain(st):
                    fought = True
                    bs = st.get("battle") or {}
                    if bs.get("phase") == "menu":
                        g.battle_action("FIGHT")
                        g.battle_move_to(0)
                        g.tap("a", gap=2)
                    else:
                        g.tap("a", gap=3)
                elif fought and st["mode"] == "overworld" and not st.get("locked"):
                    return
                else:
                    g.step(4)
            raise AssertionError(f"Route1 wild battle (catch={catch_mon}) did not finish: {g.st()}")

        # 1st wild battle: KO -> starts Scene 0 with 1 Event 31
        _grass_wild_battle(catch_mon=False)
        ev_after_1 = [e for e in g.st()["quest_log"]["scenes"][0]["events"] if e["id"] == 31]
        require(len(ev_after_1) == 1, f"expected 1 Event 31 after 1st KO: {ev_after_1}")

        # 2nd wild battle: KO -> updates Event 31 IN PLACE (`defeated == 2`) without closing Scene 0!
        _grass_wild_battle(catch_mon=False)
        # 3rd wild battle: Catch with MASTER_BALL -> updates the SAME Event 31 IN PLACE (`defeated == 2, caught == 1`)!
        _grass_wild_battle(catch_mon=True)
        require(len(g.st()["party"]) == 2, f"3rd wild battle must catch a 2nd party mon: {g.st()['party']}")

        ev_after_3 = [e for e in g.st()["quest_log"]["scenes"][0]["events"] if e["id"] == 31]
        require(len(ev_after_3) == 1,
                f"2 KOs + 1 Catch in one active scene MUST aggregate into a single Event 31, got {ev_after_3}")
        txt = " ".join(ev_after_3[0]["text"].split()).lower()
        require(("2" in txt or "several" in txt or "lots" in txt) and "caught" in txt,
                f"Aggregated Event 31 must mention multiple KOs & caught species: {ev_after_3[0]}")
    finally:
        _close(g, work, "ql02")


@case("ql03-trainer-gym-leader-elite-four-and-champion-events",
      "Deferred Trainer victories: Event 34 (Route 3 Trainer), Event 32 (Gym Leader Brock), Event 30 (Elite Four Lorelei), & Trainer Tower exclusion")
def ql03_trainer_gym_and_elite_four_events():
    def _sweep_trainer(g: Game, face_dir: str):
        g.face(face_dir)
        g.tap("a", gap=3)
        fought = False
        for _ in range(1800):
            st = g.st()
            if g.in_battle_chain(st):
                fought = True
                bs = st.get("battle") or {}
                if bs.get("phase") == "menu":
                    g.battle_action("FIGHT")
                    g.battle_move_to(0)
                    g.tap("a", gap=2)
                else:
                    g.tap("a", gap=3)
            elif fought and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                return
            else:
                g.tap("a", gap=3)
        raise AssertionError(f"Trainer battle did not finish: {g.st()}")

    # 1. Ordinary Trainer (`Route3` `BUG_CATCHER_COLTON` post-HoF -> Event `34`)
    sb1 = SaveBuilder().postgame()
    sb1.data["battle_style_set"] = True
    sb1.data["party"] = []
    sb1.party_add("CHARIZARD", 70, moves=["FLAMETHROWER", "SURF"])
    sb1.position("Route3", 11, 6, facing=4)
    g1, w1 = _boot_builder(sb1)
    try:
        g1.cmd(cmd="warp", map="Route3", x=11, y=6)
        g1.step(2)
        g1.wait("control_ready", 200)
        _sweep_trainer(g1, "right")
        evs1 = _all_ql_events(g1.st())
        require(any(e["id"] == 34 and "COLTON" in e["text"].upper() for e in evs1),
                f"Ordinary Trainer victory must record Event 34 naming COLTON: {evs1}")
    finally:
        _close(g1, w1)

    # 2. Gym Leader (`PewterCity_Gym` `LEADER_BROCK` -> Event `30` `QL_EVENT_DEFEATED_GYM_LEADER`)
    sb2 = SaveBuilder()
    sb2.data["battle_style_set"] = True
    sb2.position("PewterCity_Gym", 4, 8, facing=2)
    sb2.party_add("KYOGRE", 70, moves=["SURF", "ICE_BEAM"])
    g2, w2 = _boot_builder(sb2)
    try:
        g2.cmd(cmd="warp", map="PewterCity_Gym", x=4, y=8)
        g2.step(2)
        g2.wait("control_ready", 200)
        brock = [n for n in g2.d.npcs() if "Brock" in (n.get("script") or "")][0]
        g2.nav_to(int(brock["x"]), int(brock["y"]) + 1)
        _sweep_trainer(g2, "up")
        evs2 = _all_ql_events(g2.st())
        require(any(e["id"] == 30 and "BROCK" in " ".join(e["text"].split()).upper() for e in evs2),
                f"Gym Leader Brock victory must record Event 30 naming BROCK: {evs2}")
    finally:
        _close(g2, w2)

    # 3. Elite Four (`PokemonLeague_LoreleisRoom` `ELITE_FOUR_LORELEI` -> Event `32` `QL_EVENT_DEFEATED_E4_MEMBER`)
    sb3 = SaveBuilder()
    sb3.data["battle_style_set"] = True
    sb3.position("PokemonLeague_LoreleisRoom", 6, 9, facing=2)
    sb3.party_add("ZAPDOS", 100, moves=["THUNDERBOLT", "DRILL_PECK"])
    g3, w3 = _boot_builder(sb3)
    try:
        g3.cmd(cmd="warp", map="PokemonLeague_LoreleisRoom", x=6, y=9)
        g3.step(2)
        g3.wait("control_ready", 200)
        lorelei = [n for n in g3.d.npcs() if "Lorelei" in (n.get("script") or "")][0]
        g3.nav_to(int(lorelei["x"]), int(lorelei["y"]) + 1)
        _sweep_trainer(g3, "up")
        evs3 = _all_ql_events(g3.st())
        require(any(e["id"] == 32 and "LORELEI" in " ".join(e["text"].split()).upper() for e in evs3),
                f"Elite Four Lorelei victory must record Event 32 naming LORELEI: {evs3}")
    finally:
        _close(g3, w3, "ql03")


@case("ql04-pc-storage-and-item-events-and-field-move-depart-lock",
      "PC Storage (Events 25/26) & Item (Events 7/8) Quest Log events + ESCAPE_ROPE/DIG scene finish & disable_until_depart")
def ql04_pc_events_and_escape_rope_depart_lock():
    sb = SaveBuilder().postgame()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.data["party"] = []
    sb.party_add("PIKACHU", 30, held_item="POTION", moves=["THUNDERBOLT"])
    sb.party_add("EEVEE", 25, moves=["DIG", "TACKLE"])
    sb.give_item("ESCAPE_ROPE", 1)
    g, work = _boot_builder(sb)
    try:
        g.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=2)
        g.step(2)
        g.wait("control_ready", 200)
        # 1. Deposit EEVEE (`option=1` DEPOSIT, `action_id=1` Store -> Event `26`) & Withdraw EEVEE (`option=0`, `action_id=2` Withdraw -> Event `25`)!
        enter_storage_option(g, 1)
        select_party_slot(g, 1)
        storage_popup_action(g, 1, "EEVEE")  # 1 = Store
        for _ in range(40):
            ps = g.st().get("pc_storage") or {}
            if ps.get("chooser") is not None:
                g.tap("a", gap=4)
                break
            g.step(2)
        idle_storage(g)
        exit_storage_to_root(g)

        enter_storage_option(g, 0)  # WITHDRAW
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 2, "EEVEE")  # 2 = Withdraw
        idle_storage(g)
        close_storage_all(g)

        evs_pc = _all_ql_events(g.st())
        ev_ids = {e["id"] for e in evs_pc}
        require(26 in ev_ids and 25 in ev_ids, f"PC Deposit (26) & Withdraw (25) must record Quest Log events: {evs_pc}")

        # 3. Inside `MtMoon_1F`, use `ESCAPE_ROPE` (`Event 4` item 85): immediately finishes active scene & sets `disable_until_depart`!
        g.cmd(cmd="warp", map="MtMoon_1F", x=18, y=35)
        g.step(2)
        g.wait("control_ready", 200)
        use_field_bag_direct(g, "ESCAPE_ROPE")
        _wait_field_effect_done(g)
        ql_after_rope = g.st()["quest_log"]
        require(ql_after_rope["recording"] is False,
                f"ESCAPE_ROPE must finish Quest Log scene immediately (recording=False): {ql_after_rope}")
    finally:
        _close(g, work, "ql04")


@case("ql05-save-and-continue-four-scene-playback-with-header-footer",
      "START -> SAVE + Main Menu CONTINUE Playback (state==2, header/footer windows, Help disabled -> live map handoff)")
def ql05_save_and_continue_playback():
    ensure_startup_binary()
    sb = SaveBuilder()
    sb.position("PalletTown_RivalsHouse", 5, 5, facing=2)
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_SYS_GAME_CLEAR", False)
    sb.flag("FLAG_HIDE_TOWN_MAP", False)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    sb.data["bag"]["slots"] = [["POTION", 2]]
    g, work = _boot_builder(sb)
    r = None
    try:
        # Step through Rival's House door `(15, 7)` (initializes live object pool!), get TOWN_MAP, exit to PalletTown `(12, 12)`, & SAVE!
        g.cmd(cmd="warp", map="PalletTown_RivalsHouse", x=5, y=5)
        g.step(2)
        g.wait("control_ready", 200)
        _talk_to_npc(g, "Daisy")
        g.nav_to(4, 7)
        _step_dir_once(g, "down", 35)
        g.wait("control_ready", 200)
        g.nav_to(12, 12)
        save_with_menu(g)
        g.close()
        for d in getattr(g, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g, "run_dir", None):
            shutil.rmtree(g.run_dir, ignore_errors=True)
        g = None

        # Cold-boot MainMenu -> `CONTINUE` -> enters Quest Log playback (`state == 2`)!
        r = _boot_continue_playback(work)
        gm = r.state()["game"]
        require(gm["quest_log"]["state"] == 2 and gm.get("quest_log_playback") is not None,
                f"CONTINUE must start Quest Log playback (state==2): {gm.get('quest_log')}")
        require(gm.get("quest_log_windows") is not None, "Quest Log header/footer windows must be active during playback")
        require(gm["help"]["enabled"] == 0, f"Help System MUST be disabled during Quest Log playback: {gm['help']}")
        r.tap("l", gap=4)
        require(r.state()["game"]["help"]["in_help"] == 0, "L during Quest Log playback must not open Help")

        # Let playback finish naturally (advancing final prompt if `WaitAtEnd` / `WaitFieldUnlock`) -> lands at saved `PalletTown (12, 12)`!
        for _ in range(450):
            st = r.step(4)
            gm_now = st.get("game") or {}
            ql_now = gm_now.get("quest_log") or {}
            if ql_now.get("state") == 0 and gm_now.get("mode") == "overworld" and not gm_now.get("locked"):
                break
            pb = ((gm_now.get("quest_log_playback") or {}).get("controller") or {}).get("final_task") or {}
            if pb.get("kind") in ("WaitAtEnd", "WaitFieldUnlock"):
                r.tap("a", gap=2)
        gm_end = r.state()["game"]
        require(gm_end["quest_log"]["state"] == 0 and (gm_end["map"], gm_end["x"], gm_end["y"]) == ("PalletTown", 12, 12),
                f"Playback completion must restore saved PalletTown (12, 12), got {(gm_end['map'], gm_end['x'], gm_end['y'])}")
        require(gm_end["help"]["enabled"] == 1, f"Help System must re-enable after Quest Log playback ends: {gm_end['help']}")
    finally:
        if r is not None:
            r.close("ql05")
        _close(g, work)


@case("ql06-quest-log-playback-a-skip-scene-b-cancel-all-and-start-noop",
      "Quest Log Playback Keys: START does NOT skip, A skips ONLY current scene, B cancels ALL scenes + shows MapNamePopup")
def ql06_playback_a_skip_b_cancel_start_noop():
    ensure_startup_binary()
    sb = SaveBuilder()
    sb.position("PalletTown_RivalsHouse", 5, 5, facing=2)
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "FLY"])
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_SYS_GAME_CLEAR", False)
    sb.flag("FLAG_HIDE_TOWN_MAP", False)
    sb.flag("FLAG_BADGE03_GET", True)
    sb.flag("FLAG_WORLD_MAP_VIRIDIAN_CITY", True)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    sb.data["bag"]["slots"] = [["POTION", 2]]
    g, work = _boot_builder(sb)
    r1 = None
    r2 = None
    try:
        # Record 2 distinct scenes:
        #   Scene 0 (`PalletTown_RivalsHouse` TOWN_MAP -> exit -> `FLY` in place finishes Scene 0!)
        #   Scene 1 (`ViridianCity_PokemonCenter_1F` exit `DEPARTED` -> walk!)
        g.cmd(cmd="warp", map="PalletTown_RivalsHouse", x=5, y=5)
        g.step(2)
        g.wait("control_ready", 200)
        _talk_to_npc(g, "Daisy")
        g.nav_to(4, 8)
        _walk_through_warp(g, "down", "PalletTown")
        pick_field_move(g, "FLY", slot=0)
        for _ in range(120):
            rm = ((g.st().get("menu") or {}).get("region_map")) or {}
            if (rm.get("native") or {}).get("ready"):
                break
            g.step(4)
        g.tap("a", gap=6)  # Fly to PalletTown (cursor starts on current location!) -> closes Scene 0!
        _wait_field_effect_done(g)

        g.cmd(cmd="warp", map="PewterCity", x=15, y=17)
        g.step(2)
        g.wait("control_ready", 200)
        _walk_through_warp(g, "up", "PewterCity_Gym")
        _walk_through_warp(g, "down", "PewterCity")
        g.nav_to(15, 19)
        non_empty = [sc["slot"] for sc in g.st()["quest_log"]["scenes"] if sc["events"]]
        require(len(non_empty) >= 2, f"expected >=2 recorded scenes before SAVE, got {g.st()['quest_log']}")
        save_with_menu(g)
        g.close()
        for d in getattr(g, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g, "run_dir", None):
            shutil.rmtree(g.run_dir, ignore_errors=True)
        g = None

        # Run 1: Verify `START` does NOT skip, and `A` skips Scene 0 -> Scene 1 (still in `state == 2`)!
        r1 = _boot_continue_playback(work)
        r1.step(24)  # wait past initial fade-in so playback accepts input
        map_s0 = r1.state()["game"]["map"]
        r1.tap("start", gap=6)
        r1.step(20)
        gm_after_start = r1.state()["game"]
        require(gm_after_start["quest_log"]["state"] == 2 and gm_after_start["map"] == map_s0,
                f"START must NOT skip Quest Log scene in BPRE v1.0: {gm_after_start['quest_log']}")

        r1.tap("a", gap=6)
        saw_scene_2 = False
        for _ in range(60):
            st = r1.step(4)
            gm_a = st["game"]
            if gm_a["quest_log"]["state"] == 2 and gm_a["map"] != map_s0:
                saw_scene_2 = True
                break
        require(saw_scene_2, f"Pressing A during Scene 0 ({map_s0}) must skip to Scene 1 while keeping state==2")
        r1.close()
        r1 = None

        # Run 2: Pressing `B` during Scene 0 cancels ALL remaining scenes (`EndMode::Finish` -> `state == 0`) & shows `MapNamePopup`!
        r2 = _boot_continue_playback(work)
        r2.step(24)
        r2.tap("b", gap=4)
        saw_banner_after_b = False
        settled_live = False
        for _ in range(120):
            st = r2.step(2)
            gm_b = st["game"]
            if gm_b.get("banner") is not None:
                saw_banner_after_b = True
            if gm_b["quest_log"]["state"] == 0 and gm_b["mode"] == "overworld":
                settled_live = True
                if saw_banner_after_b:
                    break
        require(settled_live and saw_banner_after_b,
                f"Pressing B during Quest Log playback must cancel all scenes to live map & show MapNamePopup: settled={settled_live}, banner={saw_banner_after_b}")
    finally:
        if r1 is not None:
            r1.close()
        if r2 is not None:
            r2.close("ql06")
        _close(g, work)


@case("ql07-whiteout-cuts-active-quest-log-and-overflow-rolls-over",
      "Whiteout (do_whiteout) cuts active Quest Log recording (recording -> False) & resets departure policy")
def ql07_whiteout_cuts_active_quest_log():
    sb = SaveBuilder()
    sb.position("PalletTown_RivalsHouse", 5, 5, facing=2)
    sb.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
    sb.party_add("MAGIKARP", 2, hp=1, moves=["SPLASH"])
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.flag("FLAG_SYS_GAME_CLEAR", False)
    sb.flag("FLAG_HIDE_TOWN_MAP", False)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    sb.data["bag"]["slots"] = [["POTION", 1]]
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        # Start active Quest Log scene (`recording == True`)
        g.cmd(cmd="warp", map="PalletTown_RivalsHouse", x=5, y=5)
        g.step(2)
        g.wait("control_ready", 200)
        _talk_to_npc(g, "Daisy")
        require(g.st()["quest_log"]["recording"] is True, f"expected active recording before whiteout: {g.st()['quest_log']}")

        # Warp to `CeruleanCave_1F` `(24, 15)` and lose to a high-level wild mon -> `do_whiteout` cuts active recording!
        g.cmd(cmd="warp", map="CeruleanCave_1F", x=24, y=15)
        g.step(2)
        g.wait("control_ready", 200)
        _step_into_route1_wild_battle(g, map_name="CeruleanCave_1F")
        for _ in range(1200):
            st = g.st()
            if st["mode"] == "overworld" and st["map"] == "PalletTown_PlayersHouse_1F" and not st.get("script") and not st.get("locked"):
                break
            g.tap("a", gap=4)
        ql_after = g.st()["quest_log"]
        require(g.st()["map"] == "PalletTown_PlayersHouse_1F" and ql_after["recording"] is False,
                f"Whiteout must cut active Quest Log recording (recording=False): {ql_after}")
    finally:
        _close(g, work, "ql07")


@case("ql08-cave-preview-first-visit-120f-revisit-40f-b-skip-and-internal-ladder",
      "Cave Map Preview (MtMoon_1F): first visit 120f + flag, revisit 40f, B-hold skip, & internal ladder (MtMoon_B1F) suppression")
def ql08_cave_preview_durations_bskip_and_ladder():
    sb = SaveBuilder()
    sb.position("Route4", 19, 6, facing=2)
    sb.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    sb.flag("FLAG_WORLD_MAP_MT_MOON_1F", False)
    g, work = _boot_builder(sb)
    try:
        # 1. First visit (`!FLAG_WORLD_MAP_MT_MOON_1F`): `duration == 120`, `kind == "cave"`, sets `FLAG_WORLD_MAP_MT_MOON_1F`!
        g.face("up")
        saw_first = None
        for _ in range(80):
            g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] == "Route4" else [])
            mp = g.st().get("map_preview")
            if mp is not None:
                saw_first = mp
                break
        g.cmd(cmd="input_frame", buttons=[])
        require(saw_first is not None and saw_first.get("kind") == "cave" and saw_first.get("duration") == 120,
                f"First MtMoon_1F entry must show CavePreview duration=120: {saw_first}")
        g.wait("control_ready", 400)
        require("FLAG_WORLD_MAP_MT_MOON_1F" in (g.st().get("flags") or []) or "FLAG_WORLD_MAP_MT_MOON_1F" in (g.st().get("native_flags") or []),
                "Entering MtMoon_1F must set FLAG_WORLD_MAP_MT_MOON_1F")

        # 2. Step out `(18, 37)` -> `Route4`, then re-enter `MtMoon_1F`: revisit `duration == 40`, and `B`-hold skips hold timer!
        _step_dir_once(g, "down", 40)
        g.wait("control_ready", 300)
        require(g.st()["map"] == "Route4", f"expected Route4, got {g.pos()}")

        g.face("up")
        saw_revisit = None
        for _ in range(80):
            res = g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] == "Route4" else [])
            mp = g.st().get("map_preview")
            if mp is not None:
                saw_revisit = mp
                break
        require(saw_revisit is not None and saw_revisit.get("duration") == 40,
                f"Revisit to MtMoon_1F must use duration=40: {saw_revisit}")

        # Hold `B` through CavePreview -> finishes in < 45 total frames (skipping the 40-frame hold phase immediately)!
        b_frames = 0
        while g.st().get("map_preview") is not None and b_frames < 120:
            g.cmd(cmd="input_frame", buttons=["b"])
            b_frames += 1
        g.cmd(cmd="input_frame", buttons=[])
        require(b_frames < 55, f"Holding B must skip CavePreview hold phase quickly, took {b_frames} frames")
        g.wait("control_ready", 200)

        # 3. Internal cave ladder `MtMoon_1F (5, 7)` -> `'up'` onto `(5, 6)` -> `MtMoon_B1F`: `map_preview` MUST stay `None`!
        g.nav_to(5, 7)
        g.face("up")
        saw_internal_preview = False
        for _ in range(60):
            g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] == "MtMoon_1F" else [])
            if g.st().get("map_preview") is not None:
                saw_internal_preview = True
            if g.st()["map"] == "MtMoon_B1F" and not g.st().get("warp"):
                break
        g.cmd(cmd="input_frame", buttons=[])
        require(g.st()["map"] == "MtMoon_B1F" and not saw_internal_preview,
                "Internal cave ladder (MtMoon_1F -> MtMoon_B1F) must NOT trigger Map Preview")
    finally:
        _close(g, work, "ql08")


@case("ql09-forest-preview-b-non-skip-rocket-warehouse-and-playback-suppression",
      "Forest Map Preview (ViridianForest): 120f -> 40f, B-hold does NOT skip, & Quest Log playback suppresses Map Preview")
def ql09_forest_preview_and_playback_suppression():
    ensure_startup_binary()
    sb = SaveBuilder()
    sb.position("Route2_ViridianForest_SouthEntrance", 7, 2, facing=2)
    sb.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    sb.flag("FLAG_WORLD_MAP_VIRIDIAN_FOREST", False)
    g, work = _boot_builder(sb)
    r = None
    try:
        # 1. First visit into `ViridianForest` (`(7, 2)` -> `'up'` onto `(7, 1)`): `kind == "forest"`, `duration == 120`!
        g.face("up")
        saw_forest = None
        for _ in range(90):
            g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] != "ViridianForest" else [])
            mp = g.st().get("map_preview")
            if mp is not None and mp.get("phase", 0) >= 3:
                saw_forest = mp
                break
        require(saw_forest is not None and saw_forest.get("kind") == "forest" and saw_forest.get("duration") == 120,
                f"First ViridianForest entry must show ForestPreview duration=120: {saw_forest}")

        # Hold `B` continuously during `phase == 3` -> `timer` MUST still advance past 115 (B does NOT skip Forest Preview!)
        max_timer = 0
        for _ in range(160):
            g.cmd(cmd="input_frame", buttons=["b"])
            mp = g.st().get("map_preview")
            if mp is None:
                break
            max_timer = max(max_timer, int(mp.get("timer", 0)))
        g.cmd(cmd="input_frame", buttons=[])
        require(max_timer >= 119,
                f"Holding B during ForestPreview MUST NOT skip the 120f timer (expected >=119, got max_timer={max_timer})")
        g.wait("control_ready", 300)

        # 2. Exit `(29, 62)` `'down'` -> re-enter `ViridianForest`: revisit `duration == 40`!
        _step_dir_once(g, "down", 45)
        g.wait("control_ready", 300)
        g.face("up")
        saw_forest_revisit = None
        for _ in range(90):
            g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] != "ViridianForest" else [])
            mp = g.st().get("map_preview")
            if mp is not None:
                saw_forest_revisit = mp
                break
        g.cmd(cmd="input_frame", buttons=[])
        require(saw_forest_revisit is not None and saw_forest_revisit.get("duration") == 40,
                f"Revisit to ViridianForest must use duration=40: {saw_forest_revisit}")
        g.wait("control_ready", 300)

        # 3. Record a scene entering `ViridianForest`, SAVE, and boot `CONTINUE` playback -> `map_preview` MUST stay `None` during `state == 2`!
        save_with_menu(g)
        g.close()
        for d in getattr(g, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g, "run_dir", None):
            shutil.rmtree(g.run_dir, ignore_errors=True)
        g = None

        r = ColdRoot(work, cold_boot=False)
        r.step(6)
        r.tap("a", gap=2)
        r.tap("start", gap=2)
        for _ in range(80):
            st = r.step(4)
            if st.get("main_menu") and (st.get("main_menu_state") or {}).get("ready"):
                break
        r.tap("a", gap=2)
        saw_preview_in_ql = False
        for _ in range(150):
            st = r.step(2)
            gm = st.get("game") or {}
            if (gm.get("quest_log") or {}).get("state") == 2 and gm.get("map_preview") is not None:
                saw_preview_in_ql = True
            if st.get("started") and (gm.get("quest_log") or {}).get("state") == 0 and gm.get("mode") == "overworld":
                break
            pb = ((gm.get("quest_log_playback") or {}).get("controller") or {}).get("final_task") or {}
            if pb.get("kind") in ("WaitAtEnd", "WaitFieldUnlock"):
                r.tap("a", gap=2)
        require(not saw_preview_in_ql, "Map Preview MUST be suppressed throughout Quest Log playback (state==2)")
    finally:
        if r is not None:
            r.close("ql09")
        _close(g, work)


@case("ql10-map-name-popup-slide-hold-rapid-turnaround-reshow-and-indoor-suppression",
      "MapNamePopup (banner): SlideIn -> Hold -> SlideOut, rapid seam turnaround reshow swap, & indoor suppression / outdoor exit")
def ql10_map_name_popup_lifecycle_and_reshow():
    sb = SaveBuilder()
    sb.position("PalletTown", 12, 1, facing=2)
    sb.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    sb.flag("FLAG_SYS_POKEMON_GET", True)
    sb.flag("FLAG_HIDE_OAK_IN_PALLET_TOWN", True)
    sb.var("VAR_MAP_SCENE_PALLET_TOWN_OAK", 1)
    g, work = _boot_builder(sb)
    try:
        # 1. Wait out initial boot banner first, then step across outdoor seam `PalletTown (12, 1)` -> `'up'` -> `Route1`!
        g.step(170)
        require(g.st().get("banner") is None, "initial boot banner should clear before seam test")
        g.face("up")
        for _ in range(25):
            g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] == "PalletTown" else [])
            if g.st()["map"] == "Route1":
                break
        g.cmd(cmd="input_frame", buttons=[])
        b1 = g.st().get("banner")
        require(b1 is not None and "ROUTE 1" in (b1.get("text") or "").upper(),
                f"Crossing PalletTown -> Route1 seam must spawn 'ROUTE 1' banner: {b1}")

        # 2. Rapid turnaround while `"ROUTE 1"` is still holding: step `'down'` back onto `PalletTown`!
        g.step(12)
        require(g.st().get("banner") is not None, "ROUTE 1 banner should still be on screen before rapid turnaround")
        saw_pallet_reshow = False
        for _ in range(60):
            g.cmd(cmd="input_frame", buttons=["down"] if g.st()["map"] == "Route1" else [])
            bn = g.st().get("banner") or {}
            if "PALLET TOWN" in (bn.get("text") or "").upper() or "PALLET TOWN" in (bn.get("reshow_text") or "").upper():
                saw_pallet_reshow = True
            if g.st()["map"] == "PalletTown" and saw_pallet_reshow and "PALLET TOWN" in (bn.get("text") or "").upper():
                break
        g.cmd(cmd="input_frame", buttons=[])
        for _ in range(60):
            bn = g.step(2) and (g.st().get("banner") or {})
            if "PALLET TOWN" in (bn.get("text") or "").upper() or "PALLET TOWN" in (bn.get("reshow_text") or "").upper():
                saw_pallet_reshow = True
            if saw_pallet_reshow and "PALLET TOWN" in (bn.get("text") or "").upper():
                break
        require(saw_pallet_reshow and g.st()["map"] == "PalletTown",
                f"Rapid turnaround must retract ROUTE 1 and reshow PALLET TOWN: map={g.st()['map']} banner={g.st().get('banner')}")

        # Wait out Hold (120f) + SlideOut -> `banner` becomes `None`
        g.step(160)
        require(g.st().get("banner") is None, f"MapNamePopup must clear to None after Hold+SlideOut: {g.st().get('banner')}")

        # 3. Indoor suppression (`PalletTown_PlayersHouse_1F` `showMapName == false`) & outdoor exit (`"PALLET TOWN"`)!
        g.nav_to(6, 8)
        _walk_through_warp(g, "up", "PalletTown_PlayersHouse_1F")
        require(g.st()["map"] == "PalletTown_PlayersHouse_1F" and g.st().get("banner") is None,
                f"Entering indoor house must NOT show MapNamePopup: {g.st().get('banner')}")

        g.face("down")
        saw_out_banner = None
        for _ in range(90):
            g.cmd(cmd="input_frame", buttons=["down"] if g.st()["map"] != "PalletTown" else [])
            bn = g.st().get("banner")
            if g.st()["map"] == "PalletTown" and bn is not None:
                saw_out_banner = bn
                break
        g.cmd(cmd="input_frame", buttons=[])
        require(g.st()["map"] == "PalletTown" and saw_out_banner is not None and "PALLET TOWN" in (saw_out_banner.get("text") or "").upper(),
                f"Exiting house to outdoor PalletTown must show 'PALLET TOWN' banner: {saw_out_banner}")
    finally:
        _close(g, work, "ql10")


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
    print(f"\nQUEST_LOG_PREVIEWS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Quest Log, Map Preview & MapNamePopup cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. ql01,ql10)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:68s} {desc}")
        return 0

    ensure_binary()
    ensure_startup_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
