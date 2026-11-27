"""Ordinary ferry, shop and sidequest visits after the Network Machine story.

Only controller input changes gameplay. Quest flags, saved individuals and
inventory are observations; the original scripts own conditions and rewards.
"""

import json

from frlg import require
from icefall_playthrough import surf_walk
from sapphire_playthrough import cave_ladder, sail, scene
import playthrough_frlg as p


def saved(g):
    p.settle_field(g, frames=1600)
    g.save()
    return json.loads(g.save_path.read_text())


def talk(g, direction="up"):
    texts = []
    scene(g, texts, [])
    g.face(direction)
    g.tap("a", gap=1)
    scene(g, texts, [])
    return " ".join(texts)


def cross_water_edge(g, direction, destination, span):
    """Walk/Surf a reachable tile on the original connection's covered edge."""
    grid = g.grid()
    source = g.pos()[0]
    blocked = {(npc["x"], npc["y"]) for npc in g.d.npcs()}
    for offset in span:
        tile = ((offset, 0) if direction == "up" else
                (offset, grid["h"] - 1) if direction == "down" else
                (0, offset) if direction == "left" else (grid["w"] - 1, offset))
        if grid["grid"][tile[1]][tile[0]] not in ".g~":
            continue
        try:
            st = g.st()
            g.bfs(grid, (st["x"], st["y"]), tile, water=True, blocked=blocked)
        except AssertionError:
            continue
        surf_walk(g, *tile, elev_aware=True)
        g.face(direction)
        try:
            p.walk_to_map(g, direction, destination, presses=3, item=p.road_item(g))
        except AssertionError as error:
            # A reachable source edge is not necessarily open on the other
            # map. A refused seam retains control here; try the next pair.
            if not str(error).startswith(f"walking {direction} never reached {destination}:"):
                raise
            require(g.pos()[0] == source and not g.in_battle_chain(),
                    "a refused connection must leave the player on the source map")
            continue
        g.wait("control_ready", 600)
        return
    raise AssertionError(f"no reachable original connection to {destination} from {g.pos()}")


def two_island_supplies(g, checkpoint):
    """Visit each original shop expansion, then pay for the memorial offering."""
    require(g.pos()[0] == "OneIsland_PokemonCenter_1F", "start after the summit return and healing")
    require("FLAG_SYS_CAN_LINK_WITH_RS" in g.st()["flags"], "finish the Network Machine first")
    p.enter_warp(g, (9, 9), "down", expect_map="OneIsland", item=p.road_item(g))
    p.enter_warp(g, (12, 18), "down", expect_map="OneIsland_Harbor", item=p.road_item(g))
    sail(g, "OneIsland", "TwoIsland")
    p.enter_warp(g, (8, 2), "up", expect_map="TwoIsland", item=p.road_item(g))
    for _ in range(4):
        p.walk(g, 28, 5, item=p.road_item(g))
        g.face("up")
        g.interact()
        require(g.st().get("shop") is not None, "the clerk's actual introduction must reach the shop")
        stock = g.st()["shop"]["stock"]
        print(f"  [island shop] actual stock: {stock}", flush=True)
        need = max(0, 2 - g.bag_count("LEMONADE"))
        if "LEMONADE" in stock and need:
            money = g.st()["money"]
            g.shop_buy("LEMONADE", need)
            require(g.st()["money"] == money - p.item_price("LEMONADE") * need,
                    "the shop must charge for the actual drinks")
        g.shop_close()
        if "FLAG_TWO_ISLAND_SHOP_EXPANDED_3" in g.st()["flags"]:
            break
        # Expansion state is evaluated on map entry, not repeated clerk talk.
        p.enter_warp(g, (21, 7), "up", expect_map="TwoIsland_PokemonCenter_1F", item=p.road_item(g))
        p.leave_map_by_warp(g, "TwoIsland", item=p.road_item(g))
    require("FLAG_TWO_ISLAND_SHOP_EXPANDED_3" in g.st()["flags"], "all original shop introductions must complete")
    require(g.bag_count("LEMONADE") >= 2, "the memorial supplies were not bought")
    checkpoint("two_island_shop")
    p.enter_warp(g, (10, 8), "down", expect_map="TwoIsland_Harbor", item=p.road_item(g))
    sail(g, "TwoIsland", "FiveIsland")
    p.enter_warp(g, (8, 2), "up", expect_map="FiveIsland", item=p.road_item(g))
    checkpoint("five_island_arrival")


