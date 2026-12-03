"""FireRed-specific content adapter for the local game editor.

Reads the same embedded assets as the runtime. No dependency on adjacent repos.
All writes use content revisions; file paths come from the adapter, not clients.
"""
import studio_move_animations
import studio_new_game
import studio_field_animation
import studio_easy_chat
import studio_shops
import studio_typechart
import studio_trainer_art
import studio_movements
import studio_tilesets
import studio_map_settings
import studio_record_removal
import studio_map_bindings
import studio_script_flow
import base64
import hashlib
import io
import json
import re
import struct
from pathlib import Path
from PIL import Image
import studio_trade_mail
import studio_menus
import studio_trades
import studio_resources
import studio_links
import studio_layouts
import studio_terrain
import studio_assets
import studio_dialogue
import studio_npcs
import studio_prizes
import studio_npc_removal
import studio_events
import studio_hidden_items
import studio_abilities
import studio_moves
import studio_encounters
import studio_growth
import studio_species
import studio_items
import studio_item_art
import studio_credits
import studio_credits_scenes
import studio_credits_timeline
import studio_heal_locations
import studio_ferry_ports
import studio_ferry_routes
import studio_ferry_menu
import copy

ROOT = Path(__file__).resolve().parents[1]
# Tables projected by the transactional content compiler. Advanced record
# editors have separate dependency projections and do not change this schema.
TRANSACTION_TABLES = {'species': ('宝可梦', 'pokedex.json', ['species']), 'moves': ('招式', 'pokedex.json', ['moves']), 'trainers': ('训练师', 'trainers.json', []), 'rematches': ('训练师再战', 'rematches.json', []), 'items': ('道具', 'items.json', []), 'dex': ('图鉴说明', 'pokedex_entries.json', []), 'encounters': ('野生遭遇', 'encounters.json', ['maps']), 'scripts': ('事件脚本', 'scripts/objects.json', ['scripts']), 'texts': ('对话文本', 'text/lines.json', ['lines']), 'movements': ('人物移动序列', 'movements.json', ['common']), 'map_movements': ('地图专用移动序列', 'movements.json', ['maps'])}
TABLES = {
    'field-animation': ('秘传技动画', 'editor/field-animation.json', ['settings']),
    'new-game': ('开局配置', 'editor/new-game.json', ['settings']),
    'easy-chat': ('简易聊天词库', 'editor/easy-chat.json', ['groups']),
    'species': ('宝可梦', 'pokedex.json', ['species']),
    'ferry-routes': ('渡轮航线', 'seagallop/routes.json', ['routes']),
    'ferry-menu': ('渡轮菜单文案', 'seagallop/destinations.json', []),
    'ferry-ports': ('渡轮港口', 'seagallop/ports.json', ['ports']),
    'heal-locations': ('治疗与重生点', 'heal_locations.json', ['locations']),
    'abilities': ('自定义特性', 'editor/abilities.json', ['abilities']),
    'ability-text': ('特性说明', 'summary/ability_text.json', []),
    'credits-timeline': ('片尾时间线', 'credits_timeline.json', []),
    'credits-scenes': ('片尾场景', 'credits_playback.json', []),
    'credits': ('职员表', 'credits.json', []),
    'menus': ('多选菜单', 'multichoice.json', ['lists']),
    'trade-mail': ('交换邮件', 'ingame_trade_mail.json', []),
    'trades': ('NPC 交换', 'ingame_trades.json', ['trades']),
    'typechart': ('属性相克', 'typechart.json', []),
    'move-animations': ('招式动画', 'move_anims.json', ['moves']),
    'moves': ('招式', 'pokedex.json', ['moves']),
    'trainers': ('训练师', 'trainers.json', []),
    'rematches': ('训练师再战', 'rematches.json', []),
    'items': ('道具', 'items.json', []),
    'prizes': ('游戏厅奖品', 'prizes.json', []),
    'dex': ('图鉴说明', 'pokedex_entries.json', []),
    'encounters': ('野生遭遇', 'encounters.json', ['maps']),
    'scripts': ('事件脚本', 'scripts/objects.json', ['scripts']),
    'map-settings': ('地图属性', 'editor/map-settings.json', ['maps']),
    'map-bindings': ('地图剧情绑定', 'scripts/map_scripts.json', ['maps']),
    'map-scripts': ('地图入场脚本', 'scripts/map_scripts.json', ['scripts']),
    'trigger-scripts': ('地图触发脚本', 'scripts/triggers.json', ['scripts']),
    'texts': ('对话文本', 'text/lines.json', ['lines']),
    'movements': ('人物移动序列', 'movements.json', ['common']),
    'map_movements': ('地图专用移动序列', 'movements.json', ['maps']),
}


def script_operand_metadata():
    import studio_script_operands
    return dict(references=studio_script_operands.metadata(),**studio_script_operands.catalog(__import__(__name__)))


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
    raw = path.read_bytes() if path.exists() or table!='map-settings' else b'{"version":1,"maps":{}}\n'
    doc = json.loads(raw)
    records = doc
    for part in parts:
        records = records[part]
    if table=='easy-chat':records=studio_easy_chat.entries(ROOT)
    if table=='movements':records=studio_movements.flatten(doc)
    if table=='typechart':records=studio_typechart.rows(__import__(__name__),doc)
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
        if key in ('new-game','ferry-menu','field-animation'):
            tables.append(dict(id=key,label=label,count=1));continue
        count=len(table_root(key)[3]['commands']) if key=='credits-timeline' else len(table_root(key)[3]['scenes']) if key=='credits-scenes' else len(map_registry()) if key in ('map-bindings','map-settings') else sum(not r.get('studio_retired') for r in table_root(key)[3]) if key in ('trainers','items','moves','species') else len(table_root(key)[3])
        tables.append(dict(id=key,label=label,count=count))
    tables.append(dict(id='ui_scenes',label='游戏界面',count=4))
    tables.append(dict(id='events', label='NPC 与出口', count=len(map_registry())))
    return dict(tables=tables, maps=[dict(id=k, width=v['width'], height=v['height'],
                generated=k.startswith('Johto_'),custom=bool(v.get('template_map'))) for k, v in map_registry().items()])


def records(table):
    if table=='ui_scenes':
        import studio_ui
        return [dict(id=id,label=label) for id,label in studio_ui.SCENES.items()]
    if table=='move-animations':return [dict(id=k,label=k) for k in table_root(table)[3]]
    if table=='field-animation':return [dict(id='overview',label='秘传技横幅与时序')]
    if table=='new-game':return [dict(id='overview',label='新游戏开局')]
    if table=='easy-chat':return [dict(id=k,label=k,search_text=v['name']) for k,v in studio_easy_chat.entries(ROOT).items()]
    if table=='ferry-menu':return [dict(id='overview',label='其他目的地与退出文案')]
    if table=='ferry-routes':return [dict(id=k,label=k+' · '+('向东' if v['eastbound'] else '向西')+' · '+str(v['number'])+'号') for k,v in table_root(table)[3].items()]
    if table=='ferry-ports':return [dict(id=k,label=studio_ferry_ports.PORT_IDS[int(k)] if int(k)<11 else v['name'],map=v['map']) for k,v in table_root(table)[3].items()]
    if table=='heal-locations':return [dict(id=k,label=k,map=v['map'],center=v.get('center')) for k,v in table_root(table)[3].items()]
    if table=='credits-timeline':return [dict(id='overview',label='片尾分镜与镜头时间线')]
    if table=='credits-scenes':return [dict(id='overview',label='片尾场景与播放配置')]
    if table=='credits':return [dict(id='overview',label=f"职员表 · {len(table_root(table)[3])} 页")]
    if table in ('events','map-bindings','map-settings'):
        return [dict(id=k,label=k) for k in map_registry()]
    source = table_root(table)[3]
    if table=='scripts':
        import studio_script_catalog
        source=studio_script_catalog.records(ROOT)
    if table == 'trainers':
        used=studio_links.trainer_usage(ROOT)
        return [dict(id=str(i),content_id=v['id'],label=v['name']+' · '+v['id'],double_battle=bool(v.get('double_battle')),**studio_links.trainer_summary(ROOT,v,used)) for i,v in enumerate(source) if not v.get('studio_retired')]
    return [dict(id=v['name'] if table=='species' and isinstance(v,dict) and v.get('template_species') else str(k), label=(v.get('name') or v.get('id') or str(k)) if isinstance(v, dict) else str(k), **({'content_id':v['name']} if table in ('species','moves','items') else {}), **({'search_text':v.get('display','')} if table=='moves' else {}))
            for k, v in (enumerate(source) if isinstance(source, list) else source.items()) if not (table in ('items','moves','species','abilities') and v.get('studio_retired'))]


