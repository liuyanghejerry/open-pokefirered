"""Explicit native tileset migration; map identity and event data stay independent."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import struct
import studio_map_palettes

FIELDS=('tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary','primary_tileset','secondary_tileset')

def info(studio,base,value,native=None):
    import studio_cave_source
    if studio_cave_source.independent(value.get('source_document')):
        return studio_map_palettes.info(studio_cave_source.material_info(base,value['source_document']),value)
    if value.get('material_trim'):
        import studio_material_trim
        return studio_map_palettes.info(studio_material_trim.apply(studio_material_trim.raw_info(studio,base,value,native),value['material_trim']),value)
    if '_studio_material_native' in base:
        native_base=base['_studio_material_native']
        base=dict(base,**{k:native_base[k] for k in FIELDS})
        base.pop('_studio_material_native',None)
    target=value.get('tileset_map')
    if target is None:return studio_map_palettes.info(base,value)
    if native is None:native=studio.map_registry(native_only=True)
    if not isinstance(target,str) or target not in native:raise ValueError('素材来源必须是原生地图')
    return studio_map_palettes.info(dict(base,**{k:native[target][k] for k in FIELDS},tileset_map=target),value)

def migrate(studio,name,value,target,mapping):
    if studio.source_project(name) or value.get('source_document'):raise ValueError('洞穴源项目请使用地形素材笔刷')
    if not isinstance(mapping,dict):raise ValueError('需要旧图块到新图块的编号映射')
    base=studio.map_info(value.get('template_map',name));dest=info(studio,base,{'tileset_map':target})
    if target is None:raise ValueError('请选择素材来源地图')
    _,valid=studio.atlas(dest);valid=set(valid)
    converted={}
    for key,new in mapping.items():
        if not isinstance(key,str) or not key.isdecimal() or str(int(key))!=key or not 0<=int(key)<=1023 or type(new) is not int or new not in valid:raise ValueError('图块映射编号无效')
        converted[int(key)]=new
    out=copy.deepcopy(value)
    pattern=out.get('border_pattern') or (dict(width=1,height=1,blocks=[out['border_fill']]) if out.get('border_fill') is not None else None) or dict(width=base['border_width'],height=base['border_height'],blocks=[v[0] for v in struct.iter_unpack('<H',base['border'].read_bytes())])
    used={b&1023 for b in out['blocks']+pattern['blocks']}
    if out.get('border_fill') is not None:used.add(out['border_fill']&1023)
    missing=used-converted.keys()
    if missing:raise ValueError('缺少图块映射：'+','.join(map(str,sorted(missing))))
    def remap(b):return (b&~1023)|converted[b&1023]
    out['blocks']=[remap(b) for b in out['blocks']]
    out['border_pattern']=dict(pattern,blocks=[remap(b) for b in pattern['blocks']])
    if out.get('border_fill') is not None:out['border_fill']=remap(out['border_fill'])
    out.update(tileset_map=target,tileset_revision=studio.studio_layouts.signature(dest),extra=[],custom_tilesets=[],metatiles=[],graphics={'tiles':[],'palettes':[]})
    out.pop('palette_overrides',None)
    out.pop('material_trim',None)
    out.pop('source_tileset',None)
    return out
