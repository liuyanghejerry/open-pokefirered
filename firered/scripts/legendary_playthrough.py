"""Drive ordinary preparation, Zapdos capture and physical reentry checkpoints.

Only controller input changes the game; inventory, battle identity and story
flags are observations. Reuse the existing navigation and battle owners.
"""

import json

from frlg import require, required_party_input
from icefall_playthrough import surf_walk
import playthrough_frlg as p
from sapphire_playthrough import cave_ladder, cross_land

CAPTURE_KIT = {"ULTRA_BALL": 40, "HYPER_POTION": 12, "FULL_HEAL": 4, "MAX_REPEL": 6}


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


def buy_at_mart(g, city, door, targets):
    """Top up actual shelf items through the clerk's ordinary BUY pages."""
    require(g.pos()[0] == city, f"start outside {city}'s mart")
    p.enter_warp(g, door, "up", expect_map=city + "_Mart", item=p.road_item(g))
    g.nav_to(2, 5)
    g.face("up")
    g.tap("a")
    g.wait("shop_open", 600)
    for item, target in targets.items():
        need = max(0, target - g.bag_count(item))
        require(g.st()["money"] >= need * p.item_price(item), f"cannot afford {need} {item}")
        if need:
            g.shop_buy(item, need)
        require(g.bag_count(item) >= target, f"the clerk did not supply {item}")
    g.shop_close()
    p.leave_map_by_warp(g, city, item=p.road_item(g))


def buy_capture_supplies(g, checkpoint):
    """Use Saffron's medicine shelf and Fuchsia's original ULTRA BALL shelf."""
    if g.pos()[0] == "SaffronCity_PokemonCenter_1F":
        p.leave_center(g)
    require(g.pos()[0] == "SaffronCity", "start after the ordinary rematch trip")
    needed = sum(max(0, target - g.bag_count(item)) * p.item_price(item)
                 for item, target in CAPTURE_KIT.items())
    require(g.st()["money"] >= needed, f"capture kit needs {needed} from the actual bag")
    buy_at_mart(g, "SaffronCity", (40, 21),
                {item: count for item, count in CAPTURE_KIT.items() if item != "ULTRA_BALL"})
    checkpoint("capture_medicine")
    p.seeker_saffron_to_fuchsia(g, item=p.road_item(g))
    buy_at_mart(g, "FuchsiaCity", p.FUCHSIA_MART_DOOR, {"ULTRA_BALL": CAPTURE_KIT["ULTRA_BALL"]})
    checkpoint("capture_balls")
    p.seeker_road_to_saffron(g, item=p.road_item(g), base=False)
    p.saffron_center(g, item=p.road_item(g))
    checkpoint("capture_kit_ready")


def prepare_capture_party(g, checkpoint):
    """Visit Saffron's PC for the Magneton caught on the Dex tour and Mewtwo."""
    import pc_playthrough as pc

    wanted = ("MAGNETON", "MEWTWO")
    missing = [name for name in wanted if not any(mon["sp"] == name for mon in g.st()["party"])]
    if not missing:
        checkpoint("capture_party_ready")
        return
    if g.pos()[0] == "SaffronCity":
        p.enter_warp(g, p.SAFFRON_CENTER_DOOR, "up", expect_map="SaffronCity_PokemonCenter_1F",
                     item=p.road_item(g))
    require(g.pos()[0] == "SaffronCity_PokemonCenter_1F", "prepare the party at Saffron's center")
    g.save()
    saved = json.loads(g.save_path.read_text())
    for species in missing:
        pc.box_member(saved, species)  # reject missing or ambiguous individuals before changing the party
    to_deposit = max(0, len(g.st()["party"]) + len(missing) - 6)
    reserves = [mon for mon in saved["party"] if mon["species"] in ("GLOOM", "PIDGEY")]
    require(len(reserves) >= to_deposit, "retain the mainline HM carriers and battle lead")
    if to_deposit:
        box_id = next((i for i, box in enumerate(saved["pc_boxes"])
                       if len(box["mons"]) + to_deposit <= 30), None)
        require(box_id is not None, "no room to store the reserve party members")
        pc.open_storage(g, 1)
        for mon in reserves[:to_deposit]:
            slot = next(i for i, row in enumerate(g.st()["party"]) if row["sp"] == mon["species"])
            pc.deposit(g, slot, mon.get("nickname") or mon["species"], box_id)
        pc.close_storage(g)
    g.save()
    saved = json.loads(g.save_path.read_text())
    pc.open_storage(g, 0)
    for species in missing:
        box_id, slot, mon = pc.box_member(saved, species)
        pc.withdraw(g, box_id, slot, mon.get("nickname") or species)
    pc.close_storage(g)
    p.leave_center(g)
    checkpoint("capture_party_ready")


