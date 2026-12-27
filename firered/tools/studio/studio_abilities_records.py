"""Authored ability records with explicit supported entry behavior."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
from studio_moves import STATS
DAMAGE_TYPES=('ANY',)+tuple('TYPE_'+n for n in 'NORMAL FIGHTING FLYING POISON GROUND ROCK BUG GHOST STEEL MYSTERY FIRE WATER GRASS ELECTRIC PSYCHIC ICE DRAGON DARK'.split())
HEAL_FIELDS=('entry_heal_percent','turn_end_heal_percent','damage_taken_heal_percent','damage_dealt_heal_percent')

def path(studio):return studio.ROOT/'assets/editor/abilities.json'
def library(studio):
    p=path(studio)
    return json.loads(p.read_text()) if p.exists() else dict(version=1,abilities={})

def validate(studio,key,value):
    if not isinstance(key,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',key):raise ValueError('特性标识需要大写字母、数字或下划线')
    native=json.loads((studio.ROOT/'assets/summary/ability_text.json').read_text())
    if key in native or key=='NONE':raise ValueError('不能覆盖原生特性')
    return validate_value(value)

def validate_value(value):
    if not isinstance(value,dict) or not {'display','description','on_entry'}<=set(value) or set(value)-({'display','description','on_entry','on_turn_end','damage_rules','on_damage_taken','on_damage_dealt','damage_taken_filter','damage_dealt_filter'}|set(HEAL_FIELDS)):raise ValueError('特性需要显示名称、说明和登场效果')
    for field,limit in [('display',12),('description',32)]:
        text=value[field]
        if not isinstance(text,str) or not text.strip() or len(text)>limit or any(ord(c)<32 or ord(c)==127 for c in text):raise ValueError(f'{field} 需要 1–{limit} 个可显示字符')
    for trigger in ('on_entry','on_turn_end','on_damage_taken','on_damage_dealt'):validate_changes(value.get(trigger,[]))
    for field in HEAL_FIELDS:
        heal=value.get(field,0)
        if type(heal) is not int or not 0<=heal<=100:raise ValueError('回复比例需要 0–100 的整数')
    for name,trigger in [('damage_taken_filter','on_damage_taken'),('damage_dealt_filter','on_damage_dealt')]:
        if name in value:
            if not value.get(trigger) and not value.get(trigger.removeprefix('on_')+'_heal_percent'):raise ValueError('命中条件需要对应的能力变化或回复效果')
            rule=value[name]
            if not isinstance(rule,dict) or set(rule)!={'chance_percent','contact','move_type','category','hp_at_most_percent'}:raise ValueError('命中条件字段不完整或含有未知字段')
            if rule['contact'] not in ('any','contact','non_contact') or rule['move_type'] not in DAMAGE_TYPES or rule['category'] not in ('any','physical','special'):raise ValueError('未知接触条件、招式属性或伤害类别')
            for key in ('chance_percent','hp_at_most_percent'):
                if type(rule[key]) is not int or not 1<=rule[key]<=100:raise ValueError('概率与 HP 条件需要 1–100 的整数')
    validate_damage_rules(value.get('damage_rules',[]))
    if not value['on_entry'] and not value.get('on_turn_end') and not any(value.get(k,0)>0 for k in HEAL_FIELDS) and not value.get('damage_rules') and not value.get('on_damage_taken') and not value.get('on_damage_dealt'):raise ValueError('至少配置一个触发效果')
    return value

def validate_damage_rules(rules):
    if not isinstance(rules,list) or len(rules)>8:raise ValueError('伤害规则最多 8 项')
    for rule in rules:
        if not isinstance(rule,dict) or set(rule)!={'direction','move_type','category','hp_at_most_percent','multiplier_percent'}:raise ValueError('伤害规则字段不完整或含有未知字段')
        if rule['direction'] not in ('outgoing','incoming') or rule['category'] not in ('any','physical','special') or rule['move_type'] not in DAMAGE_TYPES:raise ValueError('未知伤害方向、类别或招式属性')
        if type(rule['hp_at_most_percent']) is not int or not 1<=rule['hp_at_most_percent']<=100:raise ValueError('HP 条件需要 1–100 的整数')
        if type(rule['multiplier_percent']) is not int or not 1<=rule['multiplier_percent']<=400 or rule['multiplier_percent']==100:raise ValueError('伤害倍率需要 1–400 的整数，100 表示无变化，请移除该规则')

def validate_changes(changes):
    if not isinstance(changes,list) or not 0<=len(changes)<=7:raise ValueError('每个触发时机最多 7 项能力变化')
    seen=set()
    for change in changes:
        if not isinstance(change,dict) or set(change)!={'stat','stages'}:raise ValueError('每项需要 stat 和 stages')
        stat,stages=change['stat'],change['stages']
        if not isinstance(stat,str) or stat not in STATS or stat in seen:raise ValueError('能力项未知或重复')
        if type(stages) is not int or not -6<=stages<=6 or stages==0:raise ValueError('变化等级需要 -6 至 6，不能为 0')
        seen.add(stat)

def create(studio,key,value):
    validate(studio,key,value)
    if key in library(studio)['abilities']:raise FileExistsError('特性标识已存在')
    return copy.deepcopy(value)

def save(studio,key,value,expected):
    validate(studio,key,value);p=path(studio);raw=p.read_bytes();doc=json.loads(raw);rows=doc['abilities']
    if rows.get(key,{}).get('studio_retired'):raise ValueError('特性已退役，不能修改或复用')
    if expected=='new':
        if key in rows:raise FileExistsError('特性标识已存在')
        if len(rows)>=256:raise ValueError('自定义特性数量上限为 256')
    elif key not in rows or studio.revision(raw)!=expected:raise FileExistsError('特性数据已变化，请重新载入')
    rows[key]=copy.deepcopy(value)
    return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))

def read(studio,key):
    p=path(studio);raw=p.read_bytes();rows=json.loads(raw)['abilities']
    return dict(value=copy.deepcopy(rows.get(key)),revision=studio.revision(raw) if key in rows else 'new',source=str(p.relative_to(studio.ROOT)),choices=dict(stat=list(STATS),damage_type=list(DAMAGE_TYPES)),resources=dict(cards=[]))