def field_choices():
    dex=json.loads((ROOT/'assets/pokedex.json').read_text())
    retired_moves={r['name'] for r in dex['moves'] if r.get('studio_retired')}
    art=studio_species.studio_species_art.sprites(ROOT) if (ROOT/'assets/editor/tilesets.json').exists() else {}
    art.update(studio_item_art.sprites(ROOT))
    return dict(requested_species=[r['name'] for r in dex['species'] if r['name']!='NONE' and not r.get('studio_retired')],held_item=[r['name'] for r in table_root('items')[3] if not r.get('studio_retired')],ot_gender=['MALE','FEMALE'],pic=sorted({t['pic'] for t in table_root('trainers')[3]}|set(studio_trainer_art.sprites(ROOT))),sprite_labels={key:sprite['label'] for key,sprite in art.items()},**{field:['']+[key for key,sprite in art.items() if sprite['size']==size] for field,size in studio_species.studio_species_art.FIELDS.items()},cry=studio_species.cry_choices(ROOT),icon=list(json.loads((ROOT/'assets/item_icons.json').read_text())['icons'])+list(studio_item_art.sprites(ROOT)) if (ROOT/'assets/item_icons.json').exists() else [],animation=[n for n in json.loads((ROOT/'assets/move_anims.json').read_text())['moves'] if n not in retired_moves] if (ROOT/'assets/move_anims.json').exists() else [],species=[r['name'] for r in dex['species'] if not r.get('studio_retired')], moves=[r['name'] for r in dex['moves'] if not r.get('studio_retired')],
                types=list(dex['types']), move_type=list(dex['types']), type_ids=dex['types'],
                effect=sorted({m['effect'] for m in dex['moves']}),
                abilities=sorted(({a for r in dex['species'] for a in r.get('abilities',[])}|set(studio_abilities.library(__import__(__name__))['abilities']))-{k for k,v in studio_abilities.library(__import__(__name__))['abilities'].items() if v.get('studio_retired')}),
                egg_groups=sorted({a for r in dex['species'] for a in r.get('egg_groups',[])}))


def read_record(table, key):
    if table=='move-animations':return studio_move_animations.read(__import__(__name__),key)
    if table=='field-animation':return studio_field_animation.read(__import__(__name__),key)
    if table=='new-game':return studio_new_game.read(__import__(__name__),key)
    if table=='easy-chat':return studio_easy_chat.read(__import__(__name__),key)
    if table=='prizes':return studio_prizes.read(__import__(__name__),key)
    if table=='ferry-menu':return studio_ferry_menu.read(__import__(__name__),key)
    if table=='ferry-routes':return studio_ferry_routes.read(__import__(__name__),key)
    if table=='ferry-ports':return studio_ferry_ports.read(__import__(__name__),key)
    if table=='heal-locations':return studio_heal_locations.read(__import__(__name__),key)
    if table=='credits-timeline':return studio_credits_timeline.read(__import__(__name__),key)
    if table=='credits-scenes':return studio_credits_scenes.read(__import__(__name__),key)
    if table=='credits':return studio_credits.read(__import__(__name__),key)
    if table=='abilities':return studio_abilities.read(__import__(__name__),key)
    if table=='typechart':return studio_typechart.read(__import__(__name__),key)
    if table=='movements':return studio_movements.read(__import__(__name__),key)
    if table=='map-settings':return studio_map_settings.read(__import__(__name__),key)
    if table=='map-bindings':return studio_map_bindings.read(__import__(__name__),key)
    if table=='growth':return studio_growth.read(__import__(__name__),key)
    if table == 'events':
        info=map_info(key);path=info['events'];layout=studio_layouts.effective(ROOT,key,info);raw=(layout.get('events_json') or path.read_text()).encode()
        source=studio_layouts.path(ROOT) if layout.get('events_json') else path
        return dict(value=json.loads(raw),revision=revision(raw),source=str(source.relative_to(ROOT)),choices=dict(menu=[dict(id=k,**v) for k,v in table_root('menus')[3].items()],trade=[dict(id=k,**v) for k,v in table_root('trades')[3].items()],event_script=list(studio_script_flow.event_scripts(ROOT)),item=['ITEM_'+r['name'] for r in table_root('items')[3] if r['name']!='NONE' and not r.get('studio_retired')],script=[k for k,v in table_root('scripts')[3].items() if v.get('runnable')],dest_map_name=list(map_registry()),graphics_id=studio_npcs.graphics(ROOT),prize_counter=list(studio_prizes.KINDS),movement_type=studio_npcs.MOVEMENTS,movement_labels=studio_npcs.MOVEMENT_LABELS,graphics_labels={'OBJ_EVENT_GFX_'+n.upper():s['label'] for n,s in studio_npcs.studio_ow.sheets(ROOT).items()}),resources=studio_resources.record_resources(ROOT,table,key,json.loads(raw)))
    path, raw, _, source = table_root(table,key)
    if table=='trade-mail' and key not in source:
        studio_trade_mail.identity(key)
        return dict(value=None,revision='new',source=str(path.relative_to(ROOT)),choices=field_choices(),resources=dict(cards=[]))
    if table in ('trades','menus') and key not in source:
        (studio_trades if table=='trades' else studio_menus).identity(key)
        return dict(value=None,revision='new',source=str(path.relative_to(ROOT)),choices=field_choices(),resources=dict(cards=[]))
    if table=='encounters' and key not in source:
        return dict(value=dict(rate=0,mons=[]),revision='new',source=str(path.relative_to(ROOT)),choices=field_choices(),resources=dict(cards=[]))
    if table=='species' and not str(key).isdigit():
        found=next((i for i,v in enumerate(source) if v['name']==key),None)
        if found is None:
            studio_species.identifier(key)
            return dict(value=None,revision='new',source=str(path.relative_to(ROOT)),choices=field_choices(),resources=dict(cards=[]))
        key=found
    if table=='items' and not str(key).isdigit():
        found=next((i for i,v in enumerate(source) if v['name']==key),None)
        if found is None:
            studio_items.identifier(key)
            return dict(value=None,revision='new',source=str(path.relative_to(ROOT)),choices=field_choices(),resources=dict(cards=[]))
        key=found
    if table=='moves' and not str(key).isdigit():
        found=next((i for i,m in enumerate(source) if m['name']==key),None)
        if found is None:
            studio_moves.identifier(key)
            return dict(value=None,revision='new',source=str(path.relative_to(ROOT)),choices=field_choices(),resources=dict(cards=[]))
        key=found
    if table=='trainers' and not str(key).isdigit():
        found=next((i for i,t in enumerate(source) if t['id']==key),None)
        if found is None:
            validate_text_label(key)
            return dict(value=None,revision='new',source=str(path.relative_to(ROOT)),choices=field_choices(),resources=dict(cards=[]))
        key=found
    if table in studio_script_flow.TABLES and key not in source:
        studio_dialogue.label(key)
        return dict(value=None,revision='new',source=str(path.relative_to(ROOT)),choices={},resources=dict(cards=[]),script_targets=studio_script_flow.owners(ROOT),script_commands=studio_script_flow.commands(ROOT),movement_targets=sorted(table_root('movements')[3]),script_operands=script_operand_metadata())
    if table=='texts' and key not in source:
        validate_text_label(key)
        return dict(value='',revision='new',source=str(path.relative_to(ROOT)),choices={},resources=dict(cards=[]))
    key = record_key(source, key)
    if table in ('trainers','items','moves','species') and source[key].get('studio_retired'):return dict(value=None,revision=revision(raw),source=str(path.relative_to(ROOT)),choices={},resources=dict(cards=[]),retired=True)
    extra={}
    if table in studio_script_flow.TABLES:extra['script_targets']=studio_script_flow.owners(ROOT);extra['script_commands']=studio_script_flow.commands(ROOT);extra['movement_targets']=sorted(table_root('movements')[3])
    if table in studio_script_flow.TABLES:extra['script_operands']=script_operand_metadata()
    if table=='trainers': extra['usage']=studio_links.trainer_summary(ROOT,source[key],studio_links.trainer_usage(ROOT))
    if table=='trainers':
        source[key]=copy.deepcopy(source[key])
        for mon in source[key]['party']:mon.setdefault('held_item','NONE')
    if table=='moves':
        source[key]=studio_moves.with_description(__import__(__name__),source[key]);source[key].setdefault('animation',source[key]['name'])
    if table=='items':source[key]=studio_items.with_icon(__import__(__name__),source[key])
    if table=='species':
        source[key]=copy.deepcopy(source[key]);source[key].setdefault('cry',source[key]['name'])
        for field in studio_species.studio_species_art.FIELDS:source[key].setdefault(field,'')
        name=source[key]['name']
        if name!='NONE' and (ROOT/'assets/growth.json').exists():
            growth=json.loads((ROOT/'assets/growth.json').read_text())
            if name in growth.get('learnsets',{}) and name in growth.get('growth_rate',{}):extra['growth']=dict(id=name,**read_record('growth',name))
        dex_path=ROOT/'assets/pokedex_entries.json'
        if dex_path.exists() and name in json.loads(dex_path.read_text()): extra['related']=dict(table='dex',id=name,label='图鉴说明',path=[],**read_record('dex',name))
    return dict(**extra,value=source[key], revision=revision(raw), source=str(path.relative_to(ROOT)),choices={**field_choices(),**(dict(move_display_default=studio_moves.native_display(ROOT,source[key]['name'])) if table=='moves' else {})},resources=studio_resources.record_resources(ROOT,table,key,source[key]))


