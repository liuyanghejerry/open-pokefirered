"""FireRed-specific content adapter for the local game editor.

Reads the same embedded assets as the runtime. No dependency on adjacent repos.
All writes use content revisions; file paths come from the adapter, not clients.
"""
import base64
import hashlib
import io
import json
import re
import struct
from pathlib import Path
from PIL import Image
import studio_resources
import studio_links
import studio_layouts
import studio_terrain
import studio_assets

ROOT = Path(__file__).resolve().parents[1]
TABLES = {
    'species': ('宝可梦', 'pokedex.json', ['species']),
    'moves': ('招式', 'pokedex.json', ['moves']),
    'trainers': ('训练师', 'trainers.json', []),
    'rematches': ('训练师再战', 'rematches.json', []),
    'items': ('道具', 'items.json', []),
    'dex': ('图鉴说明', 'pokedex_entries.json', []),
    'encounters': ('野生遭遇', 'encounters.json', ['maps']),
    'scripts': ('事件脚本', 'scripts/objects.json', ['scripts']),
    'texts': ('对话文本', 'text/lines.json', ['lines']),
    'movements': ('人物移动序列', 'movements.json', ['common']),
    'map_movements': ('地图专用移动序列', 'movements.json', ['maps']),
}


def revision(raw):
    return hashlib.sha256(raw).hexdigest()


def write_checked(path, raw, expected):
    if revision(path.read_bytes()) != expected:
        raise FileExistsError('文件已被其他编辑器修改，请导出草稿后重新载入')
    tmp = path.with_suffix(path.suffix + '.studio-tmp')
    tmp.write_bytes(raw)
    tmp.replace(path)
    return revision(raw)


def table_root(table, key=None):
    if table not in TABLES:
        raise ValueError('未知数据表')
    _, file, parts = TABLES[table]
    path = ROOT / 'assets' / file
    if table=='scripts' and key is not None:
        import studio_script_catalog
        path=studio_script_catalog.source(ROOT,key)
    raw = path.read_bytes()
    doc = json.loads(raw)
    records = doc
    for part in parts:
        records = records[part]
    return path, raw, doc, records


def record_key(records, key):
    if isinstance(records, list):
        if not str(key).isdigit() or not 0 <= int(key) < len(records):
            raise ValueError('未知记录')
        return int(key)
    if key not in records:
        raise ValueError('未知记录')
    return key


def catalog():
    tables = []
    for key, (label, _, _) in TABLES.items():
        tables.append(dict(id=key, label=label, count=sum(not r.get('studio_retired') for r in table_root(key)[3]) if key in ('items','moves','species','trainers') else len(records('scripts')) if key=='scripts' else len(table_root(key)[3])))
    tables.append(dict(id='ui_scenes',label='游戏界面',count=4))
    import studio_authoring
    tables.append(dict(id='abilities',label='自制特性',count=len(studio_authoring.snapshot()['tables']['abilities'])))
    tables.append(dict(id='events', label='NPC 与出口', count=len(map_registry())))
    return dict(tables=tables, maps=[dict(id=k, width=v['width'], height=v['height'],
                generated=k.startswith('Johto_'),custom=bool(v.get('template_map'))) for k, v in map_registry().items()])


def records(table):
    if table=='ui_scenes':
        import studio_ui
        return [dict(id=id,label=label) for id,label in studio_ui.SCENES.items()]
    if table == 'events':
        return [dict(id=k,label=k) for k in map_registry()]
    source = table_root(table)[3]
    if table=='scripts':
        import studio_script_catalog
        source=studio_script_catalog.records(ROOT)
    if table == 'trainers':
        used=studio_links.trainer_usage(ROOT)
        return [dict(id=str(i),label=v['name']+' · '+v['id'],**studio_links.trainer_summary(ROOT,v,used)) for i,v in enumerate(source) if not v.get('studio_retired')]
    return [dict(id=str(k), label=(v.get('name') or v.get('id') or str(k)) if isinstance(v, dict) else str(k))
            for k, v in (enumerate(source) if isinstance(source, list) else source.items()) if not (table in ('items','moves','species') and v.get('studio_retired'))]


