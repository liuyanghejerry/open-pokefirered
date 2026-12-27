"""Read-only previews decoded from the exact assets embedded by the game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import io
import json
import re
import studio_assets
from PIL import Image, ImageOps
import studio_ow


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
        elif name=='UNOWN':
            file='unown_fronts.bin' if asset=='battle_fronts' else 'unown_backs.bin';image=rgba(root,file,64,64)
            if image:result.append(card(image,label,file))
    species = read(root, 'pokedex.json').get('species', [])
    for i, row in enumerate(species):
        if row['name'] == source:
            custom=registered_card(root,'species_icon',name,'菜单图标')
            if custom:result.append(custom)
            else:
                file='unown_icons.bin' if source=='UNOWN' else 'pokemon_icons.bin'
                image = rgba(root,file,32,32,0 if source=='UNOWN' else i*8192)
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


def npc_sprites(root, events, bundles=(), active_names=None, *, assets=None):
    registry = root / 'crates/firered-data/src/sprites_gen.rs'
    if not registry.exists(): return []
    sheets = {m[0]: (int(m[1]), int(m[2])) for m in re.findall(
        r'name: "([^"]+)",\s*width: (\d+),\s*height: (\d+)', registry.read_text())}
    if assets is not None:bundles=assets
    if isinstance(bundles,dict):bundles=bundles.get('tilesets',[])
    sizes = read(root, 'object_graphics_sizes.json')
    custom=studio_ow.sheets(root,bundles)
    if active_names is not None:custom={k:v for k,v in custom.items() if k in active_names}
    result = []
    for event in events.get('objects', []):
        name = event.get('graphics_id', '').removeprefix('OBJ_EVENT_GFX_').lower()
        item = dict(x=event['x'], y=event['y'], label=custom[name]['label'] if name in custom else event.get('graphics_id', name),
                    local_id=event.get('local_id'),graphics_id=event.get('graphics_id'), conditional=event.get('flag') not in (None,'',0,'0'))
        if name not in sheets and name not in custom:
            result.append(dict(item, missing=True)); continue
        if name in custom:
            art=custom[name];w,h=art['width'],art['height'];sheet=Image.frombytes('RGBA',(w,h),art['raw'])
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
            for prefix in ('FACE_', 'WANDER_', 'WALK_BACK_AND_FORTH_', 'WALK_SEQUENCE_', 'WALK_'):
                if direction.startswith(prefix): direction = direction.removeprefix(prefix).split('_')[0]; break
        frame = 1 if direction == 'UP' else 2 if direction in ('LEFT', 'RIGHT') else 0
        fw=custom[name]['frame_width'] if name in custom else sizes.get(name,[16,min(h,32)])[0]
        fh=h if name in custom else sizes.get(name,[16,min(h,32)])[1]
        if frame >= w // fw: frame = 0
        image = sheet.crop((frame * fw, 0, frame * fw + fw, fh))
        if direction == 'RIGHT' and not (name in custom and w == fw): image = ImageOps.mirror(image)
        result.append(dict(item,frame=frame, **card(image, item.pop('label'), ('editor/tilesets.json · '+custom[name]['label']) if name in custom else 'sprites/' + name + '.bin')))
    return result


def move_cards(root, name):
    animations = read(root, 'move_anims.json')
    entry = animations.get('studio_sources', {}).get(name, animations.get('moves', {}).get(name, {})).get('entry')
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


def record_resources(root, table, key, value, overrides=None, _view=None):
    from studio_resource_view import ResourceView
    view=_view or ResourceView(root,overrides)
    result, note, sounds = [], '', []
    if table in ('species', 'dex'):
        name = value['name'] if table == 'species' else key
        result = species_cards(root, name)
        if not result and table=='species' and value.get('template_species'):
            result=species_cards(root,value['template_species'])
            note='草稿图片沿用种族模板；保存后会建立新种族的资源索引。'

        species_value=value if table=='species' else view.row('species',name) or {}
        for field,label in [('front_sprite','正面'),('back_sprite','背面'),('icon_sprite','菜单图标'),('footprint_sprite','图鉴足迹')]:
            binding=species_value.get(field);sprite=view.art('species',binding)
            if binding:result=[c for c in result if c['label']!=label]
            if sprite:
                image=Image.frombytes('RGBA',(sprite['size'],sprite['size']),sprite['frames'][0])
                if field=='footprint_sprite':
                    mask=image.getchannel('A');image=Image.new('RGBA',image.size,(52,65,70,255));image.putalpha(mask)
                result.append(view.decorate(card(image,label,'editor/tilesets.json'),'species',name,binding))
            elif binding:note='未找到绑定的像素素材：'+binding
        result.sort(key=lambda c:{'正面':0,'背面':1,'菜单图标':2,'图鉴足迹':3}.get(c['label'],4))
        for entry in result:entry.setdefault('record_target',dict(table='species',id=name))
        if name=='UNOWN':note=(note+' ' if note else '')+'默认预览为 A 形态；自定义图片绑定覆盖所有文字形态。'
        cry_name=species_value.get('cry') or read(root,'editor/species.json').get('species',{}).get(name,{}).get('cry_source',name)
        cry = root / 'assets/cries' / (cry_name + '.wav')
        import studio_audio
        imported=next((r for r in studio_audio.catalog(root,'sfx') if r['id']==cry_name and r['source'].startswith('assets/editor/audio/')),None) if cry_name.startswith('SE_STUDIO_') else None
        if imported:sounds.append({**imported,'label':'叫声 · '+cry_name})
        elif cry.is_file():
            sounds.append(dict(label='叫声 · ' + cry_name, source='assets/cries/' + cry_name + '.wav',
                               audio='data:audio/wav;base64,' + base64.b64encode(cry.read_bytes()).decode()))
    elif table == 'prizes':
        for name in value.get('mons',{}):
            species=view.row('species',name)
            cards=record_resources(root,'species',name,species,_view=view)['cards'] if species else []
            if cards:result.append({**next((c for c in cards if c['label']=='正面'),cards[0]),'label':name})
        for name in [*value.get('tms',{}),*value.get('items',{})]:
            item=view.row('items',name)
            if item:result.extend(record_resources(root,'items',name,item,_view=view)['cards'])
    elif table == 'trades':
        for field,label in (('requested_species','交出'),('species','收到')):
            species=view.row('species',value[field])
            cards=record_resources(root,'species',value[field],species,_view=view)['cards'] if species else []
            if cards:
                front=next((c for c in cards if c['label']=='正面'),cards[0]);result.append({**front,'label':label+' · '+value[field]})
    elif table == 'items':
        custom=registered_card(root,'item_icon',value['name'],value.get('display',value['name']))
        if custom:result.append(custom)
        index = read(root, 'item_icons.json')
        registered=custom
        name = value.get('icon',index.get('items', {}).get(value.get('icon_source',value['name'])))
        custom=view.art('items',name)
        if custom:result.append(view.decorate(card(Image.frombytes('RGBA',(24,24),custom['frames'][0]),value.get('display',name),'editor/tilesets.json · '+custom['label']),'items',value['name'],name))
        entry = index.get('icons', {}).get(name) if not str(name).startswith('studio_') else None
        if entry and not registered and not custom:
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
        result = move_cards(root, value.get('animation',value['name']))
        note = '实际动画脚本引用的精灵首帧；位移、混色、背景与音效请在试玩中查看。'
        if not result: note = '此招式没有可独立展示的精灵模板；可能使用背景或程序特效，请在试玩中查看。'
    elif table == 'trainers':
        registered=registered_card(root,'trainer_pic',value.get('pic',''),'训练师立绘')
        if registered:result.append(registered)
        else:
            if value.get('double_battle') and len(value.get('party',[]))<2:note='此原作记录标记为双打，但队伍不足两只。可编辑立绘和奖励；用于新战斗前请补齐队伍。'
            name = value.get('pic', '').removeprefix('TRAINER_PIC_').lower()
            custom=view.art('trainers',value.get('pic'))
            image = Image.frombytes('RGBA',(64,64),custom['frames'][0]) if custom else rgba(root, 'trainer_pics/' + name + '_front_pic.bin', 64, 64)
            if image: result.append(view.decorate(card(image, '训练师立绘', ('editor/tilesets.json · '+custom['label']) if custom else 'trainer_pics/' + name + '_front_pic.bin'),'trainers',value['id'],value.get('pic')))
        for mon in value.get('party', []):
            species=view.row('species',mon['species'])
            cards=record_resources(root,'species',mon['species'],species,_view=view)['cards'] if species else []
            front=next((c for c in cards if c['label']=='正面'),None)
            if front:result.append(dict(front,label=mon['species']))
            held=mon.get('held_item','NONE');item=view.row('items',held) if held!='NONE' else None
            if item:result.extend(dict(c,label='携带 · '+held) for c in record_resources(root,'items',held,item,_view=view)['cards'])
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
            species=view.row('species',name)
            cards=record_resources(root,'species',name,species,_view=view)['cards'] if species else []
            front=next((c for c in cards if c['label']=='正面'),None)
            if front:result.append(dict(front,label=name))
    elif table == 'events':
        bundles=view.bundles()
        result = [s for s in npc_sprites(root, value,bundles,set(view.targets)) if not s.get('missing')]
        for entry in result:
            binding=entry.get('graphics_id','').removeprefix('OBJ_EVENT_GFX_').lower()
            if binding in view.targets:
                if view.check:view.check('assets',view.targets[binding]['id'])
                entry['edit_target']={**view.targets[binding],'frame':entry.get('frame',0)}
        for event in value.get('bg_events',[]):
            if event.get('type')=='hidden_item':
                name=event.get('item','').removeprefix('ITEM_')
                item=view.row('items',name)
                if item:
                    result.extend(dict(c,label=f"隐藏道具 ({event['x']}, {event['y']}) · {c['label']} ×{event.get('quantity',1)}") for c in record_resources(root,'items',name,item,_view=view)['cards'])
        note = 'NPC 初始位置与朝向，以及隐藏道具资源；隐藏道具图标仅用于编辑预览。'
    if table=='items':
        for entry in result:entry.setdefault('record_target',dict(table='items',id=value['name']))
    if not result and table in ('species', 'dex', 'items', 'trainers'):
        note = '此记录没有对应的已导出图片资源。'
    return dict(cards=result, note=note, sounds=sounds)
