"""Independent semantic cave source compiler for Studio map creation and saving.

This module is deliberately pure: it neither registers a map nor saves a source
document. Studio registers its source and derived layout together, so normal
group save, rollback, map revisions and deletion own their lifecycle.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re
import struct

import studio_cave_model as model
import studio_cave_mounts as mounts
from studio_cave_catalog import FLOORS
from studio_rock_terraces import terrace_footprint

TEMPLATE = 'MtMoon_1F'


def independent(doc):
    return isinstance(doc, dict) and isinstance(doc.get('id'), str) and doc['id'].startswith('cave:Custom_')


def geometry(layout, doc):
    packet = compile(doc)
    result = dict(layout, **{k:packet[k] for k in ('width', 'height', 'blocks', 'border_fill')},
                  extra=[], custom_tilesets=copy_document(doc.get('custom_tilesets', [])), source_document=copy_document(doc))
    result['border_pattern'] = packet.get('border_pattern')
    return result


def copy_document(value):
    import copy
    return copy.deepcopy(value)


def material_info(base, doc):
    validate(doc)
    ts, _, _ = model.compile_cave(doc, fixed=False)
    return dict(base, **mounts.ts_info(ts))


def validate(doc):
    if not isinstance(doc, dict) or type(doc.get('version')) is not int or doc['version'] != 1:
        raise ValueError('需要 version=1 的洞穴源项目')
    identity = doc.get('id')
    if not isinstance(identity, str) or not re.fullmatch(r'cave:Custom_[A-Za-z0-9_]+', identity):
        raise ValueError('独立洞穴项目标识应为 cave:Custom_地图名')
    if doc.get('kind') != 'cave':
        raise ValueError('项目类型需要为 cave')
    return model.validate_cave(doc, fixed=False)


def create(name, width=20, height=18):
    doc = dict(version=1, id='cave:' + name if isinstance(name, str) else None,
               kind='cave', width=width, height=height, corner_mode='native')
    # Validate the dimensions before allocating even one row.
    if any(type(n) is not int or not 1 <= n <= 255 for n in (width, height)) or width * height > 16384:
        raise ValueError('洞穴宽高应为 1–255 格，最多 16384 格')
    # Small maps remain useful as passages; larger blank rooms have a rock rim.
    rim = 2 if min(width, height) >= 7 else 1 if min(width, height) >= 3 else 0
    doc['terrain'] = [''.join('#' if rim and (x < rim or x >= width-rim or y < rim or y >= height-rim)
                              else '.' for x in range(width)) for y in range(height)]
    footprint = terrace_footprint(model.cave_cells(doc))
    doc['upper'] = [''.join('1' if (x, y) in footprint else '0' for x in range(width*2))
                    for y in range(height*2)]
    validate(doc)
    return doc


def preview(doc):
    validate(doc)
    return model.cave_preview(doc, fixed=False)


def resize(doc, width, height, fill='#', events=None):
    validate(doc)
    return model.resize_cave(doc, width, height, fill, events, fixed=False)


def compile(doc):
    """Return complete derived art/geometry; named source cells remain the input.

    The full base tileset is essential: generated IDs belong to this compilation,
    and must never address the unrelated Well's generated metatile definitions.
    Custom extensions stay separate, preserving their animation targets.
    """
    validate(doc)
    issues = model.diagnostics(doc, fixed=False)
    if issues:
        raise ValueError('；'.join(issues))
    ts, art, border = model.compile_cave(doc, fixed=False)
    custom = mounts.compile(mounts.ts_info(ts), doc)
    width, height = doc['width'], doc['height']
    props = doc.get('props', ['-'*width]*height)
    blocks = [art['blocks'][y][x] | 0x3000 |
              (0xC00 if c not in set(FLOORS) | {'L'} or props[y][x] != '-' else 0)
              for y, row in enumerate(doc['terrain']) for x, c in enumerate(row)]
    for cell in custom['source_overlays']:
        blocks[cell['y']*width+cell['x']] = cell['block']
    def metas(raw, attrs):
        return [dict(entries=list(struct.unpack_from('<8H', raw, i*16)),
                     attributes=struct.unpack_from('<I', attrs, i*4)[0])
                for i in range(len(raw)//16)]
    result = dict(width=width, height=height, blocks=blocks,
                  border_fill=art['void'] | 0xC00,
                  border_pattern=None,
                  source_tileset=dict(tiles=[list(ts.tiles[i:i+64]) for i in range(0, len(ts.tiles), 64)],
                                      palettes=[[list(ts.pal[i+j:i+j+4]) for j in range(0, 64, 4)]
                                                for i in range(0, len(ts.pal), 64)],
                                      primary=metas(ts.primary, ts.attributes),
                                      secondary=[dict(entries=list(m), attributes=a) for m, a in zip(ts.extra, ts.attrs)]),
                  graphics=custom['graphics'], metatiles=custom['metatiles'])
    if border:
        result['border_pattern'] = dict(width=len(border[0]), height=len(border),
                                        blocks=[b for row in border for b in row])
    return result
