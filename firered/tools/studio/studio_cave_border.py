"""Semantic, periodic cave surrounds; never persist generated metatile IDs."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from studio_cave_catalog import FLOORS


def validate(value):
    if value is None:
        return
    if not isinstance(value, dict) or set(value) != {'width', 'height', 'terrain'}:
        raise ValueError('洞穴边界需要 width、height、terrain')
    w, h = value['width'], value['height']
    if any(type(v) is not int or not 1 <= v <= 8 for v in (w, h)):
        raise ValueError('洞穴边界宽高应为 1–8 格')
    rows = value['terrain']
    allowed = set(FLOORS) | {'#', 'H', '~', '-'}
    if not isinstance(rows, list) or len(rows) != h or any(not isinstance(r, str) or len(r) != w or set(r) - allowed for r in rows):
        raise ValueError('洞穴边界材质或尺寸无效')


def compile_pattern(ts, value):
    validate(value)
    if value is None:
        return None
    from studio_cave_model import CELL_NAMES
    from studio_cave_art import cave_materials
    from studio_rock_terraces import terrace_footprint
    w, h = value['width'], value['height']
    names = {**CELL_NAMES, 'H': 'ROCK', '-': 'VOID'}
    rows = [[value['terrain'][y % h][x % w] for x in range(w * 5)] for y in range(h * 5)]
    rows.append(['#'] * (w * 5))
    cells = [[names[c] for c in row] for row in rows]
    footprint = terrace_footprint(cells)
    upper = [''.join('1' if (x, y) in footprint and rows[y // 2][x // 2] == 'H' else '0' for x in range(w * 10)) for y in range(len(rows) * 2)]
    try:
        art = cave_materials(ts, cells, upper, 'native')
    except AssertionError as error:
        raise ValueError('洞穴边界无法生成：' + str(error)) from error
    return [[art['blocks'][y + h * 2][x + w * 2] | 0xC00 for x in range(w)] for y in range(h)]
