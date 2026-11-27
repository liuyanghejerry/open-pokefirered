#!/usr/bin/env python3
"""Replay the Sapphire theft from a genuine Six Island checkpoint.

Controller input only: traverse Water Path/Ruin Valley, examine and CUT the
braille door, follow the four pit clues and finish the original thief scene.
Separate genuine phase checkpoints can replay recovery and the Network Machine
handover. Each report names only the leg it actually exercised.
"""

import argparse
import hashlib
import json
import shutil
import time
from pathlib import Path

from frlg import Game, require
from field_text_snapshot import decode_field_text
from spin_route import plan as plan_spin_route
from playthrough_frlg import (
    enter_warp, league_boost, nurse_heal, pick_field_move, road_battle, road_item, saved_var,
    seeker_heal_lead, settle_field, walk,
)

PITS = (
    ("SixIsland_DottedHole_B1F", (6, 5), (6, 7)),
    ("SixIsland_DottedHole_B2F", (6, 1), (6, 7)),
    ("SixIsland_DottedHole_B3F", (1, 5), (6, 7)),
    ("SixIsland_DottedHole_B4F", (11, 5), (6, 7)),
    ("SixIsland_DottedHole_SapphireRoom", (6, 9), (5, 9)),
)



def quest_battle(g, item=None, revive=True, observe=None):
    # Rock attacks punish the Fire/Flying lead fourfold. Use the shared
    # preparation driver: each item gives the opponent a turn, so a faint
    # must hand control to the replacement/revival driver before another use.
    for _ in range(300):
        st = g.st()
        b = st.get("battle") or {}
        if b.get("phase") in ("menu", "switch") or st["mode"] == "dbattle":
            break
        g.tap("a")
    plan = ()
    if (g.st().get("battle") or {}).get("trainer") == "RUIN MANIAC STANLY":
        plan = (("X_DEFEND", 2), ("X_ATTACK", 1))
    state = g.st()
    owners = {state.get("script"), (state.get("script_pos") or [""])[0]}
    admin1 = "FiveIsland_RocketWarehouse_EventScript_Admin1" in owners
    admin2 = "FiveIsland_RocketWarehouse_EventScript_Admin2" in owners
    if admin1 or admin2:
        plan = (("X_DEFEND", 2), ("X_ATTACK", 2))
    if plan:
        league_boost(g, boost=plan, mark=g.whiteouts, item=road_item(g))
    road_battle(g, item=road_item(g), floor=0.6 if admin2 else 0.3,
                revive=True, follow_lead=True, observe=observe)


def quest_walk(g, x, y, tries=80):
    return walk(g, x, y, tries=tries, item=road_item(g), elev_aware=True,
                revive=True, battle_handler=quest_battle)


def cross_land(g, stand, direction, dest):
    quest_walk(g, *stand)
    g.face(direction)
    for _ in range(6):
        g.d.press(direction)
        g.step(24)
        if g.st()["map"] == dest:
            scene(g, [], [])
            g.wait("control_ready", 600)
            return
    raise AssertionError(f"the actual connection to {dest} did not cross: {g.pos()}")


def observe_field_text(state, texts):
    owner = state.get("native_field_message") or {}
    printer = owner.get("printer") or {}
    lines = ([decode_field_text(printer["raw"])]
             if owner.get("script_owner") and printer.get("raw") is not None
             else state.get("dtext") or [])
    for line in lines:
        if line not in texts:
            texts.append(line)


def scene(g, texts, braille, budget=1600, *, stop_when=None):
    # Observe real printer ownership, including raw original-script messages.
    # Braille remains a separate screen and must still be sampled each callback.
    for _ in range(budget * 8):
        st = g.st()
        owner = st.get("native_field_message") or {}
        printer = owner.get("printer") or {}
        observe_field_text(st, texts)
        if st.get("braille") and st["braille"] not in braille:
            braille.append(st["braille"])
            g.cmd(cmd="capture_frame", path=str(g.save_path.parent /
                  f"braille-{len(braille):02d}.png"))
        if stop_when is not None and stop_when(st):
            return
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")):
            return
        if g.in_battle_chain(st):
            quest_battle(g, observe=lambda state: observe_field_text(state, texts))
        elif st["mode"] in ("menu", "name", "evolution"):
            g.tap("b")
        else:
            interaction = st.get("field_interaction")
            require(interaction is not None, "scene requires actual field interaction ownership")
            require(not interaction.get("error"),
                    f"field script error: {interaction.get('error')}")
            dialogue = interaction.get("dialogue") or {}
            choice = interaction.get("yes_no") or dialogue.get("yes_no")
            # A script multichoice owns its own window after waitmessage;
            # its finished printer no longer requests an A acknowledgement.
            # Callers selecting a particular row can still yield via stop_when.
            ack = (choice.get("input_ready", False) if choice is not None else
                   bool(st.get("mchoice") or interaction.get("terminal_button")
                        or dialogue.get("ack_ready") or dialogue.get("awaiting_choice")
                        or (owner.get("script_owner") and printer.get("waiting_new_ab"))))
            if ack:
                g.tap("a", gap=1)
            else:
                g.step(1)
    raise AssertionError(f"the scene did not finish at {g.pos()}")


