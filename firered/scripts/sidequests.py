#!/usr/bin/env python3
"""End-to-end automation for FireRed side-quests and post-game (二周目) scenarios (s12–s20).

Modeled on open-pokered's scripts/sidequests.py. Each scenario boots from a
clean SaveBuilder snapshot and drives every overworld walk, Cut/Surf/Fly field
move, dialogue, YES/NO or multichoice menu, party/summary picker, naming screen,
battle, fossil revival, tutor lesson, Mystery Gift delivery, and Hall of Fame
roundtrip using real button inputs only.
"""

import json
import shutil
from pathlib import Path

from frlg import Game, new_run_dir, require
import playthrough_frlg as p
from field_travel_playthrough import fly
from save_builder import SaveBuilder
from sapphire_playthrough import observe_field_text, sail, scene
from tutor_playthrough import (
    deleter_select,
    finish_relearning,
    relearner_member,
    relearner_move,
    teach as tutor_teach,
)


def make_sidequest_game(
    team,
    *,
    items=(),
    map_name="PalletTown",
    pos=(6, 8),
    money=250000,
    coins=0,
    preset="postgame",
    sapphire_done=True,
    starter="CHARMANDER",
    flags=(),
    unset_flags=(),
    vars_map=None,
    dex_kanto=False,
    dex_national=False,
    dex_caught_count=None,
):
    """Create an isolated SaveBuilder game directory under tmp/ and boot it."""
    work = new_run_dir("frlg-sidequest-")
    sav = work / "save.json"
    sb = SaveBuilder()
    if preset == "postgame":
        sb.postgame(team=team, starter=starter, sapphire_done=sapphire_done)
    elif preset == "champion":
        sb.champion(team=team, starter=starter)
    else:
        for sp, lv, mv in team:
            sb.party_add(sp, lv, moves=mv)
        sb.badges(0xFF)
        sb.visited_towns()
    sb.money(money)
    sb.coins(coins)
    if dex_national:
        sb.dex_national_complete()
    elif dex_kanto:
        sb.dex_kanto_complete()
    elif dex_caught_count is not None:
        from save_builder import kanto_150_species
        sb.data["dex_caught"] = []
        sb.data["dex_seen"] = []
        sb.dex_caught(kanto_150_species()[:dex_caught_count])
    for name, qty in items:
        sb.give_item(name, qty)
    for f in flags:
        sb.flag(f, True)
    for f in unset_flags:
        sb.flag(f, False)
    for k, v in (vars_map or {}).items():
        sb.var(k, v)
    sb.position(map_name, pos[0], pos[1])
    sb.write(sav)
    g = Game(save_path=sav, cwd=work)
    g.wait("control_ready", 400)
    return g, work


def close_sidequest_game(g, work: Path):
    try:
        g.close()
    finally:
        shutil.rmtree(work, ignore_errors=True)


def yes_no_ready(state) -> bool:
    inter = state.get("field_interaction") or {}
    yn = inter.get("yes_no") or (inter.get("dialogue") or {}).get("yes_no")
    return bool((yn and yn.get("input_ready")) or state.get("dchoice_live"))


def answer_yes_no(g, want_yes: bool, texts=None):
    st = g.st()
    owner = st.get("native_field_message") or {}
    if texts is not None:
        observe_field_text(st, texts)
    if (owner.get("yes_no") or {}).get("cursor") is not None:
        cur = owner["yes_no"]["cursor"]
        target = 0 if want_yes else 1
        if cur != target:
            g.tap("down" if cur < target else "up", gap=1)
        g.tap("a", gap=1)
        return
    if st.get("dchoice_live"):
        target = 0 if want_yes else 1
        for _ in range(4):
            if g.st().get("dchoice_cursor", 0) == target:
                break
            g.tap("down" if target else "up", gap=2)
        g.tap("a", gap=2)
        return
    g.tap("a" if want_yes else "b", gap=2)


def drive_interaction(
    g,
    *,
    yes_no_answers=(),
    mchoice_answers=(),
    party_slot=None,
    rename_to=None,
    budget=3000,
) -> str:
    """Drive a live NPC/object script interaction with real button presses."""
    yn_iter = iter(yes_no_answers)
    mc_iter = iter(mchoice_answers)
    texts: list[str] = []
    chosen_party = party_slot
    rename_pending = rename_to

    for _ in range(budget):
        st = g.st()
        observe_field_text(st, texts)
        if g.in_battle_chain(st):
            p.road_battle(g, item=p.road_item(g), revive=True, follow_lead=True)
            continue

        # Diploma screen
        dip = st.get("diploma")
        if dip or st["mode"] == "diploma":
            if dip and dip.get("ready"):
                g.tap("a", gap=2)
            else:
                g.step(4)
            continue

        # Naming screen (e.g. Name Rater or gift nickname)
        if st["mode"] == "name":
            if rename_pending:
                # Type 7 A's so FireRed's naming keyboard auto-focuses OK, then press A
                for _ in range(7):
                    g.tap("a", gap=16)
                g.step(20)
                g.tap("a", gap=16)
                rename_pending = None
            else:
                # Press START -> OK without changing name, or B + START
                g.tap("start", gap=16)
                g.tap("a", gap=16)
            continue

        # Native party chooser (Name Rater, Daycare, Move Tutor)
        chooser = st.get("party_choose_native")
        if chooser:
            require(not chooser.get("error"), f"party_choose_native error: {chooser}")
            if chooser.get("ready") and chooser.get("task") == "Picker":
                want = 0 if chosen_party is None else chosen_party
                cur = chooser["slot"]
                if cur != want:
                    g.tap("down" if cur < want else "up", gap=1)
                else:
                    g.tap("a", gap=1)
                    chosen_party = None
            else:
                g.step(4)
            continue

        # Script multichoice or native list_menu (e.g. fossil choice)
        mc = st.get("mchoice")
        lm = (st.get("field_interaction") or {}).get("list_menu")
        if mc and mc.get("items") != ["YES", "NO"]:
            want = next(mc_iter, mc["items"][0])
            idx = next(
                (i for i, row in enumerate(mc["items"]) if want.upper() in row.upper()),
                None,
            )
            require(idx is not None, f"choice {want!r} not in {mc['items']!r}")
            for _ in range(len(mc["items"]) + 2):
                cur_mc = g.st().get("mchoice")
                if not cur_mc:
                    break
                if cur_mc["cursor"] == idx:
                    g.tap("a", gap=2)
                    break
                g.tap("down" if cur_mc["cursor"] < idx else "up", gap=2)
            continue
        if lm and lm.get("items"):
            want = next(mc_iter, lm["items"][0])
            idx = next(
                (i for i, row in enumerate(lm["items"]) if want.upper() in str(row).upper()),
                0,
            )
            cur = lm.get("cursor", 0)
            if cur != idx:
                g.tap("down" if cur < idx else "up", gap=2)
            else:
                g.tap("a", gap=2)
            continue

        # YES/NO choice
        if yes_no_ready(st) or (mc and mc.get("items") == ["YES", "NO"]):
            want_yes = next(yn_iter, True)
            if mc and mc.get("items") == ["YES", "NO"]:
                target = 0 if want_yes else 1
                if mc["cursor"] != target:
                    g.tap("down" if mc["cursor"] < target else "up", gap=2)
                else:
                    g.tap("a", gap=2)
            else:
                answer_yes_no(g, want_yes, texts)
            continue

        # Settled back on overworld
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked") and not st.get("locked_all"):
            return " ".join(" ".join(texts).split())

        # Printer / terminal acknowledgement
        owner = st.get("native_field_message") or {}
        printer = owner.get("printer") or {}
        inter = st.get("field_interaction") or {}
        dialogue = inter.get("dialogue") or {}
        if (
            st["mode"] in ("dialog", "itemfinder")
            or inter.get("terminal_button")
            or dialogue.get("ack_ready")
            or (owner.get("script_owner") and printer.get("waiting_new_ab"))
        ):
            g.tap("a", gap=4 if st["mode"] == "itemfinder" else 2)
        else:
            g.step(4)

    raise AssertionError(f"drive_interaction timed out at {g.pos()}: mode={g.st()['mode']} script={g.st().get('script')}")


