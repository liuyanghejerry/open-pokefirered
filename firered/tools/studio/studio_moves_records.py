"""Append-only move records and animation bindings, shared by Studio and AI."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re

def identifier(name):
    if not isinstance(name,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',name):raise ValueError('招式标识需要 1–64 个大写字母、数字或下划线，以字母开头')

STAT_EFFECT = 'EFFECT_STUDIO_STAT'
STATS = ('attack', 'defense', 'speed', 'sp_atk', 'sp_def', 'accuracy', 'evasion')

def validate_stat_change(value):
    config=value.get('stat_change')
    if value.get('effect')!=STAT_EFFECT:
        if 'stat_change' in value:raise ValueError('能力变化配置只能用于自定义能力变化效果')
        return
    configs=config if isinstance(config,list) else [config]
    if not 1<=len(configs)<=7:raise ValueError('能力变化需要 1–7 项')
    seen=set()
    for config in configs:
        if not isinstance(config,dict) or set(config)!={'stat','stages'}:raise ValueError('能力变化需要 stat 和 stages')
        if config['stat'] not in STATS or config['stat'] in seen:raise ValueError('能力项未知或重复')
        seen.add(config['stat'])
        if type(config['stages']) is not int or not -6<=config['stages']<=6 or config['stages']==0:raise ValueError('变化等级需要 -6 至 6，不能为 0')
    if value.get('power')!=0 or value.get('secondary_effect_chance')!=0:raise ValueError('能力变化招式的威力和追加效果概率需要为 0')
    target=value.get('target')
    if type(value.get('target_user')) is not bool or target not in (0,8,16) or value['target_user']!=(target==16):raise ValueError('能力变化目标与目标标记不一致')
    if target!=16 and any(c['stages']>0 for c in configs):raise ValueError('当前对手目标仅支持降低能力')

def with_description(studio,value,text=None):
    result=copy.deepcopy(value)
    path=studio.ROOT/'assets/summary/move_text.json'
    if text is None:text=json.loads(path.read_text()) if path.exists() else {}
    result.setdefault('description',text.get(value['name'],''))
    result.setdefault('display','')
    return result

def native_display(root,name):
    path=root/'assets/easy_chat/words.json'
    key=lambda s:s.replace('_','').replace(' ','').replace('-','')
    if path.exists():
        for group in json.loads(path.read_text()):
            if group['id'] in ('MOVE_1','MOVE_2'):
                for word in group['words']:
                    if key(word)==key(name):return word
    return name

def validate_display(studio,text):
    if not isinstance(text,str) or len(text)>12 or text!=text.strip() or '\n' in text:raise ValueError('招式显示名称最多12个字符，不允许换行或首尾空格')
    if not text:return
    charmap=json.loads((studio.ROOT/'assets/font/charmap.json').read_text());widths=(studio.ROOT/'assets/font/latin_widths.bin').read_bytes()
    if any(c not in charmap for c in text):raise ValueError('招式显示名称包含字体不支持的字符')
    if sum(widths[charmap[c]] for c in text)>72:raise ValueError('招式显示名称不能超过72像素')

def validate_description(studio,text):
    if not isinstance(text,str) or len(text)>512 or len(text.split('\n'))>4:raise ValueError('招式说明最多四行、512 字符')
    if not text:return
    path=studio.ROOT/'assets/font/charmap.json'
    widths_path=studio.ROOT/'assets/font/latin_widths.bin'
    charmap=json.loads(path.read_text());widths=widths_path.read_bytes()
    for line in text.split('\n'):
        if any(c not in charmap for c in line):raise ValueError('招式说明包含游戏字体不支持的字符')
        if sum(widths[charmap[c]] for c in line)>108:raise ValueError('招式说明每行不能超过108像素；请手动换行')

def stat_shape(old,value):
    shape=copy.deepcopy(old);shape.pop('stat_change',None)
    if 'stat_change' in value:shape['stat_change']=copy.deepcopy(value['stat_change'])
    for field in ('description','display'):
        if field in value and field not in shape:shape[field]=value[field]
    return shape

def validate(studio,value,extra_animations=()):
    if not isinstance(value,dict):raise ValueError('招式需要对象')
    import studio_move_removal
    studio_move_removal.reject_retired(studio,value)
    if value.get('studio_retired'):raise ValueError('不能编辑或恢复已退役招式')
    identifier(value.get('name'))
    if 'description' in value:validate_description(studio,value['description'])
    if 'display' in value:validate_display(studio,value['display'])
    moves=studio.table_root('moves')[3]
    shape=copy.deepcopy(moves[0]);shape['name']=value['name']
    shape.pop('animation',None)
    if 'animation' in value:
        animations=json.loads((studio.ROOT/'assets/move_anims.json').read_text())['moves']
        if value['animation'] not in animations and value['animation'] not in extra_animations:raise ValueError('招式动画不存在')
        shape['animation']=value['animation']
    validate_stat_change(value)
    studio.validate_shape(stat_shape(shape,value),value);studio.validate_references(value)
    if value['effect'] not in {m['effect'] for m in moves}|{STAT_EFFECT}:raise ValueError('未知招式效果')
    if not 1<=value['pp']<=64 and not (value['pp']==0 and any(m['name']==value['name'] and m['pp']==0 for m in moves)):raise ValueError('新招式 PP 需要 1–64')
    if value['secondary_effect_chance']>100:raise ValueError('追加效果概率需要 0–100')

def normalize_animation(studio,value):
    if 'animation' not in value:return value
    value=copy.deepcopy(value)
    moves=studio.table_root('moves')[3]
    document=json.loads((studio.ROOT/'assets/move_anims.json').read_text());entries=document['moves']
    if value['animation'] in document.get('studio_sources',{}) or value['animation'] in document.get('studio_programs',{}):return value
    chosen=value['animation']
    if chosen in entries and any(m['name']==chosen and 'animation' in m for m in moves):
        value['animation']=next((m['name'] for m in moves if 'animation' not in m and entries.get(m['name'],{}).get('entry')==entries[chosen]['entry']),chosen)
    return value


def create(studio,name,template,changes=None):
    identifier(name)
    if any(m['name']==name for m in studio.table_root('moves')[3]):raise FileExistsError('招式标识已存在')
    old=studio.read_record('moves',str(template))['value']
    if old is None:raise ValueError('招式模板不存在')
    value=copy.deepcopy(old);value.update(name=name,display='',animation=old.get('animation',old['name']))
    if changes is not None:
        if not isinstance(changes,dict) or set(changes)-(set(value)|{'stat_change','description'}) or 'name' in changes:raise ValueError('无效招式修改字段')
        value.update(copy.deepcopy(changes))
    value=normalize_animation(studio,value)
    validate(studio,value)
    return value

def save(studio,key,value,expected,animation_programs=None):
    animation_programs=animation_programs or {}
    value=normalize_animation(studio,value)
    path,raw,doc,moves=studio.table_root('moves')
    if expected=='new':
        identifier(key)
        if value.get('name')!=key:raise ValueError('招式标识与目标不一致')
        if any(m['name']==key for m in moves):raise FileExistsError('招式标识已存在')
        index=len(moves)
    else:
        if studio.revision(raw)!=expected:raise FileExistsError('招式表已改变，请重新载入')
        index=int(key) if str(key).isdigit() else next((i for i,m in enumerate(moves) if m['name']==key),-1)
        if not 0<=index<len(moves):raise ValueError('未知招式')
        shape=copy.deepcopy(moves[index]);shape.setdefault('animation',shape['name'])
        studio.validate_shape(stat_shape(shape,value),value)
    validate(studio,value,animation_programs)
    preserve_source=index<len(moves) and 'animation' not in moves[index]
    if index==len(moves):moves.append(copy.deepcopy(value))
    else:moves[index]=copy.deepcopy(value)
    animation_path=studio.ROOT/'assets/move_anims.json';animation_raw=animation_path.read_bytes();animations=json.loads(animation_raw)
    if 'animation' in value:
        # Preserve native source art before remapping its runtime entry.
        if preserve_source and value['name'] in animations['moves']:
            animations.setdefault('studio_sources',{}).setdefault(value['name'],copy.deepcopy(animations['moves'][value['name']]))
        chosen=value['animation']
        fallback=animation_programs.get(chosen,{}).get('template') if chosen not in animations['moves'] else chosen
        if fallback not in animations['moves']:raise ValueError('独立动画需与新招式一起保存；请使用保存全部草稿')
        entry=copy.deepcopy(animations['moves'][chosen] if chosen in animations.get('studio_programs',{}) else animations.get('studio_sources',{}).get(fallback,animations['moves'][fallback]));entry['id']=index
        animations['moves'][value['name']]=entry
        if expected=='new' and value['animation'] in animations.get('studio_programs',{}):
            source=copy.deepcopy(animations.get('studio_sources',{}).get(value['animation'],entry));source['id']=index
            animations.setdefault('studio_sources',{})[value['name']]=source
    if animations.get('studio_programs'):
        import studio_move_animations
        studio_move_animations.rebind(animations,moves)
    payload=(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode()
    revision=studio.write_checked(path,payload,studio.revision(raw))
    try:
        if 'animation' in value:studio.write_checked(animation_path,(json.dumps(animations,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(animation_raw))
    except Exception:
        if path.read_bytes()==payload:path.write_bytes(raw)
        raise
    return revision