def field_choices():
    dex=json.loads((ROOT/'assets/pokedex.json').read_text())
    return dict(species=[r['name'] for r in dex['species'] if not r.get('studio_retired')], moves=[r['name'] for r in dex['moves'] if not r.get('studio_retired')],
                types=list(dex['types']), move_type=list(dex['types']), type_ids=dex['types'],
                abilities=sorted({a for r in dex['species'] for a in r.get('abilities',[])}),
                egg_groups=sorted({a for r in dex['species'] for a in r.get('egg_groups',[])}))


def read_record(table, key):
    if table == 'events':
        info=map_info(key);path=info['events'];layout=studio_layouts.effective(ROOT,key,info);raw=(layout.get('events_json') or path.read_text()).encode()
        return dict(value=json.loads(raw),revision=revision(raw),source=str((studio_layouts.path(ROOT) if layout.get('events_json') else path).relative_to(ROOT)),choices=dict(dest_map_name=list(map_registry())),resources=studio_resources.record_resources(ROOT,table,key,json.loads(raw)))
    path, raw, _, source = table_root(table,key)
    key = record_key(source, key)
    extra={}
    if table=='trainers': extra['usage']=studio_links.trainer_summary(ROOT,source[key],studio_links.trainer_usage(ROOT))
    if table=='species':
        name=source[key]['name']
        dex_path=ROOT/'assets/pokedex_entries.json'
        if dex_path.exists() and name in json.loads(dex_path.read_text()): extra['related']=dict(table='dex',id=name,label='图鉴说明',path=[],**read_record('dex',name))
    return dict(**extra,value=source[key], revision=revision(raw), source=str(path.relative_to(ROOT)),choices=field_choices(),resources=studio_resources.record_resources(ROOT,table,key,source[key]))


def validate_shape(old, new, location='record'):
    # Keep identifiers, schema and collection cardinalities stable. A later schema
    # migration can add/delete records deliberately rather than silently shifting IDs.
    if type(old) is not type(new):
        raise ValueError(f'{location}: 类型不能改变')
    if isinstance(old, dict):
        if old.keys() != new.keys():
            raise ValueError(f'{location}: 字段不能增删')
        for key in old:
            if key in ('name', 'id', 'local_id', 'graphics_id', 'movement_type', 'script', 'flag', 'trainer_type', 'gap', 'runnable') and old[key] != new[key]:
                raise ValueError(f'{location}.{key}: 标识或执行状态不能改变')
            validate_shape(old[key], new[key], f'{location}.{key}')
    elif isinstance(old, list):
        if len(old) != len(new):
            raise ValueError(f'{location}: 本版保留列表长度')
        for i, (a, b) in enumerate(zip(old, new)):
            validate_shape(a, b, f'{location}[{i}]')
    elif isinstance(old, int) and not isinstance(old, bool):
        # Storage widths differ by field. Bound commonly authored byte fields
        # precisely; remaining nonnegative integer fields retain the unsigned 32-bit domain.
        field = location.rsplit('.', 1)[-1]
        cap = 255 if field.startswith('base_') or field in ('catch_rate', 'exp_yield', 'gender_ratio', 'power', 'accuracy', 'pp', 'money_mult', 'iv') else 4294967295
        low = -2147483648 if old < 0 else 0
        if field in ('type_id', 'secondary_effect_chance', 'target', 'flee_rate', 'battle_usage', 'movement_range_x', 'movement_range_y'):
            cap=255
        if field=='priority': low,cap=-128,127
        if field in ('egg_cycles', 'price'): cap=65535
        if field in ('level', 'min_level', 'max_level'):
            low, cap = 1, 100
        if not low <= new <= cap:
            raise ValueError(f'{location}: 范围 {low}–{cap}')
    elif isinstance(old, str) and len(new) > 32768:
        raise ValueError(f'{location}: 文本过长')


def validate_references(value):
    dex = json.loads((ROOT/'assets/pokedex.json').read_text())
    species = {r['name'] for r in dex['species']}
    moves = {r['name'] for r in dex['moves']}
    choices=field_choices()
    items={r['name'] for r in json.loads((ROOT/'assets/items.json').read_text()) if not r.get('studio_retired')}
    def visit(v):
        if isinstance(v, dict):
            if v.get('held_item') is not None and (not isinstance(v['held_item'],str) or v['held_item'] not in items):raise ValueError('未知携带道具')
            for key in ('types','abilities','egg_groups'):
                if key in v and isinstance(v[key],list) and any(a not in choices[key] for a in v[key]):
                    raise ValueError('未知选项: '+key)
            if 'move_type' in v:
                if v['move_type'] not in dex['types'] or dex['types'][v['move_type']]!=v['type_id']:
                    raise ValueError('招式属性与 type_id 不匹配')
            if 'species' in v and isinstance(v['species'], str) and v['species'] not in species:
                raise ValueError('未知宝可梦: '+v['species'])
            if 'moves' in v and isinstance(v['moves'], list) and any(m not in moves for m in v['moves']):
                raise ValueError('未知招式')
            if 'min_level' in v and v['min_level'] > v['max_level']:
                raise ValueError('最低等级不能高于最高等级')
            for child in v.values(): visit(child)
        elif isinstance(v, list):
            for child in v: visit(child)
    visit(value)


