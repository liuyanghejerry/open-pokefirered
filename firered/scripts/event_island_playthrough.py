"""Normal ferry travel and walking routes for the original event islands."""
import json

from frlg import require
import playthrough_frlg as p
from sapphire_playthrough import scene
from trainer_tower_playthrough import choose

APPROACHES = (
    ((15, 13), 'up'), ((12, 14), 'left'), ((15, 9), 'up'),
    ((19, 13), 'down'), ((13, 11), 'left'), ((17, 11), 'right'),
    ((15, 13), 'down'), ((12, 14), 'left'), ((18, 14), 'right'),
    ((15, 14), 'down'), ((15, 11), 'up'),
)
ROCKS = ((15, 12), (11, 14), (15, 8), (19, 14), (12, 11), (18, 11),
         (15, 14), (11, 14), (19, 14), (15, 15), (15, 10))
SUMMIT_ROUTE = tuple(f'NavelRock_SummitPath_{floor}F' for floor in range(2, 6)) + ('NavelRock_Summit',)
BASE_ROUTE = tuple(f'NavelRock_BasePath_B{floor}F' for floor in range(1, 12)) + ('NavelRock_Base',)
ENCOUNTERS = {
    'DEOXYS': ('BirthIsland_Exterior', (15, 14), 30, 'BirthIsland_Harbor'),
    'HO_OH': ('NavelRock_Summit', (9, 13), 70, 'NavelRock_SummitPath_5F'),
    'LUGIA': ('NavelRock_Base', (10, 16), 70, 'NavelRock_BasePath_B11F'),
}


def event_departures(g, destination=None):
    """Both ticket items and their actual receive flags gate the port list.

    None presses B at the menu; it must return control without sailing.
    """
    require(g.pos()[0] == 'VermilionCity', 'board at the actual Vermilion ferry')
    p.walk(g, *p.VERMILION_PIER_STAND)
    g.face('down')
    g.tap('down')
    # The tap starts a walking step; its landing, not the key edge, admits
    # the port's coordinate event. Do not mistake that brief field for exit.
    g.wait('dialogue_open', 600)
    texts = []
    expected = ['SEVII ISLANDS']
    flags = g.st()['flags']
    if g.bag_count('MYSTIC_TICKET') and 'FLAG_ENABLE_SHIP_NAVEL_ROCK' in flags:
        expected.append('NAVEL ROCK')
    if g.bag_count('AURORA_TICKET') and 'FLAG_ENABLE_SHIP_BIRTH_ISLAND' in flags:
        expected.append('BIRTH ISLAND')
    expected.append('EXIT')
    require(len(expected) > 2, 'receive an event ticket through the real gift delivery first')
    names = {'BirthIsland': 'BIRTH ISLAND', 'NavelRock': 'NAVEL ROCK'}
    require(destination is None or destination in names, 'choose an original event destination')
    choose(g, texts, expected, names.get(destination))
    scene(g, texts, [])
    require(g.pos()[0] == (destination + '_Harbor' if destination else 'VermilionCity'),
            'the original ferry script must reach its destination or cancel')
    return texts


def event_return(g):
    require(g.pos()[0] in ('BirthIsland_Harbor', 'NavelRock_Harbor'), 'return through the actual event harbor')
    p.walk(g, 8, 5)
    g.face('down')
    g.tap('a')
    texts = []
    choose(g, texts, ('VERMILION', 'EXIT'), 'VERMILION')
    scene(g, texts, [])
    require(g.pos()[0] == 'VermilionCity', 'the return ferry must reach Kanto')
    return texts


