"""Read-only previews decoded from the exact assets embedded by the game."""
import base64
import io
import json
import re
import studio_assets
from PIL import Image, ImageOps


def png(image):
    out = io.BytesIO()
    image.save(out, format='PNG')
    return 'data:image/png;base64,' + base64.b64encode(out.getvalue()).decode()


def read(root, name):
    path = root / 'assets' / name
    return json.loads(path.read_text()) if path.exists() else {}


def rgba(root, name, width, height, offset=0):
    path = root / 'assets' / name
    if not path.exists():
        return None
    with path.open('rb') as f:
        f.seek(offset)
        data = f.read(width * height * 4)
    return Image.frombytes('RGBA', (width, height), data) if len(data) == width * height * 4 else None


def card(image, label, source):
    return dict(image=png(image), label=label, source='assets/' + source,
                width=image.width, height=image.height)

def registered_card(root,kind,target,label,frame=0):
    match=studio_assets.registered_resources(root).get((kind,target))
    if not match:return None
    bundle,sprite=match
    colors=[tuple(int(c[i:i+2],16) for i in (1,3,5))+(0 if n==0 else 255,) for n,c in enumerate(bundle['palette'])]
    image=Image.new('RGBA',(sprite['width'],sprite['height']))
    image.putdata([colors[i] for i in sprite['frames'][min(frame,len(sprite['frames'])-1)]])
    return card(image,label,'editor/tilesets.json#'+bundle['id']+'/'+sprite['id'])