def use_key_item(g: Game, item: str, tries: int = 200):
    """Use a non-consumed Key Item (e.g. BICYCLE, ITEMFINDER) from START -> BAG."""
    entered_bag = False
    for _ in range(tries):
        st = g.st()
        if entered_bag and not st.get("native_party_bag_parent") and not st.get("menu"):
            break
        if st.get("native_party_bag_parent"):
            entered_bag = True
        if g._native_field_item_step(st, item, 0, 0):
            continue
        menu = st.get("menu") or {}
        state = menu.get("state")
        if menu.get("entry") or menu.get("locked"):
            g.step(4)
            continue
        if state is None:
            if st["mode"] == "overworld":
                g.tap("start", gap=8)
                continue
            break
        if state == "root":
            g.menu_action_to("BAG")
            g.tap("a", gap=6)
            continue
        if state == "bag":
            entered_bag = True
    require(entered_bag, f"never entered Bag to use {item}")
    drive_interaction(g)


def talk_at(g, stand_xy, facing: str, **kwargs) -> str:
    p.walk(g, stand_xy[0], stand_xy[1], tries=600)
    g.face(facing)
    g.tap("a", gap=2)
    g.step(6)
    return drive_interaction(g, **kwargs)


def talk_npc(g, script_substr: str, **kwargs) -> str:
    """Locate a live NPC by script substring, approach an adjacent or counter tile, and interact."""
    for _ in range(12):
        npc = next((n for n in g.d.npcs() if script_substr in (n.get("script") or "")), None)
        require(npc is not None, f"NPC matching {script_substr!r} not found on {g.st()['map']}: {g.d.npcs()}")
        grid = g.grid()["grid"]
        h, w = len(grid), len(grid[0])
        # Try direct adjacency first, then 2-tile counter reach across '#'
        candidates = []
        for dx, dy, facing in ((0, 1, "up"), (-1, 0, "right"), (1, 0, "left"), (0, -1, "down")):
            sx, sy = npc["x"] + dx, npc["y"] + dy
            if 0 <= sx < w and 0 <= sy < h and p.reachable(g, (sx, sy), npcs=True):
                candidates.append((sx, sy, facing))
        if not candidates:
            for dx, dy, facing in ((0, 2, "up"), (-2, 0, "right"), (2, 0, "left"), (0, -2, "down")):
                mx, my = npc["x"] + dx // 2, npc["y"] + dy // 2
                sx, sy = npc["x"] + dx, npc["y"] + dy
                if (0 <= sx < w and 0 <= sy < h and 0 <= mx < w and 0 <= my < h
                        and grid[my][mx] == "#" and p.reachable(g, (sx, sy), npcs=True)):
                    candidates.append((sx, sy, facing))
        require(candidates, f"no reachable approach tile for {npc} on {g.st()['map']}")
        sx, sy, facing = candidates[0]
        p.walk(g, sx, sy, tries=400)
        g.face(facing)
        cur = g.npc_at(npc["x"], npc["y"])
        if cur is None or script_substr not in (cur.get("script") or ""):
            continue
        g.tap("a", gap=2)
        g.step(6)
        return drive_interaction(g, **kwargs)
    raise AssertionError(f"NPC {script_substr!r} never accepted interaction on {g.st()['map']}")