def saffron_to_zapdos(g, checkpoint):
    """Walk the north gate, Route 9 and Route 10's river to the static bird."""
    if g.pos()[0] == "SaffronCity_PokemonCenter_1F":
        p.leave_center(g)
    require(g.pos()[0] == "SaffronCity", "start with the capture kit in Saffron")
    require("FLAG_FOUGHT_ZAPDOS" not in g.st()["flags"], "Zapdos must still await its story battle")
    p.enter_warp(g, (34, 5), "up", expect_map="Route5_SouthEntrance", item=p.road_item(g))
    p.enter_warp(g, (4, 1), "up", expect_map="Route5", item=p.road_item(g))
    p.route5_to_cerulean(g, item=p.road_item(g))
    p.cerulean_center(g)
    p.cerulean_to_route9(g, item=p.road_item(g))
    p.route9_cross(g, item=p.road_item(g))
    checkpoint("route10_bank")
    p.walk(g, 18, 4, item=p.road_item(g))
    for target in ((19, 20), (19, 45), (18, 45), (14, 44), (7, 41)):
        surf_walk(g, *target, elev_aware=True)
    p.enter_warp(g, (7, 40), "up", expect_map="PowerPlant", item=p.road_item(g))
    checkpoint("power_plant_entry")
    p.walk(g, 5, 12, tries=1600, item=p.road_item(g), elev_aware=True)
    checkpoint("zapdos_approach")


def capture_move(battle, paralyzed):
    """Plan only safe weakening moves; twenty HP is Sonic Boom's stop line."""
    if battle.get("player_species") != "MAGNETON":
        return None
    available = dict(zip(battle.get("moves", []), battle.get("pp", [])))
    if not paralyzed and available.get("THUNDER_WAVE", 0):
        return "THUNDER_WAVE"
    if battle["foe_hp"] > 20 and available.get("SONIC_BOOM", 0):
        return "SONIC_BOOM"
    return None


def play_capture_move(g, move):
    """Choose one move and finish its real turn, including faint replacement."""
    g.battle_menu_to(0)
    battle = g.battle_state()
    slot = battle["moves"].index(move)
    require(battle["pp"][slot] > 0, f"{move} has no remaining PP")
    if move == "SONIC_BOOM":
        require(battle["foe_hp"] > 20, "Sonic Boom would knock out the capture target")
    g.battle_action("FIGHT")
    g.battle_move_to(slot)
    g.tap("a", gap=1)
    messages, memo = [], {}
    for _ in range(2400):
        battle = g.battle_state()
        require(battle, "the capture target fainted before a ball could be thrown")
        message = " ".join((battle.get("msg") or "").replace("|", " ").split())
        if message and message not in messages:
            messages.append(message)
        handled, _ = required_party_input(g, battle, memo)
        if handled:
            continue
        if battle.get("phase") == "menu":
            print(f"  [capture] {move}: foe {battle['foe_hp']}/{battle['foe_max']}, "
                  f"{battle['player_species']} {battle['hp']}/{battle['max']}", flush=True)
            return messages
        g._advance_capture_page(battle)
    raise AssertionError(f"{move} did not finish its native turn")


def capture_heal(g, floor=0.5):
    """Recover or spend real medicine, taking the enemy's reply normally."""
    battle = g.battle_state()
    if battle["hp"] >= battle["max"] * floor:
        return False
    available = dict(zip(battle.get("moves", []), battle.get("pp", [])))
    if available.get("RECOVER", 0):
        play_capture_move(g, "RECOVER")
    else:
        item = next((name for name in ("HYPER_POTION", "FULL_RESTORE", "SUPER_POTION")
                     if g.bag_count(name)), None)
        require(item, "capture medicine has run out")
        g.use_item_in_battle(item)
    g.battle_menu_to(0)
    return True


