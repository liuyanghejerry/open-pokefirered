"""Independent map header overrides, shared by editor and game runtime."""
import json
import studio_audio
import studio_battle_previews

FIELDS=('map_type','battle_scene','music','allow_running','allow_cycling')

def choices(studio):
    rows=json.loads((studio.ROOT/'assets/maps/index.json').read_text())['maps']
    songs=studio_audio.catalog(studio.ROOT,'bgm')
    return dict(map_type=sorted({r['map_type'] for r in rows}),battle_scene=sorted({r.get('battle_scene','MAP_BATTLE_SCENE_NORMAL') for r in rows}),music=['MUS_NONE']+sorted({s['id'] for s in songs}))

def defaults(studio,key):
    info=studio.map_info(key)
    if info.get('template_map'):return read(studio,info['template_map'])['value']
    if key.startswith('Johto_'):
        show=info['show_map_name']
        return dict(map_type='MAP_TYPE_ROUTE' if show and key.startswith('Johto_Route') else 'MAP_TYPE_TOWN' if show else 'MAP_TYPE_INDOOR',battle_scene='MAP_BATTLE_SCENE_NORMAL',music='MUS_NONE',allow_running=show,allow_cycling=False)
    row=next(r for r in json.loads((studio.ROOT/'assets/maps/index.json').read_text())['maps'] if r['name']==key)
    return {k:row.get(k,False if k.startswith('allow_') else 'MUS_NONE' if k=='music' else 'MAP_BATTLE_SCENE_NORMAL') for k in FIELDS}

def read(studio,key):
    path,raw,doc,rows=studio.table_root('map-settings')
    value=defaults(studio,key) if key in studio.map_registry() else None
    if value is not None:value={**value,**rows.get(key,{})}
    return dict(value=value,revision=studio.revision(raw),source=str(path.relative_to(studio.ROOT)),choices=choices(studio),resources={**studio_audio.resources(studio.ROOT,value['music']),**studio_battle_previews.resources(studio.ROOT)} if value else dict(cards=[]))

def validate(studio,value,old=None,music_extra=()):
    import studio_audio_removal
    studio_audio_removal.reject_retired(studio,value)
    if not isinstance(value,dict) or set(value)!=set(FIELDS):raise ValueError('地图属性字段不完整或包含未知字段')
    for key in ('allow_running','allow_cycling'):
        if type(value[key]) is not bool:raise ValueError('通行开关需要布尔值')
    for key,options in choices(studio).items():
        if key=='music':options=options+list(music_extra)
        if not isinstance(value[key],str) or value[key] not in options and value[key]!=(old or {}).get(key):raise ValueError('未知地图属性：'+key)

def save(studio,key,value,expected):
    current=read(studio,key)
    if current['value'] is None:raise ValueError('地图不存在')
    if current['revision']!=expected:raise FileExistsError('地图属性已变化，请重新载入')
    validate(studio,value,current['value'])
    path,raw,doc,rows=studio.table_root('map-settings');rows[key]=value
    payload=(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode()
    if path.exists():return studio.write_checked(path,payload,expected)
    path.parent.mkdir(parents=True,exist_ok=True);temp=path.with_suffix('.json.tmp');temp.write_bytes(payload);temp.replace(path)
    return studio.revision(payload)