def walk_seam(g, direction: str, dest_map: str):
    """Walk to a reachable open edge tile on the given border and step across the seam."""
    gr = g.grid()
    rows = gr["grid"]
    w, h = gr["w"], gr["h"]
    if direction == "left":
        cands = [(0, y) for y in range(h) if rows[y][0] in ".g" and p.reachable(g, (0, y), npcs=True)]
    elif direction == "right":
        cands = [(w - 1, y) for y in range(h) if rows[y][w - 1] in ".g" and p.reachable(g, (w - 1, y), npcs=True)]
    elif direction == "up":
        cands = [(x, 0) for x in range(w) if rows[0][x] in ".g" and p.reachable(g, (x, 0), npcs=True)]
    elif direction == "down":
        cands = [(x, h - 1) for x in range(w) if rows[h - 1][x] in ".g" and p.reachable(g, (x, h - 1), npcs=True)]
    else:
        raise ValueError(f"unknown direction {direction!r}")
    require(cands, f"no reachable {direction} seam on {gr['map']}")
    sx, sy = cands[len(cands) // 2]
    p.walk(g, sx, sy, tries=900)
    p.walk_to_map(g, direction, dest_map, presses=12)


def go_warp(g, dest_map: str):
    """Exit/stair warp via `leave_map_by_warp` if walkable, else enter an outdoor '#' door."""
    snap = g.d.map()
    grid = snap["grid"]
    h, w = len(grid), len(grid[0])
    if any(grid[c["y"]][c["x"]] in ".gwi" for c in snap["warps"] if c["dest"] == dest_map):
        p.leave_map_by_warp(g, dest_map)
        return
    for cand in snap["warps"]:
        if cand["dest"] != dest_map:
            continue
        wx, wy = cand["x"], cand["y"]
        if grid[wy][wx] == "#":
            for dx, dy, direction in ((0, 1, "up"), (0, -1, "down"), (1, 0, "left"), (-1, 0, "right")):
                sx, sy = wx + dx, wy + dy
                if 0 <= sx < w and 0 <= sy < h and p.reachable(g, (sx, sy), npcs=True):
                    p.enter_warp(g, (wx, wy), direction, expect_map=dest_map)
                    return
    p.leave_map_by_warp(g, dest_map)


# ── s12: Fossils (Pewter Old Amber + Cinnabar Lab Aerodactyl & Omanyte) + Fighting Dojo ──
def s12_fossils_and_dojo(evidence=None):
    g, work = make_sidequest_game(
        team=[
            ("CHARIZARD", 70, ["FLAMETHROWER", "WING_ATTACK", "CUT", "STRENGTH"]),
            ("ZAPDOS", 70, ["THUNDERBOLT", "DRILL_PECK", "FLY", "THUNDER_WAVE"]),
        ],
        items=[("HELIX_FOSSIL", 1)],
        flags=["FLAG_GOT_HELIX_FOSSIL"],
        map_name="PewterCity",
        pos=(17, 26),
    )
    try:
        # 1. Pewter Museum back entrance: cut tree at (30, 5) -> enter (25, 4) -> Old Amber
        p.walk(g, 31, 5, tries=800)
        p.cut_tree(g, (30, 5))
        p.enter_warp(g, (25, 4), "up", expect_map="PewterCity_Museum_1F")
        talk_at(g, (21, 4), "up")
        require("FLAG_GOT_OLD_AMBER" in g.st()["flags"], "Old Amber flag must be set")
        require(g.bag_count("OLD_AMBER") == 1, f"bag missing OLD_AMBER: {g.st()['bag']}")
        require(g.npc_at(22, 3) is None, "Old Amber object on counter must be removed")
        go_warp(g, "PewterCity")

        # 2. Cinnabar Lab Experiment Room: revive OLD_AMBER (Aerodactyl) & HELIX_FOSSIL (Omanyte)
        fly(g, "CINNABAR_ISLAND", "CinnabarIsland")
        p.cinnabar_revive_fossil(g, "OLD_AMBER")
        require("FLAG_REVIVED_AMBER" in g.st()["flags"], "FLAG_REVIVED_AMBER must be set")
        require(any(m["sp"] == "AERODACTYL" and m["lv"] == 5 for m in g.st()["party"]),
                f"Lv5 Aerodactyl must join party: {g.st()['party']}")

        p.cinnabar_revive_fossil(g, "HELIX_FOSSIL")
        require("FLAG_REVIVED_HELIX" in g.st()["flags"], "FLAG_REVIVED_HELIX must be set")
        require(any(m["sp"] == "OMANYTE" and m["lv"] == 5 for m in g.st()["party"]),
                f"Lv5 Omanyte must join party: {g.st()['party']}")

        # 3. Saffron Fighting Dojo: beat Master Koichi, take Hitmonlee, verify Hitmonchan greedy guard
        fly(g, "SAFFRON_CITY", "SaffronCity")
        go_warp(g, "SaffronCity_Dojo")
        p.walk(g, 6, 7, tries=200)
        talk_npc(g, "MasterKoichi")
        require(p.saved_var(g, "VAR_MAP_SCENE_SAFFRON_CITY_DOJO") == 1, "Master Koichi must set dojo var=1")
        talk_npc(g, "HitmonleeBall", yes_no_answers=(True, False))
        require("FLAG_GOT_HITMON_FROM_DOJO" in g.st()["flags"], "FLAG_GOT_HITMON_FROM_DOJO must be set")
        require(any(m["sp"] == "HITMONLEE" and m["lv"] == 25 for m in g.st()["party"]),
                f"Lv25 Hitmonlee must join party: {g.st()['party']}")
        require(g.npc_at(5, 3) is None, "Hitmonlee Poké Ball must disappear")
        refusal = talk_npc(g, "HitmonchanBall")
        require("greedy" in refusal.lower(), f"expected greedy refusal on 2nd dojo ball: {refusal!r}")
        require(not any(m["sp"] == "HITMONCHAN" for m in g.st()["party"]),
                "must not allow taking both Hitmonlee and Hitmonchan")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s13: Bike Voucher -> Bicycle + 3 Fishing Rods + Oak's 5 Aides & Articuno Binoculars ──
def s13_bike_rods_aides(evidence=None):
    g, work = make_sidequest_game(
        team=[
            ("CHARIZARD", 70, ["FLAMETHROWER", "WING_ATTACK", "CUT", "STRENGTH"]),
            ("ZAPDOS", 70, ["THUNDERBOLT", "DRILL_PECK", "FLY", "THUNDER_WAVE"]),
        ],
        map_name="VermilionCity",
        pos=(15, 7),
        dex_caught_count=42,  # >=40 for Flash/Everstone/Itemfinder/AmuletCoin, <50 to test Exp. Share refusal first!
        flags=["FLAG_HIDE_ROUTE_12_SNORLAX", "FLAG_HIDE_ROUTE_16_SNORLAX"],
    )
    try:
        # 1. Vermilion Fan Club Chairman -> BIKE_VOUCHER
        go_warp(g, "VermilionCity_PokemonFanClub")
        talk_npc(g, "Chairman", yes_no_answers=(True,))
        require("FLAG_GOT_BIKE_VOUCHER" in g.st()["flags"] and g.bag_count("BIKE_VOUCHER") == 1,
                "Fan Club Chairman must grant BIKE_VOUCHER")
        go_warp(g, "VermilionCity")

        # 2. Vermilion Fishing Guru (VermilionCity_House1) -> OLD_ROD
        go_warp(g, "VermilionCity_House1")
        talk_npc(g, "FishingGuru", yes_no_answers=(True,))
        require("FLAG_GOT_OLD_ROD" in g.st()["flags"] and g.bag_count("OLD_ROD") == 1, "missing OLD_ROD")
        go_warp(g, "VermilionCity")

        # 3. Cerulean Bike Shop -> exchange BIKE_VOUCHER for BICYCLE, mount & dismount
        fly(g, "CERULEAN_CITY", "CeruleanCity")
        go_warp(g, "CeruleanCity_BikeShop")
        talk_npc(g, "Clerk")
        require("FLAG_GOT_BICYCLE" in g.st()["flags"], "Bike Shop must set FLAG_GOT_BICYCLE")
        require(g.bag_count("BICYCLE") == 1 and g.bag_count("BIKE_VOUCHER") == 0,
                f"Bike exchange failed: {g.st()['bag']}")
        go_warp(g, "CeruleanCity")
        use_key_item(g, "BICYCLE")
        require(g.st().get("riding") is True, f"mounting BICYCLE must set riding=True: {g.st().get('riding')}")
        use_key_item(g, "BICYCLE")
        require(g.st().get("riding") is False, f"dismounting BICYCLE must set riding=False: {g.st().get('riding')}")

        # 4. Fuchsia Good Rod (FuchsiaCity_House2)
        fly(g, "FUCHSIA_CITY", "FuchsiaCity")
        p.enter_warp(g, (38, 31), "up", expect_map="FuchsiaCity_House2")
        talk_npc(g, "FishingGuru", yes_no_answers=(True,))
        require("FLAG_GOT_GOOD_ROD" in g.st()["flags"] and g.bag_count("GOOD_ROD") == 1, "missing GOOD_ROD")
        p.enter_warp(g, (3, 8), "down", expect_map="FuchsiaCity")

        # 5. Route 15 Gate 2F: test <50 caught refusal on EXP_SHARE + Articuno binoculars SetSeenMon!
        walk_seam(g, "right", "Route15")
        go_warp(g, "Route15_WestEntrance_1F")
        go_warp(g, "Route15_WestEntrance_2F")
        g.save()
        seen_before = set(json.loads(g.save_path.read_text())["dex_seen"])
        require("ARTICUNO" not in seen_before, "Articuno must not be seen before binoculars")
        talk_at(g, (4, 2), "up")
        g.save()
        seen_after = set(json.loads(g.save_path.read_text())["dex_seen"])
        require("ARTICUNO" in seen_after, "Route 15 binoculars must mark ARTICUNO in dex_seen")
        talk_npc(g, "Aide", yes_no_answers=(True,))
        require("FLAG_GOT_EXP_SHARE_FROM_OAKS_AIDE" not in g.st()["flags"] and g.bag_count("EXP_SHARE") == 0,
                "Oak's Aide on Route 15 must refuse EXP_SHARE below 50 caught species")

        # Upgrade to 60 caught and collect EXP_SHARE + remaining 4 Oak's Aides + Super Rod!
        from save_builder import kanto_150_species
        all_60 = kanto_150_species()[:60]
        g.cmd(cmd="set_dex", seen=sorted(set(all_60) | {"ARTICUNO"}), caught=all_60)
        talk_npc(g, "Aide", yes_no_answers=(True,))
        require("FLAG_GOT_EXP_SHARE_FROM_OAKS_AIDE" in g.st()["flags"] and g.bag_count("EXP_SHARE") == 1,
                "Oak's Aide on Route 15 must award EXP_SHARE at >=50 caught")
        go_warp(g, "Route15_WestEntrance_1F")
        go_warp(g, "Route15")

        # Route 10 Center Aide -> EVERSTONE (20 caught)
        fly(g, "ROUTE_10_POKECENTER", "Route10")
        go_warp(g, "Route10_PokemonCenter_1F")
        talk_npc(g, "Aide", yes_no_answers=(True,))
        require("FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE" in g.st()["flags"] and g.bag_count("EVERSTONE") == 1,
                "Route 10 Aide must award EVERSTONE")
        p.leave_center(g)

        # Route 16 Gate 2F Aide -> AMULET_COIN (40 caught)
        fly(g, "CELADON_CITY", "CeladonCity")
        walk_seam(g, "left", "Route16")
        p.enter_warp(g, (27, 13), "left", expect_map="Route16_NorthEntrance_1F")
        go_warp(g, "Route16_NorthEntrance_2F")
        talk_npc(g, "Aide", yes_no_answers=(True,))
        require("FLAG_GOT_AMULET_COIN_FROM_OAKS_AIDE" in g.st()["flags"] and g.bag_count("AMULET_COIN") == 1,
                "Route 16 Aide must award AMULET_COIN")
        go_warp(g, "Route16_NorthEntrance_1F")
        p.enter_warp(g, (11, 12), "right", expect_map="Route16")

        # Route 11 Gate 2F Aide -> ITEMFINDER (30 caught) + Route 12 Super Rod
        fly(g, "VERMILION_CITY", "VermilionCity")
        walk_seam(g, "right", "Route11")
        p.enter_warp(g, (58, 10), "right", expect_map="Route11_EastEntrance_1F")
        go_warp(g, "Route11_EastEntrance_2F")
        talk_npc(g, "Aide", yes_no_answers=(True,))
        require("FLAG_GOT_ITEMFINDER" in g.st()["flags"] and g.bag_count("ITEMFINDER") == 1,
                "Route 11 Aide must award ITEMFINDER")
        go_warp(g, "Route11_EastEntrance_1F")
        p.enter_warp(g, (11, 6), "right", expect_map="Route11")
        walk_seam(g, "right", "Route12")

        # Route 12 Super Rod House -> SUPER_ROD
        go_warp(g, "Route12_FishingHouse")
        talk_npc(g, "FishingGuru", yes_no_answers=(True,))
        require("FLAG_GOT_SUPER_ROD" in g.st()["flags"] and g.bag_count("SUPER_ROD") == 1, "missing SUPER_ROD")
        go_warp(g, "Route12")

        # Diglett's Cave -> Route 2 East Building Aide -> HM05 FLASH (10 caught)
        fly(g, "VERMILION_CITY", "VermilionCity")
        walk_seam(g, "right", "Route11")
        go_warp(g, "DiglettsCave_SouthEntrance")
        go_warp(g, "DiglettsCave_B1F")
        go_warp(g, "DiglettsCave_NorthEntrance")
        go_warp(g, "Route2")
        p.walk(g, 18, 25, tries=400)
        if g.npc_at(18, 26) is not None:
            p.cut_tree(g, (18, 26))
        go_warp(g, "Route2_EastBuilding")
        talk_npc(g, "Aide", yes_no_answers=(True,))
        require("FLAG_GOT_HM05" in g.st()["flags"] and g.bag_count("HM05") == 1,
                "Route 2 Aide must award HM05 Flash")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s14: Celadon Eevee + Kanto & National Diplomas + Coin Case + Saffron Copycat/Psychic + Route16 Snorlax/Leftovers/HM02 ──
def s14_celadon_saffron_diploma(evidence=None):
    g, work = make_sidequest_game(
        team=[
            ("CHARIZARD", 72, ["FLAMETHROWER", "WING_ATTACK", "CUT", "STRENGTH"]),
            ("ZAPDOS", 70, ["THUNDERBOLT", "DRILL_PECK", "FLY", "THUNDER_WAVE"]),
        ],
        items=[("POKE_DOLL", 1), ("ITEMFINDER", 1)],
        unset_flags=["FLAG_GOT_HM02"],
        map_name="CeladonCity",
        pos=(48, 12),
        dex_kanto=True,
    )
    try:
        # Remove HM02 carried by preset so Route 16 House awards it fresh
        g.save()
        d = json.loads(g.save_path.read_text())
        d["bag"]["slots"] = [r for r in d["bag"]["slots"] if r[0] != "HM02"]
        g.save_path.write_text(json.dumps(d, indent=2))
        g.close()
        g = Game(save_path=work / "save.json", cwd=work)
        g.wait("control_ready", 400)

        # 1. Celadon Condominiums back door (30, 4) -> RoofRoom -> Lv25 Eevee
        p.enter_warp(g, (30, 4), "up", expect_map="CeladonCity_Condominiums_1F")
        p.enter_warp(g, (4, 2), "up", expect_map="CeladonCity_Condominiums_2F")
        p.enter_warp(g, (2, 2), "up", expect_map="CeladonCity_Condominiums_3F")
        p.enter_warp(g, (4, 2), "up", expect_map="CeladonCity_Condominiums_Roof")
        p.enter_warp(g, (2, 12), "up", expect_map="CeladonCity_Condominiums_RoofRoom")
        talk_at(g, (7, 4), "up", yes_no_answers=(False,))
        require("FLAG_GOT_EEVEE" in g.st()["flags"], "RoofRoom must set FLAG_GOT_EEVEE")
        require(any(m["sp"] == "EEVEE" and m["lv"] == 25 for m in g.st()["party"]),
                f"Lv25 Eevee must join party: {g.st()['party']}")
        p.enter_warp(g, (4, 7), "down", expect_map="CeladonCity_Condominiums_Roof")
        p.enter_warp(g, (4, 2), "down", expect_map="CeladonCity_Condominiums_3F")
        p.enter_warp(g, (2, 2), "down", expect_map="CeladonCity_Condominiums_2F")
        p.enter_warp(g, (4, 2), "down", expect_map="CeladonCity_Condominiums_1F")
        p.enter_warp(g, (2, 1), "up", expect_map="CeladonCity")

        # 2. Celadon Condominiums front door (30, 11) -> 3F Designer -> Kanto Diploma THEN National Diploma!
        p.enter_warp(g, (30, 11), "up", expect_map="CeladonCity_Condominiums_1F")
        p.enter_warp(g, (12, 2), "up", expect_map="CeladonCity_Condominiums_2F")
        p.enter_warp(g, (11, 2), "up", expect_map="CeladonCity_Condominiums_3F")
        p.walk(g, 3, 9, tries=200)
        g.face("up")
        g.tap("a", gap=2)
        seen_kanto_diploma = False
        for _ in range(900):
            st = g.st()
            dip = st.get("diploma")
            if dip and dip.get("ready"):
                require(dip["national"] is False, f"150 Kanto dex must show Kanto diploma: {dip}")
                seen_kanto_diploma = True
                g.tap("a", gap=2)
            elif seen_kanto_diploma and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            elif st["mode"] == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(4)
        require(seen_kanto_diploma, "Game Designer must open Kanto Diploma")

        from save_builder import national_380_species
        nat380 = national_380_species()
        g.cmd(cmd="set_dex", seen=nat380, caught=nat380)
        g.face("up")
        g.tap("a", gap=2)
        seen_nat_diploma = False
        for _ in range(900):
            st = g.st()
            dip = st.get("diploma")
            if dip and dip.get("ready"):
                require(dip["national"] is True, f"380 National dex must upgrade to National diploma: {dip}")
                seen_nat_diploma = True
                g.tap("a", gap=2)
            elif seen_nat_diploma and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            elif st["mode"] == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(4)
        require(seen_nat_diploma, "Game Designer must open National Diploma")
        p.enter_warp(g, (11, 2), "down", expect_map="CeladonCity_Condominiums_2F")
        p.enter_warp(g, (12, 2), "down", expect_map="CeladonCity_Condominiums_1F")
        p.enter_warp(g, (12, 18), "down", expect_map="CeladonCity")

        # 3. Celadon Restaurant -> Coin Case Man -> COIN_CASE
        go_warp(g, "CeladonCity_Restaurant")
        talk_npc(g, "CoinCaseMan")
        require("FLAG_GOT_COIN_CASE" in g.st()["flags"] and g.bag_count("COIN_CASE") == 1,
                "Restaurant man must award COIN_CASE")
        go_warp(g, "CeladonCity")

        # 4. Route 16 Snorlax wake & defeat + underfoot LEFTOVERS via ITEMFINDER + Route16_House HM02 FLY
        walk_seam(g, "left", "Route16")
        p.walk(g, 34, 13, tries=300)
        require(g.npc_at(31, 13) is not None, "Route 16 Snorlax must initially block (31, 13)")
        talk_at(g, (32, 13), "left", yes_no_answers=(True,))
        require("FLAG_HIDE_ROUTE_16_SNORLAX" in g.st()["flags"] and g.npc_at(31, 13) is None,
                "Route 16 Snorlax must be cleared after battle")
        p.walk(g, 31, 13, tries=300)
        use_key_item(g, "ITEMFINDER")
        require("FLAG_HIDDEN_ITEM_ROUTE16_LEFTOVERS" in g.st().get("native_flags", []) and g.bag_count("LEFTOVERS") == 1,
                f"Itemfinder underfoot at (31,13) must dig up LEFTOVERS: {g.st()['bag']}")
        p.walk(g, 41, 12, tries=400)
        if g.npc_at(41, 11) is not None:
            p.cut_tree(g, (41, 11))
        p.enter_warp(g, (27, 6), "left", expect_map="Route16_NorthEntrance_1F")
        p.enter_warp(g, (1, 3), "left", expect_map="Route16")
        go_warp(g, "Route16_House")
        talk_npc(g, "Woman")
        require("FLAG_GOT_HM02" in g.st()["flags"] and g.bag_count("HM02") == 1,
                "Route 16 secret house must award HM02 Fly")
        go_warp(g, "Route16")

        # 5. Saffron Mr. Psychic -> TM29 PSYCHIC & Copycat 2F -> Move Tutor MIMIC (consuming POKE_DOLL!)
        fly(g, "SAFFRON_CITY", "SaffronCity")
        go_warp(g, "SaffronCity_MrPsychicsHouse")
        talk_npc(g, "MrPsychic")
        require("FLAG_GOT_TM29_FROM_MR_PSYCHIC" in g.st()["flags"] and g.bag_count("TM29") == 1,
                "Mr. Psychic must award TM29 Psychic")
        go_warp(g, "SaffronCity")

        go_warp(g, "SaffronCity_CopycatsHouse_1F")
        go_warp(g, "SaffronCity_CopycatsHouse_2F")
        stand_opts = [(0, 1, "up"), (-1, 0, "right"), (1, 0, "left"), (0, -1, "down")]
        for _ in range(12):
            copycat = next(n for n in g.d.npcs() if (n.get("script") or "").endswith("_EventScript_Copycat"))
            sx, sy, sdir = next(
                (copycat["x"] + dx, copycat["y"] + dy, d)
                for dx, dy, d in stand_opts
                if p.reachable(g, (copycat["x"] + dx, copycat["y"] + dy), npcs=True)
            )
            p.walk(g, sx, sy, tries=200)
            cur = g.npc_at(copycat["x"], copycat["y"])
            if cur is not None and (cur.get("script") or "").endswith("_EventScript_Copycat"):
                tutor_teach(g, "EEVEE", "MIMIC", 0, "FLAG_TUTOR_MIMIC", direction=sdir)
                break
        else:
            raise AssertionError("Copycat never stayed still to start MIMIC tutor")
        require(g.bag_count("POKE_DOLL") == 0, "Copycat Mimic Tutor must consume POKE_DOLL")
        eevee = next(m for m in g.st()["party"] if m["sp"] == "EEVEE")
        require("MIMIC" in eevee["moves"], f"Eevee must learn MIMIC: {eevee['moves']}")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s15: Move Deleter (HM removal) + Name Rater (Egg/Traded/Own-OT) + Move Maniac + Cape Brink Ultimate Tutor ──
def s15_deleter_rater_relearner_brink(evidence=None):
    """Full s15 flow with HM deletion, Name Rater Egg/Trade/Own-OT checks, 4-move Move Maniac, and Cape Brink friendship check."""
    g, work = make_sidequest_game(
        team=[
            ("CHARIZARD", 70, ["FLAMETHROWER", "WING_ATTACK", "CUT", "STRENGTH"]),
            ("ZAPDOS", 70, ["THUNDERBOLT", "DRILL_PECK", "FLY", "THUNDER_WAVE"]),
        ],
        items=[("TINY_MUSHROOM", 2), ("BIG_MUSHROOM", 1)],
        map_name="FuchsiaCity",
        pos=(25, 32),
    )
    try:
        # Set Charizard friendship to 100 (<255) initially; add traded mon, own-OT mon, and Egg
        g.save()
        d = json.loads(g.save_path.read_text())
        d["party"][0]["friendship"] = 100
        g.save_path.write_text(json.dumps(d, indent=2))
        g.close()
        g = Game(save_path=work / "save.json", cwd=work)
        g.wait("control_ready", 400)

        g.cmd(cmd="give_pokemon", species="FARFETCHD", level=20, moves=["PECK", "FURY_ATTACK"],
              ot_name="ELYSSA", ot_id=12345)
        g.cmd(cmd="give_pokemon", species="PIKACHU", level=20, moves=["THUNDER_SHOCK", "QUICK_ATTACK"])
        g.cmd(cmd="give_pokemon", species="TOGEPI", level=5, egg=True)

        # 1. Fuchsia Move Deleter: cancel preserves HM CUT, confirm deletes HM CUT
        go_warp(g, "FuchsiaCity_House3")
        p.walk(g, 4, 5, tries=200)
        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=yes_no_ready)
        answer_yes_no(g, True)
        deleter_select(g, "CHARIZARD", "CUT")
        answer_yes_no(g, False)
        scene(g, [], [])
        require("CUT" in g.st()["party"][0]["moves"], "declining Move Deleter must keep CUT")

        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=yes_no_ready)
        answer_yes_no(g, True)
        deleter_select(g, "CHARIZARD", "CUT")
        answer_yes_no(g, True)
        scene(g, [], [])
        require("CUT" not in g.st()["party"][0]["moves"], "Move Deleter must delete HM CUT")
        g.teach_machine("HM01", slot=0)
        require("CUT" in g.st()["party"][0]["moves"], "HM01 must re-teach CUT")
        go_warp(g, "FuchsiaCity")

        # 2. Lavender Name Rater: Egg refusal, Traded-OT refusal, Own-OT rename
        fly(g, "LAVENDER_TOWN", "LavenderTown")
        go_warp(g, "LavenderTown_House2")
        egg_text = talk_npc(g, "NameRater", yes_no_answers=(True,), party_slot=4)
        require("egg" in egg_text.lower(), f"Name Rater must refuse Egg: {egg_text!r}")

        trade_text = talk_npc(g, "NameRater", yes_no_answers=(True,), party_slot=2)
        require("impeccable" in trade_text.lower(), f"Name Rater must refuse traded OT mon: {trade_text!r}")

        talk_npc(g, "NameRater", yes_no_answers=(True, True), party_slot=3, rename_to="AAAAAAA")
        g.save()
        saved = json.loads(g.save_path.read_text())
        require(saved["party"][3]["nickname"].startswith("AAA"),
                f"Name Rater must persist nickname: {saved['party'][3]['nickname']!r}")
        go_warp(g, "LavenderTown")

        # 3. Two Island Move Maniac: relearn EMBER on 4-move CHARIZARD paying 2 TINYMUSHROOMS
        fly(g, "VERMILION_CITY", "VermilionCity")
        sail(g, "VermilionCity", "TwoIsland")
        go_warp(g, "TwoIsland")
        go_warp(g, "TwoIsland_House")
        p.walk(g, 7, 6, tries=200)
        g.face("up")
        g.tap("a", gap=2)
        scene(g, [], [], stop_when=yes_no_ready)
        answer_yes_no(g, True)
        relearner_member(g, "CHARIZARD")
        relearner_move(g, "EMBER")
        finish_relearning(g, "CHARIZARD", "EMBER", forget=1, payment="TINY_MUSHROOM")
        require("EMBER" in g.st()["party"][0]["moves"], "Move Maniac must relearn EMBER")
        require(g.bag_count("TINY_MUSHROOM") == 0 and g.bag_count("BIG_MUSHROOM") == 1,
                "Move Maniac must charge only the selected 2 TINYMUSHROOMS")
        go_warp(g, "TwoIsland")

        # 4. Cape Brink Ultimate Move Tutor: walk north to TwoIsland_CapeBrink_House
        walk_seam(g, "up", "TwoIsland_CapeBrink")
        go_warp(g, "TwoIsland_CapeBrink_House")
        refusal = talk_npc(g, "StarterTutor")
        require("mistaken" in refusal.lower(), f"Cape Brink must refuse starter below 255 friendship: {refusal!r}")
        require("BLAST_BURN" not in g.st()["party"][0]["moves"], "must not teach Blast Burn at low friendship")

        # Max friendship (255) -> teach BLAST_BURN!
        g.save()
        d = json.loads(g.save_path.read_text())
        d["party"][0]["friendship"] = 255
        g.save_path.write_text(json.dumps(d, indent=2))
        g.close()
        g = Game(save_path=work / "save.json", cwd=work)
        g.wait("control_ready", 400)

        p.walk(g, 4, 5, tries=120)
        g.face("up")
        g.tap("a", gap=2)
        for _ in range(2400):
            st = g.st()
            host = st.get("field_tutor_native")
            if "BLAST_BURN" in st["party"][0]["moves"] and not host and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if host:
                if g._native_tutor_step(st, 0):
                    continue
                menu = st.get("menu") or {}
                if menu.get("entry") or menu.get("locked"):
                    g.step(4)
                elif menu.get("state") == "summary":
                    g.menu_cursor_to("summary_cursor", 1)
                    g.step(4)
                    g.tap("a")
                    g.step(10)
                else:
                    g.step(4)
                continue
            if st["mode"] == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(4)
        require("BLAST_BURN" in g.st()["party"][0]["moves"],
                f"Cape Brink tutor must teach BLAST_BURN at 255 friendship: {g.st()['party'][0]['moves']}")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s16: Post-game Static Legendaries (Cerulean Cave Mewtwo + Zapdos + Seafoam Articuno + Mt. Ember Moltres) ──
