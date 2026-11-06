"""Reach the seven Tanoby chambers and solve their actual Strength puzzle."""

from frlg import require
import five_island_playthrough as island
import pc_playthrough as pc
import playthrough_frlg as p
from sapphire_playthrough import quest_walk, sail, scene

KEY = "SevenIsland_SevaultCanyon_TanobyKey"
CANYON = "SevenIsland_SevaultCanyon"
RUINS = "SevenIsland_TanobyRuins"
UNLOCKED = "FLAG_SYS_UNLOCKED_TANOBY_RUINS"
CHAMBERS = (
    ("Monean", (120, 10), "A?"),
    ("Liptoo", (103, 10), "CDHUO"),
    ("Weepth", (88, 8), "NSIE"),
    ("Dilford", (44, 11), "PLJRQ"),
    ("Scufib", (32, 9), "YTGFK"),
    ("Rixy", (12, 15), "VWXMB"),
    ("Viapois", (11, 6), "Z!"),
)
# One ordinary solution to the original floor layout. Every row names the
# stand, direction, original rock tile and its next tile; no object is moved
# by the driver except through a real directional Strength push.
PUSHES = (
    ((7, 10), "left", (6, 10), (5, 10)),
    ((5, 11), "up", (5, 10), (5, 9)),
    ((5, 10), "up", (5, 9), (5, 8)),
    ((6, 10), "up", (6, 9), (6, 8)),
    ((6, 9), "up", (6, 8), (6, 7)),
    ((7, 7), "up", (7, 6), (7, 5)),
    ((7, 6), "up", (7, 5), (7, 4)),
    ((7, 5), "up", (7, 4), (7, 3)),
    ((7, 4), "up", (7, 3), (7, 2)),
    ((9, 6), "left", (8, 6), (7, 6)),
    ((7, 7), "up", (7, 6), (7, 5)),
    ((7, 6), "up", (7, 5), (7, 4)),
    ((5, 6), "right", (6, 6), (7, 6)),
    ((6, 8), "up", (6, 7), (6, 6)),
    ((8, 4), "left", (7, 4), (6, 4)),
    ((7, 4), "left", (6, 4), (5, 4)),
    ((6, 4), "left", (5, 4), (4, 4)),
    ((7, 7), "up", (7, 6), (7, 5)),
    ((7, 6), "left", (6, 6), (5, 6)),
    ((7, 6), "up", (7, 5), (7, 4)),
    ((6, 4), "right", (7, 4), (8, 4)),
    ((7, 4), "right", (8, 4), (9, 4)),
    ((7, 10), "right", (8, 10), (9, 10)),
    ((8, 10), "up", (8, 9), (8, 8)),
    ((8, 9), "up", (8, 8), (8, 7)),
    ((8, 8), "up", (8, 7), (8, 6)),
    ((7, 6), "right", (8, 6), (9, 6)),
    ((8, 4), "right", (9, 4), (10, 4)),
    ((9, 11), "up", (9, 10), (9, 9)),
    ((9, 10), "up", (9, 9), (9, 8)),
)
INITIAL = ((7, 6), (8, 6), (8, 9), (6, 10), (8, 10), (6, 9), (6, 6))
SOLVED = ((7, 2), (4, 4), (10, 4), (5, 6), (9, 6), (5, 8), (9, 8))
RUMBLE = "SevenIsland_SevaultCanyon_TanobyKey_Text_MysteriousRumbleFarAway"


def reach_seven_island(g, checkpoint):
    require(g.pos()[0] == "FiveIsland_WaterLabyrinth", "start after the actual Togepi return")
    island.labyrinth_to_center(g)
    p.enter_warp(g, (7, 8), "down", expect_map="FiveIsland", item=p.road_item(g))
    p.enter_warp(g, (12, 14), "down", expect_map="FiveIsland_Harbor", item=p.road_item(g))
    sail(g, "FiveIsland", "SevenIsland")
    p.enter_warp(g, (8, 2), "up", expect_map="SevenIsland", item=p.road_item(g))
    p.heal_at_center(g, (12, 3), "up", "SevenIsland_PokemonCenter_1F", stand=(7, 4))
    checkpoint("seven_island_arrival")


