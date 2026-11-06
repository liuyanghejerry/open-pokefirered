"""Walk actual floor tiles and let the original egg hatch scene own input."""

from frlg import require


def finish_hatch(g, frames=6000):
    """Acknowledge Huh?, wait for the animation, then decline a nickname."""
    phases = set()
    for _ in range(frames):
        state = g.st()
        hatch = state.get("hatch")
        if hatch is not None:
            require(not hatch.get("naming"), "hatch driver must not enter naming")
            phases.add(hatch["phase"])
            if hatch["phase"] == 10:
                g.tap("b", gap=1)
            else:
                g.step(1)
        elif state.get("script") or state.get("locked"):
            # interact returns when the hatch callback takes the screen.
            g.interact()
        elif state["mode"] == "overworld":
            require(10 in phases, "the real nickname choice was never observed")
            return phases
        else:
            raise AssertionError(f"unexpected hatch owner: {state['mode']}")
    raise AssertionError("the original egg hatch did not return field control")


def walk_floor_steps(g, count, tiles=((4, 5), (3, 5)), *, stop_on_hatch=False):
    """Count completed steps between adjacent clear tiles, including hatch stops."""
    require(count >= 0, "step count must be nonnegative")
    a, b = tiles
    require(abs(a[0] - b[0]) + abs(a[1] - b[1]) == 1, "the floor tiles must be adjacent")
    grid = g.grid()["grid"]
    occupied = {(npc["x"], npc["y"]) for npc in g.d.npcs()}
    for x, y in tiles:
        require(grid[y][x] == "." and (x, y) not in occupied,
                "walking steps requires unoccupied ordinary floor")
    require(g.pos()[1:] in tiles, "start on one of the two walking tiles")
    mapping = {(1, 0): "right", (-1, 0): "left", (0, 1): "down", (0, -1): "up"}
    hatched = 0
    for _ in range(count):
        before = g.st()
        require(before["mode"] == "overworld" and not before.get("script")
                and not before.get("locked"), "floor walking needs field control")
        current = (before["x"], before["y"])
        require(current in tiles, "the player left the walking lane")
        target = b if current == a else a
        direction = mapping[(target[0] - current[0], target[1] - current[1])]
        g.face(direction)
        g.d.press(direction)
        g.step(24)
        state = g.st()
        if state.get("hatch") or state.get("script") == "EventScript_EggHatch":
            finish_hatch(g)
            hatched += 1
            state = g.st()
        require((state["map"], state["x"], state["y"])
                == (before["map"], *target), "the actual floor step did not finish")
        require(state["steps"] == before["steps"] + 1,
                "one direction press must complete exactly one native step")
        if hatched and stop_on_hatch:
            return hatched
    return hatched


def hatch_togepi(g, checkpoint):
    """Hatch the received individual with ordinary steps in Selphy's house."""
    import five_island_playthrough as island
    import playthrough_frlg as p
    require(g.pos()[0] == "FiveIsland_ResortGorgeous_House", "use the actual safe indoor walking lane")
    p.walk(g, 4, 5, item=p.road_item(g))
    before = island.saved(g)
    eggs = [mon for mon in before["party"] if mon["species"] == "TOGEPI"]
    require(len(eggs) == 1, "carry the gentleman's actual Togepi")
    egg = eggs[0]
    if not egg["is_egg"]:
        # A long Selphy request sequence may already have hatched it through
        # walk_floor_steps. Revisit without attempting to hatch it twice.
        require("TOGEPI" in before["dex_caught"] and egg["ot_id"] == before["trainer_id"],
                "an already hatched gift must retain its original ownership and dex entry")
        checkpoint("togepi_hatched")
        return
    require("TOGEPI" not in before["dex_caught"], "the gift must still be an unregistered egg")
    for _ in range(20):
        hatched = walk_floor_steps(g, 256, stop_on_hatch=True)
        current = island.saved(g)
        mon = next(mon for mon in current["party"] if mon["species"] == "TOGEPI")
        print(f"  [Togepi] egg={mon['is_egg']}, native friendship/cycles={mon['friendship']}", flush=True)
        if hatched:
            break
    else:
        raise AssertionError("the original Togepi egg did not hatch after ordinary walking")
    require(not mon["is_egg"] and mon["level"] == 5 and mon["friendship"] == 120,
            "the original hatch must create a level-five mon with hatch friendship")
    for key in ("personality", "ivs", "ot_id", "ot_name", "met_game", "moves", "pokerus", "markings"):
        require(mon[key] == egg[key], f"hatching must preserve the original egg's {key}")
    require(mon["met_level"] == 0 and mon["language"] == 2 and mon["nickname"] == ""
            and mon["hp"] == mon["max_hp"], "declined naming must retain the original hatch result")
    require(mon["met_location"] == 159 and mon["met_place"] == "RESORT GORGEOUS",
            "the hatch must record the original current region-map section")
    require(set(current["dex_caught"]) == set(before["dex_caught"]) | {"TOGEPI"},
            "the hatch must register exactly Togepi as newly caught")
    require(current["bag"] == before["bag"] and current["money"] == before["money"],
            "hatching must not consume supplies")
    checkpoint("togepi_hatched")


def revisit_gentleman(g, checkpoint):
    import five_island_playthrough as island
    import playthrough_frlg as p
    if g.pos()[0] == "FiveIsland_ResortGorgeous_House":
        p.leave_map_by_warp(g, "FiveIsland_ResortGorgeous", item=p.road_item(g))
    require(g.pos()[0] == "FiveIsland_ResortGorgeous", "return from the actual resort")
    island.cross_water_edge(g, "down", "FiveIsland_WaterLabyrinth", range(12, 4, -1))
    island.labyrinth_gentleman(g)
    before = island.saved(g)
    require(any(mon["species"] == "TOGEPI" and not mon["is_egg"]
                and mon["ot_id"] == before["trainer_id"] for mon in before["party"]),
            "show the gentleman a hatched Togepi with the player's full OT id")
    text = island.talk(g)
    after = island.saved(g)
    require("DAISY" in text, "the original post-hatch Daisy comment must print")
    require(after["fame_checker"][1] & (1 << 4), "Daisy's original third Fame Checker entry must be granted")
    require(all(value == before["fame_checker"][index]
                for index, value in enumerate(after["fame_checker"]) if index != 1),
            "the Daisy comment must not change other Fame Checker people")
    require(after["party"] == before["party"] and after["bag"] == before["bag"]
            and after["money"] == before["money"], "the return comment must not give another egg")
    island.talk(g)
    repeated = island.saved(g)
    for key in ("party", "bag", "money", "fame_checker"):
        require(repeated[key] == after[key], f"repeat Daisy comment changed {key}")
    checkpoint("togepi_gentleman_revisited")


def togepi_hatch_and_revisit(g, checkpoint):
    hatch_togepi(g, checkpoint)
    revisit_gentleman(g, checkpoint)