def walk_exit(g, destination):
    """Find the actual ladder/door in the current map and walk onto it."""
    grid = g.grid()
    exits = [w for w in grid['warps'] if w['dest'] == destination]
    require(len(exits) == 1, f'expect one physical exit from {g.pos()[0]} to {destination}')
    x, y = exits[0]['x'], exits[0]['y']
    candidates = []
    for direction, dx, dy in [('up', 0, -1), ('down', 0, 1), ('left', -1, 0), ('right', 1, 0)]:
        ax, ay = x - dx, y - dy
        if 0 <= ay < grid['h'] and 0 <= ax < grid['w'] and grid['grid'][ay][ax] in '.gi':
            candidates.append((abs(g.pos()[1] - ax) + abs(g.pos()[2] - ay), direction))
    require(candidates, 'the actual exit must have an approachable floor tile')
    direction = min(candidates)[1]
    p.enter_warp(g, (x, y), direction, expect_map=destination)


def triangle_touch(g, stage):
    require(g.pos()[0] == 'BirthIsland_Exterior', 'solve by walking on the original island')
    require(p.saved_var(g, 'VAR_DEOXYS_INTERACTION_NUM') == stage, 'continue the actual puzzle stage')
    stand, facing = APPROACHES[stage]
    p.walk(g, *stand)
    g.face(facing)
    g.tap('a')
    scene(g, [], [], stop_when=lambda state: g.in_battle_chain(state))
    if stage < 10:
        require(p.saved_var(g, 'VAR_DEOXYS_INTERACTION_NUM') == stage + 1,
                f'walking to triangle {stage + 1} must stay inside the original step cap')
        rock = g.npc_at(*ROCKS[stage + 1])
        require(rock and rock['script'] == 'BirthIsland_Exterior_EventScript_Triangle',
                'the original triangle must reach the next position')
    else:
        g.wait('battle', 1800)
        battle = g.st().get('battle') or {}
        require(battle.get('foe') == 'DEOXYS' and battle.get('foe_lv') == 30,
                'the actual shatter and approach must start the level-30 Deoxys encounter')


def start_event_battle(g, species):
    """Use the original puzzle, coordinate event or object interaction."""
    map_name, stand, level, _ = ENCOUNTERS[species]
    require(g.pos()[0] == map_name, 'reach the actual event island first')
    flags = g.st()['flags']
    require(f'FLAG_FOUGHT_{species}' not in flags and f'FLAG_{species}_FLEW_AWAY' not in flags,
            'a completed event must not be replayed as a fresh encounter')
    if species == 'DEOXYS':
        triangle_touch(g, 10)
    else:
        p.walk(g, *stand)
        g.face('up')
        if species == 'HO_OH':
            g.tap('up')  # the real (9,12) coordinate event
        else:
            g.tap('a')
        g.wait('battle', 1800)
    battle = g.battle_state()
    require(battle and battle['foe'] == species and battle['foe_lv'] == level
            and not battle.get('trainer'), 'the original event species and level must reach battle')
    return battle


def verify_event_outcome(g, species, outcome):
    """Original map scripts distinguish caught, won and ran/teleported.

    pret/pokefirered 037335f4, data/maps/{BirthIsland_Exterior,
    NavelRock_Base,NavelRock_Summit}/scripts.inc: only WON sets FLEW_AWAY;
    CAUGHT sets FOUGHT, whereas RUN leaves both clear.
    """
    require(outcome in ('caught', 'won', 'ran'), 'use an observed battle outcome')
    flags = g.st()['flags']
    require((f'FLAG_FOUGHT_{species}' in flags) == (outcome == 'caught'),
            'the capture receipt must distinguish capture from knockout or escape')
    require((f'FLAG_{species}_FLEW_AWAY' in flags) == (outcome == 'won'),
            'only the actual knockout may set the permanent flew-away flag')
    require('FLAG_SYS_SPECIAL_WILD_BATTLE' not in flags, 'the original script must release battle ownership')


