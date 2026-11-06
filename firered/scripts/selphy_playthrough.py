"""Selphy's original requests, ordinary PC errands and physical step expiry."""

from functools import lru_cache
import json
import re

from frlg import require
from egg_hatch_playthrough import walk_floor_steps
import five_island_playthrough as island
import pc_playthrough as pc
import playthrough_frlg as p

REQUEST = "VAR_RESORT_GORGEOUS_REQUESTED_MON"
REWARD = "VAR_RESORT_GORGEOUS_REWARD"
STEPS = "VAR_RESORT_GOREGEOUS_STEP_COUNTER"  # Original variable's spelling.
HOUSE = "FiveIsland_ResortGorgeous_House"
RESORT = "FiveIsland_ResortGorgeous"


@lru_cache(maxsize=1)
def native_species():
    source = (p.ROOT / "crates/firered-data/src/native_species_ids.rs").read_text()
    return {int(value): name for name, value in re.findall(r'\("([A-Z0-9_]+)",\s*(\d+)\)', source)}


@lru_cache(maxsize=1)
def item_names():
    return [record["name"] for record in json.loads((p.ROOT / "assets/items.json").read_text())]


def request(save):
    variables = dict(save["vars"])
    raw = variables.get(REQUEST, 0)
    require(raw not in (0, 0xffff), "Selphy must have an active original request")
    species = native_species()[raw]
    require(species in save["dex_seen"], "Selphy may only request an actually seen species")
    return species, item_names()[variables[REWARD]], variables.get(STEPS, 0)


def approach(g):
    require("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" not in g.st()["flags"],
            "finish Selphy's actual rescue before fulfilling requests")
    if g.pos()[0] == RESORT:
        island.surf_walk(g, 39, 9, elev_aware=True)
        p.enter_warp(g, (39, 8), "up", expect_map=HOUSE, item=p.road_item(g))
    require(g.pos()[0] == HOUSE, "visit Selphy at her actual house")
    p.walk(g, 4, 5, item=p.road_item(g))


def box_candidate(save, species):
    return next((candidate for candidate in pc.box_members(save, species)
                 if not candidate[2]["is_egg"]), None)


def fetch_from_pc(g, species, checkpoint):
    if g.pos()[0] == HOUSE:
        p.leave_map_by_warp(g, RESORT, item=p.road_item(g))
    if g.pos()[0] == RESORT:
        # Resort x=5..12 enters the labyrinth's connected central sea. The
        # seemingly closer x=17 leads to a one-tile pocket at (65,0).
        island.cross_water_edge(g, "down", "FiveIsland_WaterLabyrinth", range(12, 4, -1))
    if g.pos()[0] == "FiveIsland_WaterLabyrinth":
        island.cross_water_edge(g, "down", "FiveIsland", range(48, 72))
    if g.pos()[0] == "FiveIsland":
        island.five_island_heal(g)
    require(g.pos()[0] == "FiveIsland_PokemonCenter_1F", "use the actual Five Island PC")
    before = island.saved(g)
    candidate = box_candidate(before, species)
    require(candidate is not None, "the requested individual must actually be in storage")
    box_id, slot, mon = candidate
    if len(before["party"]) == 6:
        deposit_slot = next(i for i, member in enumerate(before["party"])
                            if not member["is_egg"] and member["species"] != species
                            and member["species"] not in ("CHARIZARD", "MEWTWO", "TOGEPI", "TOGETIC")
                            and not any(move in ("CUT", "SURF", "STRENGTH", "WATERFALL")
                                        for move, _ in member["moves"]))
        free_box = next(i for i, box in enumerate(before["pc_boxes"]) if len(box["mons"]) < 30)
        pc.open_storage(g, 1)
        pc.deposit(g, deposit_slot, storage_label(before["party"][deposit_slot]), free_box)
        pc.close_storage(g)
    pc.open_storage(g, 0)
    pc.withdraw(g, box_id, slot, storage_label(mon))
    pc.close_storage(g)
    after = island.saved(g)
    require(any(member["species"] == species and member["personality"] == mon["personality"]
                and member["ot_id"] == mon["ot_id"] for member in after["party"]),
            "withdraw the saved individual through the actual PC")
    checkpoint("selphy_requested_party")
    p.enter_warp(g, (7, 8), "down", expect_map="FiveIsland", item=p.road_item(g))
    island.cross_water_edge(g, "up", "FiveIsland_WaterLabyrinth", range(24))
    island.cross_water_edge(g, "up", RESORT, range(60, 52, -1))
    approach(g)


def storage_label(mon):
    return mon["nickname"] or {"NIDORAN_F": "NIDORAN♀", "NIDORAN_M": "NIDORAN♂",
                               "MR_MIME": "MR. MIME", "FARFETCHD": "FARFETCH'D",
                               "HO_OH": "HO-OH"}.get(mon["species"], mon["species"])