def reach_tanoby_key(g, checkpoint):
    if g.pos()[0] == "SevenIsland_PokemonCenter_1F":
        p.enter_warp(g, (7, 8), "down", expect_map="SevenIsland", item=p.road_item(g))
    if g.pos()[0] == "SevenIsland":
        island.cross_water_edge(g, "down", "SevenIsland_SevaultCanyon_Entrance", range(g.grid()["w"]))
    if g.pos()[0] == "SevenIsland_SevaultCanyon_Entrance":
        island.cross_water_edge(g, "right", CANYON, range(g.grid()["h"]))
    require(g.pos()[0] == CANYON, "walk the actual Sevault Canyon connection")
    quest_walk(g, 7, 18)
    p.enter_warp(g, (7, 17), "up", expect_map=KEY, item=p.road_item(g))
    require(UNLOCKED not in g.st()["flags"], "visit the untouched puzzle before solving it")
    checkpoint("tanoby_key_unstarted")


def canyon_to_ruins(g):
    if g.pos()[0] == KEY:
        p.leave_map_by_warp(g, CANYON, item=p.road_item(g))
    require(g.pos()[0] == CANYON, "reach the ruins from their actual northern canyon")
    island.cross_water_edge(g, "down", RUINS, range(g.grid()["w"]))


def enter_chamber(g, name, door):
    require(g.pos()[0] == RUINS, "use the chamber's actual island entrance")
    island.surf_walk(g, door[0], door[1] + 1, elev_aware=True)
    p.enter_warp(g, door, "up", expect_map=f"{RUINS}_{name}Chamber", item=p.road_item(g))


def chamber_lane(g):
    """Choose reachable adjacent encounter tiles, without moving the player."""
    grid = g.grid()
    start = g.pos()[1:]
    pairs = [((x, y), (x + 1, y))
             for y, row in enumerate(grid["grid"])
             for x in range(grid["w"] - 1) if row[x:x + 2] == "gg"]
    pairs.sort(key=lambda pair: abs(pair[0][0] - start[0]) + abs(pair[0][1] - start[1]))
    for pair in pairs:
        try:
            path = g.bfs(grid, start, pair[0], elev_aware=True)
            require(g.bfs(grid, pair[0], pair[1], elev_aware=True) == [pair[1]],
                    "the encounter tiles must be directly adjacent and passable")
        except AssertionError:
            continue
        return pair, path
    raise AssertionError("no reachable original encounter-floor lane")


def chamber_step(g, target):
    before = g.st()
    require(before["mode"] == "overworld" and not before.get("locked")
            and not before.get("script"), "walking needs the original field owner")
    delta = target[0] - before["x"], target[1] - before["y"]
    direction = {(0, -1): "up", (0, 1): "down", (-1, 0): "left", (1, 0): "right"}.get(delta)
    require(direction is not None, "walk one adjacent chamber tile")
    g.face(direction)
    g.d.press(direction)
    g.step(24)
    state = g.st()
    require((state["map"], state["x"], state["y"]) == (before["map"], *target)
            and state["steps"] == before["steps"] + 1, "the chamber step must really complete")
    return g.in_battle_chain(state)


def visit_locked_chambers(g, checkpoint):
    require(UNLOCKED not in g.st()["flags"], "inspect the original pre-puzzle rooms")
    canyon_to_ruins(g)
    for name, door, _ in CHAMBERS:
        enter_chamber(g, name, door)
        before = island.saved(g)
        require(g.st()["repel"] == 0, "Repel must not mask the locked-ruins encounter gate")
        pair, path = chamber_lane(g)
        for target in path:
            require(not chamber_step(g, target), "an unsolved chamber started a wild encounter")
        for _ in range(128):
            target = pair[1] if g.pos()[1:] == pair[0] else pair[0]
            require(not chamber_step(g, target), "an unsolved chamber started a wild encounter")
        after = island.saved(g)
        require(after["saved_weather"] == 11, "the unsolved room must retain original WEATHER_SHADE")
        for key in ("dex_seen", "dex_caught", "bag", "money"):
            require(after[key] == before[key], f"locked-room walking changed {key}")
        require(UNLOCKED not in after["flags"], "visiting the rooms must not solve the key")
        checkpoint(f"tanoby_locked_{name.lower()}")
        p.leave_map_by_warp(g, RUINS, item=p.road_item(g))
    island.cross_water_edge(g, "up", CANYON, range(48, 72))
    reach_tanoby_key(g, checkpoint)
    checkpoint("tanoby_locked_rooms_complete")


