"""Native Mt Moon components, grouped by their authoring/collision roles."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
FLOORS = {
    '.': ('碎石 A', 641),
    ',': ('碎石 B', (641, 'x')),
    ':': ('碎石 C', (641, 'y')),
    ';': ('弧纹地面', 733),
    's': ('斜纹地面', 734),
    'p': ('碎石 D', (641, 'xy')),
}
PROPS = {
    'b': ('圆岩', 642),
    'c': ('裂岩', 643),
    'r': ('矮岩', 671),
    'd': ('碎裂岩堆', 694),
}
GROUND_NAMES = {'FLOOR', 'LADDER'} | {'FLOOR_' + c for c in FLOORS if c != '.'}


def floor_tile(name):
    return FLOORS[name[6:]][1] if name.startswith('FLOOR_') else 641
