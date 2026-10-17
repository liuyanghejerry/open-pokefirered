"""Map properties independent of generated geometry, including layered caves."""
import json


def path(root):return root/'assets/editor/map-settings.json'


def document(root):
    p=path(root)
    value=json.loads(p.read_text()) if p.exists() else dict(version=1,maps={})
    if value.get('version')!=1 or not isinstance(value.get('maps'),dict):raise ValueError('地图属性目录格式无效')
    return value


def attach(root,state,digest):
    p=path(root);doc=document(root)
    state['docs'][p]=doc;state['tables']['map_settings']=doc['maps']
    digest.update(str(p).encode()+(p.read_bytes() if p.exists() else b''))


def music_options(root):
    return ['MUS_NONE']+sorted({s['name'] for s in json.loads((root/'assets/bgm/index.json').read_text())['songs']})


def options(root):
    rows=json.loads((root/'assets/maps/index.json').read_text())['maps']
    result={key:sorted({r[key] for r in rows if r.get(key)}) for key in ('map_type','battle_scene')}
    result['weather']=['WEATHER_NONE','WEATHER_SUNNY','WEATHER_RAIN','WEATHER_SNOW','WEATHER_FOG_HORIZONTAL','WEATHER_SANDSTORM','WEATHER_SHADE','WEATHER_DROUGHT']
    result['battle_weather']=['none','field','rain','sun','sandstorm','hail']
    return result


def validate(root,id,value,state):
    if id not in state['registry']:raise ValueError('地图属性引用未知地图：'+id)
    fields={'music','map_type','battle_scene','allow_running','allow_cycling','requires_flash','allow_escaping','escape_target','weather','battle_weather','display_name','callbacks'}
    if not isinstance(value,dict) or not value or set(value)-fields:raise ValueError('地图属性字段无效')
    name=value.get('display_name')
    if name is not None:
        from studio_ui import font
        glyphs=font(root)
        if not isinstance(name,str) or not 1<=len(name)<=40 or name!=name.strip() or any(c not in glyphs for c in name):
            raise ValueError('地图显示名需要游戏字体支持的可打印拉丁字符，1–40 字符，首尾不留空白；null 恢复默认')
        if sum(glyphs[c]['width'] for c in name)>104:
            raise ValueError('地图显示名超过名称框的 104 像素可用宽度，请缩短名称')
    for key in ('allow_running','allow_cycling','requires_flash','allow_escaping'):
        if value.get(key) is not None and type(value[key]) is not bool:raise ValueError(key+' 需要布尔值或 null')
    for key,choices in options(root).items():
        if value.get(key) is not None and value[key] not in choices:raise ValueError(key+' 需要已支持的标识或 null')
    target=value.get('escape_target')
    if target is not None:
        from studio_map_delete import validate_point
        try:validate_point(target,state['registry'],state['overlays'],state['events'],root)
        except ValueError as e:raise ValueError(str(e).replace('旧存档迁移','离洞')) from e
    if 'callbacks' in value:
        from studio_map_callbacks import validate as validate_callbacks
        validate_callbacks(value['callbacks'],state['tables']['scripts'])
    music=value.get('music')
    if music is None:return
    if not isinstance(music,str):raise ValueError('地图音乐需要标识或 null')
    if music.startswith('AUDIO_'):
        if state['tables']['audio'].get(music,{}).get('kind')!='bgm':raise ValueError('地图音乐需要存在的 bgm 音频，已有引用不能删除或改类型')
    elif music not in music_options(root):raise ValueError('未知或未渲染的地图音乐：'+music)


def preview_settings(root,name,state,headers=None):
    """Resolve defaults like GameMap, without inheriting a template's overrides."""
    if headers is None:headers={r['name']:r for r in json.loads((root/'assets/maps/index.json').read_text())['maps']}
    original=name;seen=set()
    while state['registry'][name].get('template_map'):
        if name in seen:raise ValueError('地图属性模板循环')
        seen.add(name);name=state['registry'][name]['template_map']
    info=state['registry'][name]
    if name.startswith('Johto_'):
        shown=info.get('show_map_name',False)
        base=dict(map_type='MAP_TYPE_ROUTE' if shown and name.startswith('Johto_Route') else 'MAP_TYPE_TOWN' if shown else 'MAP_TYPE_INDOOR',battle_scene='MAP_BATTLE_SCENE_NORMAL',music='MUS_NONE',allow_running=shown,allow_cycling=False)
    else:base=headers.get(name,{})
    overrides=state['tables']['map_settings'].get(original,{})
    def resolve(key,default):
        value=overrides.get(key)
        return value if value is not None else base.get(key,default)
    return dict(callbacks=overrides.get('callbacks',{}),allow_escaping=overrides.get('allow_escaping'),escape_target=overrides.get('escape_target'),display_name=overrides.get('display_name'),map_type=resolve('map_type','MAP_TYPE_INDOOR'),battle_scene=resolve('battle_scene','MAP_BATTLE_SCENE_NORMAL'),
                music=resolve('music','MUS_NONE'),default_music=base.get('music') or 'MUS_NONE',
                requires_flash=overrides.get('requires_flash') if overrides.get('requires_flash') is not None else name in ('RockTunnel_1F','RockTunnel_B1F'),
                allow_running=bool(resolve('allow_running',False)),allow_cycling=bool(resolve('allow_cycling',False)),
                weather={'WEATHER_SUNNY':2,'WEATHER_RAIN':3,'WEATHER_SNOW':4,'WEATHER_FOG_HORIZONTAL':6,'WEATHER_SANDSTORM':8,'WEATHER_SHADE':11,'WEATHER_DROUGHT':12}.get(overrides.get('weather'),0),
                battle_weather=overrides.get('battle_weather') or 'none')


# Transaction authoring and record editors retain independent validated APIs.
def __getattr__(name):
    import studio_map_settings_records as records
    return getattr(records,name)

_transaction_validate = validate
def validate(*args, **kwargs):
    import studio_map_settings_records as records
    if bool(args) and hasattr(args[0], 'ROOT'):
        return records.validate(*args, **kwargs)
    return _transaction_validate(*args, **kwargs)
