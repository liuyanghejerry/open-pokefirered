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

ROOT = Path(__file__).resolve().parents[1]
TABLES = {
    'species': ('宝可梦', 'pokedex.json', ['species']),
    'moves': ('招式', 'pokedex.json', ['moves']),
    'trainers': ('训练师', 'trainers.json', []),
    'items': ('道具', 'items.json', []),
    'dex': ('图鉴说明', 'pokedex_entries.json', []),
    'encounters': ('野生遭遇', 'encounters.json', ['maps']),
    'scripts': ('事件脚本', 'scripts/objects.json', ['scripts']),
    'texts': ('对话文本', 'text/lines.json', ['lines']),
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


def table_root(table):
    if table not in TABLES:
        raise ValueError('未知数据表')
    _, file, parts = TABLES[table]
    path = ROOT / 'assets' / file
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
        tables.append(dict(id=key, label=label, count=len(table_root(key)[3])))
    tables.append(dict(id='events', label='NPC 与出口', count=sum(not k.startswith('Johto_') for k in map_registry())))
    return dict(tables=tables, maps=[dict(id=k, width=v['width'], height=v['height'],
                generated=k.startswith('Johto_')) for k, v in map_registry().items()])


def records(table):
    if table == 'events':
        return [dict(id=k,label=k) for k in map_registry() if not k.startswith('Johto_')]
    source = table_root(table)[3]
    return [dict(id=str(k), label=(v.get('name') or v.get('id') or str(k)) if isinstance(v, dict) else str(k))
            for k, v in (enumerate(source) if isinstance(source, list) else source.items())]


def field_choices():
    dex=json.loads((ROOT/'assets/pokedex.json').read_text())
    return dict(species=[r['name'] for r in dex['species']], moves=[r['name'] for r in dex['moves']],
                types=list(dex['types']), move_type=list(dex['types']), type_ids=dex['types'],
                abilities=sorted({a for r in dex['species'] for a in r.get('abilities',[])}),
                egg_groups=sorted({a for r in dex['species'] for a in r.get('egg_groups',[])}))


def read_record(table, key):
    if table == 'events':
        info=map_info(key);path=info['events'];raw=path.read_bytes()
        return dict(value=json.loads(raw),revision=revision(raw),source=str(path.relative_to(ROOT)),choices=dict(dest_map_name=list(map_registry())))
    path, raw, _, source = table_root(table)
    key = record_key(source, key)
    return dict(value=source[key], revision=revision(raw), source=str(path.relative_to(ROOT)),choices=field_choices())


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
    def visit(v):
        if isinstance(v, dict):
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
    if table == 'events':
        info=map_info(key)
        if key.startswith('Johto_'): raise ValueError('请在生成器源项目修改城都事件')
        path=info['events'];old=json.loads(path.read_text())
        validate_shape(old,value)
        for group in ('objects','warps','coord_events','bg_events'):
            for previous,event in zip(old.get(group,[]),value.get(group,[])):
                moved=(previous.get('x'),previous.get('y'))!=(event.get('x'),event.get('y'))
                if moved and (not 0<=event['x']<info['width'] or not 0<=event['y']<info['height']):
                    raise ValueError('事件坐标超出地图')
                if not 0<=event.get('elevation',0)<=15: raise ValueError('高度应为 0–15')
                dest=event.get('dest_map_name')
                if dest and dest != 'MAP_DYNAMIC' and (dest,event.get('dest_warp_id'))!=(previous.get('dest_map_name'),previous.get('dest_warp_id')):
                    registry=map_registry()
                    if dest not in registry: raise ValueError('未知目标地图')
                    warps=json.loads(registry[dest]['events'].read_text()).get('warps',[])
                    # -1/255 are runtime dynamic warp sentinels.
                    warp=event.get('dest_warp_id',-1)
                    if warp not in (-1,255) and not 0<=warp<len(warps): raise ValueError('目标出口编号不存在')
        return write_checked(path,(json.dumps(value,ensure_ascii=False,indent=2)+'\n').encode(),expected)
    path, raw, doc, source = table_root(table)
    if revision(raw) != expected:
        raise FileExistsError('数据表已改变，请重新载入')
    key = record_key(source, key)
    old = source[key]
    validate_shape(old, value)
    validate_references(value)
    if table == 'scripts':
        # This is an operand editor, not a compiler for arbitrary opcodes.
        for label, commands in old['stmts'].items():
            for i, command in enumerate(commands):
                if command[0] != value['stmts'][label][i][0]:
                    raise ValueError('本版只能修改脚本参数，不能更换指令')
    source[key] = value
    return write_checked(path, (json.dumps(doc, ensure_ascii=False, indent=2)+'\n').encode(), expected)


def map_registry():
    result = {}
    for file in ('maps_gen.rs', 'johto_maps_gen.rs'):
        source = ROOT/'crates/firered-data/src'/file
        for block in re.findall(r'MapFiles\s*\{(.*?)\n    \}', source.read_text(), re.S):
            name = re.search(r'name:\s*"([^"]+)"', block)
            if not name: continue
            row = {k:int(re.search(r'\b'+k+r':\s*(\d+)', block)[1]) for k in ('width','height')}
            for field, path in re.findall(r'(\w+):\s*include_(?:bytes|str)!\("([^"]+)"\)', block):
                row[field] = (source.parent/path).resolve()
            result[name[1]] = row
    return result


def map_info(name):
    if name not in map_registry(): raise ValueError('未知地图')
    return map_registry()[name]


def map_revision(info):
    return revision(info['map'].read_bytes()+info['events'].read_bytes())


def png(image):
    data = io.BytesIO(); image.save(data, format='PNG')
    return 'data:image/png;base64,'+base64.b64encode(data.getvalue()).decode()


def atlas(info):
    tiles = info['tiles'].read_bytes(); pals = info['palettes'].read_bytes()
    primary = list(struct.iter_unpack('<8H', info['metatiles_primary'].read_bytes()))
    secondary = list(struct.iter_unpack('<8H', info['metatiles_secondary'].read_bytes()))
    entries = dict(enumerate(primary)); entries.update({640+i:v for i,v in enumerate(secondary)})
    image = Image.new('RGBA', (256, ((max(entries)+16)//16)*16))
    for mt, parts in entries.items():
        for q, entry in enumerate(parts):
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


def read_map(name):
    info=map_info(name)
    image, valid=atlas(info)
    return dict(id=name,width=info['width'],height=info['height'],
                blocks=[v[0] for v in struct.iter_unpack('<H',info['map'].read_bytes())],
                events=json.loads(info['events'].read_text()),atlas=png(image),valid=valid,
                revision=map_revision(info),prefabs=prefab_library(info),readonly=name.startswith('Johto_'),
                workshop='slowpoke-well' if name=='Johto_Azalea_SlowpokeWell_B1F' else 'azalea-houses' if name=='Johto_AzaleaTown' else None)


def save_map(name, blocks, expected):
    info=map_info(name)
    if name.startswith('Johto_'):
        raise ValueError('城都为生成地图，请在地图工坊修改源项目')
    original=info['map'].read_bytes();event_raw=info['events'].read_bytes()
    if revision(original+event_raw)!=expected: raise FileExistsError('地图已改变，请重新载入')
    valid=set(range(len(info['metatiles_primary'].read_bytes())//16))|set(range(640,640+len(info['metatiles_secondary'].read_bytes())//16))
    if not isinstance(blocks,list) or len(blocks)!=info['width']*info['height']:
        raise ValueError('地图尺寸不能改变')
    if any(type(v) is not int or not 0<=v<=65535 or (v&1023) not in valid for v in blocks):
        raise ValueError('无效元瓦片或碰撞数据')
    events=json.loads(event_raw)
    old=[v[0] for v in struct.iter_unpack('<H',original)]
    for e in events.get('warps',[])+events.get('objects',[]):
        x,y=e['x'],e['y']
        if 0<=x<info['width'] and 0<=y<info['height']:
            i=y*info['width']+x
            if (blocks[i]&0xC00)!=(old[i]&0xC00):
                raise ValueError('NPC 与出口格的碰撞需保留')
    if map_revision(info)!=expected: raise FileExistsError('地图已改变，请重新载入')
    write_checked(info['map'],struct.pack('<'+'H'*len(blocks),*blocks),revision(original))
    return map_revision(info)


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