def memorial_pillar(g, checkpoint):
    require(g.pos()[0] == "FiveIsland", "start at the actual Five Island ferry arrival")
    require(g.bag_count("LEMONADE") >= 2, "bring the drinks purchased on Two Island")
    require("FLAG_GOT_TM42_AT_MEMORIAL_PILLAR" not in g.st()["flags"], "the offering is still pending")
    p.walk(g, 23, 12, item=p.road_item(g))
    p.walk_to_map(g, "right", "FiveIsland_Meadow", item=p.road_item(g))
    cross_water_edge(g, "right", "FiveIsland_MemorialPillar", range(20, 40))
    surf_walk(g, 8, 45, elev_aware=True)
    checkpoint("memorial_approach")
    before = (g.bag_count("TM42"), g.bag_count("LEMONADE"))
    for _ in range(2):
        require("ONIX" in talk(g), "the elder must tell the original Tectonix story")
        require((g.bag_count("TM42"), g.bag_count("LEMONADE")) == before,
                "repeated conversation alone must not award the TM")
    p.walk(g, 9, 44, item=p.road_item(g), elev_aware=True)
    g.face("up")
    g.interact(stop_at_choice=True)
    require(g.bag_count("LEMONADE") == before[1], "the choice must precede consumption")
    g.tap("down")
    g.tap("a")
    scene(g, [], [])
    require((g.bag_count("TM42"), g.bag_count("LEMONADE")) == before, "declining must retain the drink")
    require("FLAG_GOT_TM42_AT_MEMORIAL_PILLAR" not in g.st()["flags"], "declining must not complete the offering")
    talk(g)
    after = (before[0] + 1, before[1] - 1)
    require((g.bag_count("TM42"), g.bag_count("LEMONADE")) == after, "one offering must consume one drink and give one TM")
    require("FLAG_GOT_TM42_AT_MEMORIAL_PILLAR" in g.st()["flags"], "the original reward flag must persist")
    checkpoint("memorial_reward")
    talk(g)
    p.walk(g, 8, 45, item=p.road_item(g), elev_aware=True)
    talk(g)
    require((g.bag_count("TM42"), g.bag_count("LEMONADE")) == after, "the grave and elder must not repeat the reward")
    memorial_return(g, checkpoint)


def memorial_return(g, checkpoint):
    require(g.pos()[0] == "FiveIsland_MemorialPillar", "start at the actual memorial map")
    require("FLAG_GOT_TM42_AT_MEMORIAL_PILLAR" in g.st()["flags"], "the native offering must be complete")
    cross_water_edge(g, "left", "FiveIsland_Meadow", range(0, 20))
    surf_walk(g, 0, 12, elev_aware=True)
    p.walk_to_map(g, "left", "FiveIsland", item=p.road_item(g))
    five_island_heal(g)
    checkpoint("memorial_complete")


def labyrinth_gentleman(g):
    if g.pos()[0] == "FiveIsland_PokemonCenter_1F":
        p.enter_warp(g, (7, 8), "down", expect_map="FiveIsland", item=p.road_item(g))
    if g.pos()[0] == "FiveIsland":
        cross_water_edge(g, "up", "FiveIsland_WaterLabyrinth", range(24))
    require(g.pos()[0] == "FiveIsland_WaterLabyrinth", "visit the actual Water Labyrinth")
    surf_walk(g, 14, 12, elev_aware=True)


def labyrinth_to_center(g):
    require(g.pos()[0] == "FiveIsland_WaterLabyrinth", "return from the actual egg island")
    cross_water_edge(g, "down", "FiveIsland", range(48, 72))
    five_island_heal(g)


def five_island_heal(g):
    require(g.pos()[0] == "FiveIsland", "heal at the actual island center")
    # Northern returns land in town's sea. Step onto the real bank before
    # using the ordinary door navigator, which only walks on land.
    surf_walk(g, 18, 7, elev_aware=True)
    p.heal_at_center(g, (18, 6), "up", "FiveIsland_PokemonCenter_1F", stand=(7, 4))