def validate_shape(old, new, location='record'):
    # Keep identifiers, schema and collection cardinalities stable. A later schema
    # migration can add/delete records deliberately rather than silently shifting IDs.
    if type(old) is not type(new):
        raise ValueError(f'{location}: 类型不能改变')
    if isinstance(old, dict):
        if old.keys() != new.keys():
            raise ValueError(f'{location}: 字段不能增删')
        for key in old:
            if key in ('name', 'id', 'local_id', 'object_id', 'retired_hidden_flags', 'graphics_id', 'movement_type', 'script', 'flag', 'trainer_type', 'gap', 'runnable') and old[key] != new[key]:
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


def create_trainer(key,template,party=None,name=None,extra_moves=(),extra_species=(),extra_items=()):
    validate_text_label(key)
    source=table_root('trainers')[3]
    if any(t['id']==key or t['name']=='TRAINER_'+key for t in source):raise FileExistsError('训练师标识已存在')
    value=copy.deepcopy(read_record('trainers',str(template))['value'])
    if value is None:raise ValueError('训练师模板不存在')
    value.update(id=key,name=name if name is not None else key[:30])
    if party is not None:value['party']=copy.deepcopy(party)
    validate_new_trainer(key,value,extra_moves,extra_species,extra_items)
    return value


def validate_new_trainer(key,value,extra_moves=(),extra_species=(),extra_items=()):
    validate_text_label(key)
    source=table_root('trainers')[3]
    if not isinstance(value,dict) or value.get('id')!=key:raise ValueError('新训练师身份与目标不一致')
    if not isinstance(value.get('name'),str) or not value['name'].strip() or len(value['name'])>30 or any(ord(c)<32 for c in value['name']):raise ValueError('训练师显示名称需要 1–30 个字符')
    shape=copy.deepcopy(source[0]);shape.pop('studio_retired',None);shape.update(id=key,name=value['name'])
    studio_trainer_art.validate(ROOT,value.get('pic'))
    if not value['pic'].startswith('studio_') and value['pic'] not in {t['pic'] for t in source}:raise ValueError('未知训练师资源: pic')
    for field in ('class','class_display'):
        if value.get(field) not in {t.get(field) for t in source}:raise ValueError('未知训练师资源: '+field)
    items=value.get('items')
    known={item for t in source for item in t.get('items',[])}
    if not isinstance(items,list) or len(items)>4 or any(not isinstance(v,str) or v not in known for v in items):raise ValueError('训练师道具需要最多 4 个已支持道具')
    shape['items']=copy.deepcopy(items)
    if type(value.get('ai_flags')) is not int or not 0<=value['ai_flags']<=255:raise ValueError('ai_flags 范围 0–255')
    validate_record_value('trainers',shape,value,extra_moves,extra_species,extra_items=extra_items)


def validate_trainer_party(party,extra_moves=(),extra_species=(),extra_items=()):
    if not isinstance(party,list) or not 1<=len(party)<=6:
        raise ValueError('训练师队伍需要 1–6 只宝可梦')
    for mon in party:
        if not isinstance(mon,dict) or not {'species','level','iv','moves'}<=set(mon) or set(mon)-{'species','level','iv','moves','held_item'}:
            raise ValueError('队伍成员字段应为 species、level、iv、moves，可选 held_item')
        if not isinstance(mon['species'],str):raise ValueError('宝可梦标识需要文本')
        for field,low,high in (('level',1,100),('iv',0,255)):
            if type(mon[field]) is not int or not low<=mon[field]<=high:raise ValueError(f'{field} 范围 {low}–{high}')
        held=mon.get('held_item','NONE')
        known={r['name'] for r in table_root('items')[3] if not r.get('studio_retired')}|set(extra_items)
        if not isinstance(held,str) or held not in known:raise ValueError('未知或退役的携带道具')
        moves=mon['moves']
        if not isinstance(moves,list) or len(moves)>4 or any(not isinstance(m,str) for m in moves):
            raise ValueError('每只宝可梦最多 4 个招式；留空使用等级招式')
        if len(set(moves))!=len(moves):raise ValueError('招式不能重复')
    validate_references({'party':party},extra_moves,extra_species,extra_items=extra_items)


def validate_record_value(table,old,value,extra_moves=(),extra_species=(),extra_assets=(),extra_mail=(),extra_abilities=(),extra_items=(),extra_animations=()):
    if table=='field-animation':return studio_field_animation.validate(__import__(__name__),value)
    if table=='new-game':return studio_new_game.validate(__import__(__name__),value,check_refs=False)
    if table=='easy-chat':
        if not isinstance(value,dict):raise ValueError('词组需要对象')
        return studio_easy_chat.validate(__import__(__name__),(old or value).get('id',''),value,old)
    if table=='prizes':return studio_prizes.validate(__import__(__name__),value,extra_species, [v for v in table_root('items')[3] if v['name'] in extra_items])
    if table=='ferry-menu':return studio_ferry_menu.validate(__import__(__name__),value)
    if table in ('heal-locations','ferry-ports','ferry-routes'):return
    studio_record_removal.reject_retired_references(__import__(__name__),table,value)
    if table=='abilities':return studio_abilities.validate_value(value)
    if table=='ability-text':
        if not isinstance(value,str) or not 1<=len(value)<=32 or any(ord(c)<32 or ord(c)==127 for c in value):raise ValueError('特性说明需要 1–32 个字符的单行文本')
        return
    if table=='move-animations':return studio_move_animations.validate(__import__(__name__),value)
    if table=='credits-timeline':return studio_credits_timeline.validate(__import__(__name__),value,check_refs=False)
    if table=='credits-scenes':return studio_credits_scenes.validate(ROOT,value)
    if table=='credits':return studio_credits.validate(ROOT,value)
    if table=='menus':return studio_menus.validate(old,value)
    if table=='trade-mail':return studio_trade_mail.validate(value)
    if table=='trades':return studio_trades.validate(__import__(__name__),old,value,extra_species,extra_mail)
    if table=='typechart':return studio_typechart.validate(__import__(__name__),value)
    if table=='moves':
        studio_moves.validate(__import__(__name__),value,extra_animations)
    if table=='items':
        studio_items.validate(__import__(__name__),value,extra_moves,extra_assets,extra_species)
    if table=='movements':return studio_movements.validate(value)
    if table=='map-settings':return studio_map_settings.validate(__import__(__name__),value,old)
    if table in studio_script_flow.TABLES and value.get('studio_flow') is True:
        # Full validation runs with the batch's reference context at save time.
        if not isinstance(value.get('stmts'),dict):raise ValueError('需要脚本标签与指令')
        return
    if table=='scripts':
        for name in old.get('stmts',{}):
            for template in (studio_dialogue.choice_template,studio_dialogue.condition_template):
                if template(name,old):
                    if not template(name,value):raise ValueError('剧情对话必须保留有效的完整模板')
                    return
    shape=studio_shops.shape(studio_events.validate_deletions(studio_npcs.identity_shape(old,value),value),value,[v['name'] for v in table_root('items')[3]],ROOT) if table=='events' else old
    if table=='species':
        shape=copy.deepcopy(old)
        for field in studio_species.studio_species_art.FIELDS:
            if field in value:shape.setdefault(field,'')
            elif not shape.get(field):shape.pop(field,None)
        studio_species.studio_species_art.validate(ROOT,value,extra_assets)
    if table=='moves':shape=studio_moves.stat_shape(shape,value)
    if table=='items':shape=studio_items.machines.shape(shape,value)
    if table=='trainers':
        if not isinstance(value,dict):raise ValueError('训练师需要对象')
        studio_trainer_art.validate(ROOT,value.get('pic'),extra_assets)
        validate_trainer_party(value.get('party'),extra_moves,extra_species,extra_items)
        legacy_party=old.get('double_battle') and [dict(m,held_item=m.get('held_item','NONE')) for m in old.get('party',[])]==[dict(m,held_item=m.get('held_item','NONE')) for m in value['party']]
        if value.get('double_battle') and len(value['party'])<2 and not legacy_party:raise ValueError('双打训练师至少需要两只宝可梦')
        if not isinstance(value.get('name'),str) or not value['name'].strip() or len(value['name'])>30 or any(ord(c)<32 for c in value['name']):raise ValueError('训练师显示名称需要 1–30 个字符')
        shape=copy.deepcopy(old);shape['party']=copy.deepcopy(value['party']);shape['name']=value['name']
    validate_shape(shape,value)
    validate_references(value,extra_moves,extra_species,extra_abilities,extra_items)
    if table in ('scripts','map-scripts','trigger-scripts'):
        for label,commands in old['stmts'].items():
            for i,command in enumerate(commands):
                if command[0]!=value['stmts'][label][i][0]:
                    raise ValueError('本版只能修改脚本参数，不能更换指令')