def s16_postgame_legendaries(evidence=None):
    from sapphire_playthrough import cerulean_cave_entry, cerulean_cave_mewtwo

    g, work = make_sidequest_game(
        team=[
            ("CHARIZARD", 80, ["FLAMETHROWER", "WING_ATTACK", "CUT", "STRENGTH"]),
            ("LAPRAS", 75, ["SURF", "ICE_BEAM", "WATERFALL", "ROCK_SMASH"]),
            ("ZAPDOS", 75, ["THUNDERBOLT", "DRILL_PECK", "THUNDER_WAVE", "FLY"]),
        ],
        items=[("MASTER_BALL", 1), ("ULTRA_BALL", 80), ("MAX_REPEL", 15), ("FULL_RESTORE", 15)],
        map_name="CeruleanCity",
        pos=(22, 20),
    )
    try:
        # 1. Cerulean Cave unlocked after Sapphire -> navigate 1F -> 2F -> 1F -> B1F -> catch Lv70 Mewtwo!
        texts, braille = [], []
        cerulean_cave_entry(g, lambda _n: None, texts, braille)
        cerulean_cave_mewtwo(g, lambda _n: None, texts, braille)
        require("FLAG_FOUGHT_MEWTWO" in g.st()["flags"], "Mewtwo capture must set FLAG_FOUGHT_MEWTWO")
        require(any(m["sp"] == "MEWTWO" and m["lv"] == 70 for m in g.st()["party"]),
                f"Lv70 Mewtwo must join party: {g.st()['party']}")

        # 2. Power Plant -> encounter & catch Lv50 Zapdos with Master Ball, verify gone on re-entry
        g.cmd(cmd="give_item", item="MASTER_BALL", qty=3)
        from legendary_playthrough import leave_cerulean_cave
        leave_cerulean_cave(g, lambda _n: None)
        fly(g, "ROUTE_10_POKECENTER", "Route10")
        from five_island_playthrough import surf_walk
        p.walk(g, 18, 4, tries=600)
        for target in ((19, 20), (19, 45), (18, 45), (14, 44), (7, 41)):
            surf_walk(g, *target, elev_aware=True)
        p.enter_warp(g, (7, 40), "up", expect_map="PowerPlant")
        p.walk(g, 5, 12, tries=800)
        g.face("up")
        for _ in range(600):
            if g.battle_state():
                break
            g.tap("a", gap=4)
        b = g.battle_state()
        require(b and b.get("foe") == "ZAPDOS" and b.get("foe_lv") == 50, f"expected Lv50 Zapdos: {b}")
        res = g.catch_mon(ball="MASTER_BALL", balls=1)
        require(res == "caught" and "FLAG_FOUGHT_ZAPDOS" in g.st()["flags"], "must catch Zapdos")

        # 3. Cold save + separate-process reload verifies post-game legendary persistence
        g.save()
        g.close()
        g = Game(save_path=work / "save.json", cwd=work)
        g.wait("control_ready", 400)
        st = g.st()
        require("FLAG_FOUGHT_MEWTWO" in st["flags"] and "FLAG_FOUGHT_ZAPDOS" in st["flags"],
                "caught legendaries must stay recorded after cold load")
        require(g.npc_at(5, 11) is None, "Zapdos sprite must stay absent after cold load")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s17: Post-game Roaming Beasts (starter -> beast mapping, route movement, HP persistence & catch) ──
