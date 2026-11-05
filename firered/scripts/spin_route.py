"""QA button planner: retain the last spin arrow across ordinary floor.
Only STOP_SPINNING or a real collision ends the forced input chain.
"""
from collections import deque
DIRECTIONS = {'down': (0, 1, 1), 'up': (0, -1, 2), 'right': (1, 0, 8), 'left': (-1, 0, 4)}
ARROWS = {0x54: 'right', 0x55: 'left', 0x56: 'up', 0x57: 'down'}
STOP = 0x58


def landing(grid, start, direction, blocked=frozenset()):
    width, height = grid['w'], grid['h']
    cells, behavior = grid['grid'], grid['behaviors']
    edges, elevation = grid.get('edges'), grid.get('elev')

    def step(pos, pad):
        x, y = pos
        dx, dy, bit = DIRECTIONS[pad]
        nx, ny = x + dx, y + dy
        if not (0 <= nx < width and 0 <= ny < height): return None
        if (nx, ny) in blocked or cells[ny][nx] not in '.g': return None
        if edges and int(edges[y][x], 16) & bit: return None
        if elevation:
            here, there = int(elevation[y][x], 16), int(elevation[ny][nx], 16)
            if here and there and there != 15 and here != there: return None
        return nx, ny

    pos = step(start, direction)
    if pos is None: return None
    if behavior[pos[1]][pos[0]] not in ARROWS: return pos
    seen = set()
    while True:
        tile = behavior[pos[1]][pos[0]]
        if tile == STOP: return pos
        direction = ARROWS.get(tile, direction)
        state = pos, direction
        if state in seen: return None
        seen.add(state)
        dest = step(pos, direction)
        if dest is None: return pos
        pos = dest


def plan(grid, start, goal, blocked=frozenset()):
    width, height = grid['w'], grid['h']
    for name in ('grid', 'behaviors', 'edges', 'elev'):
        if grid.get(name):
            assert len(grid[name]) == height and all(len(row) == width for row in grid[name]), name
    assert 'behaviors' in grid, 'native behavior layer required'
    queue, previous = deque([start]), {start: None}
    while queue:
        pos = queue.popleft()
        if pos == goal:
            route = []
            while pos != start:
                origin, pad = previous[pos]
                route.append((origin, pad, pos)); pos = origin
            return route[::-1]
        for pad in DIRECTIONS:
            dest = landing(grid, pos, pad, blocked)
            if dest is not None and dest not in previous:
                previous[dest] = pos, pad; queue.append(dest)
    raise AssertionError(f'no spin route from {start} to {goal}')