def examine(g, texts, braille, *, budget=1600):
    # Walking onto the stand can first start an unrelated field script (e.g.
    # Repel wore off). Finish that owner before issuing the examination A.
    scene(g, texts, braille, budget=budget)
    g.face("up")
    g.tap("a", gap=1)
    scene(g, texts, braille, budget=budget)


def sapphire_theft(g, checkpoint, texts, braille):
    require(g.st()["map"] == "SixIsland", "start on Six Island")
    require(saved_var(g, "VAR_MAP_SCENE_MT_EMBER_EXTERIOR") == 2,
            "the first warehouse password scene must be complete")
    require(saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 5,
            "CELIO must have exchanged the Ruby")
    require("FLAG_HIDE_RUIN_VALLEY_SCIENTIST" in g.st()["flags"],
            "finish Lorelei's poacher scene before visiting the door")
    require("FLAG_LEARNED_YES_NAH_CHANSEY" not in g.st()["flags"],
            "the theft must still be ahead")
    enter_warp(g, (11, 11), "up", expect_map="SixIsland_PokemonCenter_1F")
    settle_field(g, frames=1600)
    nurse_heal(g, "SixIsland_PokemonCenter_1F", stand=(7, 4))
    enter_warp(g, (7, 8), "down", expect_map="SixIsland")
    # Neighbor collision admits the eastern seam at row 13; the apparently
    # open southern border faces Water Path walls. Native offsets are -40/80.
    cross_land(g, (23, 13), "right", "SixIsland_WaterPath")
    require(g.pos() == ("SixIsland_WaterPath", 0, 53), "native connection offset")
    cross_land(g, (0, 89), "left", "SixIsland_RuinValley")
    require(g.pos() == ("SixIsland_RuinValley", 47, 9), "native connection offset")
    quest_walk(g, 24, 25)
    checkpoint("ruin_valley_door")
    require(g.npc_at(24, 25) is None, "Lorelei's result clears the scientist")
    examine(g, texts, braille)
    require("CUT" in braille, "the original door clue must read CUT")
    require("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE" not in g.st()["flags"],
            "examining the dots must not open the door")
    slot = next(i for i, mon in enumerate(g.st()["party"]) if "CUT" in mon["moves"])
    g.face("up")
    pick_field_move(g, "CUT", slot=slot)
    g.step(240)
    settle_field(g, frames=1000)
    require("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE" in g.st()["flags"],
            "party-menu CUT must open the actual door")
    enter_warp(g, (24, 24), "up", expect_map="SixIsland_DottedHole_1F")
    checkpoint("dotted_hole_1f")
    for dest, pit, landing in PITS:
        previous = g.st()["map"]
        g.nav_to(*pit, tries=160, item=road_item(g))
        g.step(180)
        scene(g, texts, braille)
        g.wait("control_ready", 600)
        require(g.pos() == (dest, *landing),
                f"pit {previous} {pit} must land at {dest} {landing}: {g.pos()}")
        checkpoint(dest.rsplit("_", 1)[-1].lower())
        clue = {"SixIsland_DottedHole_B1F": "UP", "SixIsland_DottedHole_B2F": "LEFT",
                "SixIsland_DottedHole_B3F": "RIGHT", "SixIsland_DottedHole_B4F": "DOWN"}.get(dest)
        if clue:
            walk(g, 6, 6, tries=120)
            old = len(braille)
            examine(g, texts, braille)
            require(clue in braille[old:], f"the original braille clue must read {clue}")
    theft_scene(g, checkpoint, texts, braille)


def theft_scene(g, checkpoint, texts, braille):
    require(g.st()["map"] == "SixIsland_DottedHole_SapphireRoom", "start in the actual room")
    require("FLAG_LEARNED_YES_NAH_CHANSEY" not in g.st()["flags"],
            "arrival at the gem must not skip the thief scene")
    walk(g, 7, 8, tries=300, item=road_item(g))
    examine(g, texts, braille, budget=2400)
    require("FLAG_LEARNED_YES_NAH_CHANSEY" in g.st()["flags"],
            "the last thief dialogue must teach the second password")
    require(g.bag_count("SAPPHIRE") == 0, "the thief takes the gem before the bag")
    require(not any(n["script"] in (
        "SixIsland_DottedHole_SapphireRoom_EventScript_Sapphire",
        "SixIsland_DottedHole_SapphireRoom_EventScript_Thief") for n in g.d.npcs()),
        "gem and thief must leave through their original scene")
    joined = " ".join(" ".join(texts).split())
    require("found a SAPPHIRE" in joined, "original pickup text")
    require("tailing you" in joined, "original thief taunt")
    require("Yes, nah, CHANSEY" in joined, "original second password text")
    checkpoint("sapphire_stolen")


