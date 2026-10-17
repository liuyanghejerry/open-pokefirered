"""Region arrangement and runtime map connections, saved together with revisions."""
import copy
import hashlib
import json
import re
from pathlib import Path
import firered_studio as studio
import studio_layouts as layouts
import studio_connections
import studio_map_settings

DIRECTIONS={'up':'down','down':'up','left':'right','right':'left'}
def path():return studio.ROOT/'assets/editor/regions.json'

def snapshot(state=None):
    registry=state['registry'] if state is not None else studio.map_registry()
    overlays=state['overlays']['maps'] if state is not None else layouts.document(studio.ROOT)['maps'];nodes=[]
    settings=state['tables']['map_settings'] if state is not None else studio_map_settings.document(studio.ROOT)['maps']
    index_path=studio.ROOT/'assets/maps/index.json'
    headers={m['name']:m for m in json.loads(index_path.read_text())['maps']} if index_path.exists() else {}
    for name,info in registry.items():
        layer=overlays.get(name,{})
        events=state['events'][name] if state is not None else json.loads(layer.get('events_json') or info['events'].read_text());template=info.get('template_map',name)
        outdoors=headers.get(template,{}).get('map_type') in ('MAP_TYPE_TOWN','MAP_TYPE_CITY','MAP_TYPE_ROUTE','MAP_TYPE_OCEAN_ROUTE') or template.startswith('Johto_') and info.get('show_map_name',False)
        if settings.get(name,{}).get('map_type') is not None:outdoors=settings[name]['map_type'] in ('MAP_TYPE_TOWN','MAP_TYPE_CITY','MAP_TYPE_ROUTE','MAP_TYPE_OCEAN_ROUTE')
        nodes.append(dict(map_settings=copy.deepcopy(settings.get(name,{})),id=name,width=layer.get('width',info['width']),height=layer.get('height',info['height']),custom=bool(info.get('template_map')),outdoors=outdoors,region='johto' if template.startswith('Johto_') else 'kanto',connections=events.get('connections',[]),warps=events.get('warps',[])))
    raw=path().read_bytes() if path().exists() else b''
    revision=hashlib.sha256(raw+json.dumps(nodes,sort_keys=True).encode()+json.dumps(overlays,sort_keys=True).encode()).hexdigest()
    return nodes,revision

def defaults(nodes):
    lookup={n['id']:n for n in nodes};regions=[]
    for id,name in [('kanto','关都'),('johto','城都')]:
        members=[n for n in nodes if n['region']==id];positions={};cursor_x=cursor_y=row_height=0
        for start in sorted(members,key=lambda n:(not n['outdoors'],n['id'])):
            if start['id'] in positions:continue
            component={start['id']:dict(x=0,y=0)};queue=[start['id']]
            for current in queue:
                a=lookup[current];p=component[current]
                for c in a['connections']:
                    target=c.get('map_name');direction=c.get('direction')
                    if target not in lookup or lookup[target]['region']!=id or target in component or target in positions or direction not in DIRECTIONS:continue
                    b=lookup[target];offset=c['offset'];x=p['x'];y=p['y']
                    if direction=='up':x+=offset;y-=b['height']
                    elif direction=='down':x+=offset;y+=a['height']
                    elif direction=='left':x-=b['width'];y+=offset
                    else:x+=a['width'];y+=offset
                    component[target]=dict(x=x,y=y);queue.append(target)
            left=min(p['x'] for p in component.values());top=min(p['y'] for p in component.values())
            width=max(p['x']+lookup[n]['width'] for n,p in component.items())-left;height=max(p['y']+lookup[n]['height'] for n,p in component.items())-top
            if cursor_x and cursor_x+width>600:cursor_y+=row_height+24;cursor_x=row_height=0
            for n,p in component.items():positions[n]=dict(x=p['x']-left+cursor_x,y=p['y']-top+cursor_y)
            cursor_x+=width+24;row_height=max(row_height,height)
        regions.append(dict(id=id,name=name,positions=positions))
    return regions