def key_objects(save):
    return {obj["local_id"]: (tuple(obj["initial"]), tuple(obj["current"]))
            for obj in save["field_objects"]
            if obj["map"] == KEY and obj["sprite_name"] == "pushable_boulder"}


def wait_for_final_rumble(g, frames=1600):
    """The final message must hold the unlock until actual acknowledgement."""
    for _ in range(frames):
        state = g.st()
        require(UNLOCKED not in state["flags"], "the final rumble was unlocked before acknowledgement")
        if (state.get("native_field_message") or {}).get("source") == RUMBLE:
            g.step(600)
            state = g.st()
            require(UNLOCKED not in state["flags"]
                    and (state.get("native_field_message") or {}).get("source") == RUMBLE,
                    "waiting must leave the final message and unlock gate intact")
            return
        g.step(1)
    raise AssertionError("the seventh switch did not print the original final rumble")


def push_rows(g, rows):
    for stand, direction, source, target in rows:
        require(g.pos()[0] == KEY, "push in the actual Tanoby Key")
        p.walk(g, *stand, item=p.road_item(g))
        before = island.saved(g)
        count = dict(before["vars"]).get("VAR_TEMP_8", 0)
        if "FLAG_SYS_USE_STRENGTH" not in before["flags"]:
            text = island.talk(g, direction)
            require("used STRENGTH!" in text and "FLAG_SYS_USE_STRENGTH" in g.st()["flags"],
                    "the ordinary boulder question must activate Strength")
        g.face(direction)
        rocks = set(p.boulder_tiles(g))
        require(source in rocks and target not in rocks, "the planned rock and empty destination must exist")
        g.d.press(direction)
        for _ in range(96):
            g.step(1)
            if set(p.boulder_tiles(g)) != rocks:
                break
        else:
            raise AssertionError(f"the real Strength push did not move {source}")
        require(set(p.boulder_tiles(g)) == rocks - {source} | {target},
                "a push must move exactly the selected rock by one tile")
        g.step(64)
        require(g.pos() == (KEY, *stand), "the player must walk in place during the push")
        expected = count + int(target in SOLVED)
        if expected == 7:
            wait_for_final_rumble(g)
        texts = []
        scene(g, texts, [])
        after = island.saved(g)
        require(dict(after["vars"])["VAR_TEMP_8"] == expected,
                "the original coordinate script must count exactly the landed switch")
        require((UNLOCKED in after["flags"]) == (expected == 7), "only all seven switches may unlock the ruins")
        require({key: value[0] for key, value in key_objects(before).items()}
                == {key: value[0] for key, value in key_objects(after).items()},
                "Strength must preserve the original initial coordinates")
        if expected == 7:
            require("rumble" in " ".join(texts).lower(), "the original completion message must print")
        if expected != count:
            print(f"  [Tanoby] original switch count {count} -> {expected}", flush=True)


def partial_key(g, checkpoint):
    before = island.saved(g)
    require(g.pos()[0] == KEY and UNLOCKED not in before["flags"], "begin with the unsolved key")
    require(set(p.boulder_tiles(g)) == set(INITIAL), "the original seven starting rocks must be present")
    require(all(dict(before["vars"]).get(f"VAR_TEMP_{i}", 0) == 0 for i in range(1, 9)),
            "begin with no pressed switches")
    push_rows(g, PUSHES[:3])
    state = island.saved(g)
    require(dict(state["vars"])["VAR_TEMP_6"] == 100 and dict(state["vars"])["VAR_TEMP_8"] == 1,
            "the first real floor switch must be recorded")
    checkpoint("tanoby_partial")