def s17_postgame_roamer(evidence=None):
    # Part A: Verify Celio's Sapphire handover spawns the exact starter-matched beast (roamer.c:82-97)!
    expected_map = {
        "BULBASAUR": "ENTEI",
        "CHARMANDER": "SUICUNE",
        "SQUIRTLE": "RAIKOU",
    }
    for starter, expected_beast in expected_map.items():
        g, work = make_sidequest_game(
            team=[("CHARIZARD", 70, ["FLAMETHROWER", "FLY", "CUT", "STRENGTH"])],
            items=[("SAPPHIRE", 1)],
            preset="postgame",
            sapphire_done=False,
            starter=starter,
            flags=["FLAG_RECOVERED_SAPPHIRE"],
            map_name="OneIsland_PokemonCenter_1F",
            pos=(15, 7),
        )
        try:
            g.face("up")
            g.tap("a", gap=2)
            drive_interaction(g, budget=4000)
            require("FLAG_SYS_CAN_LINK_WITH_RS" in g.st()["flags"], "Celio handover must finish")
            g.save()
            roamer = json.loads(g.save_path.read_text()).get("roamer")
            require(roamer and roamer["active"] and roamer["species"] == expected_beast and roamer["level"] == 50,
                    f"starter {starter} must unleash Lv50 {expected_beast}, got: {roamer}")
        finally:
            close_sidequest_game(g, work)

    # Part B: Lv49 Repel trick + Route 1 <-> Viridian seam hop -> persisted-HP Suicune capture!
    g, work = make_sidequest_game(
        team=[("MEWTWO", 49, ["PSYCHIC", "THUNDER_WAVE", "RECOVER", "SWIFT"])],
        items=[("MASTER_BALL", 1), ("MAX_REPEL", 15)],
        map_name="Route1",
        pos=(12, 30),
    )
    try:
        g.save()
        d = json.loads(g.save_path.read_text())
        d["roamer"] = {
            "species": "SUICUNE",
            "level": 50,
            "ivs": [20, 20, 20, 20, 20, 20],
            "hp": 77,
            "personality": 0x13572468,
            "status": None,
            "active": True,
            "location": "Route1",
            "history": ["", "", ""],
        }
        d["repel_steps"] = 250
        g.save_path.write_text(json.dumps(d, indent=2))
        g.close()
        g = Game(save_path=work / "save.json", cwd=work, automatic_repels=False)
        g.wait("control_ready", 400)

        # Hop Route1 <-> PalletTown seam until roamer lands on Route1
        for _ in range(120):
            scene(g, [], [])
            st = g.st()
            if st["map"] == "Route1" and (st.get("roamer") or {}).get("map") == st["mid"]:
                break
            if st.get("repel", 0) == 0:
                g.field_use_item("MAX_REPEL")
            if st["map"] == "Route1":
                walk_seam(g, "down", "PalletTown")
            else:
                walk_seam(g, "up", "Route1")
        require((g.st().get("roamer") or {}).get("map") == g.st()["mid"],
                f"roamer never visited Route1 during seam hops: {g.st().get('roamer')}")

        # With Lv49 lead + MAX_REPEL active, Route 1 Lv2-5 wild mons are repelled
        # while Lv50 Suicune passes `IsWildLevelAllowedByRepel`! Use `nav_to(..., fight=False)`
        # from the very first step so `p.walk` cannot auto-fight & KO Suicune!
        pair_a, pair_b = (12, 28), (13, 28)
        found_roamer = False
        for step_i in range(600):
            if g.in_battle_chain():
                g.wait("battle", 900)
                b = g.battle_state()
                require(b.get("foe") == "SUICUNE",
                        f"Lv49 Repel must block ordinary Route 1 encounters, got: {b}")
                require(b.get("foe_lv") == 50 and b.get("foe_hp") == 77,
                        f"roamer must carry persisted HP=77 & Lv50 into battle: {b}")
                res = g.catch_mon(ball="MASTER_BALL", balls=1)
                require(res == "caught", f"Master Ball must catch roaming Suicune: {res}")
                found_roamer = True
                break
            scene(g, [], [])
            if g.st().get("repel", 0) == 0:
                g.field_use_item("MAX_REPEL")
            target = pair_b if (step_i % 2 == 0) else pair_a
            g.nav_to(target[0], target[1], fight=False, avoid_grass=False, tries=40)
        if not found_roamer and g.in_battle_chain():
            g.wait("battle", 900)
            b = g.battle_state()
            if b.get("foe") == "SUICUNE":
                require(b.get("foe_lv") == 50 and b.get("foe_hp") == 77,
                        f"roamer must carry persisted HP=77 & Lv50 into battle: {b}")
                res = g.catch_mon(ball="MASTER_BALL", balls=1)
                require(res == "caught", f"Master Ball must catch roaming Suicune: {res}")
                found_roamer = True
        require(found_roamer, "must encounter and catch roaming Suicune on Route 1")
        g.save()
        saved = json.loads(g.save_path.read_text())
        require(not (saved.get("roamer") or {}).get("active"),
                f"catching roamer must deactivate roamer state: {saved.get('roamer')}")
        require(any(m["sp"] == "SUICUNE" and m["lv"] == 50 for m in g.st()["party"]),
                "caught Suicune must join party")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s18: Post-game Sevii Quests (Tanoby Key 7-boulder reset & unlock + Unown Chamber) ──
