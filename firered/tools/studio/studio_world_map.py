"""Player-facing region artwork, locations and map bindings consumed by the game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import hashlib
import json
import re
import firered_studio as studio
import studio_layouts

PALETTE=['#547fa7','#93bc80','#d5c48a','#5d8260','#e3eee0']
def path():return studio.ROOT/'assets/editor/world-maps.json'
def read():
    raw=path().read_bytes()
    return dict(value=json.loads(raw),revision=hashlib.sha256(raw).hexdigest(),palette=PALETTE,protected_locations=fly_ids())

def fly_ids():
    source=studio.ROOT/'crates/firered-data/src/region_map.rs'
    return re.findall(r'sec!\("([A-Z0-9_]+)"[^\n]+Some\(',source.read_text())

def validate(value,registry=None,state=None,*,extra_maps=()):
    if not isinstance(value,dict) or value.get('version')!=1:raise ValueError('地区大地图版本无效')
    worlds=value.get('regions')
    if not isinstance(worlds,list) or not 1<=len(worlds)<=64:raise ValueError('地区数量需要 1–64')
    # The record editor's second positional argument is a pending layout map;
    # transaction callers pass registry metadata followed by projected state.
    if state is None and isinstance(registry,dict) and all(isinstance(v,dict) and 'blocks' in v for v in registry.values()):
        extra_maps={**registry,**(extra_maps if isinstance(extra_maps,dict) else {})};registry=None
    registry=studio.map_registry() if registry is None else registry
    additional=extra_maps if isinstance(extra_maps,dict) else {name:studio.map_info(name)for name in extra_maps}
    registry={**additional,**registry};ids=set();sections=set();bindings=set()
    for world in worlds:
        if not isinstance(world,dict):raise ValueError('地区需要对象')
        id=world.get('id');name=world.get('name')
        if not isinstance(id,str) or not re.fullmatch(r'[A-Za-z0-9_-]{1,80}',id) or id in ids:raise ValueError('地区标识无效或重复')
        ids.add(id)
        if not isinstance(name,str) or not 1<=len(name)<=80:raise ValueError('地区名称需要 1–80 字符')
        # The game and preview use the same 20 x 15 grid.
        if world.get('width')!=20 or world.get('height')!=15:raise ValueError('玩家地区大地图使用 20 × 15 网格')
        cells=world.get('cells')
        if not isinstance(cells,list) or len(cells)!=300 or any(type(c) is not int or not 0<=c<len(PALETTE) for c in cells):raise ValueError('地区底图格无效')
        locations=world.get('locations')
        if not isinstance(locations,list) or len(locations)>512:raise ValueError('地区地点列表无效')
        for loc in locations:
            if not isinstance(loc,dict):raise ValueError('地点需要对象')
            key=loc.get('id')
            if not isinstance(key,str) or not re.fullmatch(r'[A-Za-z0-9_]{1,80}',key) or key in sections:raise ValueError('地点标识无效或重复')
            sections.add(key)
            if not isinstance(loc.get('name'),str) or not 1<=len(loc['name'])<=80:raise ValueError('地点名称需要 1–80 字符')
            if any(type(loc.get(k)) is not int for k in ('x','y','width','height')) or not (0<=loc['x']<20 and 0<=loc['y']<15 and 1<=loc['width']<=20-loc['x'] and 1<=loc['height']<=15-loc['y']):raise ValueError('地点超出地区网格')
            if loc.get('kind') not in ('city','route','landmark'):raise ValueError('地点类型无效')
            if not isinstance(loc.get('maps'),list):raise ValueError('地点需要地图绑定列表')
            for m in loc['maps']:
                if not isinstance(m,str) or m not in registry or m in bindings:raise ValueError('绑定的地图不存在或重复：'+str(m))
                bindings.add(m)
            fly=loc.get('fly')
            if fly is not None:
                if not isinstance(fly,dict) or set(fly) not in ({'enabled','map','x','y','flag'},{'map','x','y'}) or type(fly.get('enabled',True)) is not bool:raise ValueError('飞行设置需要 enabled/map/x/y/flag')
                name=fly['map'];flag=fly.get('flag')
                if not isinstance(name,str) or name not in registry:raise ValueError('飞行落点地图不存在')
                if flag is not None and (not isinstance(flag,str) or not re.fullmatch(r'FLAG_[A-Z0-9_]+',flag)):raise ValueError('飞行解锁条件需要 FLAG_ 标识或 null')
                layout=state['overlays']['maps'].get(name,{}) if state else extra_maps.get(name,{}) if isinstance(extra_maps,dict) else {}
                if 'blocks' not in layout:layout=studio_layouts.effective(studio.ROOT,name,registry[name])
                x,y=fly['x'],fly['y']
                if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('飞行落点超出地图范围')
                if fly.get('enabled',True):
                    if (layout['blocks'][y*layout['width']+x]>>10)&3:raise ValueError('飞行落点位于阻挡图块，不可通行')
                    events=state['events'][name] if state else json.loads(layout.get('events_json') or registry[name]['events'].read_text())
                    if any(e.get('x')==x and e.get('y')==y for group in ('objects','warps') for e in events.get(group,[])):raise ValueError('飞行落点与 NPC 或出入口重叠')

    # Native fly identifiers retain their gates and landing points in Rust.
    if not set(fly_ids())<=sections:raise ValueError('已有飞行地点需要保留；可以移动或改名，不能删除')
    return value

def save(value,expected):
    if read()['revision']!=expected:raise FileExistsError('地区大地图已改变，请重新载入；草稿未保存')
    validate(value)
    tmp=path().with_suffix('.tmp');tmp.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n');tmp.replace(path())
    return read()


def validate_landing(fly,layout):
    x,y=fly.get('x'),fly.get('y')
    if type(x) is not int or type(y) is not int or not (0<=x<layout['width'] and 0<=y<layout['height']):raise ValueError('飞行落点超出地图范围')
    if layout['blocks'][y*layout['width']+x]&0xC00:raise ValueError('飞行落点不能位于阻挡图块上')


def landing_layout(layout):
    if layout.get('source_document'):
        import studio_cave_model as model
        model.validate(layout['source_document'])
        return model.source_layout(layout,layout['source_document'])
    return layout


def validate_map_landings(name,layout,world_value=None):
    if world_value is None:
        if not path().exists():return
        world_value=read()['value']
    layout=landing_layout(layout)
    for region in world_value['regions']:
        for location in region['locations']:
            fly=location.get('fly')
            if fly and fly['map']==name:validate_landing(fly,layout)


def validate_scopes(overrides):
    maps={id:landing_layout(value) for (table,id),value in overrides.items() if table=='maps' and isinstance(value,dict) and not studio.studio_record_removal.pending(value)}
    world=overrides.get(('world-maps','overview'))
    if world is not None:validate(world,extra_maps=maps)
    else:
        for name,layout in maps.items():validate_map_landings(name,layout)