def sail(g, current, dest):
    """Select the original ferry's paged list, which omits this island."""
    if current == "VermilionCity":
        from playthrough_frlg import VERMILION_PIER_STAND
        require(g.pos()[0] == current, "start at the actual Kanto ferry city")
        quest_walk(g, *VERMILION_PIER_STAND)
    else:
        quest_walk(g, 8, 5)
    g.face("down")
    # Kanto boards through its coordinate-event row; island harbors use
    # the sailor interaction. Both hand off to the same Rainbow Pass menu.
    g.tap("down" if current == "VermilionCity" else "a")
    for _ in range(100):
        if g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage1", 3]:
            break
        g.tap("a")
    require(g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage1", 3],
            "the native ferry menu must open")
    page1 = [n for n in ("VermilionCity", "OneIsland", "TwoIsland", "ThreeIsland",
                         "FourIsland") if n != current][:4] + ["MORE", "EXIT"]
    # The native second page begins at FIVE when departing islands 1-4,
    # and at FOUR when departing islands 5-7, then fills three destinations.
    second = (("FourIsland", "FiveIsland", "SixIsland", "SevenIsland")
              if current in ("FiveIsland", "SixIsland", "SevenIsland")
              else ("FiveIsland", "SixIsland", "SevenIsland"))
    page2 = [n for n in second
             if n != current][:3] + ["MORE", "EXIT"]
    choice = dest if dest in page1 else "MORE"
    for _ in range(page1.index(choice)):
        g.tap("down")
    g.tap("a")
    if choice == "MORE":
        for _ in range(100):
            if g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage2", 3]:
                break
            g.step(4)
        require(g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage2", 3],
                "MORE must open page two")
        for _ in range(page2.index(dest)):
            g.tap("down")
        g.tap("a")
    settle_field(g, frames=1600)
    landing = dest if dest == "VermilionCity" else dest + "_Harbor"
    require(g.st()["map"] == landing, "the ferry must sail to the native destination")


def network_to_cerulean(g, checkpoint, texts, braille):
    """Return from the genuine final handover through the ferry and roads."""
    from playthrough_frlg import road_to_cerulean, cerulean_center
    require(g.st()["map"] == "OneIsland_PokemonCenter_1F", "start after CELIO")
    # The handover ends at 6; the original OnTransition advances to 7 after
    # leaving and reentering the center. Both are completed Network saves.
    require(saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") in (6, 7),
            "the Network Machine scene must be complete")
    require("FLAG_HIDE_CERULEAN_CAVE_GUARD" in g.st()["flags"], "CELIO opened the cave")
    nurse_heal(g, "OneIsland_PokemonCenter_1F", stand=(5, 4))
    enter_warp(g, (9, 9), "down", expect_map="OneIsland")
    enter_warp(g, (12, 18), "down", expect_map="OneIsland_Harbor")
    sail(g, "OneIsland", "VermilionCity")
    checkpoint("vermilion_return")
    road_to_cerulean(g, item=road_item(g))
    cerulean_center(g)
    require(g.st()["map"] == "CeruleanCity", "normal road returns to Cerulean")
    checkpoint("cerulean_return")


def cerulean_cave_entry(g, checkpoint, texts, braille):
    """Surf back from Nugget Bridge and physically cross the opened cave door."""
    from icefall_playthrough import surf_walk
    from playthrough_frlg import cerulean_to_route24, spray_repel
    require(g.st()["map"] == "CeruleanCity", "genuine Cerulean return checkpoint")
    require("FLAG_HIDE_CERULEAN_CAVE_GUARD" in g.st()["flags"], "native final scene removed the guard")
    spray_repel(g)
    cerulean_to_route24(g)
    checkpoint("route24_river")
    grid = g.grid()
    target = None
    for x, cell in enumerate(grid["grid"][-1]):
        if cell != "~":
            continue
        tile = (x, grid["h"] - 1)
        try:
            g.bfs(grid, (g.st()["x"], g.st()["y"]), tile, water=True,
                  blocked={(n["x"], n["y"]) for n in g.d.npcs()})
        except AssertionError:
            continue
        target = tile
        break
    require(target is not None, "the western river must reach Cerulean's connected water")
    surf_walk(g, *target)
    g.face("down")
    for _ in range(6):
        g.d.press("down")
        g.step(24)
        if g.st()["map"] == "CeruleanCity":
            break
    require(g.st()["map"] == "CeruleanCity", "the normal river connection crosses south")
    scene(g, texts, braille)
    g.wait("control_ready", 600)
    walk(g, 1, 13, water=True, item=road_item(g), elev_aware=True)
    require(g.npc_at(1, 13) is None, "the guard's real tile is now passable")
    checkpoint("cerulean_cave_door")
    enter_warp(g, (1, 12), "up", expect_map="CeruleanCave_1F")
    checkpoint("cerulean_cave_entry")


