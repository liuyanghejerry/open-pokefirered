"""Drive ordinary preparation, legendary bird captures and reentry checkpoints.

Only controller input changes the game; inventory, battle identity and story
flags are observations. Reuse the existing navigation and battle owners.
"""

import json

from frlg import require, required_party_input
from icefall_playthrough import surf_walk
import playthrough_frlg as p
from sapphire_playthrough import cave_ladder, cross_land

CAPTURE_KIT = {"ULTRA_BALL": 40, "HYPER_POTION": 12, "FULL_HEAL": 4, "MAX_REPEL": 6}
BIRD_KIT = dict(CAPTURE_KIT, ULTRA_BALL=80)


class CaptureSuppliesExhausted(AssertionError):
    """The player escaped normally; the save retains the unsuccessful throws."""


class CaptureTurnLimit(AssertionError):
    """Escape before a long capture can exhaust the target into Struggle."""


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
    if g.pos()[0] == "SaffronCity_PokemonCenter_1F":
        p.leave_center(g)
    if g.pos()[0] == "CeruleanCity":
        p.cerulean_to_route5(g, item=p.road_item(g))
        p.route5_to_saffron(g, item=p.road_item(g))
    mark = g.whiteouts
    if g.st()["money"] < target:
        p.seeker_to_lane(g, item=p.road_item(g))
        checkpoint("capture_funds_entry")
    for first in range(1, 61, 3):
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
    reserves = [mon for mon in saved["party"] if mon["species"] in ("ODDISH", "GLOOM", "PIDGEY")]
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


def capture_available(battle):
    """Read the runtime's actual move restrictions, including Taunt/Disable."""
    moves = battle.get("moves", [])
    usable = battle.get("usable_moves", range(len(moves)))
    return {name: pp for slot, (name, pp) in enumerate(zip(moves, battle.get("pp", [])))
            if slot in usable and pp > 0}


def capture_move(battle, paralyzed, level=None):
    """Use only known fixed damage strictly below the target's remaining HP."""
    available = capture_available(battle)
    if not paralyzed and available.get("THUNDER_WAVE", 0):
        return "THUNDER_WAVE"
    if battle["foe_hp"] > 20 and available.get("SONIC_BOOM", 0):
        return "SONIC_BOOM"
    if battle["foe_hp"] > 40 and available.get("DRAGON_RAGE", 0):
        return "DRAGON_RAGE"
    if level and battle["foe_hp"] > level and available.get("SEISMIC_TOSS", 0):
        return "SEISMIC_TOSS"
    return None


def play_capture_move(g, move):
    """Choose one move and finish its real turn, including faint replacement."""
    g.battle_menu_to(0)
    battle = g.battle_state()
    slot = battle["moves"].index(move)
    require(battle["pp"][slot] > 0, f"{move} has no remaining PP")
    require(move in capture_available(battle), f"{move} is blocked by the current battle rules")
    if move == "SONIC_BOOM":
        require(battle["foe_hp"] > 20, "Sonic Boom would knock out the capture target")
    if move == "DRAGON_RAGE":
        require(battle["foe_hp"] > 40, "Dragon Rage would knock out the capture target")
    if move == "SEISMIC_TOSS":
        level = next(mon["lv"] for mon in g.st()["party"] if mon["sp"] == battle["player_species"])
        require(battle["foe_hp"] > level, "Seismic Toss would knock out the capture target")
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
    active = (battle.get("party") or [{}])[0]
    condition = str(active.get("status", "None")).split("(")[0]
    incapacitated = condition in ("Freeze", "Sleep")
    if battle["hp"] >= battle["max"] * floor:
        if incapacitated:
            cure = "ICE_HEAL" if condition == "Freeze" else "AWAKENING"
            item = next((name for name in (cure, "FULL_HEAL") if g.bag_count(name)), None)
            if item:
                g.use_item_in_battle(item)
                g.battle_menu_to(0)
                return True
        return False
    available = capture_available(battle)
    if available.get("RECOVER", 0) and not incapacitated:
        play_capture_move(g, "RECOVER")
    else:
        item = next((name for name in ("HYPER_POTION", "FULL_RESTORE", "SUPER_POTION")
                     if g.bag_count(name)), None)
        require(item, "capture medicine has run out")
        g.use_item_in_battle(item)
    g.battle_menu_to(0)
    return True


