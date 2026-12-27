"""Shared validation for VS Seeker chains; IDs match the runtime's raw names."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json

def validate(root,state,id,value):
    trainers={r['id'] for r in state['tables']['trainers'] if not r.get('studio_retired')}
    if id not in trainers:raise ValueError('再战基础训练师不存在或已删除')
    if not isinstance(value,dict) or set(value)!={'map','stages'}:raise ValueError('再战需要 map 和 stages')
    native=json.loads((root/'assets/maps/index.json').read_text())['maps']
    maps={r['map_id'].removeprefix('MAP_'):r['name'] for r in native}
    token=value['map']
    if not isinstance(token,str) or maps.get(token,token) not in state['registry']:raise ValueError('再战地图不存在')
    stages=value['stages']
    if not isinstance(stages,list) or not 2<=len(stages)<=64 or stages[0]!=id:raise ValueError('再战需要 2–64 个阶段，第一阶段必须为基础训练师')
    if any(not isinstance(s,str) or s not in trainers for s in stages):raise ValueError('再战阶段训练师不存在或已删除')
