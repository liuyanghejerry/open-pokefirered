"""Append species with its linked native art and progression records."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
import studio_species_art

FILES=('pokedex.json','growth.json','tmhm_learnsets.json','pokedex_entries.json',
       'battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin','egg_moves.json','tutor_learnsets.json')

def identifier(name):
    if not isinstance(name,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',name):
        raise ValueError('宝可梦标识需要 1–64 个大写字母、数字或下划线，以字母开头')

def cry_choices(root):
    import studio_audio_import
    native=[c['species'] for c in json.loads((root/'assets/cries/index.json').read_text())['cries']] if (root/'assets/cries/index.json').exists() else []
    return native+[r['name'] for r in studio_audio_import.library(root)['sounds'] if r['kind']=='sfx']

def validate_cry(root,cry,default=None,audio_extra=()):
    if not isinstance(cry,str) or cry not in cry_choices(root)+list(audio_extra) and cry!=default:raise ValueError('叫声资源不存在；请选择原生叫声或已导入音效')

def validate(studio,value,asset_overrides=(),audio_extra=(),extra_abilities=()):
    if not isinstance(value,dict):raise ValueError('宝可梦需要对象')
    identifier(value.get('name'))
    source=studio.table_root('species')[3]
    template=next((v for v in source if v['name']==value.get('template_species')),None)
    if template is None or 'template_species' in template:raise ValueError('需要原生宝可梦模板')
    shape=copy.deepcopy(template);shape.update(name=value['name'],template_species=template['name'])
    if 'display' in value:
        display=value['display']
        if not isinstance(display,str) or not display.strip() or len(display)>10 or any(ord(c)<32 for c in display):raise ValueError('宝可梦显示名称需要 1–10 个可显示字符')
        shape['display']=display
    if 'cry' in value:
        validate_cry(studio.ROOT,value['cry'],audio_extra=audio_extra)
        shape['cry']=value['cry']
    studio_species_art.validate(studio.ROOT,value,asset_overrides)
    for field in studio_species_art.FIELDS:
        if field in value:shape[field]=value[field]
    studio.validate_record_value('species',shape,value,extra_assets=asset_overrides,extra_abilities=extra_abilities)
    if not value['types'] or not value['abilities'] or any(value[k]<1 for k in value if k.startswith('base_')):
        raise ValueError('宝可梦需要属性、特性和非零基础能力')
    return template

def create(studio,name,template,changes=None,asset_overrides=(),audio_extra=(),extra_abilities=()):
    identifier(name)
    source=studio.table_root('species')[3]
    if any(v['name']==name for v in source):raise FileExistsError('宝可梦标识已存在')
    old=studio.read_record('species',str(template))['value']
    if old is None:raise ValueError('宝可梦模板不存在')
    value=copy.deepcopy(old);value.update(name=name,template_species=old.get('template_species',old['name']),display=old.get('display',old['name'][:10]),cry=old.get('cry',old.get('template_species',old['name'])))
    for field in studio_species_art.FIELDS:value.setdefault(field,'')
    if changes is not None:
        if not isinstance(changes,dict) or set(changes)-set(value) or set(changes)&{'name','template_species'}:raise ValueError('无效宝可梦修改字段')
        value.update(copy.deepcopy(changes))
    validate(studio,value,asset_overrides,audio_extra,extra_abilities)
    return value

def save(studio,key,value,expected):
    template=validate(studio,value)
    root=studio.ROOT/'assets'
    before={name:(root/name).read_bytes() for name in FILES}
    documents={name:json.loads(raw) for name,raw in before.items() if name.endswith('.json')}
    dex=documents['pokedex.json'];rows=dex['species']
    name=value['name'];source=template['name']
    if expected=='new':
        if key!=name:raise ValueError('宝可梦标识与目标不一致')
        if any(v['name']==name for v in rows):raise FileExistsError('宝可梦标识已存在')
        index=len(rows);rows.append(copy.deepcopy(value))
    else:
        if studio.revision(before['pokedex.json'])!=expected:raise FileExistsError('宝可梦表已改变，请重新载入')
        index=int(key) if str(key).isdigit() else next((i for i,v in enumerate(rows) if v['name']==key),-1)
        if not 0<=index<len(rows) or rows[index]['name']!=name:raise ValueError('宝可梦标识不能改变')
        if rows[index].get('template_species')!=source:raise ValueError('宝可梦模板不能改变')
        studio.validate_record_value('species',rows[index],value);rows[index]=copy.deepcopy(value)
    if expected=='new':
        source_index=next(i for i,v in enumerate(rows) if v['name']==source)
        for table in ('learnsets','evolutions','growth_rate'):
            mapping=documents['growth.json'][table]
            if source not in mapping and table!='evolutions':raise ValueError('模板缺少成长数据')
            mapping[name]=copy.deepcopy(mapping.get(source,[]))
        documents['tutor_learnsets.json']['learnsets'][name]=documents['tutor_learnsets.json']['learnsets'].get(source,0)
        documents['egg_moves.json'][name]=copy.deepcopy(documents['egg_moves.json'].get(source,[]))
        for file in ('tmhm_learnsets.json','pokedex_entries.json','dex_footprints.json'):
            if source not in documents[file]:raise ValueError('模板缺少关联资源: '+file)
            documents[file][name]=copy.deepcopy(documents[file][source])
        for file in ('battle_fronts.json','battle_backs.json'):
            if source.lower() not in documents[file]:raise ValueError('模板缺少战斗图片')
            documents[file][name.lower()]=documents[file][source.lower()]
        icons=before['pokemon_icons.bin'];frame_size=8192
        if len(icons)!=index*frame_size:raise ValueError('菜单图标数量与宝可梦表不一致')
        icon=icons[source_index*frame_size:(source_index+1)*frame_size]
        icon_payload=icons+icon
    payloads={n:(json.dumps(v,ensure_ascii=False,indent=2)+'\n').encode() for n,v in documents.items()}
    if expected=='new':payloads['pokemon_icons.bin']=icon_payload
    written=[]
    try:
        for file,payload in payloads.items():
            studio.write_checked(root/file,payload,studio.revision(before[file]));written.append(file)
    except Exception:
        for file in reversed(written):
            if (root/file).read_bytes()==payloads[file]:(root/file).write_bytes(before[file])
        raise
    return studio.revision(payloads['pokedex.json'])
