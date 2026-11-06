"""Ordinary party-menu travel using the native region map and field callbacks."""

import json

from frlg import ROOT, require
from playthrough_frlg import pick_field_move


def fly(g, section, destination):
    """Fly within the current region to an already visited original destination.

    Read the imported cursor cell; never turn a debug warp into travel evidence.
    A matching map name alone is insufficient: the bird and landing callback
    must finish before the next scene can take input.
    """
    target = json.loads((ROOT / 'assets/fly_map_native/data.json').read_text())['sections'][section]
    before = g.st()
    slot = next(i for i, mon in enumerate(before['party']) if 'FLY' in mon['moves'])
    pp = before['party'][slot]['pp'][:]
    require(target['visit'] in before['flags'], 'Fly needs the original destination visit flag')
    pick_field_move(g, 'FLY', slot=slot)
    for _ in range(400):
        region = (g.st().get('menu') or {}).get('region_map') or {}
        native = region.get('native') or {}
        if not native.get('ready'):
            g.step(4)
            continue
        require(native['region'] == target['region'], 'Fly cannot cross the current region')
        require(section in region['destinations'], 'the actual Fly menu must allow this destination')
        x, y = native['cursor']
        tx, ty = target['x'], target['y']
        if (x, y) == (tx, ty):
            require(native['section'] == section, 'native cursor identifies the wrong destination')
            g.tap('a', gap=1)
            break
        g.tap('right' if x < tx else 'left' if x > tx else 'down' if y < ty else 'up', gap=1)
    else:
        raise AssertionError('native Fly map did not select its destination')
    stages = set()
    for _ in range(1800):
        state = g.st()
        host = state.get('fly')
        if host:
            stages.add(host['stage'])
        if (state['map'] == destination and state['mode'] == 'overworld'
                and not any(state.get(k) for k in ('fly', 'locked', 'script', 'menu'))):
            require({'Out', 'In'} <= stages, 'observe both actual departure and arrival')
            require(state['party'][slot]['pp'] == pp, 'field Fly must not spend battle PP')
            return state
        g.step(4)
    raise AssertionError(f'Fly did not return control at {destination}')