def species_cards(root, name):
    result = []
    source=read(root,'editor/species.json').get('species',{}).get(name,{}).get('graphics_source',name)
    for asset, label in [('battle_fronts', '正面'), ('battle_backs', '背面')]:
        custom=registered_card(root,asset[:-1],name,label)
        if custom:result.append(custom);continue
        index = read(root, asset + '.json')
        if source.lower() in index:
            image = rgba(root, asset + '.bin', 64, 64, index[source.lower()])
            if image: result.append(card(image, label, asset + '.bin'))
    species = read(root, 'pokedex.json').get('species', [])
    for i, row in enumerate(species):
        if row['name'] == source:
            custom=registered_card(root,'species_icon',name,'菜单图标')
            if custom:result.append(custom)
            else:
                image = rgba(root, 'pokemon_icons.bin', 32, 32, i * 8192)
                if image: result.append(card(image, '菜单图标', 'pokemon_icons.bin'))
            break
    footprint = read(root, 'dex_footprints.json').get(source)
    if footprint:
        image = Image.new('RGBA', (16, 16))
        for y in range(16):
            for x in range(16):
                if footprint[y * 2 + x // 8] & (128 >> (x % 8)):
                    image.putpixel((x, y), (52, 65, 70, 255))
        result.append(card(image, '图鉴足迹', 'dex_footprints.json'))
    return result


def npc_sprites(root, events, assets=None):
    registry = root / 'crates/firered-data/src/sprites_gen.rs'
    if not registry.exists(): return []
    sheets = {m[0]: (int(m[1]), int(m[2])) for m in re.findall(
        r'name: "([^"]+)",\s*width: (\d+),\s*height: (\d+)', registry.read_text())}
    sizes = read(root, 'object_graphics_sizes.json')
    custom = {key.removeprefix('OBJ_EVENT_GFX_').lower():value for key,value in studio_assets.registered_sprites(root,assets).items()}
    result = []
    for event in events.get('objects', []):
        name = event.get('graphics_id', '').removeprefix('OBJ_EVENT_GFX_').lower()
        item = dict(x=event['x'], y=event['y'], label=event.get('graphics_id', name),
                    local_id=event.get('local_id'), conditional=event.get('flag') not in (None,0,'','0','0x0'))
        if name not in sheets and name not in custom:
            result.append(dict(item, missing=True)); continue
        source='sprites/' + name + '.bin'
        if name in custom:
            bundle,sprite=custom[name];w,h=sprite['width']*len(sprite['frames']),sprite['height']
            sheet=Image.new('RGBA',(w,h));colors=[tuple(int(c[i:i+2],16) for i in (1,3,5))+(0 if n==0 else 255,) for n,c in enumerate(bundle['palette'])]
            for frame,pixels in enumerate(sprite['frames']):
                for i,index in enumerate(pixels):sheet.putpixel((frame*sprite['width']+i%sprite['width'],i//sprite['width']),colors[index])
            source='editor/tilesets.json#'+bundle['id']+'/'+sprite['id']
        else:
            w, h = sheets[name]
            sheet = rgba(root, 'sprites/' + name + '.bin', w, h)
        if sheet is None:
            result.append(dict(item, missing=True)); continue
        movement = event.get('movement_type', '')
        direction = movement.removeprefix('MOVEMENT_TYPE_')
        if direction == 'FACE_UP_AND_DOWN': direction = 'DOWN'
        elif direction == 'FACE_RIGHT_AND_LEFT': direction = 'LEFT'
        else:
            for prefix in ('FACE_', 'WANDER_', 'WALK_BACK_AND_FORTH_'):
                if direction.startswith(prefix): direction = direction.removeprefix(prefix).split('_')[0]; break
        frame = 1 if direction == 'UP' else 2 if direction in ('LEFT', 'RIGHT') else 0
        frame_width,frame_height = (sprite['width'],sprite['height']) if name in custom else sizes.get(name,[16,min(h,32)])
        if frame >= w // frame_width or name == 'deoxys_n' and name not in custom: frame = 0
        image = sheet.crop((frame * frame_width, 0, (frame + 1) * frame_width, frame_height))
        if direction == 'RIGHT': image = ImageOps.mirror(image)
        result.append(dict(item, **card(image, item.pop('label'), source)))
    return result


def move_cards(root, name):
    animations = read(root, 'move_anims.json')
    entry = animations.get('moves', {}).get(name, {}).get('entry')
    labels = animations.get('labels', {})
    order = animations.get('label_order', [])
    pending, seen, templates = [entry], set(), set()
    while pending:
        label = pending.pop()
        if label in seen or label not in labels: continue
        seen.add(label)
        commands = labels[label]
        for command in commands:
            if command[0] == 'createsprite': templates.add(command[1])
            pending.extend(v for v in command[1:] if isinstance(v, str) and v in labels)
        if commands and commands[-1][0] not in ('end', 'return', 'goto') and label in order:
            i = order.index(label)
            if i + 1 < len(order): pending.append(order[i + 1])
    index = read(root, 'move_anim_sprites.json')
    path = root / 'assets/move_anim_gfx.bin'
    raw = path.read_bytes() if path.exists() else b''
    result = []
    for name in sorted(templates):
        template = index.get('templates', {}).get(name)
        if not template: continue
        tag = index.get('tags', {}).get(template['tag'])
        if not tag: continue
        w, h = template['w'], template['h']
        frames = template.get('variants', [[]])[0]
        frame = frames[0] if frames else dict(off=0)
        image = Image.new('RGBA', (w, h))
        for y in range(h):
            for x in range(w):
                off = tag['off'] + (frame['off'] + y // 8 * (w // 8) + x // 8) * 64 + y % 8 * 8 + x % 8
                if tag['off'] <= off < min(len(raw), tag['off'] + tag['tiles'] * 64):
                    ink = raw[off]
                    if ink: image.putpixel((x, y), tuple(tag['pal'][ink]) + (255,))
        if frame.get('hf'): image = ImageOps.mirror(image)
        if frame.get('vf'): image = ImageOps.flip(image)
        result.append(card(image, name, 'move_anim_gfx.bin · ' + template['tag']))
    return result


def record_resources(root, table, key, value):
    result, note, sounds = [], '', []
    if table in ('species', 'dex'):
        name = value['name'] if table == 'species' else key
        result = species_cards(root, name)
        cry_name=read(root,'editor/species.json').get('species',{}).get(name,{}).get('cry_source',name)
        cry = root / 'assets/cries' / (cry_name + '.wav')
        if cry.is_file():
            sounds.append(dict(label='叫声 · ' + name, source='assets/cries/' + cry_name + '.wav',
                               audio='data:audio/wav;base64,' + base64.b64encode(cry.read_bytes()).decode()))
    elif table == 'items':
        custom=registered_card(root,'item_icon',value['name'],value.get('display',value['name']))
        if custom:result.append(custom)
        index = read(root, 'item_icons.json')
        name = index.get('items', {}).get(value.get('icon_source',value['name']))
        entry = index.get('icons', {}).get(name)
        if entry and not custom:
            raw = (root / 'assets/item_icons.bin').read_bytes()
            image = Image.new('RGBA', (24, 24))
            for y in range(24):
                for x in range(24):
                    b = raw[entry['tiles'] + (y // 8 * 3 + x // 8) * 32 + y % 8 * 4 + x % 8 // 2]
                    ink = b >> 4 if x % 2 == 0 else b & 15
                    if ink:
                        off = entry['pal'] + ink * 4
                        image.putpixel((x, y), tuple(raw[off:off + 4]))
            result.append(card(image, value.get('display', name), 'item_icons.bin · ' + name))
    elif table == 'moves':
        result = move_cards(root, value['name'])
        note = '实际动画脚本引用的精灵首帧；位移、混色、背景与音效请在试玩中查看。'
        if not result: note = '此招式没有可独立展示的精灵模板；可能使用背景或程序特效，请在试玩中查看。'
    elif table == 'trainers':
        custom=registered_card(root,'trainer_pic',value.get('pic',''),'训练师立绘')
        if custom:result.append(custom)
        name = value.get('pic', '').removeprefix('TRAINER_PIC_').lower()
        image = rgba(root, 'trainer_pics/' + name + '_front_pic.bin', 64, 64)
        if image and not custom: result.append(card(image, '训练师立绘', 'trainer_pics/' + name + '_front_pic.bin'))
        for mon in value.get('party', []):
            cards = species_cards(root, mon['species'])
            if cards: result.append(dict(cards[0], label=mon['species']))
    elif table == 'encounters':
        names = set()
        def collect(node):
            if isinstance(node, dict):
                if isinstance(node.get('species'), str): names.add(node['species'])
                for child in node.values(): collect(child)
            elif isinstance(node, list):
                for child in node: collect(child)
        collect(value)
        for name in sorted(names):
            cards = species_cards(root, name)
            if cards: result.append(dict(cards[0], label=name))
    elif table == 'events':
        result = [s for s in npc_sprites(root, value) if not s.get('missing')]
        note = 'NPC 初始位置与朝向；包含受剧情旗标控制的对象。'
    if not result and table in ('species', 'dex', 'items', 'trainers'):
        note = '此记录没有对应的已导出图片资源。'
    return dict(cards=result, note=note, sounds=sounds)
