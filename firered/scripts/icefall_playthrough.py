#!/usr/bin/env python3
"""Play the Sapphire quest's Icefall prerequisite from a genuine Ruby save.

Uses only controller input and read-only observations, plus normal saves.
Keeps the input checkpoint untouched. Optionally continues through the cave
exit and ferry to Six Island. This is a prerequisite leg, not a claim that
the entire Sapphire quest or all post-game content has been accepted.
"""

import argparse
import hashlib
import json
import shutil
import time
from pathlib import Path

from frlg import Game, require
from playthrough_frlg import (
    enter_warp, leave_map_by_warp, nurse_heal, page_until, pick_field_move, road_item,
    saved_var, settle_field, surf_water, walk,
)


def surf_walk(g, x, y, *, elev_aware=False):
    """Enter water through the party-menu SURF scene before crossing it."""
    grid = g.grid()
    st = g.st()
    path = g.bfs(grid, (st["x"], st["y"]), (x, y), water=True, elev_aware=elev_aware,
                 blocked={(n["x"], n["y"]) for n in g.d.npcs()})
    previous = (st["x"], st["y"])
    for tile in path:
        if grid["grid"][tile[1]][tile[0]] == "~":
            walk(g, *previous, tries=1600, item=road_item(g), elev_aware=elev_aware)
            delta = (tile[0] - previous[0], tile[1] - previous[1])
            facing = {(0, -1): "up", (0, 1): "down",
                      (-1, 0): "left", (1, 0): "right"}[delta]
            surf_water(g, facing=facing)
            break
        previous = tile
    walk(g, x, y, water=True, tries=1600, item=road_item(g), elev_aware=elev_aware)


def icefall_leg(g, checkpoint):
    require(g.st()["map"] == "OneIsland_PokemonCenter_1F", "start at CELIO")
    require(saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 5,
            "CELIO must have exchanged the Ruby for the Rainbow Pass")
    require(g.bag_count("RAINBOW_PASS") == 1, "the ferry needs the Rainbow Pass")
    require("FLAG_HIDE_RUIN_VALLEY_SCIENTIST" not in g.st()["flags"],
            "Lorelei's battle must still be ahead")
    nurse_heal(g, "OneIsland_PokemonCenter_1F", stand=(5, 4))
    enter_warp(g, (9, 9), "down", expect_map="OneIsland")
    enter_warp(g, (12, 18), "down", expect_map="OneIsland_Harbor")
    walk(g, 8, 5)
    g.face("down")
    g.tap("a")
    for _ in range(100):
        if g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage1", 3]:
            break
        g.tap("a")
    require(g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage1", 3],
            "the ferry destination list did not open")
    for _ in range(3):
        g.tap("down")  # FOUR ISLAND, page 1 row 3 from ONE ISLAND
    g.tap("a")
    settle_field(g, frames=1600)
    require(g.st()["map"] == "FourIsland_Harbor", "the ferry must actually sail")
    enter_warp(g, (8, 2), "up", expect_map="FourIsland")
    surf_walk(g, 38, 13)
    enter_warp(g, (38, 12), "up", expect_map="FourIsland_IcefallCave_Entrance")
    surf_walk(g, 10, 21)
    g.step(80)
    require(g.st()["map"] == "FourIsland_IcefallCave_1F", "the entrance ladder")
    checkpoint("icefall_1f")

    def fall(stand, direction, landing):
        walk(g, *stand, tries=1500, item=road_item(g))
        reverse = {"up": "down", "down": "up"}[direction]
        for pad in (direction, reverse, direction):
            g.face(pad)
            g.d.press(pad)
            g.step(30)
        g.step(200)
        g.wait("control_ready", 600)
        require(g.pos() == ("FourIsland_IcefallCave_B1F", *landing),
                f"the thin ice must fall to its own coordinates: {g.pos()}")

    fall((8, 4), "up", (8, 3))
    walk(g, 12, 3, tries=1000, item=road_item(g))
    g.step(80)
    require(g.st()["map"] == "FourIsland_IcefallCave_1F", "the upper-right ladder")
    fall((16, 8), "down", (16, 9))
    # Each icy landing is checked; an ordinary walking BFS cannot model slides.
    for pad, tile in [("up", (16, 6)), ("right", (19, 6)), ("down", (19, 13)),
                      ("left", (17, 13)), ("down", (17, 14)), ("down", (17, 15)),
                      ("down", (17, 16)), ("left", (16, 16)), ("left", (15, 16))]:
        g.face(pad)
        g.d.press(pad)
        g.step(180)
        settle_field(g)
        if tile != (15, 16):
            require(g.pos() == ("FourIsland_IcefallCave_B1F", *tile),
                    f"ice slide {pad} must land at {tile}: {g.pos()}")
    require(g.st()["map"] == "FourIsland_IcefallCave_1F", "the HM room ladder")
    walk(g, 12, 17, item=road_item(g))
    g.face("up")
    g.tap("a")
    settle_field(g, frames=1200)
    require(g.bag_count("HM07") == 1, "HM07 must be picked up from its ball")
    checkpoint("hm07")
    # The National Dex tour caught this HORSEA. KRABBY cannot learn HM07.
    slot = next((i for i, mon in enumerate(g.st()["party"])
                 if mon["sp"] == "HORSEA"), None)
    require(slot is not None, "the tour's HORSEA is needed for WATERFALL")
    g.teach_machine("HM07", slot=slot)
    walk(g, 11, 16, item=road_item(g))
    g.face("left")
    g.d.press("left")
    g.step(60)
    require((g.st()["x"], g.st()["y"]) == (9, 16), "the HM room's west ledge")
    enter_warp(g, (3, 17), "down", expect_map="FourIsland_IcefallCave_Entrance")
    walk(g, 12, 22, item=road_item(g))
    surf_water(g, facing="right")
    walk(g, 17, 21, water=True, tries=1200, item=road_item(g))
    g.face("up")
    pick_field_move(g, "WATERFALL", slot=slot)
    g.step(600)  # show-mon plus eight 32-frame climbing steps
    settle_field(g, frames=1200)
    require(g.pos() == ("FourIsland_IcefallCave_Entrance", 17, 13),
            f"WATERFALL must reach the upper bank: {g.pos()}")
    walk(g, 9, 7, water=True, tries=1200, item=road_item(g))
    g.step(80)
    require(g.pos() == ("FourIsland_IcefallCave_1F", 2, 8), "the upper-bank ladder")
    walk(g, 3, 6, item=road_item(g))
    g.step(80)
    require(g.st()["map"] == "FourIsland_IcefallCave_Back", "Lorelei's chamber")
    require("FLAG_HIDE_RUIN_VALLEY_SCIENTIST" not in g.st()["flags"],
            "entering the chamber cannot replace the battle")
    checkpoint("lorelei_approach")
    walk(g, 12, 19, item=road_item(g))
    g.face("up")
    g.d.press("up")
    g.step(24)
    page_until(g, lambda s: (s["mode"] == "overworld" and not s.get("script")
                            and not s.get("locked")),
               item=road_item(g), budget=6000, label="Lorelei's poacher battle")
    g.save()
    saved = json.loads(g.save_path.read_text())
    require("TEAM_ROCKET_GRUNT_45" in saved["defeated_trainers"], "win the poacher battle")
    require("FLAG_HIDE_RUIN_VALLEY_SCIENTIST" in g.st()["flags"], "finish the departure scene")
    require(dict(saved["vars"]).get("VAR_MAP_SCENE_ICEFALL_CAVE_BACK") == 1,
            "Lorelei's final scene state")
    checkpoint("lorelei_finished")