def solve_key(g, checkpoint):
    require(g.pos()[0] == KEY, "resume the actual partially solved puzzle")
    require(p.saved_var(g, "VAR_TEMP_8") == 1 and UNLOCKED not in g.st()["flags"],
            "the partial save must preserve one switch without unlocking")
    p.leave_map_by_warp(g, CANYON, item=p.road_item(g))
    reach_tanoby_key(g, checkpoint)
    before = island.saved(g)
    require(set(p.boulder_tiles(g)) == set(INITIAL), "a real new visit must restore unsolved rocks")
    require(all(dict(before["vars"]).get(f"VAR_TEMP_{i}", 0) == 0 for i in range(1, 9)),
            "a real new visit must reset the partial switch counters")
    checkpoint("tanoby_partial_reset")
    push_rows(g, PUSHES)
    after = island.saved(g)
    require(set(p.boulder_tiles(g)) == set(SOLVED), "all seven actual rocks must rest on floor buttons")
    require(after["bag"] == before["bag"] and after["money"] == before["money"],
            "pushing the puzzle must not consume inventory")
    checkpoint("tanoby_solved")
    p.leave_map_by_warp(g, CANYON, item=p.road_item(g))
    quest_walk(g, 7, 18)
    p.enter_warp(g, (7, 17), "up", expect_map=KEY, item=p.road_item(g))
    verify_solved_visit(g, checkpoint)


def verify_solved_visit(g, checkpoint):
    require(g.pos()[0] == KEY, "inspect the solved key after actual reentry")
    # At the entrance only the four southern objects are instantiated. The
    # original map transition has placed the northern templates, but they
    # become live objects only when the player actually approaches them.
    p.walk(g, 7, 7, item=p.road_item(g))
    entered = island.saved(g)
    require(UNLOCKED in entered["flags"], "a new visit must retain the original unlock flag")
    require({key: value[1] for key, value in key_objects(entered).items()}
            == dict(enumerate(SOLVED, 1)), "the original transition must restore each solved-ring object by id")
    require(all(dict(entered["vars"]).get(f"VAR_TEMP_{i}", 0) == 0 for i in range(1, 9)),
            "a solved new visit clears temporary counts without replaying the solution")
    checkpoint("tanoby_solved_reentered")


def unown_letter(personality):
    # Original GET_UNOWN_LETTER: the two low bits of each byte, then mod 28.
    folded = (((personality >> 24) & 3) << 6 | ((personality >> 16) & 3) << 4
              | ((personality >> 8) & 3) << 2 | (personality & 3))
    return "ABCDEFGHIJKLMNOPQRSTUVWXYZ!?"[folded % 28]


def new_boxed_unown(before, after, letters):
    """Prove a new individual, including when the species was already caught."""
    require(sum(len(box["mons"]) for box in after["pc_boxes"])
            == sum(len(box["mons"]) for box in before["pc_boxes"]) + 1,
            "the capture must add exactly one actual boxed Unown")
    other_species = {mon["species"] for box in before["pc_boxes"] for mon in box["mons"]} - {"UNOWN"}
    for species in other_species:
        require(pc.box_members(before, species) == pc.box_members(after, species),
                "the capture must preserve other boxed species and slots")
    old = pc.box_members(before, "UNOWN")
    remaining = pc.box_members(after, "UNOWN")
    for record in old:
        require(record in remaining, "catching another form must preserve existing boxed individuals and slots")
        remaining.remove(record)
    require(len(remaining) == 1, "the capture must add exactly one actual boxed Unown")
    mon = remaining[0][2]
    require(not mon["is_egg"] and mon["level"] == 25 and mon["met_level"] == 25
            and mon["ot_id"] == after["trainer_id"], "the original wild level and catching trainer must be retained")
    require(unown_letter(mon["personality"]) in letters, "the form must belong to this original chamber")
    require(set(after["dex_caught"]) == set(before["dex_caught"]) | {"UNOWN"},
            "different Unown forms must share the same caught-species entry")
    return mon