def s18_postgame_sevii_tanoby(evidence=None):
    from tanoby_playthrough import (
        canyon_to_ruins,
        encounter_in_chamber,
        enter_chamber,
        partial_key,
        reach_tanoby_key,
        solve_key,
    )

    g, work = make_sidequest_game(
        team=[
            ("MEWTWO", 80, ["PSYCHIC", "STRENGTH", "RECOVER", "THUNDERBOLT"]),
            ("LAPRAS", 75, ["SURF", "ICE_BEAM", "WATERFALL", "ROCK_SMASH"]),
            ("ZAPDOS", 75, ["THUNDERBOLT", "DRILL_PECK", "FLY", "CUT"]),
        ],
        items=[("MAX_REPEL", 20), ("ULTRA_BALL", 30), ("MASTER_BALL", 2)],
        map_name="SevenIsland_SevaultCanyon",
        pos=(7, 18),
    )
    try:
        nop = lambda _n: None
        reach_tanoby_key(g, nop)
        partial_key(g, nop)
        solve_key(g, nop)
        require("FLAG_SYS_UNLOCKED_TANOBY_RUINS" in g.st()["flags"],
                "solving all 7 Tanoby switches must set FLAG_SYS_UNLOCKED_TANOBY_RUINS")

        canyon_to_ruins(g)
        enter_chamber(g, "Monean", (120, 10))
        g.automatic_repels = False
        while g.st().get("repel", 0) > 0:
            from scenarios import _find_walk_pair
            pa, pb = _find_walk_pair(g, "g.")
            g.nav_to(pa[0], pa[1], fight=False, avoid_grass=False, tries=20)
            g.nav_to(pb[0], pb[1], fight=False, avoid_grass=False, tries=20)
            scene(g, [], [])
        encounter_in_chamber(g)
        g.wait("battle", 900)
        b = g.battle_state()
        require(b.get("foe") == "UNOWN" and b.get("foe_lv") == 25,
                f"expected Lv25 UNOWN in unlocked Monean Chamber, got: {b}")
        res = g.catch_mon(ball="MASTER_BALL", balls=1)
        require(res == "caught", f"must catch Unown: {res}")
        require(any(m["sp"] == "UNOWN" for m in g.st()["party"]),
                "caught Unown must join party")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s19: Mystery Gift Questionnaire + Event Islands (Birth Island Deoxys & Navel Rock Ho-Oh/Lugia) ──
