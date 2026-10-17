"""Player-facing region artwork, locations and map bindings consumed by the game."""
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

def validate(value,registry=None,state=None):
    if not isinstance(value,dict) or value.get('version')!=1:raise ValueError('地区大地图版本无效')
    worlds=value.get('regions')
    if not isinstance(worlds,list) or not 1<=len(worlds)<=64:raise ValueError('地区数量需要 1–64')
    registry=studio.map_registry() if registry is None else registry;ids=set();sections=set();bindings=set()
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
                if not isinstance(fly,dict) or set(fly)!={'enabled','map','x','y','flag'} or type(fly['enabled']) is not bool:raise ValueError('飞行设置需要 enabled/map/x/y/flag')
                name=fly['map'];flag=fly['flag']
                if not isinstance(name,str) or name not in registry:raise ValueError('飞行落点地图不存在')
                if flag is not None and (not isinstance(flag,str) or not re.fullmatch(r'FLAG_[A-Z0-9_]+',flag)):raise ValueError('飞行解锁条件需要 FLAG_ 标识或 null')
                layout=state['overlays']['maps'].get(name,{}) if state else {}
                if 'blocks' not in layout:layout=studio_layouts.effective(studio.ROOT,name,registry[name])
                x,y=fly['x'],fly['y']
                if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('飞行落点超出地图')
                if fly['enabled']:
                    if (layout['blocks'][y*layout['width']+x]>>10)&3:raise ValueError('飞行落点不可通行')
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