def validate_references(value,extra_moves=(),extra_species=(),extra_abilities=(),extra_items=()):
    dex = json.loads((ROOT/'assets/pokedex.json').read_text())
    species = {r['name'] for r in dex['species'] if not r.get('studio_retired')}|set(extra_species)
    moves = {r['name'] for r in dex['moves'] if not r.get('studio_retired')}|set(extra_moves)
    choices=field_choices()
    items={r['name'] for r in json.loads((ROOT/'assets/items.json').read_text()) if not r.get('studio_retired')}|set(extra_items)
    choices['abilities']=list(set(choices['abilities'])|set(extra_abilities))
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


def validate_text_label(key):
    if not isinstance(key,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',key):
        raise ValueError('对话标签需要 1–128 个英文字母、数字或下划线，且不能以数字开头')


def save_record(table, key, value, expected, event_targets=None, warp_shape=None, script_targets=(), movement_targets=(), scope_overrides=None):
    import studio_item_delete,studio_move_delete,studio_species_delete,studio_trainers
    if table in ('items','moves','species','trainers') and expected!='new':
        rows=table_root(table)[3]
        index=int(key) if str(key).isdigit() else next((i for i,row in enumerate(rows) if row.get('name')==key or row.get('id')==key),-1)
        if 0<=index<len(rows) and rows[index].get('studio_retired'):raise ValueError('已删除内容的保留编号不能编辑或复用')
    studio_trainers.validate_standalone(ROOT,table,value)
    studio_item_delete.validate_standalone(ROOT,table,value)
    studio_move_delete.validate_standalone(ROOT,table,value)
    studio_species_delete.validate_standalone(ROOT,table,value)
    if table in studio_script_flow.TABLES:
        import studio_map_delete,studio_item_rename,studio_move_rename,studio_species_rename
        studio_map_delete.reject_legacy_script_maps(value,studio_layouts.document(ROOT).get('aliases',{}))
        for file,guard in [('editor/items.json',studio_item_rename.reject_legacy_script_items),('move_anims.json',studio_move_rename.reject_legacy_script_moves),('editor/species.json',studio_species_rename.reject_legacy_script_species)]:
            metadata=ROOT/'assets'/file
            guard(value,json.loads(metadata.read_text()).get('aliases',{}) if metadata.exists() else {})
    if table=='field-animation':return studio_field_animation.save(__import__(__name__),key,value,expected)
    if table=='new-game':return studio_new_game.save(__import__(__name__),key,value,expected,scope_overrides)
    if table=='easy-chat':return studio_easy_chat.save(__import__(__name__),key,value,expected)
    if table=='ferry-menu':return studio_ferry_menu.save(__import__(__name__),key,value,expected)
    studio_record_removal.reject_retired_references(__import__(__name__),table,value)
    if table in ('ferry-ports','ferry-routes') and studio_record_removal.pending(value):return studio_record_removal.save(__import__(__name__),table,key,value,expected,scope_overrides)
    if table=='ferry-routes':return studio_ferry_routes.save(__import__(__name__),key,value,expected,scope_overrides)
    if table=='ferry-ports':return studio_ferry_ports.save(__import__(__name__),key,value,expected,scope_overrides)
    if table=='events':studio_new_game.validate_scopes(__import__(__name__),{**(scope_overrides or {}),('events',key):value})
    if table in studio_script_flow.TABLES:studio_ferry_routes.validate_scopes(__import__(__name__),{**(scope_overrides or {}),(table,key):value})
    if table in (*studio_script_flow.TABLES,'events','heal-locations'):
        studio_heal_locations.validate_scopes(__import__(__name__),{**(scope_overrides or {}),(table,key):value})
    if table=='heal-locations' and not studio_record_removal.pending(value):return studio_heal_locations.save(__import__(__name__),key,value,expected,scope_overrides)
    if table=='move-animations':return studio_move_animations.save(__import__(__name__),key,value,expected)
    if table=='credits-timeline':return studio_credits_timeline.save(__import__(__name__),key,value,expected,scope_overrides)
    if table=='credits-scenes':return studio_credits_scenes.save(__import__(__name__),key,value,expected)
    if table=='credits':return studio_credits.save(__import__(__name__),key,value,expected,scope_overrides)
    if table=='trade-mail' and expected=='new':return studio_trade_mail.save_new(__import__(__name__),key,value,expected)
    if table=='menus' and expected=='new':return studio_menus.save_new(__import__(__name__),key,value,expected)
    if table=='trades' and expected=='new':return studio_trades.save_new(__import__(__name__),key,value,expected)
    if table=='prizes':return studio_prizes.save(__import__(__name__),key,value,expected,scope_overrides)
    if table=='typechart':return studio_typechart.save(__import__(__name__),key,value,expected)
    if table in (*studio_script_flow.TABLES,'events','map-bindings'):
        __import__('studio_material_trim').validate_scopes(__import__(__name__),{**(scope_overrides or {}),(table,key):value})
        studio_movements.validate_scopes(__import__(__name__),{**(scope_overrides or {}),(table,key):value})
    if table=='movements':return studio_movements.save(__import__(__name__),key,value,expected)
    if studio_record_removal.pending(value):return studio_record_removal.save(__import__(__name__),table,key,value,expected)
    if table in studio_script_flow.TABLES:studio_record_removal.validate_trainer_references(__import__(__name__),value)
    if table in studio_script_flow.TABLES:
        import studio_script_operands
        studio_script_operands.validate_scopes(__import__(__name__),{**(scope_overrides or {}),(table,key):value})
    if table=='map-settings':return studio_map_settings.save(__import__(__name__),key,value,expected)
    if table=='map-bindings':return studio_map_bindings.save(__import__(__name__),key,value,expected)
    if table=='encounters':return studio_encounters.save(__import__(__name__),key,value,expected)
    if table=='growth':return studio_growth.save(__import__(__name__),key,value,expected)
    if table=='species' and isinstance(value,dict) and 'template_species' in value:return studio_species.save(__import__(__name__),key,value,expected)
    if table=='species' and not str(key).isdigit():key=str(next((i for i,v in enumerate(table_root('species')[3]) if v['name']==key),-1))
    if table=='items':return studio_items.save(__import__(__name__),key,value,expected)
    if table=='items' and not str(key).isdigit():key=str(next((i for i,v in enumerate(table_root('items')[3]) if v['name']==key),-1))
    if table=='abilities':return studio_abilities.save(__import__(__name__),key,value,expected)
    if table=='moves':return studio_moves.save(__import__(__name__),key,value,expected,{k:v for (t,k),v in (scope_overrides or {}).items() if t=='move-animations'})
    if table == 'events':
        if '_studio_map_shift' in value:raise ValueError('整图位移请通过助手面板同时保存地图和事件')
        if '_studio_warp_removal' in value:raise ValueError('出口删除请通过助手面板整组保存，以同步关联入口')
        studio_prizes.validate_scopes(__import__(__name__),{**(scope_overrides or {}),('events',key):value})
        info=map_info(key)
        layout=studio_layouts.effective(ROOT,key,info)
        path=info['events'];raw=(layout.get('events_json') or path.read_text()).encode();old=json.loads(raw)
        if revision(raw)!=expected: raise FileExistsError('事件已改变，请重新载入')
        if warp_shape is not None:old['warps']=copy.deepcopy(warp_shape)
        # Remove only explicitly supported interactions, matching unchanged survivors.
        # The remaining validators still protect identities and bindings.
        old=studio_npcs.identity_shape(old,value)
        old=studio_npc_removal.shape(__import__(__name__),key,old,value)
        old=studio_events.validate_deletions(old,value)
        shape=copy.deepcopy(old)
        scripts=None
        for previous,event in zip(shape.get('objects',[]),value.get('objects',[])):
            for field,options in (('graphics_id',None),('movement_type',studio_npcs.MOVEMENTS)):
                if previous.get(field)!=event.get(field):
                    if event.get(field) not in (studio_npcs.graphics(ROOT) if options is None else options):raise ValueError('未知 NPC 外观或移动方式')
                    previous[field]=event[field]
            if previous.get('prize_counter')!=event.get('prize_counter'):
                if event.get('prize_counter') is None:previous.pop('prize_counter',None)
                elif event['prize_counter'] in studio_prizes.KINDS:previous['prize_counter']=event['prize_counter']
                else:raise ValueError('未知奖品柜台类型')
            if previous.get('flag')!=event.get('flag'):previous['flag']=studio_npcs.visibility_flag(event.get('flag'))
            script_changed=previous.get('script')!=event.get('script')
            if script_changed:
                if scripts is None:scripts=table_root('scripts')[3]
                target=event.get('script')
                if not isinstance(target,str) or target not in scripts or not scripts[target].get('runnable'):
                    raise ValueError('NPC 必须绑定已存在且可执行的脚本')
                previous['script']=target
            binding_fields=('trainer_id','trainer_type','trainer_sight_or_berry_tree_id')
            if script_changed or any(previous.get(f)!=event.get(f) for f in binding_fields):
                if scripts is None:scripts=table_root('scripts')[3]
                target=event.get('script');script=scripts.get(target,{})
                if studio_dialogue.trainer_binding(target,script):
                    sight=event.get('trainer_sight_or_berry_tree_id','0')
                    if not isinstance(sight,str) or not sight.isdigit():raise ValueError('训练师视线距离需要 0–15 格')
                    binding=studio_dialogue.trainer_binding(target,script,int(sight))
                    if any(event.get(f)!=v for f,v in binding.items()):raise ValueError('绑定脚本与训练师身份或视线模式不一致')
                    previous.update(binding)
        old_count=len(old.get('objects',[]));added=value.get('objects',[])[old_count:]
        for index,event in enumerate(added):
            known=copy.deepcopy(value);known['objects']=known['objects'][:old_count]+added[:index]
            expected_npc=studio_npcs.create(ROOT,event,layout,known,table_root('scripts')[3],preserve_id=True)
            if event!=expected_npc:raise ValueError('新增 NPC 字段不符合对象模板')
            shape['objects'].append(copy.deepcopy(event))
        items=[v['name'] for v in table_root('items')[3]]
        shape=studio_shops.shape(shape,value,items,ROOT,scope_overrides)
        shape=studio_hidden_items.validate_updates(shape,value,layout,items)
        shape=studio_events.validate_updated(shape,value,layout,studio_script_flow.event_scripts(ROOT))
        shape=studio_events.validate_added(shape,value,layout,studio_script_flow.event_scripts(ROOT),lambda event,known:studio_hidden_items.create(key,event,layout,known,items))
        def destination_events(name):
            if name==key:return value
            if event_targets and name in event_targets:return event_targets[name]
            if ('events',name) in (scope_overrides or {}):return scope_overrides[('events',name)]
            return read_record('events',name)['value']
        shape=studio_events.validate_warps(shape,value,layout,destination_events)
        validate_shape(shape,value)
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
                    warps=destination_events(dest).get('warps',[])
                    # -1/255 are runtime dynamic warp sentinels.
                    warp=event.get('dest_warp_id',-1)
                    if warp not in (-1,255) and not 0<=warp<len(warps): raise ValueError('目标出口编号不存在')
        import studio_map_delete
        studio_map_delete.protect_destination(ROOT,key,layout,value)
        if key.startswith('Johto_') or studio_layouts.entry(ROOT,key):
            raw=json.dumps(value,ensure_ascii=False,indent=2)+'\n'
            studio_layouts.put(ROOT,key,dict(source_project=source_project(key),events_json=raw) if source_project(key) and not layout.get('cave_assets') and (not studio_layouts.entry(ROOT,key) or studio_layouts.entry(ROOT,key).get('source_project')) else dict(layout,events_json=raw,tileset=studio_layouts.source_signature(info)))
            return revision(raw.encode())
        return write_checked(path,(json.dumps(value,ensure_ascii=False,indent=2)+'\n').encode(),expected)
    path, raw, doc, source = table_root(table,key)
    if table=='trainers' and expected=='new':
        if any(t['id']==key or t['name']=='TRAINER_'+key for t in source):raise FileExistsError('训练师标识已存在')
        validate_new_trainer(key,value)
        source.append(copy.deepcopy(value))
        return write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),revision(raw))
    if table=='trainers' and not str(key).isdigit():
        key=next((i for i,t in enumerate(source) if t['id']==key),-1)
    if table in studio_script_flow.TABLES and expected=='new':
        studio_dialogue.label(key)
        if key in source or key in doc.get('engine',{}).get('scripts',{}):raise FileExistsError('脚本标签已存在')
        for other in studio_script_flow.TABLES.values():
            other_path=path.parent/other
            if other_path.exists() and key in json.loads(other_path.read_text()).get('scripts',{}):raise FileExistsError('脚本标签与地图脚本冲突')
        if value.get('studio_flow'):studio_script_flow.validate_program(ROOT,value,texts=table_root('texts')[3],extra=script_targets,name=key,movement_extra=movement_targets)
        elif table=='scripts':studio_dialogue.validate_script(key,value,table_root('texts')[3],table_root('trainers')[3],table_root('items')[3])
        else:raise ValueError('新地图或触发脚本需要结构脚本格式')
        labels=set(value['stmts'])
        documents=[doc]
        for other in studio_script_flow.TABLES.values():
            other_path=path.parent/other
            if other_path.exists():documents.append(json.loads(other_path.read_text()))
        for document in documents:
            records={**document.get('scripts',{}),**document.get('engine',{}).get('scripts',{})}
            for name,record in records.items():
                existing={name}|set(record.get('stmts',{}) if isinstance(record,dict) else ())
                if labels&existing:raise FileExistsError('脚本分支标签已存在：'+next(iter(labels&existing)))
        source[key]=value
        if table=='scripts':
            doc['objects']=len(source)
            doc['studio_authored_scripts']=sorted(set(doc.get('studio_authored_scripts',[]))|{key})
        if table=='trigger-scripts':doc['triggers']=len(source)
        doc['compiled']=len(source);doc['runnable']=sum(bool(s.get('runnable')) for s in source.values())
        return write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),revision(raw))
    if table=='texts' and expected=='new':
        validate_text_label(key)
        if key in source:raise FileExistsError('对话标签已存在；新草稿未覆盖原文')
        if not isinstance(value,str) or not value.strip() or len(value)>32768:raise ValueError('新对话需要 1–32768 字符')
        source[key]=value
        if 'labels' in doc:doc['labels']=len(source)
        return write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),revision(raw))
    if revision(raw) != expected:
        raise FileExistsError('数据表已改变，请重新载入')
    key = record_key(source, key)
    old = source[key]
    if table in ('items','moves','species') and old.get('studio_retired'):raise ValueError('已删除内容的保留编号不能编辑')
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
    if table=='species':
        old=copy.deepcopy(old);old.setdefault('cry',old['name'])
        # Older callers may submit a native record without an explicit cry.
        if 'cry' not in value:old.pop('cry',None)
        else:studio_species.validate_cry(ROOT,value['cry'],old['name'])
    if table=='trainers' and old.get('studio_retired'):raise ValueError('已删除训练师的编号与标识已退役，不能复用')
    if table=='rematches':
        import studio_authoring,studio_rematches
        studio_rematches.validate(ROOT,studio_authoring.snapshot(),key,value)
    else:validate_record_value(table,old,value)
    if table in studio_script_flow.TABLES:studio_script_flow.validate_changes(ROOT,old,value,script_targets,movement_targets)
    if table in studio_script_flow.TABLES and value.get('studio_flow'):
        studio_script_flow.validate_program(ROOT,value,old,table_root('texts')[3],script_targets,key,movement_extra=movement_targets)
    elif table in ('scripts','map-scripts','trigger-scripts'):
        if table=='scripts' and (studio_dialogue.studio_gifts.template(key,old) or studio_dialogue.choice_template(key,old) or studio_dialogue.condition_template(key,old)):
            studio_dialogue.validate_script(key,value,table_root('texts')[3],table_root('trainers')[3],table_root('items')[3])
        # Choice templates validate their complete generated structure above.
        for label, commands in ({} if table=='scripts' and (studio_dialogue.choice_template(key,old) or studio_dialogue.condition_template(key,old)) else old['stmts']).items():
            for i, command in enumerate(commands):
                if command[0] != value['stmts'][label][i][0]:
                    raise ValueError('本版只能修改脚本参数，不能更换指令')
    source[key] = value
    if table == 'scripts':doc['studio_authored_scripts']=sorted(set(doc.get('studio_authored_scripts',[]))|{key})
    return write_checked(path, (json.dumps(doc, ensure_ascii=False, indent=2)+'\n').encode(), expected)