def show_requested(g, checkpoint, *, expect_full=False):
    """Show the requested individual and check the original reward outcome.

    A full ITEMS pocket still ends this visit's request in the original script.
    It does not leave the failed reward pending for another conversation.
    """
    before = island.saved(g)
    species, reward, steps = request(before)
    require(any(mon["species"] == species and not mon["is_egg"] for mon in before["party"]),
            "the actual party must contain the requested non-egg species")
    count = g.bag_count(reward)
    if expect_full:
        catalog = {item['name']: item for item in
                   json.loads((p.ROOT / 'assets/items.json').read_text())}
        require(catalog[reward]['pocket'] == 'ITEMS' and count == 0,
                'the requested reward must need a new ITEMS slot')
        occupied = sum(quantity > 0 and catalog[name]['pocket'] == 'ITEMS'
                       for name, quantity in before['bag']['slots'])
        require(occupied == 42, 'the original ITEMS pocket must actually be full')
    text = island.talk(g)
    after = island.saved(g)
    require(dict(after["vars"])[REQUEST] == 0 and "FLAG_TEMP_2" in after["flags"],
            "the original script must finish this visit's request")
    if expect_full:
        require(g.bag_count(reward) == count and after['bag'] == before['bag'],
                'a full pocket must not receive the failed reward or replace another item')
        words = ' '.join(text.lower().split())
        require('bag appears to be unfortunately full' in words and 'how disappointing' in words,
                'the original butler and Selphy refusal messages must print')
    else:
        require(g.bag_count(reward) == count + 1, "the preselected original reward must arrive exactly once")
    require(after["money"] == before["money"] and after["party"] == before["party"],
            "showing a requested species must not sell it or alter the party")
    require("thank" in text.lower(), "Selphy and the butler's reward scene must print")
    island.talk(g)
    repeated = island.saved(g)
    require(repeated["bag"] == after["bag"] and repeated["party"] == after["party"]
            and repeated["money"] == after["money"] and dict(repeated["vars"])[REQUEST] == 0,
            "repeated conversation in the same visit must not give another reward or request")
    print(f"  [Selphy] showed {species} at {steps} steps; {reward} "
          f"{'refused because the pocket is full' if expect_full else 'received'}", flush=True)
    checkpoint("selphy_full_bag" if expect_full else "selphy_reward")
    return reward


def new_visit(g):
    require(g.pos()[0] == HOUSE, "leave the real house before starting another visit")
    p.leave_map_by_warp(g, RESORT, item=p.road_item(g))
    approach(g)
    require("FLAG_TEMP_2" not in g.st()["flags"], "the per-visit reward gate must clear on reentry")
    island.talk(g)
    return request(island.saved(g))


def expire_request(g, checkpoint):
    before = island.saved(g)
    species, reward, steps = request(before)
    require(steps < 250, "begin before the original timeout")
    walk_floor_steps(g, 249 - steps)
    at_249 = island.saved(g)
    require(request(at_249) == (species, reward, 249), "249 steps must retain the same request and reward")
    checkpoint("selphy_step_249")
    walk_floor_steps(g, 1)
    after = island.saved(g)
    require(dict(after["vars"])[REQUEST] == 0xffff and dict(after["vars"])[STEPS] == 0,
            "only the actual 250th step may expire the request")
    require(after["bag"] == before["bag"] and after["money"] == before["money"],
            "waiting too long must not receive or consume a reward")
    checkpoint("selphy_expired")
    print(f"  [Selphy] {species}: active at 249, expired at 250", flush=True)


def renew_expired(g, checkpoint):
    require(dict(island.saved(g)["vars"])[REQUEST] == 0xffff, "the original request must really have expired")
    p.walk(g, 4, 5, item=p.road_item(g))
    text = island.talk(g)
    result = request(island.saved(g))
    require("tired of waiting" in " ".join(text.lower().split()), "the timeout message must print before the new wish")
    require(result[2] == 0, "the original sampler resets the new request's step counter")
    checkpoint("selphy_request_renewed")
    return result


def selphy_requests(g, checkpoint, max_requests=20):
    approach(g)
    if dict(island.saved(g)["vars"]).get(REQUEST, 0) == 0:
        island.talk(g)
    for _ in range(max_requests):
        state = island.saved(g)
        if dict(state["vars"])[REQUEST] == 0xffff:
            renew_expired(g, checkpoint)
            state = island.saved(g)
        species, _, _ = request(state)
        ready = any(mon["species"] == species and not mon["is_egg"] for mon in state["party"])
        if not ready:
            # An unanswered request is stable; dialogue alone must not reroll.
            previous = request(state)
            island.talk(g)
            repeated = island.saved(g)
            require(request(repeated) == previous and repeated["bag"] == state["bag"],
                    "wrong-species talk must retain the selected request and reward")
            if box_candidate(state, species) is None:
                expire_request(g, checkpoint)
                continue
            fetch_from_pc(g, species, checkpoint)
            if dict(island.saved(g)["vars"])[REQUEST] == 0xffff:
                continue
        show_requested(g, checkpoint)
        new_visit(g)
        checkpoint("selphy_next_request")
        expire_request(g, checkpoint)
        renew_expired(g, checkpoint)
        return
    raise AssertionError("no owned species was requested within the ordinary waiting budget")