def revisit_completed_event(g, species):
    """Actually leave and return, then try the former encounter trigger."""
    map_name, stand, _, exit_map = ENCOUNTERS[species]
    require(g.pos()[0] == map_name, 'leave the actual completed encounter room')
    flags = g.st()['flags']
    require(f'FLAG_FOUGHT_{species}' in flags or f'FLAG_{species}_FLEW_AWAY' in flags,
            'only a caught or defeated event stays absent on reentry')
    walk_exit(g, exit_map)
    walk_exit(g, map_name)
    if species == 'DEOXYS':
        require(not any(n['script'] == 'BirthIsland_Exterior_EventScript_Triangle' for n in g.d.npcs()),
                'the completed triangle must not respawn')
        p.walk(g, 15, 13)
        g.face('up')
        g.tap('a')
    elif species == 'HO_OH':
        require(p.saved_var(g, 'VAR_TEMP_1') == 1, 'the completed summit trigger must stay disabled')
        p.walk(g, *stand)
        g.face('up')
        g.tap('up')
    else:
        require(g.npc_at(10, 15) is None, 'the completed Lugia must not respawn')
        p.walk(g, *stand)
        g.face('up')
        g.tap('a')
    g.step(240)
    require(g.pos()[0] == map_name and not g.in_battle_chain() and not g.st().get('locked'),
            'the completed encounter must leave the player in control without another battle')
    if species == 'HO_OH':
        require(g.pos()[1:] == (9, 12), 'try the former summit trigger by stepping onto it, not just turning')


def catch_event(g, checkpoint, species, *, weakener_species=None):
    """Catch through the shared real-battle driver, with original event entry."""
    from legendary_playthrough import catch_static_legendary

    map_name, stand, level, _ = ENCOUNTERS[species]
    catch_static_legendary(g, checkpoint, species=species, level=level,
                          map_name=map_name, stand=stand, max_turns=22,
                          lead_species='ZAPDOS', start=start_event_battle,
                          weakener_species=weakener_species)
    verify_event_outcome(g, species, 'caught')
    saved = json.loads(g.save_path.read_text())
    caught = next(mon for box in saved['pc_boxes'] for mon in box['mons'] if mon['species'] == species)
    require(caught['modern_fateful_encounter'] and caught['met_level'] == level,
            'seteventmon must preserve fateful origin and original encounter level')
    require(caught['ot_id'] == saved['trainer_id'] and caught['ot_name'] == saved['player_name'],
            'the actual capture must belong to the player')


def reach_event(g, species):
    """Sail and walk from Vermilion to the original pre-encounter position."""
    event_departures(g, 'BirthIsland' if species == 'DEOXYS' else 'NavelRock')
    if species == 'DEOXYS':
        walk_exit(g, 'BirthIsland_Exterior')
        for stage in range(10):
            triangle_touch(g, stage)
    else:
        for destination in ('NavelRock_Exterior', 'NavelRock_1F', 'NavelRock_B1F', 'NavelRock_Fork'):
            walk_exit(g, destination)
        for destination in SUMMIT_ROUTE if species == 'HO_OH' else BASE_ROUTE:
            walk_exit(g, destination)
    p.walk(g, *ENCOUNTERS[species][1])


def return_from_event(g):
    """Walk every intervening ladder back to the real return ferry."""
    name = g.pos()[0]
    if name == 'BirthIsland_Exterior':
        walk_exit(g, 'BirthIsland_Harbor')
    elif name.startswith('NavelRock_'):
        if name == 'NavelRock_Summit':
            for destination in reversed(SUMMIT_ROUTE[:-1]):
                walk_exit(g, destination)
        elif name == 'NavelRock_Base':
            for destination in reversed(BASE_ROUTE[:-1]):
                walk_exit(g, destination)
        else:
            require(name == 'NavelRock_Harbor', 'start the return at an encounter room or harbor')
        if g.pos()[0] != 'NavelRock_Harbor':
            for destination in ('NavelRock_Fork', 'NavelRock_B1F', 'NavelRock_1F',
                                'NavelRock_Exterior', 'NavelRock_Harbor'):
                walk_exit(g, destination)
    event_return(g)