def icefall_to_six_island(g, checkpoint):
    """Leave Lorelei's scene through the upper ladder and sail via page 2."""
    require(g.st()["map"] == "FourIsland_IcefallCave_Back", "start after Lorelei")
    require("FLAG_HIDE_RUIN_VALLEY_SCIENTIST" in g.st()["flags"],
            "Lorelei's departure must have finished")
    for dest in ("FourIsland_IcefallCave_1F", "FourIsland_IcefallCave_Entrance"):
        leave_map_by_warp(g, dest, item=road_item(g))
    surf_walk(g, 17, 29)
    enter_warp(g, (17, 30), "down", expect_map="FourIsland")
    surf_walk(g, 38, 23)
    enter_warp(g, (10, 28), "down", expect_map="FourIsland_Harbor")
    checkpoint("four_island_harbor")
    walk(g, 8, 5)
    g.face("down")
    g.tap("a")
    for _ in range(100):
        if g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage1", 3]:
            break
        g.tap("a")
    require(g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage1", 3],
            "the page 1 destination list must open")
    # Native seagallop excludes the current island. From FOUR ISLAND,
    # page 1 is VERMILION, ONE, TWO, THREE, MORE, EXIT.
    for _ in range(4):
        g.tap("down")
    g.tap("a")
    for _ in range(100):
        if g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage2", 3]:
            break
        g.step(4)
    require(g.st().get("script_pos") == ["EventScript_SeviiDestinationsPage2", 3],
            "MORE must open the page 2 list")
    # Page 2 excludes FOUR: FIVE, SIX, SEVEN, MORE, EXIT.
    g.tap("down")
    g.tap("a")
    settle_field(g, frames=1600)
    require(g.st()["map"] == "SixIsland_Harbor", "the ferry must actually sail")
    enter_warp(g, (8, 2), "up", expect_map="SixIsland")
    checkpoint("six_island")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--checkpoint", type=Path, required=True)
    ap.add_argument("--output", type=Path, required=True)
    ap.add_argument("--continue-to-six-island", action="store_true",
                    help="also replay the cave exit and page 2 ferry")
    args = ap.parse_args()
    source, output = args.checkpoint.resolve(), args.output.resolve()
    require(source.is_file(), "input checkpoint is missing")
    require(not output.exists() or not any(output.iterdir()), "use an empty output directory")
    output.mkdir(parents=True, exist_ok=True)
    original = hashlib.sha256(source.read_bytes()).hexdigest()
    shutil.copyfile(source, output / "play.json")
    g = Game(save_path=output / "play.json", trace=output / "protocol.jsonl")
    started = time.monotonic()
    report = {"status": "running", "checkpoint": str(source), "sha256": original,
              "scope": "icefall_to_six_island" if args.continue_to_six_island else "icefall",
              "stages": []}

    def checkpoint(name):
        settle_field(g, frames=1600)
        g.save()
        shutil.copyfile(g.save_path, output / f"{name}.json")
        g.cmd(cmd="capture_frame", path=str(output / f"{name}.png"))
        report["stages"].append({"name": name, "position": g.pos()})
        print(name, g.pos(), flush=True)

    try:
        g.wait("control_ready", 600)
        icefall_leg(g, checkpoint)
        if args.continue_to_six_island:
            icefall_to_six_island(g, checkpoint)
        report["status"] = "pass"
    except BaseException as error:
        report.update(status="fail", error=repr(error), position=g.pos())
        g.save()
        raise
    finally:
        report["source_unchanged"] = hashlib.sha256(source.read_bytes()).hexdigest() == original
        report["battles"] = g.battles
        report["whiteouts"] = g.whiteouts
        report["wall_seconds"] = round(time.monotonic() - started, 2)
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        g.close()


if __name__ == "__main__":
    main()