def map_registry(native_only=False):
    result = {}
    for file in ('maps_gen.rs', 'johto_maps_gen.rs'):
        source = ROOT/'crates/firered-data/src'/file
        text = source.read_text()
        blobs = {
            ident: (source.parent/path).resolve()
            for ident, path in re.findall(
                r'(?:static|const)\s+(MAP_BLOB_\d+)\s*:[^=]+=\s*\*?include_bytes!\("([^"]+)"\);',
                text,
            )
        }
        for block in re.findall(r'MapFiles\s*\{(.*?)\n    \}', text, re.S):
            name = re.search(r'name:\s*"([^"]+)"', block)
            if not name: continue
            row = {k:int(re.search(r'\b'+k+r':\s*(\d+)', block)[1]) for k in ('width','height','border_width','border_height')}
            row['name']=name[1];row['show_map_name']=bool(re.search(r'show_map_name:\s*true',block))
            for key in ('primary_tileset','secondary_tileset'):
                row[key]=re.search(key+r':\s*"([^"]+)"',block)[1]
            for field, path in re.findall(r'(\w+):\s*include_(?:bytes|str)!\("([^"]+)"\)', block):
                row[field] = (source.parent/path).resolve()
            for field, ident in re.findall(r'(\w+):\s*&?(MAP_BLOB_\d+)', block):
                per_map = (ROOT / 'assets/maps' / name[1] / f'{field}.bin').resolve()
                row[field] = per_map if per_map.exists() else blobs[ident]
            result[name[1]] = row
    if native_only:return result
    native=dict(result)
    for name,layer in studio_layouts.document(ROOT)['maps'].items():
        template=layer.get('template_map')
        if template:
            if name in native or template not in native:raise ValueError('自制地图模板或标识无效：'+name)
            result[name]=dict(native[template],name=name,width=layer['width'],height=layer['height'],template_map=template)
    for name,layer in studio_layouts.document(ROOT)['maps'].items():
        if name in result and (layer.get('tileset_map') or layer.get('material_trim')):result[name]=studio_tilesets.info(__import__(__name__),result[name],layer,native)
    return result


