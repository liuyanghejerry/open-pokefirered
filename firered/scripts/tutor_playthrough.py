"""Visit original move tutors and drive their native party/summary lessons."""

from frlg import require
import playthrough_frlg as p
from sapphire_playthrough import cave_ladder


def teach(g, species, move, forget, flag):
    """Talk from the tutor's south tile and replace the named physical slot."""
    slot = next(i for i, mon in enumerate(g.st()["party"]) if mon["sp"] == species)
    before = g.st()["party"][slot]["moves"][:]
    if move in before:
        return
    require(flag not in g.st()["flags"], f"the one-use {move} tutor was already spent")
    require(0 <= forget < len(before), "the lesson needs an existing move slot")
    g.face("up")
    g.tap("a")
    for _ in range(2400):
        state = g.st()
        host = state.get("field_tutor_native")
        if (flag in state["flags"] and not host and state["mode"] == "overworld"
                and not state.get("script") and not state.get("locked")):
            break
        if host:
            # The shared native lesson owner is also used by TM/HM learning.
            if g._native_tutor_step(state, slot):
                continue
            menu = state.get("menu") or {}
            if menu.get("entry") or menu.get("locked"):
                g.step(4)
            elif menu.get("state") == "summary":
                g.menu_cursor_to("summary_cursor", forget)
                g.step(4)
                g.tap("a")
                g.step(10)
            else:
                g.step(4)
            continue
        # Both original tutor questions default to YES; subsequent A presses
        # acknowledge the ordinary script's printed pages, never inject a result.
        if state["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(4)
    else:
        raise AssertionError(f"{move} lesson did not finish: {g.st().get('field_tutor_native')}")
    expected = before[:]
    expected[forget] = move
    require(g.st()["party"][slot]["moves"] == expected, "tutor replaced the wrong move or party member")
    require(flag in g.st()["flags"], "the original tutor's one-use flag was not set")


def vermilion_to_saffron(g):
    p.vermilion_to_route6(g, item=p.road_item(g))
    p.enter_warp(g, (12, 5), "up", expect_map="Route6_NorthEntrance", item=p.road_item(g))
    p.enter_warp(g, (4, 1), "up", expect_map="SaffronCity", item=p.road_item(g))


def thunder_wave(g, checkpoint):
    if g.pos()[0] == "SaffronCity_PokemonCenter_1F":
        p.leave_center(g)
    require(g.pos()[0] == "SaffronCity", "start the Silph tutor visit in Saffron")
    p.enter_warp(g, (33, 30), "up", expect_map="SilphCo_1F", item=p.road_item(g))
    cave_ladder(g, (31, 2), "SilphCo_2F")
    p.silph_door(g, (5, 10), "up", (5, 9), item=p.road_item(g))
    p.walk(g, 10, 5, item=p.road_item(g))
    teach(g, "MEWTWO", "THUNDER_WAVE", 2, "FLAG_TUTOR_THUNDER_WAVE")
    checkpoint("mewtwo_thunder_wave")
    cave_ladder(g, (30, 2), "SilphCo_1F")
    p.leave_map_by_warp(g, "SaffronCity", item=p.road_item(g))


def seismic_toss(g, checkpoint):
    """Take Diglett's Cave to the museum's CUT-gated back entrance and return."""
    require(g.pos()[0] in ("SaffronCity", "Route2", "PewterCity"),
            "start in Saffron or resume the cave's north exit/museum city")
    if g.pos()[0] == "SaffronCity":
        p.seeker_saffron_to_vermilion(g, item=p.road_item(g))
        p.walk(g, 39, 19, tries=1600, item=p.road_item(g))
        p.walk_to_map(g, "right", "Route11", presses=12, item=p.road_item(g))
        p.enter_warp(g, (6, 7), "up", expect_map="DiglettsCave_SouthEntrance", item=p.road_item(g))
        for tile, dest in (((6, 4), "DiglettsCave_B1F"),
                           ((3, 3), "DiglettsCave_NorthEntrance"),
                           ((4, 6), "Route2")):
            cave_ladder(g, tile, dest)
    if g.pos()[0] == "Route2":
        p.cut_tree(g, (11, 13), item=p.road_item(g))
        p.walk(g, 9, 3, tries=1600, item=p.road_item(g), elev_aware=True)
        p.walk_to_map(g, "up", "PewterCity", presses=12, item=p.road_item(g))
        p.heal_at_center(g, (17, 25), "up", "PewterCity_PokemonCenter_1F")
        p.leave_center(g)
    # Its north/south tiles are walls. Approach the east side before the
    # camera-spawned tree can be mistaken for an open route into the yard.
    p.walk(g, 31, 5, tries=1600, item=p.road_item(g))
    p.cut_tree(g, (30, 5), item=p.road_item(g))
    p.walk(g, 25, 5, tries=1600, item=p.road_item(g))
    p.enter_warp(g, (25, 4), "up", expect_map="PewterCity_Museum_1F", item=p.road_item(g))
    p.walk(g, 26, 8, item=p.road_item(g))
    teach(g, "MEWTWO", "SEISMIC_TOSS", 0, "FLAG_TUTOR_SEISMIC_TOSS")
    checkpoint("mewtwo_seismic_toss")
    museum_to_saffron(g)


def museum_to_saffron(g):
    # The adjacent event at (22,9) is plain floor; the actual arrow mat is (21,9).
    if g.pos()[0] == "PewterCity_Museum_1F":
        p.enter_warp(g, (21, 9), "down", expect_map="PewterCity", item=p.road_item(g))
        p.walk(g, 29, 5, item=p.road_item(g))
        if g.npc_at(30, 5) is not None:
            p.cut_tree(g, (30, 5), item=p.road_item(g))
    if g.pos()[0] == "PewterCity":
        p.walk(g, 21, 33, item=p.road_item(g))
        p.walk_to_map(g, "down", "Route2", presses=12, item=p.road_item(g))
    p.the_kanto_road(g, item=p.road_item(g), mark=g.whiteouts)
    vermilion_to_saffron(g)
    p.saffron_center(g, item=p.road_item(g))


def prepare_capture_moves(g, checkpoint):
    """Give the surviving tank fixed damage and paralysis through real lessons."""
    moves = next(mon["moves"] for mon in g.st()["party"] if mon["sp"] == "MEWTWO")
    if "THUNDER_WAVE" not in moves:
        thunder_wave(g, checkpoint)
    if "SEISMIC_TOSS" not in moves:
        seismic_toss(g, checkpoint)
    elif g.pos()[0] in ("PewterCity_Museum_1F", "PewterCity", "Route2"):
        museum_to_saffron(g)
    checkpoint("capture_tutors_complete")