def recover_sapphire(g, checkpoint, texts, braille):
    require(g.st()["map"] in ("SixIsland_DottedHole_SapphireRoom", "SixIsland_Harbor"),
            "resume after the real theft or at the genuine return harbor")
    require("FLAG_LEARNED_YES_NAH_CHANSEY" in g.st()["flags"], "second password required")
    require(g.bag_count("SAPPHIRE") == 0, "the gem is still with GIDEON")
    if g.st()["map"] == "SixIsland_DottedHole_SapphireRoom":
        enter_warp(g, (11, 7), "up", expect_map="SixIsland_DottedHole_1F")
        quest_walk(g, 13, 6)
        g.face("down")
        g.d.press("down")
        g.step(36)
        scene(g, texts, braille)
        g.wait("control_ready", 600)
        require(g.pos() == ("SixIsland_DottedHole_1F", 13, 8), "the native south ledge landing")
        enter_warp(g, (6, 9), "down", expect_map="SixIsland_RuinValley")
        checkpoint("dotted_hole_exit")
        cross_land(g, (47, 9), "right", "SixIsland_WaterPath")
        require(g.pos() == ("SixIsland_WaterPath", 0, 89), "reverse valley offset")
        cross_land(g, (0, 53), "left", "SixIsland")
        require(g.pos() == ("SixIsland", 23, 13), "reverse town offset")
        enter_warp(g, (11, 23), "down", expect_map="SixIsland_Harbor")
    sail(g, "SixIsland", "FiveIsland")
    enter_warp(g, (8, 2), "up", expect_map="FiveIsland")
    checkpoint("five_island")
    enter_warp(g, (18, 6), "up", expect_map="FiveIsland_PokemonCenter_1F")
    nurse_heal(g, "FiveIsland_PokemonCenter_1F", stand=(7, 4))
    checkpoint("five_island_restored")
    enter_warp(g, (7, 8), "down", expect_map="FiveIsland")
    # The native connection has zero offset. Find a floor pair on the seam
    # through read-only map metadata, then walk there normally.
    grid = g.grid()
    candidates = [y for y, row in enumerate(grid["grid"]) if row[-1] == "."]
    last = None
    for y in candidates:
        try:
            cross_land(g, (grid["w"] - 1, y), "right", "FiveIsland_Meadow")
            break
        except AssertionError as error:
            last = error
            require(g.st()["map"] == "FiveIsland", "a failed seam must remain in town")
    require(g.st()["map"] == "FiveIsland_Meadow", f"no meadow connection: {last}")
    warehouse_leg(g, checkpoint, texts, braille)


def warehouse_admin2(g, checkpoint, texts, braille):
    if "FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE" in g.st()["flags"]:
        return
    seeker_heal_lead(g, floor=0.8)
    lead = g.st()["party"][0]
    if lead.get("status") != "None" and g.bag_count("FULL_HEAL"):
        g.field_use_item("FULL_HEAL", slot=0)
    quest_walk(g, 24, 11)
    scene(g, texts, braille)
    if "FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE" not in g.st()["flags"]:
        g.face("right")
        g.tap("a")
        scene(g, texts, braille, budget=6000)
    require("FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE" in g.st()["flags"],
            "the second admin's original defeat scene must finish")
    require("FLAG_HIDE_FIVE_ISLAND_ROCKETS" in g.st()["flags"],
            "the remaining warehouse Rockets must depart")
    g.save()
    require("TEAM_ROCKET_ADMIN_2" in json.loads(g.save_path.read_text())["defeated_trainers"],
            "the second admin's original battle must be won")
    checkpoint("warehouse_rockets_departed")


def automatic_admin_scene(g, checkpoint, texts, braille):
    require(g.st()["map"] == "FiveIsland_RocketWarehouse", "real warehouse checkpoint")
    require((saved_var(g, "VAR_MAP_SCENE_ROCKET_WAREHOUSE") or 0) == 0, "coordinate scene remains armed")
    require("FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE" not in g.st()["flags"], "admin not yet defeated")
    quest_walk(g, 24, 12)
    checkpoint("native_admin_approach")
    g.face("up")
    g.d.press("up")
    g.step(20)
    scene(g, texts, braille, budget=6000)
    require(saved_var(g, "VAR_MAP_SCENE_ROCKET_WAREHOUSE") == 1, "native turn scene finishes")
    for flag in ("FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE", "FLAG_HIDE_FIVE_ISLAND_ROCKETS"):
        require(flag in g.st()["flags"], f"automatic battle and departure set {flag}")
    g.save()
    require("TEAM_ROCKET_ADMIN_2" in json.loads(g.save_path.read_text())["defeated_trainers"],
            "automatic sight starts the actual ADMIN_2 battle")
    checkpoint("warehouse_rockets_departed")


def warehouse_leg(g, checkpoint, texts, braille):
    require(g.st()["map"] == "FiveIsland_Meadow", "start on the actual meadow")
    require("FLAG_LEARNED_YES_NAH_CHANSEY" in g.st()["flags"], "the original theft taught the second password")
    require(saved_var(g, "VAR_MAP_SCENE_MT_EMBER_EXTERIOR") == 2, "the original first-password scene finished")
    require(g.bag_count("SAPPHIRE") == 0, "recover the gem through GIDEON's battle")
    quest_walk(g, 14, 6, tries=80)
    quest_walk(g, 19, 11, tries=80)
    g.face("down")
    if g.npc_at(19, 12) is not None:
        slot = next(i for i, mon in enumerate(g.st()["party"]) if "CUT" in mon["moves"])
        pick_field_move(g, "CUT", slot=slot)
        g.step(240)
        settle_field(g, frames=1000)
        require(g.npc_at(19, 12) is None, "normal CUT clears the coast tree")
    checkpoint("meadow_tree_cut")
    quest_walk(g, 12, 22)
    require("FLAG_UNLOCKED_ROCKET_WAREHOUSE" not in g.st()["flags"], "door starts locked")
    g.face("up")
    g.tap("a")
    scene(g, texts, braille)
    require("FLAG_UNLOCKED_ROCKET_WAREHOUSE" in g.st()["flags"], "the original password script opens the door")
    enter_warp(g, (12, 21), "up", expect_map="FiveIsland_RocketWarehouse")
    require(g.pos() == ("FiveIsland_RocketWarehouse", 24, 25), "native warehouse landing")
    checkpoint("warehouse_entry")
    warehouse_maze(g, checkpoint, texts, braille)