def map_info(name):
    if name not in map_registry(): raise ValueError('未知地图')
    return map_registry()[name]


def source_project(name):
    return 'slowpoke-well' if name=='Johto_Azalea_SlowpokeWell_B1F' else None


def source_authoring(name):
    project=source_project(name)
    import johto_editor_model as model
    if project:
        import studio_caves
        doc=studio_caves.legacy_document(ROOT,name);rev=revision(json.dumps(doc,sort_keys=True).encode())
    else:
        layer=studio_layouts.entry(ROOT,name) or {};doc=layer.get('source_document')
        if not isinstance(doc,dict) or doc.get('kind')!='cave':return None
        rev=revision(json.dumps(doc,sort_keys=True).encode())
    return dict(document=doc,revision=rev,materials=model.material_catalog(independent=__import__('studio_cave_source').independent(doc)),preview=model.preview(doc))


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


def metatile_layers(info,extra=None,mounts=None):
    _,attrs=studio_terrain.definitions(info)
    attrs=dict(attrs);start=640+len(info['metatiles_secondary'].read_bytes())//16
    attrs.update({start+i:m['attributes'] for i,m in enumerate(studio_terrain.extension(info,extra or []))})
    if mounts:
        compiled=studio_assets.compile_mounts(info,extra or [],mounts)
        attrs.update({compiled['start']+i:m['attributes'] for i,m in enumerate(compiled['metatiles'])})
    return {i:(a>>29)&3 for i,a in attrs.items()}


def atlas(info, extra=None, foreground=False, mounts=None, cave_assets=None):
    def raw(key):return bytes(cave_assets[key+'.bin']) if cave_assets else info[key].read_bytes()
    tiles = raw('tiles'); pals = bytearray(raw('palettes') if cave_assets else __import__('studio_map_palettes').raw(info))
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
    layout_override=layout
    if layout is None and info is not None and 'blocks' in info and 'map' not in info:
        layout_override=info;info=None
    info=map_info(name) if info is None else info
    saved_info=info
    layout=studio_layouts.effective(ROOT,name,info)
    if layout_override is not None:
        layout={**layout,**layout_override}
        info=studio_tilesets.info(__import__(__name__),info,layout)
    if __import__('studio_cave_source').independent(layout.get('source_document')):
        layout=__import__('studio_cave_source').geometry(layout,layout['source_document'])
    authoring=source_authoring(name)
    if layout.get('source_document'):
        import johto_editor_model as model
        doc=layout['source_document'];authoring=dict(document=doc,revision=map_revision(saved_info),materials=model.material_catalog(independent=__import__('studio_cave_source').independent(doc)),preview=model.preview(doc))
    info=studio_tilesets.info(__import__(__name__),info,{**layout,**({'source_document':layout.get('source_document')or authoring['document']}if authoring else {})})
    image, valid=atlas(info,layout.get('extra'),mounts=layout.get('custom_tilesets'),cave_assets=layout.get('cave_assets'))
    mounted=studio_assets.compile_mounts(info,layout.get('extra',[]),layout.get('custom_tilesets',[])) if layout.get('custom_tilesets') else None
    events=json.loads(layout.get('events_json') or info['events'].read_text())
    return dict(**({'material_trim':layout['material_trim']}if layout.get('material_trim') else {}),**({'palette_overrides':layout['palette_overrides']}if layout.get('palette_overrides')and not authoring else {}),id=name,tileset_map=layout.get('tileset_map') or info.get('template_map',name),tileset_revision=studio_layouts.source_signature(info),**{k:layout[k] for k in ('width','height','blocks','extra')},border_fill=layout.get('border_fill'),border_pattern=layout.get('border_pattern'),border_default=dict(width=info['border_width'],height=info['border_height'],blocks=[v[0] for v in struct.iter_unpack('<H',info['border'].read_bytes())]),
                custom_tilesets=layout.get('custom_tilesets',[]),custom_start=mounted['start'] if mounted else 1024,custom_packs=mounted['packs'] if mounted else [],events=events,atlas=png(image),layers=metatile_layers(info,layout.get('extra'),layout.get('custom_tilesets')),foreground_atlas=png(atlas(info,layout.get('extra'),foreground=True,mounts=layout.get('custom_tilesets'))[0]),valid=valid,material_groups=studio_terrain.material_groups(info,valid),door_tiles=[i for i,a in studio_terrain.definitions(info)[1].items() if a&511==0x69],terrain=studio_terrain.brushes(info),extra_start=640+len(info['metatiles_secondary'].read_bytes())//16,
                palette_banks=authoring['preview']['native_palettes']if authoring else __import__('studio_map_palettes').catalog(info),npcs=studio_resources.npc_sprites(ROOT,events),
                authoring=authoring,revision=map_revision(saved_info),prefabs=prefab_library(info),readonly=False,
                generated=name.startswith('Johto_'),
                building_project='azalea-houses' if name=='Johto_AzaleaTown' else None)


def resize_cave_map(name,value,width,height,fill='#',events=None):
    import johto_editor_model as model
    doc=value.get('source_document') if isinstance(value,dict) else None
    if not doc or doc.get('id') not in {source_project(name),'cave:'+name,name}:raise ValueError('目标不是可编辑洞穴源地图')
    if events is None:
        if value.get('events_json') is not None:events=json.loads(value['events_json'])
        else:
            info=map_info(name);layout=studio_layouts.effective(ROOT,name,info)
            events=json.loads(layout.get('events_json') or info['events'].read_text())
    doc=model.resize_cave(value['source_document'],width,height,fill,events)
    result=model.source_layout(copy.deepcopy(value),doc);result['source_document']=doc
    return result


