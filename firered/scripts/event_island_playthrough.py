"""Normal ferry travel and walking routes for the original event islands."""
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