def spin_walk(g, goal, texts, braille, budget=512, checkpoint=None):
    """Issue real Dpad inputs between controllable, source-derived endpoints."""
    for _ in range(budget):
        scene(g, texts, braille)
        grid = g.grid()
        require(not grid['forced_movement'], 'finish the preceding spin before planning')
        state = g.st()
        require(state['map'] == 'FiveIsland_RocketWarehouse', 'spin route stays in warehouse')
        start = state['x'], state['y']
        if start == goal:
            return
        blocked = {(npc['x'], npc['y']) for npc in g.d.npcs()}
        route = plan_spin_route(grid, start, goal, blocked)
        _, pad, wanted = route[0]
        battles_before = g.battles
        g.face(pad)
        require(g.pos() == ('FiveIsland_RocketWarehouse', *start),
                'turn must finish without leaving the source stand')
        g.d.press(pad)
        g.step(24)
        for _ in range(2048):
            scene(g, texts, braille)
            if not g.grid()['forced_movement']:
                break
            g.step(8)
        else:
            raise AssertionError(f'forced spin did not release after input {start} {pad}')
        require(g.pos() == ('FiveIsland_RocketWarehouse', *wanted),
                f'spin landing after {start} {pad}: {g.pos()}, expected {wanted}')
        if checkpoint is not None and g.battles > battles_before:
            checkpoint(f'warehouse_after_battle_{g.battles:02d}')
    raise AssertionError(f'spin route did not reach {goal}: {g.pos()}')


def wait_warehouse_admin2(g, texts, braille, callbacks=120):
    # The coordinate script releases during ScriptContext, after this frame's
    # CB1 already ran. Original ProcessPlayerFieldInput checks trainer sight
    # on the following callback, even without a fresh direction or talk A.
    for _ in range(callbacks):
        state = g.st()
        if "FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE" in state["flags"]:
            return
        if g.in_battle_chain(state) or state.get("script") or state.get("locked"):
            scene(g, texts, braille, budget=6000)
        else:
            g.step(1)
    require(False, "the native coordinate turn and sight must complete ADMIN_2 without talking")


def warehouse_maze(g, checkpoint, texts, braille):
    """Follow full original spin chains, then the mandatory admin scene."""
    require(g.st()["map"] == "FiveIsland_RocketWarehouse", "real warehouse entry")
    spin_walk(g, (24, 12), texts, braille, checkpoint=checkpoint)
    checkpoint("warehouse_admin_approach")
    if g.bag_count("FULL_RESTORE") < 4:
        warehouse_resupply(g, checkpoint, texts, braille)
        spin_walk(g, (24, 12), texts, braille, checkpoint=checkpoint)
    spin_walk(g, (24, 11), texts, braille, checkpoint=checkpoint)
    wait_warehouse_admin2(g, texts, braille)
    require("FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE" in g.st()["flags"],
            "the native coordinate turn and sight must complete ADMIN_2 without talking")
    checkpoint("warehouse_rockets_departed")
    spin_walk(g, (27, 5), texts, braille, checkpoint=checkpoint)
    checkpoint("gideon_approach")
    examine(g, texts, braille, budget=6000)
    require("FLAG_RECOVERED_SAPPHIRE" in g.st()["flags"], "GIDEON's defeat script recovers the gem")
    require(g.bag_count("SAPPHIRE") == 1, "GIDEON gives exactly one SAPPHIRE")
    g.save()
    require("SCIENTIST_GIDEON" in json.loads(g.save_path.read_text())["defeated_trainers"],
            "the original GIDEON battle must be won")
    checkpoint("sapphire_recovered")


def warehouse_to_five(g, checkpoint, texts, braille):
    if g.st()["map"] == "FiveIsland_RocketWarehouse":
        # Admin 1 reverses the east shaft's entry. The western shaft retains its
        # south-facing arrows and carries the player toward the exit side.
        spin_walk(g, (24, 24), texts, braille)
        enter_warp(g, (24, 25), "down", expect_map="FiveIsland_Meadow")
        checkpoint("warehouse_exit")
    require(g.st()["map"] == "FiveIsland_Meadow", "start on the genuine warehouse exit")
    if g.pos() not in (("FiveIsland_Meadow", 0, 11), ("FiveIsland_Meadow", 0, 12)):
        # The defeated grunt returns to (11,27) on map entry. Pass on the east
        # side instead of letting a whole-map fallback try to walk through him.
        quest_walk(g, 12, 26)
        quest_walk(g, 12, 28)
        quest_walk(g, 13, 29)
        # Cut trees can return after leaving the map. Reopen the coast from its
        # southern side instead of asking navigation to bypass a solid tree.
        quest_walk(g, 19, 13)
        if g.npc_at(19, 12) is not None:
            g.face("up")
            slot = next(i for i, mon in enumerate(g.st()["party"]) if "CUT" in mon["moves"])
            pick_field_move(g, "CUT", slot=slot)
            g.step(240)
            settle_field(g, frames=1000)
            require(g.npc_at(19, 12) is None, "CUT reopens the returning coast")
        quest_walk(g, 14, 6)
    cross_land(g, (0, 12), "left", "FiveIsland")