def catch_zapdos(g, checkpoint):
    catch_static_bird(g, checkpoint, species="ZAPDOS", map_name="PowerPlant", stand=(5, 12))


def refill_zapdos(g, checkpoint):
    require("FLAG_FOUGHT_ZAPDOS" not in g.st()["flags"], "the escaped Zapdos must remain available")
    # A return trip must preserve the first visit's archived kit and approach.
    def restock(name):
        checkpoint(f"zapdos_refill_{name}")

    restore_field_lead(g)
    power_plant_to_saffron(g, restock)
    raise_capture_funds(g, restock)
    buy_capture_supplies(g, restock)
    saffron_to_zapdos(g, restock)


def catch_articuno(g, checkpoint):
    for attempt in range(3):
        try:
            catch_static_bird(g, checkpoint, species="ARTICUNO", map_name="SeafoamIslands_B4F", stand=(9, 3))
            return
        except CaptureSuppliesExhausted:
            if attempt == 2:
                raise
            refill_articuno(g, checkpoint)


def catch_moltres(g, checkpoint):
    for attempt in range(3):
        try:
            catch_static_bird(g, checkpoint, species="MOLTRES", map_name="MtEmber_Summit",
                              stand=(9, 7), lead_species="MEWTWO", max_turns=30)
            return
        except CaptureTurnLimit:
            if attempt == 2:
                raise
            require("FLAG_FOUGHT_MOLTRES" not in g.st()["flags"], "the escaped bird must remain unfought")
            reenter_ember_summit(g)
            require(g.npc_at(9, 6) is not None, "the escaped Moltres did not return on map entry")
            checkpoint("moltres_retry")
        except CaptureSuppliesExhausted:
            if attempt == 2:
                raise
            refill_moltres(g, checkpoint)


def escape_capture(g):
    """Retry RUN after harmless turns when binding refuses it without a turn."""
    for attempt in range(13):
        g.battle_action("RUN")
        for _ in range(2400):
            battle = g.battle_state()
            if not battle:
                p.settle_field(g)
                return
            if battle.get("phase") == "menu":
                break
            g._advance_capture_page(battle)
        else:
            raise AssertionError("the escape result did not finish printing")
        require(attempt < 12, "the capture target still prevents escape after twelve safe turns")
        # Repeating a refused RUN can leave binding's duration frozen. A real
        # non-damaging turn lets it expire while keeping the target alive.
        if not capture_heal(g):
            available = capture_available(battle)
            move = next((name for name in ("RECOVER", "THUNDER_WAVE") if available.get(name, 0)), None)
            require(move, "no harmless move remains while escape is blocked")
            play_capture_move(g, move)


def catch_static_bird(g, checkpoint, *, species, map_name, stand, lead_species="MAGNETON",
                      max_turns=None):
    """Catch the original level-50 bird with earned party members and balls."""
    return catch_static_legendary(g, checkpoint, species=species, level=50,
                                 map_name=map_name, stand=stand,
                                 lead_species=lead_species, max_turns=max_turns)


