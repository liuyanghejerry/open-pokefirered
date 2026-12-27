"""Retire custom maps only after external references are removed explicitly."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import studio_layouts
import studio_regions
import studio_world_map
from studio_map_rename import contains


def validate_point(point,registry,overlays,events,root):
    if not isinstance(point,dict) or set(point)!={'map','x','y'}:raise ValueError('删除地图必须指定旧存档迁移落点 {map,x,y}')
    name=point['map']
    if not isinstance(name,str) or name not in registry:raise ValueError('旧存档迁移目标地图不存在')
    layout=overlays['maps'].get(name,{})
    if 'blocks' not in layout:layout=studio_layouts.effective(root,name,registry[name])
    x,y=point['x'],point['y']
    if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('旧存档迁移落点超出地图')
    if layout['blocks'][y*layout['width']+x]&0xC00:raise ValueError('旧存档迁移落点不可通行')
    if any(e.get('x')==x and e.get('y')==y for group in ('objects','warps','coord_events') for e in events[name].get(group,[])):raise ValueError('旧存档迁移落点与 NPC、出入口或自动触发事件重叠')


def validate_retired(root,state):
    aliases=state['overlays'].get('aliases',{});retired=state['overlays'].get('retired',{})
    if not isinstance(retired,dict):raise ValueError('已删除地图迁移目录无效')
    for old,point in retired.items():
        validate_point(point,state['registry'],state['overlays'],state['events'],root)
        if old in state['registry'] or aliases.get(old)!=point['map']:raise ValueError('已删除地图的别名与迁移目标不一致')


def protect_destination(root,name,layout,events,doc=None):
    """The single-map / event / region editors share the same landing invariant."""
    doc=studio_layouts.document(root) if doc is None else doc
    from studio_map_settings import document
    for settings in document(root)['maps'].values():
        point=settings.get('escape_target')
        if point and point['map']==name:
            try:validate_point(point,{name:{}},{'maps':{name:layout}},{name:events},root)
            except ValueError as e:raise ValueError(str(e).replace('旧存档迁移','离洞')) from e
    for point in doc.get('retired',{}).values():
        if point['map']==name:validate_point(point,{name:{}},{'maps':{name:layout}},{name:events},root)


def apply(root,state,name,point):
    maps=state['overlays']['maps'];aliases=state['overlays'].setdefault('aliases',{})
    if name not in state['registry'] or not maps.get(name,{}).get('template_map'):raise ValueError('仅可删除自制地图；原生地图仍有引擎依赖')
    validate_point(point,state['registry'],state['overlays'],state['events'],root)
    if point['map']==name:raise ValueError('旧存档迁移目标不能是正在删除的地图')
    names={name}|{old for old,target in aliases.items() if target==name}
    refs=[]
    for other,events in state['events'].items():
        if other!=name and any(contains(events,n) for n in names):refs.append('events:'+other)
    # Map-owned configuration is removed; scripts, items and gameplay bindings are not.
    for table,rows in state['tables'].items():
        if table in ('texts','dex'):continue
        for id,value in (rows.items() if isinstance(rows,dict) else enumerate(rows)):
            if table in ('map_settings','encounters','map_movements') and id==name:continue
            if any(contains(value,n) for n in names):refs.append(table+':'+str(id))
    known=set(state['docs'])|{studio_layouts.path(root),studio_regions.path(),studio_world_map.path()}
    for source,doc in state['docs'].items():
        if source==root/'assets/text/lines.json':continue
        # Check unexposed parts of known documents too, after removing owned rows.
        scan=copy.deepcopy(doc)
        if source in (root/'assets/encounters.json',root/'assets/editor/map-settings.json',root/'assets/movements.json'):scan.get('maps',{}).pop(name,None)
        if source==root/'assets/pokedex_entries.json':continue
        if any(contains(scan,n) for n in names):
            if not any(r.startswith(str(source.relative_to(root))) for r in refs):refs.append(str(source.relative_to(root)))
    for source in (root/'assets').rglob('*.json'):
        if source in known or '/maps/' in str(source):continue
        try:doc=json.loads(source.read_text())
        except (ValueError,UnicodeError):continue
        if any(contains(doc,n) for n in names):refs.append(str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        if any('"'+n+'"' in source.read_text() for n in names):refs.append(str(source.relative_to(root)))
    atlas=copy.deepcopy(state.get('world_map'))
    if atlas is None and studio_world_map.path().exists():atlas=json.loads(studio_world_map.path().read_text())
    if atlas:
        for region in atlas['regions']:
            for loc in region['locations']:
                if isinstance(loc.get('fly'),dict) and loc['fly'].get('map') in names:refs.append('world_maps:fly:'+loc['id'])
    if refs:raise ValueError('地图仍被引用，请先在同组草稿中解除或迁移：'+', '.join(sorted(set(refs))[:12]))
    changes={('maps',name)}
    regions=dict(regions=studio_regions.read(state)['value']['regions']) if 'region_layout' in state or studio_regions.path().exists() else None
    for table in ('map_settings','encounters','map_movements'):
        if name in state['tables'][table]:state['tables'][table].pop(name);changes.add((table,name))
    maps.pop(name);state['events'].pop(name);state['registry'].pop(name)
    retired=state['overlays'].setdefault('retired',{})
    for old in names:aliases[old]=point['map'];retired[old]=copy.deepcopy(point)
    if regions:
        for region in regions['regions']:
            for old in names:region['positions'].pop(old,None)
        state['region_layout']=regions;changes.add(('regions','layout'))
    if atlas:
        touched=False
        for region in atlas['regions']:
            for loc in region['locations']:
                before=list(loc['maps']);loc['maps']=[m for m in before if m not in names];touched|=loc['maps']!=before
        if touched:state['world_map']=atlas;changes.add(('world_maps','atlas'))
    return changes


def reject_legacy_script_maps(value,aliases):
    if not isinstance(value,dict) or not isinstance(value.get('stmts'),dict):return
    for commands in value['stmts'].values():
        if not isinstance(commands,list):continue
        for statement in commands:
            if not isinstance(statement,list) or len(statement)!=2:continue
            cmd,args=statement
            if isinstance(cmd,str) and cmd in ('warp','warpsilent','setescapewarp','setdynamicwarp') and isinstance(args,list) and args and isinstance(args[0],str) and args[0] in aliases:
                raise ValueError('脚本使用已迁移或删除的地图标识，请改用现有地图：'+args[0])
