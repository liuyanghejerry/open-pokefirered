"""Validated semantic cave authoring documents and previews for FireRed Studio."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import copy
import functools
import io
import json
import re
import struct
from pathlib import Path
from PIL import Image, ImageDraw
from studio_rock_terraces import terrace_footprint, resolve_upper
from studio_cave_catalog import FLOORS, PROPS, GROUND_NAMES
from studio_cave_art import cave_materials

ROOT = Path(__file__).resolve().parents[2]
CELL_NAMES = {'.': 'FLOOR', '#': 'ROCK', '~': 'WATER', 'L': 'LADDER', **{c: 'FLOOR_' + c for c in FLOORS if c != '.'}}
NATIVE_METATILES = {0, 1, 4, 5, 10, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31, 36, 37, 38, 39, 299}
LAB_SHAPES = ('elbow', 'tee', 'steps', 'diagonal', 'hole', 'edge', 'thin')


class Tileset:
    """Compact native General base tileset for Studio semantic cave compilation."""
    def __init__(self):
        p = ROOT / 'assets/maps/PalletTown'
        self.tiles = bytearray((p / 'tiles.bin').read_bytes()[:640 * 64])
        self.primary = bytearray((p / 'metatiles_primary.bin').read_bytes())
        self.attributes = bytearray((p / 'attributes_primary.bin').read_bytes())
        grass_attr = struct.unpack_from('<I', self.attributes, 10 * 4)[0]
        struct.pack_into('<I', self.attributes, 10 * 4, grass_attr | (1 << 29))
        self.pal = bytearray((p / 'palettes.bin').read_bytes())
        self.extra = []
        self.attrs = []
        self.tile_ids = {}
        anims = json.loads((ROOT / 'assets/tileset_anims.json').read_text())['tilesets']['general']['anims']
        animated = {i for a in anims for i in range(a['tile_offset'], a['tile_offset'] + a['tiles'])}
        aliases = {}
        for i in range(640):
            if i in animated:
                continue
            data = bytes(self.tiles[i * 64:(i + 1) * 64])
            if data in self.tile_ids:
                aliases[i] = self.tile_ids[data]
            else:
                self.tile_ids[data] = i
        for off in range(0, len(self.primary), 2):
            entry = struct.unpack_from('<H', self.primary, off)[0]
            struct.pack_into('<H', self.primary, off, (entry & ~1023) | aliases.get(entry & 1023, entry & 1023))
        live = animated | {entry & 1023 for mt in NATIVE_METATILES
                           for entry in struct.unpack_from('<8H', self.primary, mt * 16)}
        self.free_tiles = sorted(set(range(640)) - live)
        self.tile_ids = {bytes(self.tiles[i * 64:(i + 1) * 64]): i for i in sorted(live - animated)}
        for mt in range(640):
            if mt not in NATIVE_METATILES:
                self.primary[mt * 16:(mt + 1) * 16] = bytes(16)
                self.attributes[mt * 4:(mt + 1) * 4] = bytes(4)
        self.meta_ids = {}

    def color(self, bank, index, rgb):
        o = (bank * 16 + index) * 4
        self.pal[o:o + 4] = bytes((*rgb, 0 if index == 0 else 255))

    def tile(self, pixels):
        data = bytes(pixels)
        if data not in self.tile_ids:
            if self.free_tiles:
                index = self.free_tiles.pop(0)
                self.tiles[index * 64:(index + 1) * 64] = data
            else:
                index = len(self.tiles) // 64
                self.tiles.extend(data)
            self.tile_ids[data] = index
        assert len(self.tiles) // 64 <= 1024, 'hardware tile budget exceeded'
        return self.tile_ids[data]

    def metatile(self, im, x, y, bank, covered=False, behavior=0, base=1):
        top = []
        for dy, dx in [(0, 0), (0, 8), (8, 0), (8, 8)]:
            crop = im.crop((x + dx, y + dy, x + dx + 8, y + dy + 8))
            top.append(self.tile(crop.tobytes()) | bank << 12)
        ground = list(struct.unpack_from('<8H', self.primary, base * 16))[:4]
        attr = (1 << 29 if covered else 0) | behavior
        return self.add_metatile(ground + top, attr)

    def add_metatile(self, entries, attr):
        key = (tuple(entries), attr)
        if key not in self.meta_ids:
            assert len(self.extra) < 384, 'compact metatiles before adding more map pieces'
            self.meta_ids[key] = 640 + len(self.extra)
            self.extra.append(entries)
            self.attrs.append(attr)
        return self.meta_ids[key]

    def tile_pixels(self, entry):
        data = self.tiles[(entry & 1023) * 64:((entry & 1023) + 1) * 64]
        return bytes(data[(7 - y if entry & 2048 else y) * 8 + (7 - x if entry & 1024 else x)] for y in range(8) for x in range(8))


def cave_cells(doc):
    return [[CELL_NAMES[c] for c in row] for row in doc['terrain']]


def validate_cave(doc, *, fixed=False):
    del fixed
    __import__('studio_map_palettes').validate(doc.get('palette_overrides', {}))
    from studio_cave_border import validate as validate_border
    validate_border(doc.get('border'))
    width, height = doc.get('width'), doc.get('height')
    if type(width) is not int or type(height) is not int or not 1 <= width <= 255 or not 1 <= height <= 255 or width * height > 16384:
        raise ValueError('洞穴宽高应为 1–255 格，最多 16384 格')
    for key, w, h, chars in [('terrain', width, height, ''.join(CELL_NAMES)), ('upper', width * 2, height * 2, '01')]:
        rows = doc.get(key)
        if not isinstance(rows, list) or len(rows) != h or any(not isinstance(r, str) or len(r) != w or set(r) - set(chars) for r in rows):
            raise ValueError(f'{key} 网格尺寸或内容无效')
    props = doc.get('props', ['-' * doc['width']] * doc['height'])
    if not isinstance(props, list) or len(props) != height or any(not isinstance(r, str) or len(r) != width or set(r) - set('-' + ''.join(PROPS)) for r in props):
        raise ValueError('岩石道具网格需要匹配地图尺寸并使用合法素材')
    if doc.get('corner_mode') not in ('legacy', 'native'):
        raise ValueError('未知转角规则')
    __import__('studio_cave_mounts').validate(doc)
    return doc


def validate(doc):
    if __import__('studio_cave_source').independent(doc):
        return __import__('studio_cave_source').validate(doc)
    if not isinstance(doc, dict) or doc.get('version') != 1:
        raise ValueError('需要 version=1 的地图项目')
    project = doc.get('id')
    if doc.get('kind') != 'cave' or not isinstance(project, str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}', project):
        raise ValueError('通用洞穴需要合法地图标识和 cave 类型')
    return validate_cave(doc, fixed=False)


def resize_cave(doc, width, height, fill='#', events=None, *, fixed=False):
    del fixed
    validate(doc)
    if type(width) is not int or type(height) is not int or not 1 <= width <= 255 or not 1 <= height <= 255 or width * height > 16384:
        raise ValueError('洞穴宽高应为 1–255 格，最多 16384 格')
    if fill not in set(FLOORS) | {'#'}:
        raise ValueError('新增区域请选择岩层或地面')
    oldw, oldh = doc['width'], doc['height']
    for group in ('objects', 'warps', 'coord_events', 'bg_events'):
        for event in (events or {}).get(group, []):
            x, y = event.get('x', -1), event.get('y', -1)
            if 0 <= x < oldw and 0 <= y < oldh and (x >= width or y >= height):
                raise ValueError(f'缩小会裁掉 {group} ({x},{y})')
    result = copy.deepcopy(doc)
    result.update(width=width, height=height)
    def grid(rows, w, h, c):
        return [''.join(rows[y][x] if y < len(rows) and x < len(rows[y]) else c for x in range(w)) for y in range(h)]
    result['terrain'] = grid(doc['terrain'], width, height, fill)
    if 'props' in doc:
        result['props'] = grid(doc['props'], width, height, '-')
    upper = terrace_footprint(cave_cells(result)) if fill == '#' else set()
    result['upper'] = [''.join(doc['upper'][y][x] if y < oldh * 2 and x < oldw * 2 else '1' if (x, y) in upper else '0' for x in range(width * 2)) for y in range(height * 2)]
    validate(result)
    issues = diagnostics(result)
    if issues:
        raise ValueError('；'.join(issues))
    cave_preview(result)
    return result


def source_layout(layout, doc):
    if __import__('studio_cave_source').independent(doc):
        return __import__('studio_cave_source').geometry(layout, doc)
    oldw, oldh = layout['width'], layout['height']
    w, h = doc['width'], doc['height']
    props = doc.get('props', ['-' * w] * h)
    blocks = []
    for y, row in enumerate(doc['terrain']):
        for x, cell in enumerate(row):
            old = layout['blocks'][y * oldw + x] if x < oldw and y < oldh else 0x3000
            blocked = cell not in set(FLOORS) | {'L'} or props[y][x] != '-'
            blocks.append((old & ~0xC00) | (0xC00 if blocked else 0))
    for x, y, b in __import__('studio_cave_mounts').blocks(doc):
        blocks[y * w + x] = b
    return dict(layout, width=w, height=h, blocks=blocks, custom_tilesets=doc.get('custom_tilesets', []))


def diagnostics(doc, *, fixed=False):
    del fixed
    errors = []
    if doc.get('kind') == 'cave':
        rows = doc['terrain']
        props = doc.get('props', ['-' * doc['width']] * doc['height'])
        for y, row in enumerate(doc['upper']):
            for x, c in enumerate(row):
                if c == '1' and rows[y // 2][x // 2] != '#':
                    errors.append(f'上层岩台 ({x},{y}) 下方不是岩层')
                    break
            if len(errors) > 4:
                break
        for y, row in enumerate(props):
            for x, c in enumerate(row):
                if c != '-' and rows[y][x] not in FLOORS:
                    errors.append(f'道具 ({x},{y}) 需要普通地面')
    return list(dict.fromkeys(errors))


def png_url(im):
    buf = io.BytesIO()
    im.save(buf, format='PNG')
    return 'data:image/png;base64,' + base64.b64encode(buf.getvalue()).decode()


def render_metatiles(ts, blocks, over=False):
    result = Image.new('RGBA', (len(blocks[0]) * 16, len(blocks) * 16))
    for y, row in enumerate(blocks):
        for x, mt in enumerate(row):
            mt &= 1023
            entries = ts.extra[mt - 640] if mt >= 640 else struct.unpack_from('<8H', ts.primary, mt * 16)
            attr = ts.attrs[mt - 640] if mt >= 640 else struct.unpack_from('<I', ts.attributes, mt * 4)[0]
            if over and (attr >> 29) & 3 == 1:
                continue
            for q, e in enumerate(entries):
                if over and q < 4:
                    continue
                pixels = ts.tile_pixels(e)
                bank = e >> 12
                for py in range(8):
                    for px in range(8):
                        ink = pixels[py * 8 + px]
                        if ink:
                            off = (bank * 16 + ink) * 4
                            result.putpixel((x * 16 + q % 2 * 8 + px, y * 16 + (q % 4) // 2 * 8 + py), tuple(ts.pal[off:off + 4]))
    return result


def new_cave_document(map_id, width, height):
    if any(type(n) is not int or not 1 <= n <= 255 for n in (width, height)) or width * height > 16384:
        raise ValueError('洞穴宽高需要 1–255，最多 16384 格')
    doc = dict(
        version=1, id=map_id, kind='cave', width=width, height=height,
        terrain=['.' * width for _ in range(height)],
        upper=['0' * (width * 2) for _ in range(height * 2)],
        props=['-' * width for _ in range(height)],
        corner_mode='native',
    )
    return validate(doc)


def _compile_collision_cave(doc, ts=None):
    validate(doc)
    ts = Tileset() if ts is None else ts
    cells = cave_cells(doc)
    props = doc.get('props', ['-' * doc['width']] * doc['height'])
    try:
        art = cave_materials(ts, cells, doc['upper'], doc['corner_mode'], props)
    except AssertionError as e:
        raise ValueError(str(e)) from e
    blocks = []
    for y, row in enumerate(cells):
        blocks.append([
            (art['ladder'] if c == 'LADDER' else art['blocks'][y][x])
            | (0xC00 if c not in GROUND_NAMES | {'LADDER'} or props[y][x] != '-' else 0)
            for x, c in enumerate(row)
        ])
    return ts, art, blocks


def compile_cave_assets(doc):
    problems = diagnostics(validate(doc))
    if problems:
        raise ValueError('；'.join(problems))
    ts, art, blocks = compile_cave(doc)
    return dict(
        width=doc['width'], height=doc['height'], border_fill=art['void'] | 0xC00,
        files={
            'map.bin': b''.join(struct.pack('<H', v) for row in blocks for v in row),
            'tiles.bin': bytes(ts.tiles),
            'palettes.bin': bytes(ts.pal),
            'metatiles_primary.bin': bytes(ts.primary),
            'attributes_primary.bin': bytes(ts.attributes),
            'metatiles_secondary.bin': b''.join(struct.pack('<8H', *row) for row in ts.extra),
            'attributes_secondary.bin': b''.join(struct.pack('<I', v) for v in ts.attrs),
        },
    )


def _compile_source_cave(doc, *, fixed=False):
    del fixed
    validate_cave(doc)
    ts = Tileset()
    try:
        art = cave_materials(ts, cave_cells(doc), doc['upper'], doc['corner_mode'], doc.get('props'))
    except AssertionError as e:
        raise ValueError(str(e)) from e
    blocks = art['blocks']
    for y, row in enumerate(doc['terrain']):
        for x, c in enumerate(row):
            if c == 'L':
                blocks[y][x] = art['ladder']
    from studio_cave_border import compile_pattern
    border = compile_pattern(ts, doc.get('border'))
    return ts, art, border


def cave_preview(doc, *, fixed=False):
    del fixed
    ts, art, border = compile_cave(doc, fixed=False)
    blocks = art['blocks']
    issues = diagnostics(doc)
    import studio_map_palettes, studio_cave_mounts
    native_palettes = studio_map_palettes.catalog(studio_cave_mounts.ts_info(ts))
    ts.pal[:] = studio_map_palettes.raw(studio_map_palettes.info(studio_cave_mounts.ts_info(ts), {'palette_overrides': doc.get('palette_overrides', {})}))
    im = render_metatiles(ts, blocks)
    border_image = png_url(render_metatiles(ts, [[v & 1023 for v in row] for row in border])) if border else None
    im, custom = __import__('studio_cave_mounts').render(ts, doc, im)
    visible = [list(row) for row in blocks]
    for c in (custom or {}).get('source_overlays', []):
        visible[c['y']][c['x']] = c['block'] & 1023
    foreground_image = png_url(render_metatiles(ts, visible, over=True))
    _, removed = resolve_upper(cave_cells(doc), doc['upper']) if doc['corner_mode'] == 'native' else (None, [])
    return dict(
        image=png_url(im), native_palettes=native_palettes, foreground_image=foreground_image,
        custom=custom, border_image=border_image, width=im.width, height=im.height, errors=issues,
        warnings=[f'{len(removed)} 个上层网格未对齐完整 16px 岩壁组件，或缺少退台空间；预览/导出已略去，可点击修整确认。'] if removed else [],
        adjusted=removed, tiles=len(ts.tiles) // 64, metatiles=len(ts.extra), anchors=[],
    )


def preview(doc):
    validate(doc)
    return cave_preview(doc)


def lab_cells(shape):
    if shape not in LAB_SHAPES:
        raise ValueError('未知转角样板')
    points = set()
    for y in range(10):
        for x in range(10):
            if shape == 'elbow':
                solid = 1 <= x < 9 and 1 <= y < 9 and (x < 5 or y < 5)
            elif shape == 'tee':
                solid = 1 <= x < 9 and 1 <= y < 4 or 3 <= x < 7 and 3 <= y < 9
            elif shape == 'steps':
                solid = 1 <= y < 9 and 1 <= x < min(9, 3 + y)
            elif shape == 'diagonal':
                solid = 1 <= x < 5 and 1 <= y < 5 or 5 <= x < 9 and 5 <= y < 9
            elif shape == 'hole':
                solid = 1 <= x < 9 and 1 <= y < 9 and not (4 <= x < 6 and 4 <= y < 6)
            elif shape == 'edge':
                solid = x < 7 and y < 8 and (x < 3 or y < 4)
            else:
                solid = 1 <= x < 9 and y == 3 or x == 5 and 1 <= y < 9
            if solid:
                points.add((x, y))
    return [['ROCK' if (x, y) in points else 'FLOOR' for x in range(10)] for y in range(10)]


def corner_lab(doc, shape='elbow'):
    validate(doc)
    board = Image.new('RGBA', (320, 704), (20, 27, 31, 255))
    draw = ImageDraw.Draw(board)
    cells = lab_cells(shape)
    for turn in range(4):
        if turn:
            cells = [list(row) for row in zip(*cells[::-1])]
        for col, mask in enumerate((['0' * 20] * 20, None)):
            ts = Tileset()
            art = cave_materials(ts, cells, mask, doc['corner_mode'])
            board.alpha_composite(render_metatiles(ts, art['blocks']), (col * 160, turn * 176 + 16))
            draw.text((col * 160 + 4, turn * 176 + 3), f"{turn * 90} DEG | {'BASE' if col == 0 else 'BASE + UPPER'}", fill='white')
    return dict(image=png_url(board), width=board.width, height=board.height, errors=diagnostics(doc))


@functools.lru_cache(maxsize=2)
def _material_catalog_cached(independent):
    result = []
    for key, (label, _) in FLOORS.items():
        ts = Tileset()
        art = cave_materials(ts, [[CELL_NAMES[key]]])
        result.append(dict(value=key, label=label, group='地面', image=png_url(render_metatiles(ts, art['blocks']))))
    for key, (label, _) in PROPS.items():
        ts = Tileset()
        art = cave_materials(ts, [['FLOOR']], props=[key])
        result.append(dict(value='prop:' + key, label=label, group='岩石道具', image=png_url(render_metatiles(ts, art['blocks']))))
    for key, label in [('#', '基层岩台'), ('upper', '上层岩台')]:
        cells = [['ROCK' if 1 <= x < 8 and 1 <= y < 8 else 'FLOOR' for x in range(9)] for y in range(9)]
        ts = Tileset()
        mask = None if key == 'upper' else ['0' * 18] * 18
        art = cave_materials(ts, cells, mask, 'native')
        result.append(dict(value=key, label=label, group='岩层', image=png_url(render_metatiles(ts, art['blocks']))))
    if independent:
        ts = Tileset()
        art = cave_materials(ts, [['LADDER']])
        result.append(dict(value='L', label='洞穴梯子', group='出入口', image=png_url(render_metatiles(ts, [[art['ladder']]]))))
    return result


def material_catalog(*, independent=True):
    return copy.deepcopy(_material_catalog_cached(bool(independent)))


def compile_cave(doc, ts=None, *, fixed=None):
    if fixed is not None:
        if ts is not None:
            raise ValueError('Source cave export owns its tileset')
        return _compile_source_cave(doc, fixed=fixed)
    return _compile_collision_cave(doc, ts)