def save_record(table, key, value, expected):
    import studio_item_delete,studio_move_delete,studio_species_delete,studio_trainers
    studio_trainers.validate_standalone(ROOT,table,value)
    studio_item_delete.validate_standalone(ROOT,table,value)
    studio_move_delete.validate_standalone(ROOT,table,value)
    studio_species_delete.validate_standalone(ROOT,table,value)
    if table == 'events':
        info=map_info(key)
        layout=studio_layouts.effective(ROOT,key,info)
        path=info['events'];raw=(layout.get('events_json') or path.read_text()).encode();old=json.loads(raw)
        if revision(raw)!=expected: raise FileExistsError('事件已改变，请重新载入')
        validate_shape(old,value)
        for group in ('objects','warps','coord_events','bg_events'):
            for previous,event in zip(old.get(group,[]),value.get(group,[])):
                moved=(previous.get('x'),previous.get('y'))!=(event.get('x'),event.get('y'))
                if moved and (not 0<=event['x']<layout['width'] or not 0<=event['y']<layout['height']):
                    raise ValueError('事件坐标超出地图')
                if not 0<=event.get('elevation',0)<=15: raise ValueError('高度应为 0–15')
                dest=event.get('dest_map_name')
                if dest and dest != 'MAP_DYNAMIC' and (dest,event.get('dest_warp_id'))!=(previous.get('dest_map_name'),previous.get('dest_warp_id')):
                    registry=map_registry()
                    if dest not in registry: raise ValueError('未知目标地图')
                    dest_layout=studio_layouts.effective(ROOT,dest,registry[dest]);warps=json.loads(dest_layout.get('events_json') or registry[dest]['events'].read_text()).get('warps',[])
                    # -1/255 are runtime dynamic warp sentinels.
                    warp=event.get('dest_warp_id',-1)
                    if warp not in (-1,255) and not 0<=warp<len(warps): raise ValueError('目标出口编号不存在')
        import studio_map_delete
        studio_map_delete.protect_destination(ROOT,key,layout,value)
        if key.startswith('Johto_') or studio_layouts.entry(ROOT,key):
            raw=json.dumps(value,ensure_ascii=False,indent=2)+'\n'
            studio_layouts.put(ROOT,key,dict(source_project=source_project(key),events_json=raw) if source_project(key) and not layout.get('cave_assets') and (not studio_layouts.entry(ROOT,key) or studio_layouts.entry(ROOT,key).get('source_project')) else dict(layout,events_json=raw,tileset=studio_layouts.signature(info)))
            return revision(raw.encode())
        return write_checked(path,(json.dumps(value,ensure_ascii=False,indent=2)+'\n').encode(),expected)
    path, raw, doc, source = table_root(table,key)
    if revision(raw) != expected:
        raise FileExistsError('数据表已改变，请重新载入')
    key = record_key(source, key)
    old = source[key]
    if table in ('items','moves','species') and old.get('studio_retired'):raise ValueError('已删除内容的保留编号不能编辑')
    if table=='rematches':
        import studio_authoring, studio_rematches
        studio_rematches.validate(ROOT,studio_authoring.snapshot(),key,value)
    else:validate_shape(old, value)
    validate_references(value)
    if table == 'movements':
        import studio_movements
        studio_movements.validate(ROOT,{'docs':{path:doc}},key,value)
    if table == 'map_movements':
        import studio_authoring, studio_movements
        state=studio_authoring.snapshot();state['tables']['map_movements'][key]=value
        studio_movements.validate_map(ROOT,state,key,value)
    if table == 'scripts':
        import studio_map_delete
        studio_map_delete.reject_legacy_script_maps(value,studio_layouts.document(ROOT).get('aliases',{}))
        import studio_item_rename
        item_meta=ROOT/'assets/editor/items.json'
        studio_item_rename.reject_legacy_script_items(value,json.loads(item_meta.read_text()).get('aliases',{}) if item_meta.exists() else {})
        import studio_move_rename
        studio_move_rename.reject_legacy_script_moves(value,json.loads((ROOT/'assets/move_anims.json').read_text()).get('aliases',{}))
        import studio_species_rename
        species_meta=ROOT/'assets/editor/species.json'
        studio_species_rename.reject_legacy_script_species(value,json.loads(species_meta.read_text()).get('aliases',{}) if species_meta.exists() else {})
        import studio_authoring
        studio_authoring.validate_service_changes(value,old)
        # This is an operand editor, not a compiler for arbitrary opcodes.
        for label, commands in old['stmts'].items():
            for i, command in enumerate(commands):
                if command[0] != value['stmts'][label][i][0]:
                    raise ValueError('本版只能修改脚本参数，不能更换指令')
    source[key] = value
    if table == 'scripts':doc['studio_authored_scripts']=sorted(set(doc.get('studio_authored_scripts',[]))|{key})
    return write_checked(path, (json.dumps(doc, ensure_ascii=False, indent=2)+'\n').encode(), expected)