def warehouse_resupply(g, checkpoint, texts, braille):
    """Take the admin's offered shortcut to heal PP and buy real supplies."""
    warehouse_to_five(g, checkpoint, texts, braille)
    enter_warp(g, (18, 6), "up", expect_map="FiveIsland_PokemonCenter_1F")
    nurse_heal(g, "FiveIsland_PokemonCenter_1F", stand=(7, 4))
    enter_warp(g, (7, 8), "down", expect_map="FiveIsland")
    enter_warp(g, (12, 14), "down", expect_map="FiveIsland_Harbor")
    sail(g, "FiveIsland", "SixIsland")
    enter_warp(g, (8, 2), "up", expect_map="SixIsland")
    enter_warp(g, (20, 11), "up", expect_map="SixIsland_Mart")
    quest_walk(g, 4, 3)
    g.face("left")
    g.tap("a")
    for _ in range(100):
        if g.st().get("shop"):
            break
        g.tap("a")
    require(g.st().get("shop"), "the native clerk opens the shop")
    qty = min(6, g.st()["money"] // 3000)
    require(qty >= 4, "earn enough ordinary prize money for the remaining battles")
    g.shop_buy("FULL_RESTORE", qty)
    for _ in range(100):
        if not g.st().get("shop"):
            break
        g.tap("b")
    scene(g, texts, braille)
    checkpoint("six_island_supplies")
    enter_warp(g, (4, 7), "down", expect_map="SixIsland")
    enter_warp(g, (11, 23), "down", expect_map="SixIsland_Harbor")
    sail(g, "SixIsland", "FiveIsland")
    enter_warp(g, (8, 2), "up", expect_map="FiveIsland")
    grid = g.grid()
    for y, row in enumerate(grid["grid"]):
        if row[-1] != ".":
            continue
        try:
            cross_land(g, (grid["w"] - 1, y), "right", "FiveIsland_Meadow")
            break
        except AssertionError:
            require(g.st()["map"] == "FiveIsland", "failed seam stays in town")
    require(g.st()["map"] == "FiveIsland_Meadow", "normal meadow connection")
    quest_walk(g, 14, 6)
    quest_walk(g, 19, 11)
    if g.npc_at(19, 12) is not None:
        g.face("down")
        slot = next(i for i, mon in enumerate(g.st()["party"]) if "CUT" in mon["moves"])
        pick_field_move(g, "CUT", slot=slot)
        g.step(240)
        settle_field(g, frames=1000)
    quest_walk(g, 12, 22)
    require("FLAG_UNLOCKED_ROCKET_WAREHOUSE" in g.st()["flags"], "the door stays unlocked")
    enter_warp(g, (12, 21), "up", expect_map="FiveIsland_RocketWarehouse")
    spin_walk(g, (24, 12), texts, braille)
    checkpoint("warehouse_resupplied")


def return_to_celio(g, checkpoint, texts, braille):
    require(g.st()["map"] in ("FiveIsland_RocketWarehouse", "FiveIsland_Meadow"),
            "resume at the actual warehouse or its genuine exit")
    require(g.bag_count("SAPPHIRE") == 1, "carry GIDEON's recovered gem")
    require(saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 5,
            "the Network Machine must still await the Sapphire")
    if "FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE" not in g.st()["flags"]:
        lead = g.st()["party"][0]
        if (g.bag_count("FULL_RESTORE") < 4 or lead["hp"] < lead["max"] * 0.8
                or lead.get("status") != "None" or not all(lead["pp"])):
            warehouse_resupply(g, checkpoint, texts, braille)
    warehouse_admin2(g, checkpoint, texts, braille)
    warehouse_to_five(g, checkpoint, texts, braille)
    enter_warp(g, (12, 14), "down", expect_map="FiveIsland_Harbor")
    sail(g, "FiveIsland", "OneIsland")
    enter_warp(g, (8, 2), "up", expect_map="OneIsland")
    enter_warp(g, (14, 5), "up", expect_map="OneIsland_PokemonCenter_1F")
    quest_walk(g, 15, 7)
    checkpoint("celio_approach")


def deliver_sapphire(g, checkpoint, texts, braille):
    return_to_celio(g, checkpoint, texts, braille)
    celio_handover(g, checkpoint, texts, braille)


def celio_handover(g, checkpoint, texts, braille):
    require(g.pos() == ("OneIsland_PokemonCenter_1F", 15, 7), "genuine CELIO approach")
    require(g.bag_count("SAPPHIRE") == 1, "carry the recovered gem")
    require(saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 5,
            "CELIO still awaits the gem")
    g.face("up")
    g.tap("a")
    scene(g, texts, braille, budget=6000)
    require(g.bag_count("SAPPHIRE") == 0, "CELIO consumes the delivered gem")
    require(saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 6,
            "the original scene must finish at state six")
    for flag in ("FLAG_SYS_CAN_LINK_WITH_RS", "FLAG_HIDE_CERULEAN_CAVE_GUARD",
                 "FLAG_HIDE_LORELEI_IN_HER_HOUSE"):
        require(flag in g.st()["flags"], f"the original final scene sets {flag}")
    # Original raw strings retain their authored line breaks (including
    # "handed the SAPPHIRE\nto CELIO"). Compare the words while keeping the
    # unmodified pages in the captured transcript.
    joined = " ".join(" ".join(texts).split())
    for line in ("handed the SAPPHIRE to CELIO", "linked up with LANETTE",
                 "Network Machine is fully operational"):
        require(line in joined, f"the original handover dialogue includes {line}")
    g.save()
    saved = json.loads(g.save_path.read_text())
    roamer = saved.get("roamer")
    starter = dict(saved.get("vars", [])).get("VAR_STARTER_MON", 0)
    expected = {0: "ENTEI", 1: "RAIKOU", 2: "SUICUNE"}.get(starter, "ENTEI")
    require(roamer and roamer.get("active") and roamer.get("level") == 50,
            f"the original scene initializes a level-50 roamer: {roamer}")
    require(roamer.get("species") == expected, f"the beast matches the actual starter: {roamer}")
    checkpoint("network_operational")



def cave_ladder(g, tile, dest):
    """Approach a native cave ladder from a reachable live-grid side."""
    from icefall_playthrough import surf_walk
    from playthrough_frlg import step_off_warp
    # The native stair's surrounding tiles vary; select a reachable side
    # from the live grid rather than inventing a fixed south approach.
    step_off_warp(g)
    grid = g.grid()
    start = g.pos()[1:]
    blocked = {(n["x"], n["y"]) for n in g.d.npcs()}
    choices = []
    for dx, dy, direction in ((0,1,"up"),(0,-1,"down"),(1,0,"left"),(-1,0,"right")):
        goal = (tile[0]+dx, tile[1]+dy)
        if not (0 <= goal[0] < grid["w"] and 0 <= goal[1] < grid["h"]):
            continue
        if grid["grid"][goal[1]][goal[0]] not in ".g":
            continue
        try:
            path = g.bfs(grid, start, goal, blocked=blocked, elev_aware=True, water=True)
        except AssertionError:
            continue
        choices.append((len(path), goal, direction, path))
    require(choices, f"no reachable native ladder side at {tile}: {g.pos()}")
    _, goal, direction, path = min(choices)
    if any(grid["grid"][y][x] == "~" for x,y in path):
        surf_walk(g, *goal, elev_aware=True)
    else:
        quest_walk(g, *goal)
    enter_warp(g, tile, direction, expect_map=dest, item=road_item(g))


def cerulean_cave_mewtwo(g, checkpoint, texts, braille):
    """Reach and catch the static Mewtwo using the genuine entry party/bag."""
    from icefall_playthrough import surf_walk
    from playthrough_frlg import step_off_warp, spray_repel, leave_map_by_warp, cerulean_center, cerulean_mart
    require(g.st()["map"] == "CeruleanCave_1F", "start from the actual cave entry")
    require("FLAG_FOUGHT_MEWTWO" not in g.st()["flags"], "Mewtwo must still be ahead")
    require(g.bag_count("MASTER_BALL") == 1, "use the Master Ball already earned at Silph")
    if g.bag_count("REPEL") + g.bag_count("SUPER_REPEL") + g.bag_count("MAX_REPEL") < 8:
        # The genuine entry party has no Repels left. Buy them in the real
        # town, restore PP with the nurse, then return through the river.
        leave_map_by_warp(g, "CeruleanCity", item=road_item(g))
        # The cave's riverbank joins town through Route24, not within the
        # city's own walkable component. Reverse the genuine entry crossing.
        surf_walk(g, 16, 0)
        g.face("up")
        for _ in range(6):
            g.d.press("up")
            g.step(24)
            if g.st()["map"] == "Route24":
                break
        require(g.st()["map"] == "Route24", "the river crosses north to Route24")
        g.wait("control_ready",600)
        walk(g, 8, 15, water=True, elev_aware=True, item=road_item(g))
        cross_land(g, (11,39), "down", "CeruleanCity")
        cerulean_center(g)
        cerulean_mart(g, potions=0, balls=0, repels=12)
        checkpoint("cerulean_cave_resupplied")
        cerulean_cave_entry(g, checkpoint, texts, braille)

    spray_repel(g)
    cave_ladder(g, (24, 11), "CeruleanCave_2F")
    checkpoint("cerulean_cave_2f")
    cave_ladder(g, (5, 6), "CeruleanCave_1F")
    checkpoint("cerulean_cave_west_ladder")
    cave_ladder(g, (1, 7), "CeruleanCave_B1F")
    checkpoint("cerulean_cave_b1f")
    step_off_warp(g)
    surf_walk(g, 7, 13, elev_aware=True)
    checkpoint("mewtwo_approach")
    g.face("up")
    g.tap("a")
    for _ in range(600):
        st = g.st()
        for line in st.get("dtext") or []:
            if line not in texts:
                texts.append(line)
        if st.get("battle"):
            break
        g.tap("a")
    b = g.battle_state()
    require(b and b.get("foe") == "MEWTWO" and b.get("foe_lv") == 70,
            f"the original static encounter must start: {b}")
    checkpoint_bag = g.bag_count("MASTER_BALL")
    require(g.catch_mon(ball="MASTER_BALL", balls=1, weaken=False) == "caught",
            "the earned Master Ball must capture Mewtwo")
    scene(g, texts, braille)
    settle_field(g, frames=1600)
    require(g.bag_count("MASTER_BALL") == checkpoint_bag - 1, "the real ball is consumed")
    require("FLAG_FOUGHT_MEWTWO" in g.st()["flags"], "the original encounter script completes")
    g.save()
    saved = json.loads(g.save_path.read_text())
    mons = list(saved.get("party", []))
    for box in saved.get("pc_boxes", []):
        mons.extend(mon for mon in box.get("mons", []) if mon)
    require(any(mon.get("species") == "MEWTWO" and mon.get("level") == 70 for mon in mons),
            "the caught level-70 Mewtwo is retained in party or PC")
    checkpoint("mewtwo_caught")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checkpoint", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--from", dest="start", choices=("six_island", "sapphire_room", "sapphire_stolen", "sapphire_recovered", "six_harbor", "five_meadow", "warehouse_exit", "meadow_return", "warehouse_reentry", "celio_approach", "warehouse_automatic_admin", "network_operational", "cerulean_return", "cerulean_cave_entry"),
                        default="six_island", help="resume only from a genuine phase checkpoint")
    parser.add_argument("--continue-to-network", action="store_true",
                        help="continue the same real-input run through recovery and CELIO's handover")
    args = parser.parse_args()
    require(not (args.continue_to_network and args.start in ("warehouse_automatic_admin", "network_operational", "cerulean_return", "cerulean_cave_entry")),
            "this phase has its own endpoint; do not combine it with --continue-to-network")
    source, output = args.checkpoint.resolve(), args.output.resolve()
    require(source.is_file(), "input checkpoint missing")
    require(not output.exists() or not any(output.iterdir()), "use an empty output directory")
    output.mkdir(parents=True, exist_ok=True)
    sha = hashlib.sha256(source.read_bytes()).hexdigest()
    shutil.copyfile(source, output / "play.json")
    g = Game(save_path=output / "play.json", trace=output / "protocol.jsonl")
    start = time.monotonic()
    finish = {"five_meadow": "sapphire_recovered", "sapphire_stolen": "sapphire_recovered", "six_harbor": "sapphire_recovered",
              "sapphire_recovered": "network_operational", "warehouse_exit": "network_operational", "meadow_return": "network_operational", "warehouse_reentry": "network_operational", "celio_approach": "network_operational", "warehouse_automatic_admin": "rockets_departed", "network_operational": "cerulean_return", "cerulean_return": "cerulean_cave_entry", "cerulean_cave_entry": "mewtwo_caught"}.get(args.start, "sapphire_theft")
    if args.continue_to_network:
        finish = "network_operational"
    report = {"status": "running", "scope": f"{args.start}_to_{finish}",
              "source": str(source), "sha256": sha, "stages": [], "texts": [], "braille": []}

    def checkpoint(name):
        settle_field(g, frames=1000)
        g.save()
        occurrence = 1 + sum(stage["name"] == name for stage in report["stages"])
        stem = name if occurrence == 1 else f"{name}-{occurrence:02d}"
        saved = output / f"{stem}.json"
        shutil.copyfile(g.save_path, saved)
        g.cmd(cmd="capture_frame", path=str(output / f"{stem}.png"))
        report["stages"].append({"name": name, "file": saved.name,
                                 "sha256": hashlib.sha256(saved.read_bytes()).hexdigest(),
                                 "position": g.pos()})
        print(name, g.pos(), flush=True)

    try:
        g.wait("control_ready", 600)
        leg = {"six_island": sapphire_theft, "sapphire_room": theft_scene,
               "sapphire_stolen": recover_sapphire, "six_harbor": recover_sapphire,
               "five_meadow": warehouse_leg,
               "sapphire_recovered": deliver_sapphire, "warehouse_exit": deliver_sapphire, "meadow_return": deliver_sapphire, "warehouse_reentry": deliver_sapphire, "celio_approach": celio_handover, "warehouse_automatic_admin": automatic_admin_scene, "network_operational": network_to_cerulean, "cerulean_return": cerulean_cave_entry, "cerulean_cave_entry": cerulean_cave_mewtwo}[args.start]
        leg(g, checkpoint, report["texts"], report["braille"])
        if args.continue_to_network and args.start not in ("sapphire_recovered", "warehouse_exit", "meadow_return", "warehouse_reentry", "celio_approach"):
            if g.st()["map"] == "SixIsland_DottedHole_SapphireRoom":
                recover_sapphire(g, checkpoint, report["texts"], report["braille"])
            deliver_sapphire(g, checkpoint, report["texts"], report["braille"])
        report["status"] = "pass"
    except BaseException as error:
        # A stop can interrupt a protocol read. Record failure before trying
        # another observation, so a broken connection cannot leave a finished
        # process labeled "running" or replace the original failure.
        report.update(status="fail", error=repr(error))
        try:
            report["position"] = g.pos()
            g.save()
        except Exception as observation_error:
            report["observation_error"] = repr(observation_error)
        raise
    finally:
        report.update(source_unchanged=hashlib.sha256(source.read_bytes()).hexdigest() == sha,
                      battles=g.battles, whiteouts=g.whiteouts,
                      wall_seconds=round(time.monotonic() - start, 2))
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        g.close()


if __name__ == "__main__":
    main()