def togepi_egg(g, checkpoint):
    """Observe both refusal conditions, then honor the saved return promise."""
    togepi_promise(g, checkpoint)
    togepi_collect(g, checkpoint)


def togepi_promise(g, checkpoint):
    require("FLAG_GOT_TOGEPI_EGG" not in g.st()["flags"], "the original egg is still pending")
    require(len(g.st()["party"]) == 6, "begin with the ordinary full traveling party")
    labyrinth_gentleman(g)
    initial = saved(g)
    unready = next((i for i, mon in enumerate(initial["party"])
                    if not mon["is_egg"] and mon["friendship"] < 255), None)
    require(unready is not None, "the ordinary party needs a non-max-friendship refusal witness")
    if unready:
        g.party_lead(unready)
    text = talk(g)
    require("I see" in text, "the gentleman must print his friendship refusal")
    require(not any(flag in g.st()["flags"] for flag in ("FLAG_GOT_TOGEPI_EGG", "FLAG_NO_ROOM_FOR_TOGEPI_EGG")),
            "insufficient friendship must not give or promise an egg")
    befriended = next((i for i, mon in enumerate(saved(g)["party"])
                       if not mon["is_egg"] and mon["friendship"] == 255), None)
    require(befriended is not None, "the ordinary party needs a naturally max-friendship member")
    if befriended:
        g.party_lead(befriended)
    require(saved(g)["party"][0]["friendship"] == 255, "use the naturally befriended party member")
    text = talk(g)
    require("space" in text, "the full-party refusal must be printed")
    require("FLAG_NO_ROOM_FOR_TOGEPI_EGG" in g.st()["flags"], "the return promise must be saved")
    require("FLAG_GOT_TOGEPI_EGG" not in g.st()["flags"], "a full party must not receive the egg")
    checkpoint("togepi_full_party")


def togepi_collect(g, checkpoint):
    import pc_playthrough as pc
    require("FLAG_NO_ROOM_FOR_TOGEPI_EGG" in g.st()["flags"], "the gentleman must have offered a later return")
    require("FLAG_GOT_TOGEPI_EGG" not in g.st()["flags"], "the gift is still pending")
    if g.pos()[0] == "FiveIsland_WaterLabyrinth":
        labyrinth_to_center(g)
    elif g.pos()[0] == "FiveIsland":
        five_island_heal(g)
    require(g.pos()[0] == "FiveIsland_PokemonCenter_1F", "use Five Island's actual PC")
    before = saved(g)
    unready_species = next(mon["species"] for mon in before["party"] if mon["friendship"] < 255)
    box_id = next(i for i, box in enumerate(before["pc_boxes"]) if len(box["mons"]) < 30)
    slot = next(i for i, mon in enumerate(g.st()["party"]) if mon["sp"] == "MAGNETON")
    pc.open_storage(g, 1)
    pc.deposit(g, slot, "MAGNETON", box_id)
    pc.close_storage(g)
    require(len(g.st()["party"]) == 5, "the actual PC deposit must make room")
    pc.box_member(saved(g), "MAGNETON")
    slot = next(i for i, mon in enumerate(g.st()["party"]) if mon["sp"] == unready_species)
    if slot:
        g.party_lead(slot)
    checkpoint("togepi_party_room")
    togepi_receive(g, checkpoint)


def togepi_receive(g, checkpoint):
    require(len(g.st()["party"]) == 5, "the actual storage visit must leave a free party slot")
    labyrinth_gentleman(g)
    before = saved(g)
    require(before["party"][0]["friendship"] < 255, "the return should prove that friendship is not rechecked")
    talk(g)
    after = saved(g)
    eggs = [mon for mon in after["party"] if mon["species"] == "TOGEPI"]
    require(len(eggs) == 1 and eggs[0]["is_egg"], "the original gift must be one unhatched Togepi")
    egg = eggs[0]
    require(egg["level"] == 5 and egg["met_level"] == 0 and egg["language"] == 1
            and egg["ot_id"] == after["trainer_id"], "preserve the original CreateEgg identity")
    require(after["dex_caught"] == before["dex_caught"], "an egg must not register a caught species yet")
    require("FLAG_GOT_TOGEPI_EGG" in after["flags"], "the actual gift must be recorded")
    checkpoint("togepi_egg")
    talk(g)
    repeated = saved(g)
    require(repeated["party"] == after["party"], "repeat dialogue must not give or alter an egg")
    require(repeated["bag"] == after["bag"] and repeated["money"] == after["money"], "repeat dialogue must not change supplies")
    checkpoint("togepi_received")