def map_registry():
    result = {}
    for file in ('maps_gen.rs', 'johto_maps_gen.rs'):
        source = ROOT/'crates/firered-data/src'/file
        for block in re.findall(r'MapFiles\s*\{(.*?)\n    \}', source.read_text(), re.S):
            name = re.search(r'name:\s*"([^"]+)"', block)
            if not name: continue
            row = {k:int(re.search(r'\b'+k+r':\s*(\d+)', block)[1]) for k in ('width','height')}
            row['name']=name[1];row['show_map_name']=bool(re.search(r'show_map_name:\s*true',block))
            for key in ('primary_tileset','secondary_tileset'):
                row[key]=re.search(key+r':\s*"([^"]+)"',block)[1]
            for field, path in re.findall(r'(\w+):\s*include_(?:bytes|str)!\("([^"]+)"\)', block):
                row[field] = (source.parent/path).resolve()
            result[name[1]] = row
    native=dict(result)
    for name,layer in studio_layouts.document(ROOT)['maps'].items():
        template=layer.get('template_map')
        if template:
            if name in native or template not in native:raise ValueError('自制地图模板或标识无效：'+name)
            result[name]=dict(native[template],name=name,width=layer['width'],height=layer['height'],template_map=template)
    return result


def map_info(name):
    if name not in map_registry(): raise ValueError('未知地图')
    return map_registry()[name]


def source_project(name):
    return 'slowpoke-well' if name=='Johto_Azalea_SlowpokeWell_B1F' else None


def source_authoring(name):
    project=source_project(name)
    if not project:return None
    import johto_editor_model as model
    import studio_caves
    doc=studio_caves.legacy_document(ROOT,name);rev=revision(json.dumps(doc,sort_keys=True).encode())
    return dict(document=doc,revision=rev,materials=model.material_catalog(),preview=model.preview(doc))


def map_revision(info):
    source=b''
    if source_project(info.get('name')):
        import johto_editor_model as model
        import studio_caves
        source=json.dumps(studio_caves.legacy_document(ROOT,info['name']),sort_keys=True).encode()
    return revision(info['map'].read_bytes()+info['events'].read_bytes()+json.dumps(studio_layouts.entry(ROOT,info.get('name','')),sort_keys=True).encode()+source)


def png(image):
    data = io.BytesIO(); image.save(data, format='PNG')
    return 'data:image/png;base64,'+base64.b64encode(data.getvalue()).decode()