def encounter_in_chamber(g, steps=512):
    require(UNLOCKED in g.st()["flags"] and g.st()["repel"] == 0,
            "encounter the unlocked room without Repel")
    pair, path = chamber_lane(g)
    for target in path:
        if chamber_step(g, target):
            break
    else:
        for _ in range(steps):
            target = pair[1] if g.pos()[1:] == pair[0] else pair[0]
            if chamber_step(g, target):
                break
        else:
            raise AssertionError("the unlocked original chamber never produced an encounter")
    g.wait("battle", 900)
    battle = g.battle_state()
    require(battle and battle["foe"] == "UNOWN" and battle["foe_lv"] == 25
            and not battle.get("trainer"), "the chamber must produce an original level-25 wild Unown")


def visit_unlocked_chambers(g, checkpoint):
    require(UNLOCKED in g.st()["flags"], "actually solve the original seven-switch puzzle first")
    canyon_to_ruins(g)
    for index, (name, door, letters) in enumerate(CHAMBERS):
        enter_chamber(g, name, door)
        before = island.saved(g)
        require(len(before["party"]) == 6, "keep the real full traveling party for storage delivery")
        encounter_in_chamber(g)
        balls = g.bag_count("ULTRA_BALL")
        result = g.catch_mon("ULTRA_BALL", balls=10, weaken=False, heal_item=p.road_item(g))
        if g.in_battle_chain():
            from legendary_playthrough import escape_capture
            escape_capture(g)
        after = island.saved(g)
        # catch_mon's dex counter only names a first-species success. For
        # later forms the actual new boxed record is the authoritative result.
        mon = new_boxed_unown(before, after, letters)
        require(after["saved_weather"] == 0, "the solved chamber must use its original clear weather")
        # Original region_map_sections.json assigns the seven chamber
        # sections consecutively from Monean (188) to Viapois (194).
        require(mon["met_location"] == 188 + index and mon["met_place"] == f"{name.upper()} CHAMBER",
                "the caught individual must record its actual original chamber")
        used = balls - g.bag_count("ULTRA_BALL")
        require(1 <= used <= 10 and after["money"] == before["money"],
                "the real capture must spend its balls without changing money")
        print(f"  [Tanoby] {name}: caught {unown_letter(mon['personality'])}, "
              f"{used} ULTRA_BALL, driver result {result}", flush=True)
        checkpoint(f"tanoby_unown_{name.lower()}")
        p.leave_map_by_warp(g, RUINS, item=p.road_item(g))
    revisit_chamber(g, checkpoint)
    return_to_seven_island(g)
    checkpoint("tanoby_chambers_complete")


def revisit_chamber(g, checkpoint):
    before = island.saved(g)
    require(g.pos()[0] == RUINS and UNLOCKED in before["flags"], "reenter after the actual capture tour")
    name, door, _ = CHAMBERS[-1]
    enter_chamber(g, name, door)
    encounter_in_chamber(g)
    from legendary_playthrough import escape_capture
    escape_capture(g)
    after = island.saved(g)
    for key in ("pc_boxes", "bag", "money", "dex_caught"):
        require(after[key] == before[key], f"ordinary reentry and escape changed {key}")
    require(UNLOCKED in after["flags"], "catching a form must not relock the chambers")
    checkpoint("tanoby_unown_revisit")
    p.leave_map_by_warp(g, RUINS, item=p.road_item(g))


def return_to_seven_island(g):
    if g.pos()[0] == RUINS:
        island.cross_water_edge(g, "up", CANYON, range(48, 72))
    if g.pos()[0] == CANYON:
        # The entrance map starts 20 rows north of the canyon. Its southern
        # half connects to canyon rows 0..19, not rows 20..39.
        island.cross_water_edge(g, "left", "SevenIsland_SevaultCanyon_Entrance", range(20))
    if g.pos()[0] == "SevenIsland_SevaultCanyon_Entrance":
        island.cross_water_edge(g, "up", "SevenIsland", range(g.grid()["w"]))
    require(g.pos()[0] == "SevenIsland", "walk back to the actual island town")
    p.heal_at_center(g, (12, 3), "up", "SevenIsland_PokemonCenter_1F", stand=(7, 4))


def tanoby_key_story(g, checkpoint):
    reach_seven_island(g, checkpoint)
    reach_tanoby_key(g, checkpoint)
    visit_locked_chambers(g, checkpoint)
    partial_key(g, checkpoint)
    solve_key(g, checkpoint)
