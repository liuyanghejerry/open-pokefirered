"""Validated editor pictures for Codex image input, never file/URL reads."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import binascii
import copy
import hashlib
import io
import math
from PIL import Image


def timeline(visual):
    total, frames, selected = visual['total_frames'], visual['frames'], visual['selected']
    if type(total) is not int or not 0 <= total <= 2000 or type(visual['terminated']) is not bool:
        raise ValueError('动画附图总帧数无效')
    if not isinstance(frames, list) or not 1 <= len(frames) <= 6 or any(type(n) is not int or not 0 <= n <= total for n in frames) or frames != sorted(set(frames)) or type(selected) is not int or selected not in frames:
        raise ValueError('动画附图帧编号无效')
    return (720, math.ceil(len(frames) / 3) * 180)


def animation(visual):
    size = timeline(visual)
    scene = visual['scene']
    if not isinstance(scene, dict) or set(scene) not in ({'doubles', 'attacker', 'target', 'turn'},{'doubles','attacker','target','turn','species','levels'}) or type(scene['doubles']) is not bool or any(type(scene[k]) is not int for k in ('attacker', 'target', 'turn')) or not all(0 <= scene[k] < (4 if scene['doubles'] else 2) for k in ('attacker', 'target')) or scene['turn'] not in (0, 1):
        raise ValueError('动画附图场景无效')
    if 'species' in scene:
        import studio_species
        if not isinstance(scene['species'],list) or len(scene['species'])!=4 or not isinstance(scene['levels'],list) or len(scene['levels'])!=4 or any(type(n)is not int or not 1<=n<=100 for n in scene['levels']):raise ValueError('动画附图队伍无效')
        for name in scene['species']:
            studio_species.identifier(name)
            if name=='NONE':raise ValueError('动画附图队伍无效')
    return size, {}


def field_animation(visual):
    import studio_field_animation
    size = timeline(visual)
    studio_field_animation.identity(visual['id'])
    studio_field_animation.validate(None, visual['value'])
    scene = visual['scene']
    if not isinstance(scene, dict) or set(scene) != {'indoor', 'species'} or type(scene['indoor']) is not bool:
        raise ValueError('秘传技附图场景无效')
    import studio_species
    studio_species.identifier(scene['species'])
    if scene['species']=='NONE':raise ValueError('秘传技附图场景无效')
    return size, {'scope': 'Native show-mon render/tick with draft settings and pixel bindings in a fixed outdoor/indoor scene; not arbitrary story or destination playback. No cry/audio preview.'}


def credits_picture(visual):
    commands=visual['value'].get('commands');index=visual['index'];tick=visual['tick']
    if visual['id']!='overview' or not isinstance(commands,list) or not 1<=len(commands)<=512 or type(index)is not int or not 0<=index<len(commands) or not isinstance(commands[index],dict) or commands[index].get('kind') not in ('map','staff','mon','closing','wait','legacy') or type(tick)is not int or not 0<=tick<=36000 or type(visual['female'])is not bool:raise ValueError('片尾附图分镜或帧参数无效')
    return (240,160),{'scope':'Static editor credits composition using current timeline/map/page/art drafts; no NPC scripts or autonomous game playback.'}


def map_picture(visual):
    value, rect = visual['value'], visual['rect']
    if not isinstance(rect, dict) or set(rect) != {'x', 'y', 'width', 'height'} or any(type(n) is not int for n in rect.values()):
        raise ValueError('地图附图裁取坐标无效')
    x, y, w, h = (rect[k] for k in ('x', 'y', 'width', 'height'))
    mw, mh = value.get('width'), value.get('height')
    if type(mw) is not int or type(mh) is not int or not 1 <= w <= 64 or not 1 <= h <= 64 or x < 0 or y < 0 or x + w > mw or y + h > mh:
        raise ValueError('地图附图裁取范围超出当前地图')
    return (w * 16, h * 16), {'scope': 'Static current map draft and event sprites; crop origin uses map tile coordinates. No editor grid or collision overlay. Not a runtime screenshot.'}


def pixel_picture(visual):
    value, kind, key, frame, scale = (visual[k] for k in ('value', 'item_kind', 'item_id', 'frame', 'scale'))
    if kind not in ('tiles', 'metatiles', 'prefabs', 'sprites') or not isinstance(key, str) or type(frame) is not int or type(scale) is not int or not 1 <= scale <= 8:
        raise ValueError('像素附图选取参数无效')
    item = next((i for i in value.get(kind, []) if isinstance(i, dict) and i.get('id') == key), None)
    if item is None:
        raise ValueError('像素附图素材不存在于当前草稿')
    if kind == 'tiles':
        import studio_tile_animation
        studio_tile_animation.validate_tile(item)
        if not 0<=frame<len(item.get('frames',[item.get('pixels')])):raise ValueError('像素附图 tile 帧超出范围')
        w,h=8,8
    elif kind == 'sprites':
        if not 0 <= frame < len(item.get('frames', [])):
            raise ValueError('像素附图精灵帧超出范围')
        w, h = item.get('width'), item.get('height')
    else:
        if frame != 0:
            raise ValueError('图块与预制件附图只有一帧')
        if kind == 'prefabs' and any(type(item.get(k)) is not int for k in ('width', 'height')):
            raise ValueError('像素附图预制件尺寸无效')
        w, h = (8, 8) if kind == 'tiles' else (16, 16) if kind == 'metatiles' else (item.get('width', 0) * 16, item.get('height', 0) * 16)
    if type(w) is not int or type(h) is not int or not 1 <= w * scale <= 2048 or not 1 <= h * scale <= 2048:
        raise ValueError('像素附图尺寸无效')
    selection=visual.get('selection')
    if selection is not None:
        if kind not in ('tiles','sprites') or not isinstance(selection,dict) or set(selection)!={'x','y','w','h'} or any(type(n) is not int for n in selection.values()):
            raise ValueError('像素附图选区格式无效')
        if selection['x']<0 or selection['y']<0 or selection['w']<1 or selection['h']<1 or selection['x']+selection['w']>w or selection['y']+selection['h']>h:
            raise ValueError('像素附图选区超出当前帧')
    return (w * scale, h * scale), {'native_width': w, 'native_height': h, 'background': 'Checkerboard indicates transparency; it is not part of the authored pixels.'}


def region_picture(visual):
    value, viewport = visual['value'], visual['viewport']
    regions = value.get('regions')
    if not isinstance(regions, list):
        raise ValueError('区域附图缺少区域数据')
    region = next((r for r in regions if isinstance(r, dict) and r.get('id') == visual['region_id']), None)
    if region is None:
        raise ValueError('区域附图的当前区域不存在')
    if not isinstance(viewport, dict) or set(viewport) != {'x', 'y', 'z', 'width', 'height'} or any(type(viewport[k]) not in (int, float) or not math.isfinite(viewport[k]) for k in ('x', 'y', 'z')) or not .01 <= viewport['z'] <= 100 or any(type(viewport[k]) is not int or not 100 <= viewport[k] <= 2048 for k in ('width', 'height')):
        raise ValueError('区域附图视口无效')
    selected = visual['selected']
    if selected is not None and not isinstance(selected, str):
        raise ValueError('区域附图选中对象无效')
    if visual['kind'] == 'world':
        locations = region.get('locations', [])
        if not isinstance(locations, list) or selected is not None and not any(isinstance(l, dict) and l.get('id') == selected for l in locations):
            raise ValueError('地区大地图选中地点不存在')
        scope = 'Current player Town Map draft; 20x15 cells. Viewport includes location markers, editor grid and selected location outline. Not a runtime screenshot.'
    else:
        positions = region.get('positions', {})
        maps = visual['maps']
        if not isinstance(positions, dict) or selected is not None and selected not in positions:
            raise ValueError('区域附图选中地图不存在')
        if not isinstance(maps, list) or len(maps) > 128:
            raise ValueError('区域附图最多128张可见地图')
        seen = set()
        for node in maps:
            if not isinstance(node, dict) or set(node) != {'id', 'x', 'y', 'width', 'height'} or not isinstance(node['id'], str) or node['id'] in seen or node['id'] not in positions or not isinstance(positions[node['id']], dict) or any(type(node[k]) is not int for k in ('x', 'y', 'width', 'height')) or not all(1 <= node[k] <= 1024 for k in ('width', 'height')) or any(node[k] != positions[node['id']].get(k) for k in ('x', 'y')):
                raise ValueError('区域附图地图位置或尺寸无效')
            seen.add(node['id'])
            left, top = node['x'] * viewport['z'] + viewport['x'], node['y'] * viewport['z'] + viewport['y']
            if left >= viewport['width'] or top >= viewport['height'] or left + node['width'] * viewport['z'] <= 0 or top + node['height'] * viewport['z'] <= 0:
                raise ValueError('区域附图包含视口外地图')
        scope = 'Current region overview viewport, including pending map/event/pixel drafts and map labels; selected map connections/warps are editor overlays. Positions and map sizes use native map tile coordinates. Screen position = tile position * viewport.z + viewport x/y. Not runtime travel or collision proof.'
    return (viewport['width'], viewport['height']), {'scope': scope}


FORMATS = {
    'credits-timeline': ('credits-timeline', {'index','tick','female'}, credits_picture),
    'field-animation': ('field-animation', {'frames', 'selected', 'total_frames', 'terminated', 'scene'}, field_animation),
    'animation': ('move-animations', {'frames', 'selected', 'total_frames', 'terminated', 'scene'}, animation),
    'map': ('maps', {'rect'}, map_picture),
    'pixels': ('assets', {'item_kind', 'item_id', 'frame', 'scale'}, pixel_picture),
    'region': ('regions', {'region_id', 'selected', 'viewport', 'maps'}, region_picture),
    'world': ('world-maps', {'region_id', 'selected', 'viewport'}, region_picture),
}


def prepare(context, directory=None):
    """Return text-only context, temporary image paths and public receipts.

    Without a directory, validate synchronously before a job starts. Image data
    and the duplicate source value never enter model text or public receipts.
    """
    context = copy.deepcopy(context)
    pictures = context.pop('visuals', [])
    if not isinstance(pictures, list) or len(pictures) > 1:
        raise ValueError('一次最多附上一张当前编辑画面')
    paths, receipts = [], []
    for visual in pictures:
        if not isinstance(visual, dict) or not isinstance(visual.get('kind'), str) or visual['kind'] not in FORMATS:
            raise ValueError('附图类型无效')
        table, fields, validate = FORMATS[visual['kind']]
        expected={'kind', 'id', 'value', 'image'} | fields
        optional={'selection'} if visual['kind']=='pixels' else set()
        if set(visual) not in (expected,expected|optional):
            raise ValueError('附图字段不完整或格式无效')
        if context.get('table') != table or context.get('id') != visual['id'] or context.get('value') != visual['value'] or not isinstance(visual['value'], dict):
            raise ValueError('附图与当前内容草稿不一致，请重新附图')
        if visual['kind']=='pixels':
            for key,field in [('kind','item_kind'),('selected','item_id'),('frame','frame'),('selection','selection')]:
                if key in context and (context[key]!=visual.get(field) or key=='frame' and type(context[key]) is not int):
                    raise ValueError('像素附图与当前素材、帧或选区不一致，请重新附图')
        size, extra = validate(visual)
        image = visual['image']
        prefix = 'data:image/png;base64,'
        if not isinstance(image, str) or not image.startswith(prefix) or len(image) > 1_500_000:
            raise ValueError('附图必须是小于 1.5 MB 的 PNG 数据')
        try:
            raw = base64.b64decode(image[len(prefix):], validate=True)
            with Image.open(io.BytesIO(raw)) as source:
                if source.format != 'PNG' or source.size != size or getattr(source, 'n_frames', 1) != 1:
                    raise ValueError('附图尺寸或帧格式无效')
                normalized = io.BytesIO()
                source.convert('RGB').save(normalized, format='PNG')
        except (binascii.Error, OSError, SyntaxError, Image.DecompressionBombError) as error:
            raise ValueError('无法解码 PNG 附图') from error
        receipt = {k: copy.deepcopy(v) for k, v in visual.items() if k not in ('image', 'value')}
        receipt.update(extra, width=size[0], height=size[1], sha256=hashlib.sha256(normalized.getvalue()).hexdigest())
        receipts.append(receipt)
        if directory is not None:
            path = directory / 'editor-picture.png'
            path.write_bytes(normalized.getvalue())
            paths.append(path)
    if receipts:
        context['visuals'] = receipts
    return context, paths, receipts