def selphy_rescue(g, checkpoint):
    """Reach Selphy through Lost Cave's original nine-room route and escort."""
    from legendary_playthrough import restore_field_lead
    require(g.pos()[0] == "FiveIsland_WaterLabyrinth", "start after the actual egg visit")
    require("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" in g.st()["flags"], "Selphy must still be lost")
    restore_field_lead(g)
    cross_water_edge(g, "up", "FiveIsland_ResortGorgeous", range(48, 72))
    surf_walk(g, 39, 9, elev_aware=True)
    p.enter_warp(g, (39, 8), "up", expect_map="FiveIsland_ResortGorgeous_House", item=p.road_item(g))
    p.walk(g, 4, 5, item=p.road_item(g))
    require(g.npc_at(4, 4) is None, "visiting the house must not skip the rescue")
    checkpoint("selphy_house_empty")
    p.leave_map_by_warp(g, "FiveIsland_ResortGorgeous", item=p.road_item(g))
    surf_walk(g, 64, 14, elev_aware=True)
    p.enter_warp(g, (64, 13), "up", expect_map="FiveIsland_LostCave_Entrance", item=p.road_item(g))
    checkpoint("lost_cave_entry")
    lost_cave_to_selphy(g, checkpoint)


def lost_cave_to_selphy(g, checkpoint):
    require(g.pos()[0] == "FiveIsland_LostCave_Entrance", "start at the real cave entrance")
    cave_ladder(g, (5, 5), "FiveIsland_LostCave_Room1")
    for room, tile, direction in (
        (2, (8, 5), "right"), (3, (5, 1), "up"), (4, (5, 8), "down"),
        (5, (5, 8), "down"), (6, (8, 5), "right"), (7, (2, 5), "left"),
        (8, (5, 8), "down"), (9, (8, 5), "right"), (10, (5, 1), "up"),
    ):
        p.enter_warp(g, tile, direction, expect_map=f"FiveIsland_LostCave_Room{room}", item=p.road_item(g))
    finish_selphy_rescue(g, checkpoint)


def wait_selphy_homecoming(g, texts, callbacks=120):
    """Let the original map callbacks start both rescue and homecoming."""
    for _ in range(callbacks):
        state = g.st()
        if (state["map"] == "FiveIsland_ResortGorgeous"
                and "FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" not in state["flags"]
                and state["mode"] == "overworld" and not state.get("script")
                and not state.get("locked")):
            return
        if g.in_battle_chain(state) or state.get("script") or state.get("locked"):
            scene(g, texts, [], budget=6000)
        else:
            # Warp control can return before the next ON_FRAME map script.
            # Idle through that callback; no talk or movement starts this scene.
            g.step(1)
    raise AssertionError("Selphy's original rescue and homecoming did not finish")


def finish_selphy_rescue(g, checkpoint):
    require(g.pos()[0] == "FiveIsland_LostCave_Room10", "finish at Selphy's actual cave room")
    texts = []
    wait_selphy_homecoming(g, texts)
    after = saved(g)
    require("LADY_SELPHY" in after["defeated_trainers"], "the original rescue battle must be won")
    require(g.pos() == ("FiveIsland_ResortGorgeous", 39, 10), "Selphy's actual escort must return home")
    require(dict(after["vars"]).get("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS") == 2,
            "the homecoming scene must finish")
    require("FLAG_HIDE_LOST_CAVE_SELPHY" in after["flags"]
            and "FLAG_HIDE_RESORT_GORGEOUS_SELPHY" in after["flags"]
            and "FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" not in after["flags"],
            "Selphy must leave the cave and enter her house")
    require("take me home" in " ".join(" ".join(texts).split()),
            f"the rescue aftermath must actually print: {texts}")
    checkpoint("selphy_rescued")
