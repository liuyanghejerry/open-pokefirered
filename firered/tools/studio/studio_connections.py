"""Shared boundary-link validation for region and content transactions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
DIRECTIONS={'up':'down','down':'up','left':'right','right':'left'}

def validate(name,connections,nodes,previous=(),resized=()):
    if not isinstance(connections,list) or len(connections)>255:raise ValueError('地图连接列表最多 255 项')
    if any(not isinstance(c,dict) for c in connections):raise ValueError('地图连接需要对象')
    for link in connections:
        d,target,offset=link.get('direction'),link.get('map_name'),link.get('offset')
        if not isinstance(d,str) or d not in DIRECTIONS or type(offset) is not int or abs(offset)>255 or target==name:raise ValueError('地图连接方向、目标或偏移无效')
    for d in DIRECTIONS:
        group=[c for c in connections if c['direction']==d]
        old=[c for c in previous if c.get('direction')==d]
        # Preserve native legacy overlaps/dynamic destinations until that edge changes.
        if group==old and name not in resized and all(isinstance(c.get('map_name'),(str,type(None))) and c.get('map_name') not in resized for c in group):continue
        spans=[];size='width' if d in ('up','down') else 'height'
        for link in group:
            target,offset=link.get('map_name'),link['offset']
            if not isinstance(target,str) or target not in nodes:raise ValueError('连接目标地图不存在')
            start,end=max(0,offset),min(nodes[name][size],offset+nodes[target][size])
            if start>=end:raise ValueError('连接边界没有重叠，请调整偏移')
            if any(start<b and a<end for a,b in spans):raise ValueError('同方向的连接区段重叠，请调整目标尺寸或偏移')
            spans.append((start,end))