def catch_static_legendary(g, checkpoint, *, species, level, map_name, stand,
                          lead_species="MAGNETON", max_turns=None, start=None,
                          weakener_species=None):
    """Share capture inputs while each original event owns its battle entry."""
    key = species.lower()
    require(g.pos() == (map_name, *stand), f"start at the original {species} approach")
    require(f"FLAG_FOUGHT_{species}" not in g.st()["flags"], f"{species} is already completed")
    party = g.st()["party"]
    levels = {mon["sp"]: mon.get("lv") for mon in party}
    slot = next(i for i, mon in enumerate(party) if mon["sp"] == lead_species)
    if slot:
        g.party_lead(slot)
    require(g.st()["party"][0]["sp"] == lead_species, "the capture lead was not selected")
    checkpoint(f"{key}_ready")
    dex_before = g.st()["dex"][1]
    if start is not None:
        start(g, species)
    else:
        g.face("up")
        g.tap("a")
        for _ in range(1000):
            if g.battle_state():
                break
            g.tap("a")
    battle = g.battle_state()
    require(battle and battle["foe"] == species and battle["foe_lv"] == level
            and not battle.get("trainer"), f"the original {species} encounter did not start")
    g.battle_menu_to(0)
    paralyzed = False
    turns = 0
    weakener_tried = False

    def check_turn_budget():
        # The caller chooses a budget below the original encounter's PP,
        # including Pressure. Count healing/weakening as well as balls,
        # then actually escape and revisit before Struggle recoil.
        if max_turns is not None and turns >= max_turns:
            print(f"  [capture] {turns} turns reached; escaping before target PP exhaustion", flush=True)
            escape_capture(g)
            p.settle_field(g)
            g.save()
            checkpoint(f"{key}_turn_limit")
            raise CaptureTurnLimit(f"{species} capture reached {turns} turns; escape retained costs")

    for _ in range(50):
        battle = g.battle_state()
        move = capture_move(battle, paralyzed, levels.get(battle["player_species"]))
        if move is None:
            if (weakener_species is not None and not weakener_tried
                    and battle["player_species"] != weakener_species):
                slot = next((i for i, mon in enumerate(battle.get("party") or [])
                             if mon["sp"] == weakener_species and mon["hp"] > 0), None)
                require(slot is not None, "the prepared capture weakener must be alive in the party")
                check_turn_budget()
                g.switch_in(slot)
                turns += 1
                weakener_tried = True
                continue
            break
        check_turn_budget()
        if capture_heal(g):
            turns += 1
            continue
        messages = play_capture_move(g, move)
        turns += 1
        paralyzed |= any(f"{species} is paralyzed!" in text or f"{species} is already paralyzed!" in text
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
            check_turn_budget()
            g.switch_in(slot)
            turns += 1
    throws = 0
    for _ in range(160):
        g.battle_menu_to(0)
        check_turn_budget()
        if capture_heal(g):
            turns += 1
            continue
        ball = next((name for name in ("ULTRA_BALL", "GREAT_BALL", "POKE_BALL")
                     if g.bag_count(name)), None)
        if ball is None:
            if max_turns is not None:
                escape_capture(g)
            else:
                p.road_flee(g)
            p.settle_field(g)
            g.save()
            checkpoint(f"{key}_out_of_balls")
            raise CaptureSuppliesExhausted("capture balls ran out; the ordinary escape checkpoint retains costs")
        result = g.catch_mon(ball=ball, balls=1, weaken=False)
        turns += 1
        throws += 1
        print(f"  [capture] throw {throws} {ball}: {result}, {g.bag_count(ball)} left", flush=True)
        if result not in ("caught", "broke"):
            # Let the real outcome script commit before reporting a failed
            # validation; a defeat must not leave only the pre-battle save.
            p.settle_field(g)
            g.save()
            checkpoint(f"{key}_ended")
            raise AssertionError(f"{species} battle ended without capture: {result}")
        if result == "caught":
            break
    else:
        raise AssertionError(f"{species} capture exceeded the action budget")
    p.settle_field(g)
    flags = g.st()["flags"]
    require(f"FLAG_FOUGHT_{species}" in flags and f"FLAG_HIDE_{species}" in flags,
            "the captured legendary's original completion flags are missing")
    require("FLAG_SYS_SPECIAL_WILD_BATTLE" not in flags, "the special battle flag did not clear")
    require(g.st()["dex"][1] == dex_before + 1, "the new species was not registered")
    g.save()
    saved = json.loads(g.save_path.read_text())
    caught = [mon for box in saved["pc_boxes"] for mon in box["mons"] if mon["species"] == species]
    require(len(saved["party"]) == 6 and len(caught) == 1 and caught[0]["level"] == level,
            f"the full party must send exactly one original level-{level} {species} to PC")
    checkpoint(f"{key}_caught")


def restore_field_lead(g):
    party = g.st()["party"]
    require(any(mon["hp"] for mon in party), "the field lead needs a living party member")
    slot = max(range(len(party)), key=lambda i: party[i]["lv"] if party[i]["hp"] else -1)
    if slot:
        g.party_lead(slot)


def revisit_zapdos(g, checkpoint):
    require(g.pos()[0] == "PowerPlant" and "FLAG_FOUGHT_ZAPDOS" in g.st()["flags"],
            "start after the completed Zapdos battle")
    restore_field_lead(g)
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


def zapdos_to_saffron(g, checkpoint):
    """Leave the plant and use the established Rock Tunnel road back to town."""
    require(g.pos()[0] == "PowerPlant" and "FLAG_FOUGHT_ZAPDOS" in g.st()["flags"],
            "start at the completed Zapdos checkpoint")
    power_plant_to_saffron(g, checkpoint)
    checkpoint("articuno_saffron")


def power_plant_to_saffron(g, checkpoint):
    p.enter_warp(g, (5, 38), "down", expect_map="Route10", item=p.road_item(g))
    p.power_plant_return_to_route10(g, item=p.road_item(g))
    p.heal_at_center(g, (13, 20), "up", "Route10_PokemonCenter_1F", stand=(7, 4))
    p.leave_center(g)
    checkpoint("route10_return")
    p.road_to_lavender(g, item=p.road_item(g))
    p.lavender_to_saffron(g, item=p.road_item(g))
    p.saffron_center(g, item=p.road_item(g))


def prepare_articuno_supplies(g, checkpoint):
    prepare_bird_supplies(g, checkpoint, "articuno_kit")


def prepare_moltres_supplies(g, checkpoint):
    from tutor_playthrough import prepare_capture_moves
    prepare_capture_moves(g, checkpoint)
    prepare_bird_supplies(g, checkpoint, "moltres_kit")


def prepare_bird_supplies(g, checkpoint, complete):
    """Earn the missing capture kit and buy it on the ordinary road to Fuchsia."""
    require(g.pos()[0] in ("SaffronCity", "SaffronCity_PokemonCenter_1F"),
            "start the next bird's supplies in Saffron")
    needed = sum(max(0, target - g.bag_count(item)) * p.item_price(item)
                 for item, target in BIRD_KIT.items())
    raise_capture_funds(g, checkpoint, target=needed + 5000)
    if g.pos()[0] == "SaffronCity_PokemonCenter_1F":
        p.leave_center(g)
    buy_at_mart(g, "SaffronCity", (40, 21),
                {item: count for item, count in BIRD_KIT.items() if item != "ULTRA_BALL"})
    p.seeker_saffron_to_fuchsia(g, item=p.road_item(g))
    buy_at_mart(g, "FuchsiaCity", p.FUCHSIA_MART_DOOR, {"ULTRA_BALL": BIRD_KIT["ULTRA_BALL"]})
    p.fuchsia_center(g, item=p.road_item(g))
    checkpoint(complete)


def fuchsia_to_seafoam_puzzle(g, checkpoint):
    """Reach the western B3F boulder room through the original sea and stairs."""
    require(g.pos()[0] in ("FuchsiaCity", "FuchsiaCity_PokemonCenter_1F"),
            "start the Seafoam road with Fuchsia's supplies")
    p.spray_repel(g)
    p.route20_to_seafoam(g, item=p.road_item(g), mark=g.whiteouts)
    checkpoint("seafoam_entry")
    for tile, dest in (((10, 6), "SeafoamIslands_B1F"),
                       ((17, 9), "SeafoamIslands_B2F"),
                       ((7, 17), "SeafoamIslands_B3F")):
        cave_ladder(g, tile, dest)
    p.walk(g, 6, 16, item=p.road_item(g), flee=True, elev_aware=True)
    checkpoint("seafoam_puzzle")


def seafoam_to_articuno(g, checkpoint):
    """Drop the two B3F rocks and let B4F's own transition stop its current."""
    require(g.pos()[0] == "SeafoamIslands_B3F", "start in the western boulder room")
    if g.st()["seafoam"]["b4f"]["drain_boulders"] != 2:
        p.boulder_push_lane(g, lane=[
            ((6, 16), "down"),  # first source rock falls at (6,18)
            ((10, 16), "left"),  # park the middle obstacle at (8,16)
            ((13, 17), "up"), ((13, 16), "up"),  # open the upper approach
            ((12, 15), "down"),
            ((13, 17), "left"), ((12, 17), "left"), ((11, 17), "left"),
            ((9, 16), "down"),  # second source rock falls at (9,18)
        ], item=p.road_item(g), flee=True)
    require(g.st()["seafoam"]["b4f"]["drain_boulders"] == 2,
            "both original B4F drain rocks must be revealed by real falls")
    checkpoint("seafoam_boulders")
    cave_ladder(g, (12, 9), "SeafoamIslands_B4F")
    require(p.seafoam_current_ready(g, "b4f"), "B4F's two-rock rule did not stop its current")
    checkpoint("seafoam_current_stopped")
    surf_walk(g, 9, 3, elev_aware=True)
    require(g.npc_at(9, 2) is not None, "Articuno is absent from its original island")
    checkpoint("articuno_approach")


def revisit_articuno(g, checkpoint):
    require(g.pos()[0] == "SeafoamIslands_B4F" and "FLAG_FOUGHT_ARTICUNO" in g.st()["flags"],
            "start after the completed Articuno battle")
    restore_field_lead(g)
    cave_ladder(g, (15, 9), "SeafoamIslands_B3F")
    cave_ladder(g, (12, 9), "SeafoamIslands_B4F")
    require(p.seafoam_current_ready(g, "b4f"), "the solved current was lost on reentry")
    surf_walk(g, 9, 3, elev_aware=True)
    require(g.npc_at(9, 2) is None, "the caught Articuno respawned after reentry")
    g.face("up")
    g.tap("a")
    g.step(120)
    require(not g.in_battle_chain(), "the completed Articuno encounter triggered again")
    checkpoint("articuno_revisited")


def seafoam_to_fuchsia(g, checkpoint):
    """Leave the bird's floor by the western stairs and Surf back to town."""
    require(g.pos()[0] == "SeafoamIslands_B4F", "start on Articuno's floor")
    restore_field_lead(g)
    for tile, dest in (((15, 9), "SeafoamIslands_B3F"),
                       ((8, 14), "SeafoamIslands_B2F"),
                       ((17, 9), "SeafoamIslands_B1F"),
                       ((10, 6), "SeafoamIslands_1F")):
        cave_ladder(g, tile, dest)
    p.enter_warp(g, (6, 21), "down", expect_map="Route20", item=p.road_item(g))
    surf_walk(g, 119, 10, elev_aware=True)
    p.walk_to_map(g, "right", "Route19", presses=8, item=p.road_item(g))
    surf_walk(g, 15, 13, elev_aware=True)
    cross_land(g, (12, 0), "up", "FuchsiaCity")
    p.fuchsia_center(g, item=p.road_item(g))
    checkpoint("seafoam_return")


def refill_articuno(g, checkpoint):
    """Keep failed-capture costs and retry only after an actual resupply trip."""
    require("FLAG_FOUGHT_ARTICUNO" not in g.st()["flags"], "a defeated bird cannot be retried")
    seafoam_to_fuchsia(g, checkpoint)
    p.seeker_road_to_saffron(g, item=p.road_item(g), base=False)
    p.saffron_center(g, item=p.road_item(g))
    prepare_articuno_supplies(g, checkpoint)
    fuchsia_to_seafoam_puzzle(g, checkpoint)
    seafoam_to_articuno(g, checkpoint)


def articuno_to_saffron(g, checkpoint):
    require("FLAG_FOUGHT_ARTICUNO" in g.st()["flags"], "start after Articuno's capture")
    seafoam_to_fuchsia(g, checkpoint)
    p.seeker_road_to_saffron(g, item=p.road_item(g), base=False)
    p.saffron_center(g, item=p.road_item(g))
    checkpoint("moltres_saffron")


def fuchsia_to_ember(g, checkpoint):
    """Walk to Kanto's port and use the original Rainbow Pass ferry."""
    from sapphire_playthrough import sail
    require(g.pos()[0] in ("FuchsiaCity", "FuchsiaCity_PokemonCenter_1F"),
            "start after Fuchsia's actual capture supplies")
    restore_field_lead(g)
    p.seeker_road_to_saffron(g, item=p.road_item(g), base=False)
    p.seeker_saffron_to_vermilion(g, item=p.road_item(g))
    sail(g, "VermilionCity", "OneIsland")
    checkpoint("moltres_harbor")
    p.leave_map_by_warp(g, "OneIsland", item=p.road_item(g))
    p.heal_at_center(g, (14, 5), "up", "OneIsland_PokemonCenter_1F", stand=(5, 4))
    p.spray_repel(g)
    p.kindle_road_to_ember(g, item=p.road_item(g), mark=g.whiteouts)
    checkpoint("moltres_ember")


def ember_to_moltres(g, checkpoint):
    """Use Mt Ember's western Strength lane, cave stairs and summit puzzle."""
    require(g.pos()[0] == "MtEmber_Exterior", "start at Mt Ember's Kindle Road entrance")
    p.boulder_push_lane(g, lane=[
        ((23, 45), "left"), ((22, 45), "left"), ((21, 45), "left"),
        ((18, 46), "left"), ((17, 46), "left"), ((16, 46), "left"),
    ], item=p.road_item(g))
    p.enter_warp(g, (14, 24), "up", expect_map="MtEmber_SummitPath_1F", item=p.road_item(g))
    checkpoint("moltres_cave")
    for tile, dest in (((11, 1), "MtEmber_SummitPath_2F"),
                       ((39, 6), "MtEmber_SummitPath_3F"),
                       ((11, 8), "MtEmber_Exterior")):
        cave_ladder(g, tile, dest)
    p.walk(g, 29, 8, tries=1600, item=p.road_item(g), elev_aware=True)
    p.enter_warp(g, (29, 7), "up", expect_map="MtEmber_Summit", item=p.road_item(g))
    checkpoint("moltres_summit_entry")
    summit_to_moltres(g, checkpoint)


def summit_to_moltres(g, checkpoint):
    cross_summit_boulders(g)
    require(g.npc_at(9, 6) is not None, "Moltres is absent from its original summit")
    checkpoint("moltres_approach")


def cross_summit_boulders(g):
    require(g.pos()[0] == "MtEmber_Summit", "start at the summit's native entrance")
    p.boulder_push_lane(g, lane=[
        ((10, 13), "up"), ((10, 12), "left"), ((9, 11), "left"),
        ((8, 11), "up"), ((7, 9), "right"), ((8, 9), "right"),
    ], item=p.road_item(g))
    p.walk(g, 9, 7, item=p.road_item(g), elev_aware=True)


def revisit_moltres(g, checkpoint):
    require(g.pos()[0] == "MtEmber_Summit" and "FLAG_FOUGHT_MOLTRES" in g.st()["flags"],
            "start after the completed Moltres battle")
    restore_field_lead(g)
    reenter_ember_summit(g)
    require(g.npc_at(9, 6) is None, "the caught Moltres respawned after reentry")
    g.face("up")
    g.tap("a")
    g.step(120)
    require(not g.in_battle_chain(), "the completed Moltres encounter triggered again")
    checkpoint("moltres_revisited")


def reenter_ember_summit(g):
    p.enter_warp(g, (9, 15), "down", expect_map="MtEmber_Exterior", item=p.road_item(g))
    p.enter_warp(g, (29, 7), "up", expect_map="MtEmber_Summit", item=p.road_item(g))
    # Ordinary movable rocks reset on unload, whether the bird was caught
    # or escaped. Both outcomes require solving the real puzzle on return.
    cross_summit_boulders(g)


def summit_to_one_island(g):
    """Leave the western summit caves and heal at the original island center."""
    require(g.pos()[0] == "MtEmber_Summit", "start at the actual summit")
    restore_field_lead(g)
    if g.st()["party"][0].get("status") not in (None, "None") and g.bag_count("FULL_HEAL"):
        g.field_use_item("FULL_HEAL")
    p.enter_warp(g, (9, 15), "down", expect_map="MtEmber_Exterior", item=p.road_item(g))
    p.enter_warp(g, (39, 19), "up", expect_map="MtEmber_SummitPath_3F", item=p.road_item(g))
    for tile, dest in (((2, 4), "MtEmber_SummitPath_2F"),
                       ((8, 39), "MtEmber_SummitPath_1F"),
                       ((2, 15), "MtEmber_Exterior")):
        cave_ladder(g, tile, dest)
    p.boulder_push_lane(g, lane=[((16, 46), "right"), ((21, 45), "right")],
                        item=p.road_item(g))
    p.one_island_road_home(g, item=p.road_item(g), mark=g.whiteouts)
    p.heal_at_center(g, (14, 5), "up", "OneIsland_PokemonCenter_1F", stand=(5, 4))


def moltres_to_saffron(g, checkpoint):
    """Retain a failed capture's costs while walking back through real ports."""
    from sapphire_playthrough import sail
    from tutor_playthrough import vermilion_to_saffron
    summit_to_one_island(g)
    p.enter_warp(g, (9, 9), "down", expect_map="OneIsland", item=p.road_item(g))
    p.enter_warp(g, (12, 18), "down", expect_map="OneIsland_Harbor", item=p.road_item(g))
    sail(g, "OneIsland", "VermilionCity")
    checkpoint("moltres_returned_to_kanto")
    vermilion_to_saffron(g)
    p.saffron_center(g, item=p.road_item(g))
    checkpoint("moltres_resupply_city")


def refill_moltres(g, checkpoint):
    require("FLAG_FOUGHT_MOLTRES" not in g.st()["flags"], "a completed bird cannot be retried")
    moltres_to_saffron(g, checkpoint)
    prepare_moltres_supplies(g, checkpoint)
    fuchsia_to_ember(g, checkpoint)
    ember_to_moltres(g, checkpoint)
