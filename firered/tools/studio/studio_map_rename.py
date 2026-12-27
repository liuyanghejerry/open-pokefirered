"""Typed custom-map renames, retaining flattened save aliases in map-layouts."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
import studio_layouts
import studio_regions
import studio_world_map

MAP_OPERANDS={'warp':0,'warpsilent':0,'setescapewarp':0,'setdynamicwarp':0}

def contains(value,name):
    if isinstance(value,dict):return name in value or any(contains(v,name) for v in value.values())
    if isinstance(value,list):return any(contains(v,name) for v in value)
    return value==name

def apply(root,state,old,new):
    maps=state['overlays']['maps'];aliases=state['overlays'].setdefault('aliases',{})
    if old not in state['registry'] or not maps.get(old,{}).get('template_map'):raise ValueError('仅自制地图可迁移标识；原生地图仍有引擎剧情依赖')
    if not isinstance(new,str) or not re.fullmatch('[A-Za-z][A-Za-z0-9_]{0,79}',new):raise ValueError('地图标识使用英文字母开头，最长 80 字符')
    if new==old or new in state['registry'] or new in aliases or new in studio_layouts.reserved_map_ids(root):raise ValueError('地图标识已存在或已保留为旧存档别名')
    changed=set();before=copy.deepcopy(state['events'])
    for name,events in state['events'].items():
        for group,field in [('connections','map_name'),('warps','dest_map_name')]:
            for row in events.get(group,[]):
                if row.get(field)==old:row[field]=new;changed.add(('events',name))
    for table,fields in [('starts',('map',)),('heal_locations',('map','center')),('rematches',('map',))]:
        for id,value in state['tables'][table].items():
            for field in fields:
                if value.get(field)==old:value[field]=new;changed.add((table,id))
    for id,value in state['tables']['map_settings'].items():
        target=value.get('escape_target')
        if target and target.get('map')==old:target['map']=new;changed.add(('map_settings',id))
    for row in state['tables']['items']:
        effect=row.get('studio_effect',{})
        if effect.get('kind')=='escape' and old in effect.get('maps',[]):
            effect['maps']=[new if name==old else name for name in effect['maps']];changed.add(('items',row['name']))
    for id,script in state['tables']['scripts'].items():
        for commands in script.get('stmts',{}).values():
            for cmd,args in commands:
                for i,arg in enumerate(args):
                    if arg!=old:continue
                    if MAP_OPERANDS.get(cmd)!=i:raise ValueError('地图仍被不支持迁移的脚本参数引用：'+id+' / '+cmd)
                    args[i]=new;changed.add(('scripts',id))
    # Unsupported embedded resources must not silently retain an old identity.
    allowed={root/'assets/encounters.json',root/'assets/items.json',root/'assets/text/lines.json',root/'assets/scripts/objects.json',root/'assets/heal_locations.json',root/'assets/editor/map-settings.json',root/'assets/editor/start-points.json'}
    for source,doc in state['docs'].items():
        scan=copy.deepcopy(doc) if source==root/'assets/movements.json' else doc
        if source==root/'assets/movements.json':scan.get('maps',{}).pop(old,None)
        if source not in allowed and contains(scan,old):raise ValueError('地图仍被未支持迁移的资源引用：'+str(source.relative_to(root)))
    engine=state['docs'].get(root/'assets/scripts/objects.json',{}).get('engine',{})
    if contains(engine,old):raise ValueError('地图仍被原生引擎脚本引用')
    known=set(state['docs'])|{root/'assets/editor/map-layouts.json',studio_regions.path(),studio_world_map.path()}
    for source in (root/'assets').rglob('*.json'):
        if source in known or '/maps/' in str(source):continue
        try:doc=json.loads(source.read_text())
        except (ValueError,UnicodeError):continue
        if contains(doc,old):raise ValueError('地图仍被未支持迁移的资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        if '"'+old+'"' in source.read_text():raise ValueError('地图仍被引擎代码引用：'+str(source.relative_to(root)))
    for table in ('map_settings','encounters','map_movements'):
        rows=state['tables'][table]
        if old in rows:
            if new in rows:raise ValueError('新地图标识已有配置：'+table)
            rows[new]=rows.pop(old);changed.add((table,new))
    regions=dict(regions=studio_regions.read(state)['value']['regions']) if 'region_layout' in state or studio_regions.path().exists() else None
    layout=maps.pop(old);maps[new]=layout
    if layout.get('source_document'):layout['source_document']['id']=new
    state['registry'][new]=dict(state['registry'].pop(old),name=new)
    state['events'][new]=state['events'].pop(old)
    changed={(t,new if t in ('events','map_settings','encounters','map_movements') and key==old else key) for t,key in changed}|{('maps',new),('events',new)}
    for source,target in list(aliases.items()):
        if target==old:aliases[source]=new
    aliases[old]=new
    for point in state['overlays'].get('retired',{}).values():
        if point['map']==old:point['map']=new
    # Read current/draft layout, then keep membership and exact pixel arrangement.
    if regions:
        placed=any(new in region['positions'] for region in regions['regions'])
        for region in regions['regions']:
            if old in region['positions']:
                position=region['positions'].pop(old)
                if not placed:region['positions'][new]=position
        state['region_layout']=dict(regions=regions['regions']);changed.add(('regions','layout'))
    atlas=state.get('world_map')
    if atlas is None and studio_world_map.path().exists():atlas=json.loads(studio_world_map.path().read_text())
    if atlas:
        touched=False
        for region in atlas['regions']:
            for loc in region['locations']:
                if old in loc['maps']:loc['maps']=[new if n==old else n for n in loc['maps']];touched=True
                if isinstance(loc.get('fly'),dict) and loc['fly'].get('map')==old:loc['fly']['map']=new;touched=True
        if touched:state['world_map']=atlas;changed.add(('world_maps','atlas'))
    return changed,{new if name==old else name:value for name,value in before.items()}

def validate_aliases(state):
    aliases=state['overlays'].get('aliases',{})
    if not isinstance(aliases,dict):raise ValueError('地图别名目录无效')
    for old,new in aliases.items():
        if old in state['registry'] or not isinstance(new,str) or new not in state['registry'] or new in aliases:raise ValueError('地图别名必须指向现有地图，且旧标识不可复用')