def atlas(info, extra=None, foreground=False, mounts=None, cave_assets=None):
    def raw(key):return bytes(cave_assets[key+'.bin']) if cave_assets else info[key].read_bytes()
    tiles = raw('tiles'); pals = bytearray(raw('palettes'))
    mounted=studio_assets.compile_mounts(info,extra or [],mounts) if mounts else None
    if mounted:
        tiles+=bytes(i for tile in mounted['graphics']['tiles'] for i in tile)
        for p in mounted['graphics']['palettes']:pals[p['bank']*64:(p['bank']+1)*64]=bytes(i for c in p['colors'] for i in c)
    primary = list(struct.iter_unpack('<8H', raw('metatiles_primary')))
    secondary = list(struct.iter_unpack('<8H', raw('metatiles_secondary')))
    secondary.extend(row['entries'] for row in studio_terrain.extension(info,extra or []))
    entries = dict(enumerate(primary)); entries.update({640+i:v for i,v in enumerate(secondary)})
    if mounted:entries.update({mounted['start']+i:row['entries'] for i,row in enumerate(mounted['metatiles'])})
    image = Image.new('RGBA', (256, ((max(entries)+16)//16)*16))
    for mt, parts in entries.items():
        for q, entry in enumerate(parts):
            if foreground and q<4:continue
            tile=entry&1023; bank=entry>>12
            for y in range(8):
                for x in range(8):
                    sx=7-x if entry&1024 else x; sy=7-y if entry&2048 else y
                    off=tile*64+sy*8+sx
                    if off>=len(tiles): continue
                    ink=tiles[off]; color=(bank*16+ink)*4
                    if ink and color+4<=len(pals):
                        image.putpixel((mt%16*16+q%2*8+x,mt//16*16+(q%4)//2*8+y),tuple(pals[color:color+4]))
    return image, sorted(entries)


def read_map(name,info=None,layout=None):
    info=map_info(name) if info is None else info
    layout=studio_layouts.effective(ROOT,name,info) if layout is None else layout
    image, valid=atlas(info,layout.get('extra'),mounts=layout.get('custom_tilesets'),cave_assets=layout.get('cave_assets'))
    mounted=studio_assets.compile_mounts(info,layout.get('extra',[]),layout.get('custom_tilesets',[])) if layout.get('custom_tilesets') else None
    events=json.loads(layout.get('events_json') or info['events'].read_text())
    authoring=source_authoring(name) if source_project(name) else None
    if layout.get('source_document'):
        import johto_editor_model as model
        authoring=dict(document=layout['source_document'],revision=map_revision(info),materials=model.material_catalog(),preview=model.preview(layout['source_document']))
        ladder=model.new_cave_document('Studio_Ladder_Preview',1,1);ladder['terrain']=['L']
        authoring['materials'].append(dict(value='L',label='梯口',group='出入口',image=model.preview(ladder)['image']))
    return dict(id=name,**{k:layout[k] for k in ('width','height','blocks','extra')},border_fill=layout.get('border_fill'),
                custom_tilesets=layout.get('custom_tilesets',[]),custom_start=mounted['start'] if mounted else 1024,custom_packs=mounted['packs'] if mounted else [],events=events,atlas=png(image),foreground_atlas=png(atlas(info,foreground=True,cave_assets=layout.get('cave_assets'))[0]),valid=valid,material_groups=studio_terrain.material_groups(info,valid),door_tiles=[i for i,a in studio_terrain.definitions(info)[1].items() if a&511==0x69],terrain=studio_terrain.brushes(info),extra_start=640+len(info['metatiles_secondary'].read_bytes())//16,
                npcs=studio_resources.npc_sprites(ROOT,events),
                authoring=authoring,revision=map_revision(info),prefabs=prefab_library(info),readonly=False,
                generated=name.startswith('Johto_'),
                building_project='azalea-houses' if name=='Johto_AzaleaTown' else None)


def save_map(name, blocks, expected, width=None, height=None, extra=None, border_fill=None, source_document=None, custom_tilesets=None):
    info=map_info(name)
    original=studio_layouts.effective(ROOT,name,info)
    if map_revision(info)!=expected: raise FileExistsError('地图已改变，请重新载入')
    if source_project(name) and not source_document:raise ValueError('井下修改必须提供源图层')
    if original.get('source_document') or source_document:
        import studio_authoring
        value=dict(width=width or original['width'],height=height or original['height'],source_document=source_document)
        studio_authoring.save(dict(operations=[dict(action='put',table='maps',id=name,value=value)]),studio_authoring.read()['revision'])
        return map_revision(info)
    value=prepare_map(info,original,blocks,width,height,extra,border_fill,custom_tilesets)
    import studio_map_delete
    studio_map_delete.protect_destination(ROOT,name,value,json.loads(value.get('events_json') or info['events'].read_text()))
    studio_layouts.put(ROOT,name,value)
    return map_revision(info)


def prepare_map(info,original,blocks,width=None,height=None,extra=None,border_fill=None,custom_tilesets=None,events=None):
    """Validate and compile a map without writing; optionally use final transaction events."""
    width=original['width'] if width is None else width
    height=original['height'] if height is None else height
    if any(type(v) is not int or not 1<=v<=255 for v in (width,height)):
        raise ValueError('地图宽高应为 1–255 格')
    if width*height>16384: raise ValueError('地图最多 16384 格')
    if not isinstance(blocks,list) or len(blocks)!=width*height: raise ValueError('地图尺寸和图块数量不一致')
    extra=original.get('extra',[]) if extra is None else extra
    generated=studio_terrain.extension(info,extra)
    mounts=original.get('custom_tilesets',[]) if custom_tilesets is None else custom_tilesets
    mounted=studio_assets.compile_mounts(info,extra,mounts) if mounts else None
    valid=set(range(len(info['metatiles_primary'].read_bytes())//16))|set(range(640,640+len(info['metatiles_secondary'].read_bytes())//16+len(extra)))
    if mounted:valid.update(range(mounted['start'],1024))
    if any(type(v) is not int or not 0<=v<=65535 or (v&1023) not in valid for v in blocks): raise ValueError('无效元瓦片或碰撞数据')
    events=json.loads(original.get('events_json') or info['events'].read_text()) if events is None else events
    # Existing source maps can contain off-map script sentinels. Only resizing
    # introduces a new crop; painting at the original size must still work.
    if width<original['width'] or height<original['height']: studio_layouts.bounds(events,width,height)
    for e in events.get('warps',[])+events.get('objects',[]):
        x,y=e['x'],e['y']
        if 0<=x<min(width,original['width']) and 0<=y<min(height,original['height']):
            if (blocks[y*width+x]&0xC00)!=(original['blocks'][y*original['width']+x]&0xC00): raise ValueError('NPC 与出口格的碰撞需保留')
    if border_fill is not None and (type(border_fill) is not int or not 0<=border_fill<=65535 or (border_fill&1023) not in valid): raise ValueError('无效图外填充')
    graphics=dict(tiles=[],palettes=[])
    if mounted:
        generated+=[dict(entries=[0]*8,attributes=0)]*(mounted['start']-(640+len(info['metatiles_secondary'].read_bytes())//16+len(generated)))
        generated+=mounted['metatiles'];graphics=mounted['graphics']
    value=dict(original,width=width,height=height,blocks=blocks,extra=extra,custom_tilesets=mounts,graphics=graphics,metatiles=generated,border_fill=border_fill if border_fill is not None else original.get('border_fill'),tileset=studio_layouts.signature(info))
    return value


def tileset_signature(info):
    return revision(b''.join(info[k].read_bytes() for k in
                    ('tiles','palettes','metatiles_primary','metatiles_secondary')))


def prefab_library(info):
    path=ROOT/'assets/editor/prefabs.json'
    raw=path.read_bytes() if path.exists() else None
    items=json.loads(raw)['prefabs'] if raw else []
    signature=tileset_signature(info)
    return dict(revision=revision(raw) if raw else 'new',
                items=[p for p in items if p['tileset']==signature],tileset=signature)


def save_prefab(name, label, pattern, expected):
    info=map_info(name)
    if not isinstance(label,str) or not label.strip() or len(label)>64:raise ValueError('预制件名称应为 1–64 个字符')
    if not isinstance(pattern,dict):raise ValueError('无效选区')
    width,height=pattern.get('width'),pattern.get('height')
    if type(width) is not int or type(height) is not int or not 1<=width<=64 or not 1<=height<=64:raise ValueError('选区尺寸应为 1–64 格')
    cells=pattern.get('cells');source=pattern.get('sourceCells',cells)
    valid=set(range(len(info['metatiles_primary'].read_bytes())//16))|set(range(640,640+len(info['metatiles_secondary'].read_bytes())//16))
    for values in (cells,source):
        if not isinstance(values,list) or len(values)!=width*height:raise ValueError('选区格数不符')
        if any(v is not None and (type(v) is not int or not 0<=v<=65535 or (v&1023) not in valid) for v in values):raise ValueError('选区包含无效图块')
    if all(v is None for v in cells):raise ValueError('选区不能全透明')
    path=ROOT/'assets/editor/prefabs.json'
    raw=path.read_bytes() if path.exists() else None
    if (revision(raw) if raw else 'new')!=expected:raise FileExistsError('预制件库已改变，请重新载入地图')
    doc=json.loads(raw) if raw else dict(version=1,prefabs=[])
    signature=tileset_signature(info)
    if any(p['name']==label.strip() and p['tileset']==signature for p in doc['prefabs']):raise ValueError('当前素材集已有同名预制件，请使用新名称')
    if len(doc['prefabs'])>=200:raise ValueError('预制件库已达 200 项')
    doc['prefabs'].append(dict(name=label.strip(),tileset=signature,pattern=dict(width=width,height=height,cells=cells,sourceCells=source,fromMap=bool(pattern.get('fromMap',False)))))
    payload=(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode()
    path.parent.mkdir(parents=True,exist_ok=True)
    if raw:write_checked(path,payload,expected)
    else:
        temp=path.with_suffix('.studio-tmp');temp.write_bytes(payload);temp.replace(path)
    return prefab_library(info)


def mount_asset(name,layout,bundle_id,bundle=None,info=None):
    if source_project(name):raise ValueError('洞穴源图层使用专用组件；自制图块请用于普通地图')
    info=map_info(name) if info is None else info;value=json.loads(json.dumps(layout));extra=value.get('extra',[])
    old=studio_assets.compile_mounts(info,extra,value.get('custom_tilesets',[]))
    bundle=studio_assets.read(ROOT,bundle_id)['value'] if bundle is None else bundle;studio_assets.validate(bundle)
    if bundle['id']!=bundle_id:raise ValueError('素材集标识不一致')
    bundle={k:v for k,v in bundle.items() if k!='sprites'};bundle['sprites']=[]
    mounts=[b for b in value.get('custom_tilesets',[]) if b['id']!=bundle_id]+[bundle]
    new=studio_assets.compile_mounts(info,extra,mounts)
    new_ids={(p['id'],k):v for p in new['packs'] for k,v in p['metatiles'].items()}
    old_ids={v:(p['id'],k) for p in old['packs'] for k,v in p['metatiles'].items()}
    for i,b in enumerate(value['blocks']):
        if b&1023 in old_ids:
            key=old_ids[b&1023]
            if key not in new_ids:raise ValueError('素材更新删除了地图仍在使用的元瓦片，请先替换地图中的引用')
            value['blocks'][i]=(b&~1023)|new_ids[key]
    value['custom_tilesets']=mounts
    image,valid=atlas(info,extra,mounts=mounts)
    return dict(value=value,atlas=png(image),valid=valid,custom_start=new['start'],custom_packs=new['packs'])


def preview_mounts(name,value):
    info=map_info(name);mounts=value.get('custom_tilesets',[])
    mounted=studio_assets.compile_mounts(info,value.get('extra',[]),mounts) if mounts else None
    image,valid=atlas(info,mounts=mounts)
    return dict(atlas=png(image),valid=valid,custom_start=mounted['start'] if mounted else 1024,custom_packs=mounted['packs'] if mounted else [])


def prepare_new_map(name,template,width,height,fill,registry=None):
    if not isinstance(name,str) or not re.fullmatch(r'[A-Za-z][A-Za-z0-9_]{0,79}',name):raise ValueError('地图标识使用英文字母开头、字母数字或下划线，最长 80 字符')
    registry=map_registry() if registry is None else registry
    if name in registry or name in studio_layouts.reserved_map_ids(ROOT) or name in studio_layouts.document(ROOT).get('aliases',{}):raise FileExistsError('地图标识已存在或已保留为旧存档别名')
    if template not in registry or registry[template].get('template_map'):raise ValueError('请选择一个原生地图作为素材模板')
    if any(type(n) is not int or not 1<=n<=255 for n in (width,height)) or width*height>16384:raise ValueError('地图宽高应为 1–255，总格数最多 16384')
    info=registry[template];_,valid=atlas(info)
    if type(fill) is not int or not 0<=fill<=65535 or fill&1023 not in valid:raise ValueError('填充图块不在所选素材模板中')
    value=dict(template_map=template,width=width,height=height,blocks=[fill]*(width*height),extra=[],custom_tilesets=[],metatiles=[],border_fill=fill,tileset=studio_layouts.signature(info),events_json=json.dumps(dict(objects=[],warps=[],coord_events=[],bg_events=[],connections=[])))
    return value


def create_map(name,template,width,height,fill):
    value=prepare_new_map(name,template,width,height,fill)
    studio_layouts.put(ROOT,name,value)
    return dict(id=name)