_UNSET=object()

def save_map(name, blocks, expected, width=None, height=None, extra=None, border_fill=_UNSET, source_document=None, custom_tilesets=None, event_shift=None, border_pattern=_UNSET, tileset_map=None, tileset_revision=None, world_value=None, timeline_value=None,heal_values=None,palette_overrides=_UNSET,material_trim=_UNSET):
    info=map_info(name)
    original=studio_layouts.effective(ROOT,name,info)
    if map_revision(info)!=expected: raise FileExistsError('地图已改变，请重新载入')
    if original.get('source_document') and not __import__('studio_cave_source').independent(original['source_document']) and (original.get('cave_assets') or not source_project(name)):
        import studio_authoring
        value=dict(width=width or original['width'],height=height or original['height'],source_document=source_document)
        studio_authoring.save(dict(operations=[dict(action='put',table='maps',id=name,value=value)]),studio_authoring.read()['revision'])
        return map_revision(info)
    import studio_cave_source as cave_source
    if cave_source.independent(original.get('source_document')):
        if not cave_source.independent(source_document) or source_document['id']!='cave:'+name:raise ValueError('洞穴源项目与地图标识不一致')
        cave_source.validate(source_document)
        events=json.loads(original.get('events_json') or info['events'].read_text())
        events=(heal_values or {}).get(('events',name),events)
        candidate=cave_source.geometry(original,source_document)
        __import__('studio_cave_mounts').protect(source_document,events)
        studio_layouts.bounds(events,candidate['width'],candidate['height'])
        scopes={**(heal_values or {}),('maps',name):candidate}
        __import__('studio_world_map').validate_map_landings(name,candidate,world_value)
        studio_ferry_ports.validate_scopes(__import__(__name__),scopes)
        studio_heal_locations.validate_scopes(__import__(__name__),scopes)
        studio_new_game.validate_scopes(__import__(__name__),scopes)
        studio_credits_timeline.validate_scopes(__import__(__name__),{**scopes,**({('credits-timeline','overview'):timeline_value} if timeline_value is not None else {})})
        layer=dict(studio_layouts.entry(ROOT,name),**cave_source.compile(source_document),source_document=copy.deepcopy(source_document),extra=[],custom_tilesets=copy.deepcopy(source_document.get('custom_tilesets',[])))
        for key in ('tileset_map','tileset_revision','palette_overrides'):layer.pop(key,None)
        studio_layouts.put(ROOT,name,layer)
        return map_revision(info)
    if source_document is not None and not source_project(name):raise ValueError('普通地图不能直接写入洞穴源项目，请新建洞穴地图')
    if source_project(name):
        if border_pattern is not _UNSET and border_pattern is not None:raise ValueError('洞穴源图层暂不支持独立边界图案')
        import johto_editor_model as model
        if not isinstance(source_document,dict) or source_document.get('id')!=source_project(name):raise ValueError('此洞穴请使用地形笔刷编辑源图层')
        layer=studio_layouts.entry(ROOT,name)
        if layer and not layer.get('source_project'):raise ValueError('此地图有独立图块覆盖层，请先导出并迁移，避免洞穴源图层覆盖已有修改')
        _,rev=model.read_document(source_project(name))
        events=json.loads(original.get('events_json') or info['events'].read_text())
        model.validate(source_document)
        __import__('studio_cave_mounts').protect(source_document,(heal_values or {}).get(('events',name),events))
        import studio_world_map
        studio_world_map.validate_map_landings(name,dict(original,source_document=source_document),world_value)
        studio_ferry_ports.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):dict(original,source_document=source_document)})
        studio_heal_locations.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):dict(original,source_document=source_document)})
        studio_new_game.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):dict(original,source_document=source_document)})
        studio_layouts.bounds(events,source_document['width'],source_document['height'])
        studio_credits_timeline.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):dict(width=source_document['width'],height=source_document['height']),**({('credits-timeline','overview'):timeline_value} if timeline_value is not None else {})})
        model.save_document(source_document,rev)
        if source_document.get('custom_tilesets') or source_document.get('palette_overrides') or layer:
            saved={k:v for k,v in (layer or {}).items() if k not in ('graphics','metatiles','source_overlays')}
            saved['source_project']=source_document['id'];studio_layouts.put(ROOT,name,saved)
        return map_revision(info)
    trim=original.get('material_trim') if material_trim is _UNSET else material_trim
    # Start with the raw source so restoring a trimmed map can recover its tails.
    import studio_material_trim
    material_value=dict(tileset_map=tileset_map or original.get('tileset_map'),material_trim=trim)
    info=studio_material_trim.raw_info(__import__(__name__),info,material_value) if original.get('material_trim') or trim else info
    if tileset_map is not None:
        info=studio_tilesets.info(__import__(__name__),info,{'tileset_map':tileset_map})
        if tileset_revision!=studio_layouts.source_signature(info):raise FileExistsError('目标素材集已变化，请重新预览')
    info=studio_tilesets.info(__import__(__name__),info,material_value)
    width=original['width'] if width is None else width
    height=original['height'] if height is None else height
    if any(type(v) is not int or not 1<=v<=255 for v in (width,height)):
        raise ValueError('地图宽高应为 1–255 格')
    if width*height>16384: raise ValueError('地图最多 16384 格')
    if not isinstance(blocks,list) or len(blocks)!=width*height: raise ValueError('地图尺寸和图块数量不一致')
    extra=original.get('extra',[]) if extra is None else extra
    palettes=original.get('palette_overrides',{})if palette_overrides is _UNSET else palette_overrides
    info=__import__('studio_map_palettes').info(info,{'palette_overrides':palettes or {}})
    generated=studio_terrain.extension(info,extra)
    mounts=original.get('custom_tilesets',[]) if custom_tilesets is None else custom_tilesets
    mounted=studio_assets.compile_mounts(info,extra,mounts) if mounts else None
    valid=set(range(len(info['metatiles_primary'].read_bytes())//16))|set(range(640,640+len(info['metatiles_secondary'].read_bytes())//16+len(extra)))
    if mounted:valid.update(range(mounted['start'],1024))
    if any(type(v) is not int or not 0<=v<=65535 or (v&1023) not in valid for v in blocks): raise ValueError('无效元瓦片或碰撞数据')
    import studio_world_map
    studio_world_map.validate_map_landings(name,dict(width=width,height=height,blocks=blocks),world_value)
    border_pattern=original.get('border_pattern') if border_pattern is _UNSET else border_pattern
    border_fill=original.get('border_fill') if border_fill is _UNSET else border_fill
    studio_layouts.validate_border(border_pattern,valid)
    events=json.loads(original.get('events_json') or info['events'].read_text())
    # Existing source maps can contain off-map script sentinels. Only resizing
    # introduces a new crop; painting at the original size must still work.
    if width<original['width'] or height<original['height']: studio_layouts.bounds(events,width,height)
    for e in events.get('warps',[])+events.get('objects',[]):
        x,y=e['x'],e['y']
        if 0<=x<min(width,original['width']) and 0<=y<min(height,original['height']):
            nx,ny=((x+event_shift[0])%width,(y+event_shift[1])%height) if event_shift else (x,y)
            if (blocks[ny*width+nx]&0xC00)!=(original['blocks'][y*original['width']+x]&0xC00): raise ValueError('NPC 与出口格的碰撞需保留')
    if border_fill is not None and (type(border_fill) is not int or not 0<=border_fill<=65535 or (border_fill&1023) not in valid): raise ValueError('无效图外填充')
    graphics=dict(tiles=[],palettes=[])
    if mounted:
        generated+=[dict(entries=[0]*8,attributes=0)]*(mounted['start']-(640+len(info['metatiles_secondary'].read_bytes())//16+len(generated)))
        generated+=mounted['metatiles'];graphics=mounted['graphics']
    graphics=__import__('studio_map_palettes').graphics(info,graphics)
    value=dict(original,width=width,height=height,blocks=blocks,border_pattern=border_pattern,extra=extra,custom_tilesets=mounts,graphics=graphics,metatiles=generated,border_fill=border_fill,tileset=studio_layouts.source_signature(info))
    if trim:
        value['material_trim']=copy.deepcopy(trim)
        value['source_tileset']=studio_material_trim.packet(info)
        studio_material_trim.validate(__import__(__name__),name,value,heal_values)
    else:
        value.pop('material_trim',None);value.pop('source_tileset',None)
    if palettes:value['palette_overrides']=palettes
    else:value.pop('palette_overrides',None)
    if tileset_map is not None:value.update(tileset_map=tileset_map,tileset_revision=tileset_revision)
    studio_ferry_ports.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):value})
    studio_heal_locations.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):value})
    studio_new_game.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):value})
    studio_credits_timeline.validate_scopes(__import__(__name__),{**(heal_values or {}),('maps',name):value,**({('credits-timeline','overview'):timeline_value} if timeline_value is not None else {})})
    studio_map_delete = __import__('studio_map_delete')
    studio_map_delete.protect_destination(ROOT,name,value,events)
    studio_layouts.put(ROOT,name,value)
    return map_revision(map_info(name))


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