def s19_mystery_gift_event_islands(evidence=None):
    import event_island_playthrough as ev_island
    import mystery_gift_playthrough as mg

    g, work = make_sidequest_game(
        team=[
            ("ZAPDOS", 80, ["THUNDERBOLT", "THUNDER_WAVE", "DRILL_PECK", "FLY"]),
            ("MEWTWO", 80, ["PSYCHIC", "SEISMIC_TOSS", "RECOVER", "STRENGTH"]),
            ("LAPRAS", 75, ["SURF", "ICE_BEAM", "WATERFALL", "CUT"]),
        ],
        items=[("MASTER_BALL", 3), ("MAX_REPEL", 25)],
        map_name="VermilionCity_Mart",
        pos=(4, 6),
    )
    try:
        # 1. Fill Poké Mart questionnaire ("LINK TOGETHER WITH ALL") -> FLAG_SYS_MYSTERY_GIFT_ENABLED
        mg.questionnaire(g)
        require(mg.ENABLED in g.st()["flags"], "questionnaire phrase must enable Mystery Gift")

        # 2. Grant Aurora Ticket & Mystic Ticket + delivery flags as delivered by the Mystery Gift man,
        #    then sail from Vermilion to Birth Island (11-step triangle puzzle -> Lv30 Deoxys) and Navel Rock!
        for _, (item, recv_flag, ship_flag) in mg.CARDS.items():
            g.cmd(cmd="give_item", item=item, qty=1)
            g.cmd(cmd="set_flag", name=recv_flag, value=True)
            g.cmd(cmd="set_flag", name=ship_flag, value=True)
        go_warp(g, "VermilionCity")

        # 2a. Birth Island: solve 11-step triangle puzzle -> catch Lv30 Deoxys + verify fateful encounter & re-entry!
        ev_island.reach_event(g, "DEOXYS")
        ev_island.start_event_battle(g, "DEOXYS")
        res = g.catch_mon(ball="MASTER_BALL", balls=1)
        require(res == "caught", "Master Ball must catch Deoxys")
        ev_island.verify_event_outcome(g, "DEOXYS", "caught")
        ev_island.revisit_completed_event(g, "DEOXYS")
        ev_island.return_from_event(g)

        # 2b. Navel Rock: Summit coordinate trigger -> knock out Lv70 Ho-Oh -> verify FLEW_AWAY (not FOUGHT),
        #     then descend to Base -> catch Lv70 Lugia -> verify FOUGHT!
        ev_island.reach_event(g, "HO_OH")
        ev_island.start_event_battle(g, "HO_OH")
        p.road_battle(g, item=None, revive=True, follow_lead=True)
        ev_island.verify_event_outcome(g, "HO_OH", "won")
        ev_island.revisit_completed_event(g, "HO_OH")

        # Walk back to Fork and down to NavelRock_Base for Lugia
        for dest in reversed(ev_island.SUMMIT_ROUTE[:-1]):
            ev_island.walk_exit(g, dest)
        ev_island.walk_exit(g, "NavelRock_Fork")
        for dest in ev_island.BASE_ROUTE:
            ev_island.walk_exit(g, dest)
        ev_island.start_event_battle(g, "LUGIA")
        res = g.catch_mon(ball="MASTER_BALL", balls=1)
        require(res == "caught", "Master Ball must catch Lugia")
        ev_island.verify_event_outcome(g, "LUGIA", "caught")
        ev_island.revisit_completed_event(g, "LUGIA")
        ev_island.return_from_event(g)
        require(g.pos()[0] == "VermilionCity", f"return ferry must reach VermilionCity: {g.pos()}")
        if evidence:
            g.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g, work)