def catch_zapdos(g, checkpoint):
    """Catch the original level-50 bird with earned party members and balls."""
    require(g.pos() == ("PowerPlant", 5, 12), "start at the original Zapdos approach")
    require("FLAG_FOUGHT_ZAPDOS" not in g.st()["flags"], "Zapdos is already completed")
    party = g.st()["party"]
    slot = next(i for i, mon in enumerate(party) if mon["sp"] == "MAGNETON")
    if slot:
        g.party_lead(slot)
    require(g.st()["party"][0]["sp"] == "MAGNETON", "the capture lead was not selected")
    checkpoint("zapdos_ready")
    dex_before = g.st()["dex"][1]
    g.face("up")
    g.tap("a")
    for _ in range(1000):
        if g.battle_state():
            break
        g.tap("a")
    battle = g.battle_state()
    require(battle and battle["foe"] == "ZAPDOS" and battle["foe_lv"] == 50
            and not battle.get("trainer"), "the original Zapdos encounter did not start")
    g.battle_menu_to(0)
    paralyzed = False
    for _ in range(50):
        battle = g.battle_state()
        move = capture_move(battle, paralyzed)
        if move is None:
            break
        if capture_heal(g):
            continue
        messages = play_capture_move(g, move)
        paralyzed |= any("ZAPDOS is paralyzed!" in text or "ZAPDOS is already paralyzed!" in text
                         for text in messages)
    else:
        raise AssertionError("capture preparation did not finish within its turn budget")
    battle = g.battle_state()
    print(f"  [capture] ready: foe HP {battle['foe_hp']}, paralysis observed {paralyzed}", flush=True)
    # Mewtwo's Recover and larger HP pool make the throw phase sustainable.
    if battle["player_species"] != "MEWTWO":
        slot = next((i for i, mon in enumerate(battle["party"])
                     if mon["sp"] == "MEWTWO" and mon["hp"] > 0), None)
        if slot is not None:
            g.switch_in(slot)
    throws = 0
    for _ in range(80):
        g.battle_menu_to(0)
        if capture_heal(g):
            continue
        ball = next((name for name in ("ULTRA_BALL", "GREAT_BALL", "POKE_BALL")
                     if g.bag_count(name)), None)
        if ball is None:
            p.road_flee(g)
            p.settle_field(g)
            checkpoint("zapdos_out_of_balls")
            raise AssertionError("capture balls ran out; the ordinary escape checkpoint retains costs")
        result = g.catch_mon(ball=ball, balls=1, weaken=False)
        throws += 1
        print(f"  [capture] throw {throws} {ball}: {result}, {g.bag_count(ball)} left", flush=True)
        require(result in ("caught", "broke"), f"Zapdos battle ended without capture: {result}")
        if result == "caught":
            break
    else:
        raise AssertionError("Zapdos capture exceeded the action budget")
    p.settle_field(g)
    flags = g.st()["flags"]
    require("FLAG_FOUGHT_ZAPDOS" in flags and "FLAG_HIDE_ZAPDOS" in flags,
            "the captured bird's original completion flags are missing")
    require("FLAG_SYS_SPECIAL_WILD_BATTLE" not in flags, "the special battle flag did not clear")
    require(g.st()["dex"][1] == dex_before + 1, "the new species was not registered")
    g.save()
    saved = json.loads(g.save_path.read_text())
    caught = [mon for box in saved["pc_boxes"] for mon in box["mons"] if mon["species"] == "ZAPDOS"]
    require(len(saved["party"]) == 6 and len(caught) == 1 and caught[0]["level"] == 50,
            "the full party must send exactly one original level-50 Zapdos to PC")
    checkpoint("zapdos_caught")


def revisit_zapdos(g, checkpoint):
    require(g.pos()[0] == "PowerPlant" and "FLAG_FOUGHT_ZAPDOS" in g.st()["flags"],
            "start after the completed Zapdos battle")
    party = g.st()["party"]
    slot = max(range(len(party)), key=lambda i: party[i]["lv"] if party[i]["hp"] else -1)
    if slot:
        g.party_lead(slot)
    # The event table also contains (4,39)/(6,39), but those cells are walls.
    # The live MB_SOUTH_ARROW_WARP mat is (5,38), the actual front exit.
    p.enter_warp(g, (5, 38), "down", expect_map="Route10", item=p.road_item(g))
    p.enter_warp(g, (7, 40), "up", expect_map="PowerPlant", item=p.road_item(g))
    p.walk(g, 5, 12, tries=1600, item=p.road_item(g), elev_aware=True)
    require(g.npc_at(5, 11) is None, "the caught Zapdos respawned after reentry")
    g.face("up")
    g.tap("a")
    g.step(120)
    require(not g.in_battle_chain(), "the completed Zapdos encounter triggered again")
    checkpoint("zapdos_revisited")