def read(state=None):
    nodes,revision=snapshot(state);initial=defaults(nodes)
    regions=copy.deepcopy(state['region_layout']['regions']) if state is not None and 'region_layout' in state else json.loads(path().read_text())['regions'] if path().exists() else copy.deepcopy(initial)
    known={n for r in regions for n in r['positions']}
    for source in initial:
        target=next((r for r in regions if r['id']==source['id']),None)
        if target is None:target=dict(id=source['id'],name=source['name'],positions={});regions.append(target)
        target['positions'].update({n:p for n,p in source['positions'].items() if n not in known})
    links=[dict(source=n['id'],direction=c['direction'],target=c.get('map_name'),offset=c['offset']) for n in nodes for c in n['connections']]
    return dict(nodes=nodes,value=dict(regions=regions,links=links),revision=revision)

def validate_layout(value,nodes):
    if not isinstance(value,dict) or not isinstance(value.get('regions'),list) or not 1<=len(value['regions'])<=64:raise ValueError('区域数量需要 1–64')
    seen=set();region_ids=set()
    for region in value['regions']:
        if not isinstance(region,dict):raise ValueError('区域需要对象')
        id=region.get('id');name=region.get('name');positions=region.get('positions')
        if not isinstance(id,str) or not re.fullmatch(r'[A-Za-z0-9_-]{1,80}',id) or id in region_ids:raise ValueError('区域标识重复或无效')
        region_ids.add(id)
        if not isinstance(name,str) or not 1<=len(name)<=80 or not isinstance(positions,dict):raise ValueError('区域名称或布局无效')
        for n,p in positions.items():
            if n not in nodes or n in seen:raise ValueError('地图不存在或属于多个区域')
            if not isinstance(p,dict) or any(type(p.get(k)) is not int or abs(p[k])>10000 for k in ('x','y')):raise ValueError('地图位置应为 -10000 至 10000 的整数')
            seen.add(n)
    if seen!=set(nodes):raise ValueError('每张地图都应保留一个区域归属')

def save(value,expected):
    current=read()
    if current['revision']!=expected:raise FileExistsError('地图或区域源已变化，请重新载入；整组未保存')
    nodes={n['id']:n for n in current['nodes']}
    validate_layout(value,nodes)
    links=value.get('links');grouped={n:[] for n in nodes};directions=set()
    if not isinstance(links,list) or len(links)>len(nodes)*255:raise ValueError('连接列表无效')
    for link in links:
        if not isinstance(link,dict) or not isinstance(link.get('source'),str) or link['source'] not in nodes:raise ValueError('连接所属地图不存在')
        grouped[link['source']].append(dict(direction=link.get('direction'),offset=link.get('offset'),map_name=link.get('target')))
    for name,connections in grouped.items():studio_connections.validate(name,connections,nodes,nodes[name]['connections'])
    warp_updates=value.get('warps',{})
    if not isinstance(warp_updates,dict) or any(n not in nodes for n in warp_updates):raise ValueError('入口所属地图不存在')
    for name,warps in warp_updates.items():
        if not isinstance(warps,list) or not len(nodes[name]['warps'])<=len(warps)<=255:raise ValueError('入口列表最多 255 个，保留已有入口编号')
        for i,w in enumerate(warps):
            if i<len(nodes[name]['warps']) and w==nodes[name]['warps'][i]:continue
            if not isinstance(w,dict) or any(type(w.get(k)) is not int for k in ('x','y','elevation','dest_warp_id')):raise ValueError('入口字段无效')
            if not 0<=w['x']<nodes[name]['width'] or not 0<=w['y']<nodes[name]['height'] or not 0<=w['elevation']<=15:raise ValueError('入口坐标超出地图')
            target=w.get('dest_map_name')
            if target not in nodes or not 0<=w['dest_warp_id']<len(warp_updates.get(target,nodes[target]['warps'])):raise ValueError('目标入口不存在')
    doc=layouts.document(studio.ROOT);registry=studio.map_registry()
    for name,connections in grouped.items():
        old=nodes[name]['connections']
        if connections==old and (name not in warp_updates or warp_updates[name]==nodes[name]['warps']):continue
        info=registry[name];layout=layouts.effective(studio.ROOT,name,info);events=json.loads(layout.get('events_json') or info['events'].read_text());events['connections']=connections
        if name in warp_updates:events['warps']=warp_updates[name]
        existing=doc['maps'].get(name)
        if studio.source_project(name) and not (existing or {}).get('cave_assets') and (not existing or existing.get('source_project')):layout=dict(source_project=studio.source_project(name))
        else:layout=dict(layout,tileset=layouts.signature(info))
        import studio_map_delete
        studio_map_delete.protect_destination(studio.ROOT,name,layout,events,doc)
        doc['maps'][name]=dict(layout,events_json=json.dumps(events,ensure_ascii=False))
    payloads={path():dict(version=1,regions=value['regions']),layouts.path(studio.ROOT):doc};backups={p:p.read_bytes() if p.exists() else None for p in payloads}
    try:
        for p,data in payloads.items():
            p.parent.mkdir(parents=True,exist_ok=True);tmp=p.with_suffix('.tmp');tmp.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n');tmp.replace(p)
    except Exception:
        for p,raw in backups.items():
            if raw is None:p.unlink(missing_ok=True)
            else:p.write_bytes(raw)
        raise
    return read()

