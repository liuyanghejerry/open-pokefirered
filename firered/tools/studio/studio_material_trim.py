"""Native material tail trimming with stable IDs and checked script references."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
import struct

import studio_assets
import studio_layouts
import studio_terrain
from studio_cave_mounts import BytesResource

KEY = '_studio_material_native'
# These operations neither synthesize metatile IDs nor dispatch arbitrary native
# specials. Unknown commands are deliberately audited before adding them here.
SAFE = set('''end return lock lockall release releaseall faceplayer msgbox message
waitmessage waitbuttonpress closemessage yesnobox multichoice multichoicedefault
multichoicegrid setvar copyvar addvar subvar setorcopyvar compare compare_var_to_value
compare_var_to_var checkflag setflag clearflag goto call
giveitem finditem additem removeitem checkitem checkitemspace checkitemtype
givemon givespecies giveegg checkpartymove getpartysize getplayerxy getplayerfacing
getfacingdirection playse waitse playfanfare waitfanfare delay
applymovement waitmovement showobjectat hideobjectat addobject removeobject
setobjectxy setobjectxyperm setobjectmovementtype turnobject setobjectpriority
trainerbattle_single trainerbattle_double checktrainerflag
settrainerflag cleartrainerflag bufferitemname bufferspeciesname buffermovename
bufferpartymonnick bufferstring buffernumber bufferstdstring buffertrainername
pokemart pokemartdecoration pokemartdecoration2 addmoney removemoney checkmoney
showmoneybox hidemoneybox updatemoneybox fadescreen fadescreenspeed
opendoor closedoor waitdooranim redrawmap playbgm fadeoutbgm fadeinbgm
savebgm setescapewarp warp warpsilent warpteleport warpwalk warphole
setdynamicwarp setdivewarp setholewarp setwarp setrespawn'''.split())


def raw_info(studio, base, value, native=None):
    source = value.get('tileset_map') or base.get('template_map') or base['name']
    if native is None:native = studio.map_registry(native_only=True)
    if not isinstance(source,str) or source not in native:
        raise ValueError('素材清理需要原生素材来源')
    from studio_tilesets import FIELDS
    return dict(base, **{k:native[source][k] for k in FIELDS}, **{KEY:native[source]})


def apply(info, spec):
    """Slice only tails; never rewrite an entry or relocate a native tile."""
    native = info.get(KEY, info)
    if not isinstance(spec, dict) or set(spec) != {'version','source','secondary_count','tile_count'} or type(spec['version']) is not int or spec['version'] != 1:
        raise ValueError('素材清理需要 version/source/secondary_count/tile_count')
    if spec['source'] != studio_layouts.signature(native):
        raise FileExistsError('原生素材源已变化，请重新整理素材')
    secondary, tiles = spec['secondary_count'], spec['tile_count']
    if type(secondary) is not int or not 0 <= secondary <= len(native['metatiles_secondary'].read_bytes())//16 or type(tiles) is not int or not 640 <= tiles <= 1024:
        raise ValueError('素材清理范围无效')
    result = dict(info, **{KEY:native})
    for field, stride in [('metatiles_secondary',16), ('attributes_secondary',4)]:
        result[field] = BytesResource(native[field].read_bytes()[:secondary*stride])
    rows, _ = studio_terrain.definitions(result)
    required = max([640, *(1+(e&1023) for row in rows.values() for e in row),
                    max(studio_assets.animation_reservations(native), default=-1)+1])
    if tiles < required:
        raise ValueError('清理会裁掉保留定义或动画需要的底层图块')
    raw = native['tiles'].read_bytes()
    if tiles > max(len(raw)//64, max(studio_assets.animation_reservations(native), default=-1)+1):
        raise ValueError('素材清理不能扩展原生图块范围')
    result['tiles'] = BytesResource((raw + bytes(max(0, tiles*64-len(raw))))[:tiles*64])
    return result


def script_ids(studio, name, value, scopes=None):
    """Audit every reachable branch, including pending scripts and map hooks."""
    scopes = scopes or {}
    events = scopes.get(('events',name))
    if events is None:
        layer = studio_layouts.entry(studio.ROOT,name) or {}
        events = json.loads(value.get('events_json') or layer.get('events_json') or '{}')
    hooks = scopes.get(('map-bindings',name))
    if hooks is None:
        doc = studio.table_root('map-bindings')[2]
        hooks = studio.studio_map_bindings.effective(doc,name)
    roots = {e['script'] for group in ('objects','coord_events','bg_events') for e in events.get(group,[]) if e.get('script') not in (None,'','0','NULL')}
    for tag, hook in hooks.items():
        if isinstance(hook,list):
            roots.update(row['script'] for row in hook)
        elif tag in studio.studio_map_bindings.CONDITIONS:
            raise ValueError('整理素材前需将原生条件脚本表转换为可审查的绑定：'+str(hook))
        else:
            roots.add(hook)
    labels = {}
    for table in studio.studio_script_flow.TABLES:
        records = dict(studio.table_root(table)[3])
        records.update({key:v for (kind,key),v in scopes.items() if kind==table})
        for record in records.values():
            if not isinstance(record,dict) or record.get('_studio_delete'):
                continue
            for label, rows in record.get('stmts',{}).items():
                if label in labels and labels[label] != rows:
                    raise ValueError('脚本标签存在冲突：'+label)
                labels[label] = rows
    pending = list(roots);seen=set();ids=set()
    while pending:
        label = pending.pop()
        if label in seen:
            continue
        seen.add(label)
        if label not in labels:
            raise ValueError('无法证明脚本的素材引用安全：'+label)
        for command in labels[label]:
            op, args = command
            if op == 'setmetatile':
                if len(args)!=4 or not re.fullmatch(r'(?:[0-9]+|0[xX][0-9a-fA-F]+)',args[2]):
                    raise ValueError(label+' 的动态元瓦片编号不能自动裁剪')
                number=int(args[2],16 if args[2].lower().startswith('0x') else 10)
                if not 0 <= number < 1024:
                    raise ValueError(label+' 的元瓦片编号越界')
                ids.add(number)
            elif op not in SAFE and not op.startswith(('goto_if_','call_if_')):
                raise ValueError(label+' 使用尚未审查素材副作用的指令：'+op)
            target = studio.studio_script_flow.target(command)
            if target:
                pending.append(target)
    return ids


def referenced(info, value):
    pattern = value.get('border_pattern')
    border = pattern['blocks'] if pattern else ([value['border_fill']] if value.get('border_fill') is not None else [v[0] for v in struct.iter_unpack('<H',info['border'].read_bytes())])
    ids = {b&1023 for b in value['blocks']+border}
    if value.get('border_fill') is not None:
        ids.add(value['border_fill']&1023)
    # Generated terrain recipes may refer to native definitions not currently
    # drawn on the map. Keep these dependencies before shifting their IDs.
    presets = {p['id']:p for p in studio_terrain.catalog(info)}
    for extra in value.get('extra',[]):
        for piece in studio_terrain.pieces(presets[extra['terrain']],extra['mask']):
            ids.add(piece['id'])
            if 'base_id' in piece:
                ids.add(piece['base_id'])
    return ids


def edit(studio, name, value, args, scopes=None):
    if not isinstance(value,dict) or value.get('source_document') or name in studio.map_registry(native_only=True):
        raise ValueError('尾部清理用于自制普通地图；原作地图和洞穴使用各自素材流程')
    if not isinstance(args,dict) or set(args)-{'restore','keep'} or type(args.get('restore',False)) is not bool:
        raise ValueError('素材整理参数需要 restore 或 keep')
    keep=args.get('keep',[])
    if not isinstance(keep,list) or any(type(i) is not int or not 0<=i<1024 for i in keep):
        raise ValueError('保留编号需要 0–1023 的元瓦片列表')
    base=studio.map_info(value.get('template_map',name))
    raw=raw_info(studio,base,value)
    before=apply(raw,value['material_trim']) if value.get('material_trim') else raw
    old_end=640+len(before['metatiles_secondary'].read_bytes())//16
    raw_end=640+len(raw['metatiles_secondary'].read_bytes())//16
    refs=script_ids(studio,name,value,scopes)
    ids=referenced(before,value)
    # Script literals must not silently change meaning when terrain IDs move.
    if any(old_end<=i<old_end+len(value.get('extra',[])) for i in refs):
        raise ValueError('脚本引用了自动地形扩展编号，请先迁移该引用再整理素材')
    if args.get('restore'):
        if keep:
            raise ValueError('恢复原素材不能同时指定保留编号')
        secondary=raw_end-640
    else:
        native_ids = {i for i in ids if 640<=i<old_end} | {i for i in refs|set(keep) if 640<=i<raw_end}
        if any(i>=raw_end for i in keep):
            raise ValueError('保留编号不在原生素材源中')
        secondary=max(native_ids,default=639)-639
    spec=dict(version=1,source=studio_layouts.signature(raw),secondary_count=secondary,tile_count=1024)
    partial=dict(raw)
    partial['metatiles_secondary']=BytesResource(raw['metatiles_secondary'].read_bytes()[:secondary*16])
    rows,_=studio_terrain.definitions(partial)
    spec['tile_count']=max([640,*(1+(e&1023) for row in rows.values() for e in row),max(studio_assets.animation_reservations(raw),default=-1)+1])
    after=raw if args.get('restore') else apply(raw,spec)
    out=copy.deepcopy(value);new_end=640+secondary;delta=new_end-old_end
    def remap(block):
        i=block&1023
        return (block&~1023)|(i+delta) if old_end<=i<old_end+len(value.get('extra',[])) else block
    out['blocks']=[remap(b)for b in out['blocks']]
    if out.get('border_pattern'):
        out['border_pattern']['blocks']=[remap(b)for b in out['border_pattern']['blocks']]
    if out.get('border_fill') is not None:
        out['border_fill']=remap(out['border_fill'])
    if args.get('restore'):
        out.pop('material_trim',None)
    else:
        out['material_trim']=spec
    # Includes native/terrain overlap and exact post-dedup hardware tile budget.
    studio_terrain.extension(after,out.get('extra',[]))
    studio_assets.compile_mounts(after,out.get('extra',[]),out.get('custom_tilesets',[]))
    validate(studio,name,out,scopes)
    return out


def validate(studio,name,value,scopes=None):
    spec=value.get('material_trim')
    if not spec:
        return
    if value.get('source_document') or name in studio.map_registry(native_only=True):
        raise ValueError('不能清理原作地图或洞穴源素材')
    raw=raw_info(studio,studio.map_info(value.get('template_map',name)),value)
    info=apply(raw,spec);end=640+spec['secondary_count'];raw_end=640+len(raw['metatiles_secondary'].read_bytes())//16
    ids=referenced(info,value)|script_ids(studio,name,value,scopes)
    custom=1024-sum(len(b['metatiles']) for b in value.get('custom_tilesets',[]))
    valid=set(range(640))|set(range(640,end+len(value.get('extra',[]))))|set(range(custom,1024))
    missing=ids-valid
    if missing:
        raise ValueError('素材清理缺少地图或脚本需要的编号：'+','.join(map(str,sorted(missing))))
    # A native script literal in the removed tail must not become a synthetic
    # terrain ID merely because that slot has since been reused.
    refs=script_ids(studio,name,value,scopes)
    if any(end<=i<raw_end for i in refs):
        raise ValueError('脚本引用已裁剪的原生编号，请先恢复或重新整理素材')


def validate_scopes(studio, scopes):
    maps=dict(studio_layouts.document(studio.ROOT)['maps'])
    maps.update({name:v for (table,name),v in scopes.items() if table=='maps'})
    for name,value in maps.items():
        if isinstance(value,dict) and not value.get('_studio_delete') and value.get('material_trim'):
            validate(studio,name,value,scopes)


def packet(info):
    def metas(kind):
        raw=info['metatiles_'+kind].read_bytes();attrs=info['attributes_'+kind].read_bytes()
        return [dict(entries=list(struct.unpack_from('<8H',raw,i*16)),attributes=struct.unpack_from('<I',attrs,i*4)[0])for i in range(len(raw)//16)]
    tiles=info['tiles'].read_bytes();pal=info['palettes'].read_bytes()
    return dict(native_map=info[KEY]['name'],tiles=[list(tiles[i:i+64])for i in range(0,len(tiles),64)],
                palettes=[[list(pal[i+j:i+j+4])for j in range(0,64,4)]for i in range(0,13*64,64)],
                primary=metas('primary'),secondary=metas('secondary'))
