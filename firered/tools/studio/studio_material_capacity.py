"""Read-only hardware budget diagnostics, using the actual mount compiler.

Visible usage is not proof that a definition can be removed: scripts, door
tables and native animation writers may reference otherwise invisible assets.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import struct

import studio_assets
import studio_map_palettes
import studio_terrain


def analyze(info, value):
    value = copy.deepcopy(value)
    extra = value.get('extra', [])
    mounts = value.get('custom_tilesets', [])
    if not isinstance(extra, list) or not isinstance(mounts, list):
        raise ValueError('扩展图块和挂载素材需要列表')
    for bundle in mounts:
        studio_assets.validate(bundle)
    entries, _ = studio_terrain.definitions(info)
    primary = len(info['metatiles_primary'].read_bytes()) // 16
    secondary = len(info['metatiles_secondary'].read_bytes()) // 16
    native_end = 640 + secondary
    custom_count = sum(len(b['metatiles']) for b in mounts)
    metatile_end = native_end + len(extra)
    custom_start = 1024 - custom_count
    blocks = value.get('blocks', [])
    if not isinstance(blocks, list) or any(type(b) is not int or not 0 <= b <= 65535 for b in blocks):
        raise ValueError('地图图块需要 u16 列表')
    pattern = value.get('border_pattern')
    border = (pattern['blocks'] if pattern else
              [value['border_fill']] if value.get('border_fill') is not None else
              [v[0] for v in struct.iter_unpack('<H', info['border'].read_bytes())])
    if any(type(b) is not int or not 0 <= b <= 65535 for b in border):
        raise ValueError('边界图块需要 u16 列表')
    used = {b & 1023 for b in blocks + border}
    if value.get('border_fill') is not None:
        used.add(value['border_fill'] & 1023)
    native_used = used & entries.keys()
    animated = studio_assets.animation_reservations(info)
    raw_tiles = len(info['tiles'].read_bytes()) // 64
    reserved_end = max(raw_tiles, max(animated, default=-1) + 1)
    banks = {entry >> 12 for row in entries.values() for entry in row}
    banks.update(int(b) for b in info.get(studio_map_palettes.KEY, {}))
    result = dict(
        limit=1024,
        metatiles=dict(primary_defined=primary, secondary_defined=secondary,
                       native_end=native_end, terrain_extra=len(extra), mounted=custom_count,
                       custom_start=custom_start, free=custom_start-metatile_end,
                       visible_native=len(native_used), visible_total=len(used)),
        tiles=dict(native_defined=raw_tiles, reserved_end=reserved_end,
                   animation_reserved=len(animated), compiled_total=None, free=None),
        palettes=dict(limit=13, native_or_overridden_banks=sorted(banks),
                      compiled_allocated_banks=[], color_remapped_assets=[]),
        mounts=[dict(id=b['id'], metatiles=len(b['metatiles']), tiles=len(b['tiles'])) for b in mounts],
        fits=False, errors=[],
        notes=['可见使用量不包含剧情换图块等动态引用，不能据此直接删除素材。',
               '原生元瓦片编号和动画写入位置需要保留。'])
    try:
        studio_terrain.extension(info, extra)
        compiled = studio_assets.compile_mounts(info, extra, mounts)
        total = raw_tiles + len(compiled['graphics']['tiles'])
        result['tiles'].update(compiled_total=total, free=1024-total)
        result['palettes'].update(
            compiled_allocated_banks=[p['bank'] for p in compiled['graphics']['palettes']],
            color_remapped_assets=[p['id'] for p in compiled['packs'] if p['remapped']])
        result['fits'] = total <= 1024 and custom_start >= metatile_end
        if total > 1024:
            result['errors'].append('原生图块及动画保留范围超过 1024')
    except ValueError as error:
        result['errors'].append(str(error))
    return result


def read(studio, name, value=None):
    """Accept the current unsaved map snapshot, including never-saved maps."""
    if value is None:
        from studio_content_tools import read_target
        value = read_target('maps', name)['value']
        if value is None:
            raise ValueError('未知地图；新地图需提供草稿')
    if not isinstance(value, dict):
        raise ValueError('需要地图草稿对象')
    value = copy.deepcopy(value)
    base = studio.map_info(value.get('template_map', name))
    doc = value.get('source_document')
    if doc:
        import studio_cave_model as model
        import studio_cave_mounts
        import studio_cave_source
        ts, art, border = model.compile_cave(doc, fixed=not studio_cave_source.independent(doc))
        info = studio_map_palettes.info(dict(base, **studio_cave_mounts.ts_info(ts)), value)
        value = dict(value, blocks=[b for row in art['blocks'] for b in row], extra=[],
                     custom_tilesets=doc.get('custom_tilesets', []),
                     border_pattern=(dict(width=len(border[0]), height=len(border), blocks=[b for row in border for b in row]) if border else None),
                     border_fill=None)
        start = 1024 - sum(len(b['metatiles']) for b in value['custom_tilesets'])
        ids = {}
        for bundle in value['custom_tilesets']:
            for mt in bundle['metatiles']:
                ids[bundle['id'], mt['id']] = start
                start += 1
        for cell in doc.get('custom_cells', []):
            value['blocks'][cell['y'] * doc['width'] + cell['x']] = ids[cell['asset'], cell['metatile']]
    else:
        info = studio.studio_tilesets.info(studio, base, value)
    return dict(map=name, **analyze(info, value))