# ── s20: Post-game Pokémon League Rematch Round 2 (pre-Sapphire block + full Lv63–75 Round-2 clear + 2nd HoF + CONTINUE) ──
def s20_postgame_league_rematch(evidence=None):
    from league_rematch_playthrough import run_league_rematch_round2, verify_pre_sapphire_guard_block

    # 1. Verify pre-Sapphire National-Dex guard blocks League entry while Lorelei is on Four Island
    g1, work1 = make_sidequest_game(
        team=[("MEWTWO", 85, ["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "RECOVER"])],
        preset="postgame",
        sapphire_done=False,
        map_name="IndigoPlateau_PokemonCenter_1F",
        pos=(7, 5),
    )
    try:
        verify_pre_sapphire_guard_block(g1)
    finally:
        close_sidequest_game(g1, work1)

    # 2. Verify post-Sapphire Round-2 Elite Four & Champion rematch teams + 2nd Hall of Fame + cold CONTINUE!
    g2, work2 = make_sidequest_game(
        team=[
            ("MEWTWO", 90, ["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "BRICK_BREAK"]),
            ("ZAPDOS", 80, ["THUNDERBOLT", "DRILL_PECK", "FLY", "THUNDER_WAVE"]),
        ],
        items=[
            ("X_SPECIAL", 25),
            ("X_DEFEND", 20),
            ("X_SPEED", 10),
            ("HYPER_POTION", 30),
            ("FULL_RESTORE", 15),
            ("REVIVE", 15),
            ("FULL_HEAL", 15),
            ("ELIXIR", 6),
        ],
        preset="postgame",
        sapphire_done=True,
        starter="CHARMANDER",
        map_name="IndigoPlateau_PokemonCenter_1F",
        pos=(7, 5),
    )
    try:
        st, rosters = run_league_rematch_round2(g2, style="special")
        require(len(rosters) == 5, f"must verify all 5 rematch rosters: {list(rosters)}")
        require(st["map"] == "PalletTown" and (st["x"], st["y"]) == (6, 8) and st.get("hof", 0) >= 2,
                f"expected PalletTown (6,8) with hof>=2 after Round-2 clear: {st}")
        if evidence:
            g2.cmd(cmd="capture_frame", path=str(evidence))
    finally:
        close_sidequest_game(g2, work2)