# Region previews keep native pixels: the canvas places every map at the same
# tile scale, so reducing long maps first permanently loses terrain/NPC detail.
# Keys include material and map revisions so an editor save cannot leave stale art.
_ATLASES={}
_THUMBNAILS={}
def thumbnail(name,info=None,layout=None):
    import base64,io
    from PIL import Image
    draft=layout is not None
    info=studio.map_info(name) if info is None else info
    layout=layouts.effective(studio.ROOT,name,info) if layout is None else layout
    art=layouts.signature(info);key=(str(studio.ROOT),name,hashlib.sha256(json.dumps(layout,sort_keys=True).encode()).hexdigest() if draft else studio.map_revision(info),art)
    if key in _THUMBNAILS:return _THUMBNAILS[key]
    atlas_key=(art,json.dumps([layout.get('extra',[]),layout.get('custom_tilesets',[]),layout.get('cave_assets')],sort_keys=True))
    if atlas_key not in _ATLASES:
        if len(_ATLASES)>32:_ATLASES.clear()
        _ATLASES[atlas_key]=studio.atlas(info,layout.get('extra'),mounts=layout.get('custom_tilesets'),cave_assets=layout.get('cave_assets'))[0]
    atlas=_ATLASES[atlas_key];w,h=layout['width'],layout['height'];image=Image.new('RGBA',(w*16,h*16),(38,49,57,255));tiles={}
    for i,block in enumerate(layout['blocks']):
        id=block&1023
        if id not in tiles:tiles[id]=atlas.crop((id%16*16,id//16*16,id%16*16+16,id//16*16+16))
        image.alpha_composite(tiles[id],(i%w*16,i//w*16))
    events=json.loads(layout.get('events_json') or info['events'].read_text())
    for npc in sorted(studio.studio_resources.npc_sprites(studio.ROOT,events),key=lambda n:n['y']):
        if npc.get('missing'):continue
        sprite=Image.open(io.BytesIO(base64.b64decode(npc['image'].split(',',1)[1]))).convert('RGBA');image.alpha_composite(sprite,(npc['x']*16+(16-npc['width'])//2,npc['y']*16+16-npc['height']))
    if len(_THUMBNAILS)>256:_THUMBNAILS.clear()
    _THUMBNAILS[key]=studio.png(image)
    return _THUMBNAILS[key]