def remap_mount_blocks(value,old,new):
    old_ids={v:(p['id'],key) for p in old['packs'] for key,v in p['metatiles'].items()}
    new_ids={(p['id'],key):v for p in new['packs'] for key,v in p['metatiles'].items()}
    def block(b):
        key=old_ids.get(b&1023)
        if key is None:return b
        if key not in new_ids:raise ValueError('挂载素材仍被地图或图外边界使用，请先替换引用')
        return (b&~1023)|new_ids[key]
    value['blocks']=[block(b) for b in value['blocks']]
    if value.get('border_pattern'):value['border_pattern']['blocks']=[block(b) for b in value['border_pattern']['blocks']]
    if value.get('border_fill') is not None:value['border_fill']=block(value['border_fill'])


def unmount_asset(name,layout,bundle_id):
    value=copy.deepcopy(layout)
    if value.get('source_document'):
        import johto_editor_model as model
        doc=value['source_document'];mounts=doc.get('custom_tilesets',[])
        if not any(b['id']==bundle_id for b in mounts):raise ValueError('此素材未挂载到洞穴')
        if any(c['asset']==bundle_id for c in doc.get('custom_cells',[])):raise ValueError('洞穴仍有此素材的放置，请先擦除或替换')
        doc['custom_tilesets']=[b for b in mounts if b['id']!=bundle_id];model.validate(doc);p=model.preview(doc)
        if p['errors']:raise ValueError('；'.join(p['errors']))
        info=map_info(name);base=dict(value,width=info['width'],height=info['height'],blocks=[b[0] for b in struct.iter_unpack('<H',info['map'].read_bytes())]);value=model.source_layout(base,doc);value['source_document']=doc
    else:
        info=studio_tilesets.info(__import__(__name__),map_info(name),value);mounts=value.get('custom_tilesets',[])
        if not any(b['id']==bundle_id for b in mounts):raise ValueError('此素材未挂载到地图')
        old=studio_assets.compile_mounts(info,value.get('extra',[]),mounts);value['custom_tilesets']=[b for b in mounts if b['id']!=bundle_id];new=studio_assets.compile_mounts(info,value.get('extra',[]),value['custom_tilesets']);remap_mount_blocks(value,old,new)
    return value


def mount_asset(name,layout,bundle_id,bundle=None,info=None):
    if layout.get('source_document'):
        import studio_cave_mounts as mounts,johto_editor_model as model
        value=copy.deepcopy(layout);doc=value['source_document'];bundle=copy.deepcopy(bundle or studio_assets.read(ROOT,bundle_id)['value'])
        if bundle['id']!=bundle_id:raise ValueError('素材集标识不一致')
        bundle={k:v for k,v in bundle.items() if k not in ('sprites','tileset_animations','player_sheets','window_frames','ui_icons')};bundle['sprites']=[]
        doc['custom_tilesets']=[b for b in doc.get('custom_tilesets',[]) if b['id']!=bundle_id]+[bundle];model.validate(doc);p=model.preview(doc)
        if p['errors']:raise ValueError('；'.join(p['errors']))
        value=model.source_layout(value,doc);value['source_document']=doc
        info=studio_tilesets.info(__import__(__name__),map_info(name),value);image,valid=atlas(info,mounts=doc['custom_tilesets']);compiled=studio_assets.compile_mounts(info,[],doc['custom_tilesets'])
        return dict(value=value,atlas=png(image),layers=metatile_layers(info,[],doc['custom_tilesets']),foreground_atlas=png(atlas(info,foreground=True,mounts=doc['custom_tilesets'])[0]),valid=valid,custom_start=compiled['start'],custom_packs=compiled['packs'])

    info=studio_tilesets.info(__import__(__name__),map_info(name) if info is None else info,layout);value=json.loads(json.dumps(layout));extra=value.get('extra',[])
    old=studio_assets.compile_mounts(info,extra,value.get('custom_tilesets',[]))
    bundle=studio_assets.read(ROOT,bundle_id)['value'] if bundle is None else bundle;studio_assets.validate(bundle)
    if bundle['id']!=bundle_id:raise ValueError('素材集标识不一致')
    bundle={k:v for k,v in bundle.items() if k not in ('sprites','tileset_animations','player_sheets','window_frames','ui_icons')};bundle['sprites']=[]
    mounts=[b for b in value.get('custom_tilesets',[]) if b['id']!=bundle_id]+[bundle]
    new=studio_assets.compile_mounts(info,extra,mounts)
    remap_mount_blocks(value,old,new)
    value['custom_tilesets']=mounts
    image,valid=atlas(info,extra,mounts=mounts)
    return dict(value=value,atlas=png(image),layers=metatile_layers(info,extra,mounts),foreground_atlas=png(atlas(info,extra,foreground=True,mounts=mounts)[0]),valid=valid,custom_start=new['start'],custom_packs=new['packs'])


def preview_mounts(name,value):
    info=studio_tilesets.info(__import__(__name__),map_info(name),value);mounts=value.get('custom_tilesets',[])
    mounted=studio_assets.compile_mounts(info,value.get('extra',[]),mounts) if mounts else None
    image,valid=atlas(info,value.get('extra'),mounts=mounts)
    return dict(atlas=png(image),layers=metatile_layers(info,value.get('extra'),mounts),foreground_atlas=png(atlas(info,value.get('extra'),foreground=True,mounts=mounts)[0]),valid=valid,custom_start=mounted['start'] if mounted else 1024,custom_packs=mounted['packs'] if mounted else [],extra_start=640+len(info['metatiles_secondary'].read_bytes())//16,terrain=studio_terrain.brushes(info),material_groups=studio_terrain.material_groups(info,valid),prefabs=prefab_library(info),door_tiles=[i for i,a in studio_terrain.definitions(info)[1].items() if a&511==0x69])


def new_map_value(name,template,width,height,fill,kind='tiles',registry=None):
    if kind not in ('tiles','cave'):raise ValueError('地图制作方式应为 tiles 或 cave')
    if kind=='cave':
        import studio_cave_source as cave_source
        if template not in (None,cave_source.TEMPLATE):raise ValueError('独立洞穴使用 MtMoon_1F 原生素材源')
        doc=cave_source.create(name,width,height)
        info=map_info(cave_source.TEMPLATE);_,valid=atlas(info)
        base=new_map_value(name,cave_source.TEMPLATE,width,height,valid[0]|0x3000)
        return cave_source.geometry(base,doc)
    if not isinstance(name,str) or not re.fullmatch(r'[A-Za-z][A-Za-z0-9_]{0,79}',name):raise ValueError('地图标识使用英文字母开头、字母数字或下划线，最长 80 字符')
    registry=map_registry() if registry is None else registry
    if name in registry or name in studio_layouts.reserved_map_ids(ROOT) or name in studio_layouts.document(ROOT).get('aliases',{}):raise FileExistsError('地图标识已存在或已保留为旧存档别名')
    if template not in registry or registry[template].get('template_map'):raise ValueError('请选择一个原生地图作为素材模板')
    if any(type(n) is not int or not 1<=n<=255 for n in (width,height)) or width*height>16384:raise ValueError('地图宽高应为 1–255，总格数最多 16384')
    info=registry[template];_,valid=atlas(info)
    if type(fill) is not int or not 0<=fill<=65535 or fill&1023 not in valid:raise ValueError('填充图块不在所选素材模板中')
    value=dict(template_map=template,width=width,height=height,blocks=[fill]*(width*height),extra=[],custom_tilesets=[],metatiles=[],border_fill=fill,tileset=studio_layouts.source_signature(info),events_json=json.dumps(dict(objects=[],warps=[],coord_events=[],bg_events=[],connections=[])))
    return value

def create_map(name,template,width,height,fill,kind='tiles'):
    value=new_map_value(name,template,width,height,fill,kind)
    if value.get('source_document'):value.update(__import__('studio_cave_source').compile(value['source_document']))
    studio_layouts.put(ROOT,name,value)
    return dict(id=name)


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

