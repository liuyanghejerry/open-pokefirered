"""Prepare ordinary story checkpoints for the legendary bird routes.

Only controller input changes the game; inventory, battle identity and story
flags are observations. Reuse the existing navigation and battle owners.
"""

from frlg import require
from icefall_playthrough import surf_walk
import playthrough_frlg as p
from sapphire_playthrough import cave_ladder, cross_land


def leave_cerulean_cave(g, checkpoint):
    require(g.pos()[0] == "CeruleanCave_B1F", "start at the completed Mewtwo save")
    require("FLAG_FOUGHT_MEWTWO" in g.st()["flags"], "Mewtwo story must be complete")
    p.spray_repel(g)
    for tile, destination in [((5, 7), "CeruleanCave_1F"),
                              ((2, 4), "CeruleanCave_2F"),
                              ((23, 10), "CeruleanCave_1F")]:
        cave_ladder(g, tile, destination)
    cerulean_cave_entrance_to_town(g, checkpoint)


def cerulean_cave_entrance_to_town(g, checkpoint):
    require(g.pos()[0] == "CeruleanCave_1F", "start in the cave entrance component")
    p.step_off_warp(g)
    surf_walk(g, 33, 20, elev_aware=True)
    p.enter_warp(g, (33, 21), "down", expect_map="CeruleanCity", item=p.road_item(g))
    surf_walk(g, 16, 0)
    g.face("up")
    for _ in range(6):
        g.d.press("up")
        g.step(24)
        if g.pos()[0] == "Route24":
            break
    require(g.pos()[0] == "Route24", "the river must cross north to Route24")
    g.wait("control_ready", 600)
    p.walk(g, 8, 15, water=True, elev_aware=True, item=p.road_item(g))
    cross_land(g, (11, 39), "down", "CeruleanCity")
    p.cerulean_center(g)
    checkpoint("cerulean_return")


def raise_capture_funds(g, checkpoint, target=65000):
    """Pay for capture supplies through the already unlocked VS Seeker."""
    require(g.bag_count("VS_SEEKER") == 1, "use the device obtained on the main route")
    if g.pos()[0] == "CeruleanCity":
        p.cerulean_to_route5(g, item=p.road_item(g))
        p.route5_to_saffron(g, item=p.road_item(g))
    mark = g.whiteouts
    if g.st()["money"] < target:
        p.seeker_to_lane(g, item=p.road_item(g))
        checkpoint("capture_funds_entry")
    for first in range(1, 31, 3):
        if g.st()["money"] >= target:
            break
        p.m27e_seeker(g, item=p.road_item(g), mark=mark, first=first, last=first + 2)
        checkpoint("capture_funds")
    require(g.st()["money"] >= target, "normal rematches did not fund the capture kit")
    p.seeker_lane_to_saffron(g, item=p.road_item(g))
    p.saffron_center(g, item=p.road_item(g))
    checkpoint("capture_supplies_city")
