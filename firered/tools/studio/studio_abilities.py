"""Composable custom ability rules; native abilities remain engine-defined."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import re


def path(root):return root/'assets/editor/abilities.json'

def attach(root,state,digest):
    p=path(root);raw=p.read_bytes() if p.exists() else b''
    doc=json.loads(raw) if raw else dict(version=1,abilities={})
    if doc.get('version')!=1 or not isinstance(doc.get('abilities'),dict):raise ValueError('自制特性目录格式无效')
    state['docs'][p]=doc;state['tables']['abilities']=doc['abilities'];digest.update(str(p).encode()+raw)
    validate_aliases(root,state)

def template():return dict(name='NEW ABILITY',description='Boosts matching damage.',rules=[dict(kind='damage_dealt',move_type=None,category='any',hp_at_most=100,percent=150)])

def native_ids(root):return set(json.loads((root/'assets/summary/ability_text.json').read_text()))|{'NONE'}

def validate(root,id,value):
    if not isinstance(id,str) or not re.fullmatch(r'STUDIO_[A-Z0-9_]{1,64}',id) or id in native_ids(root):raise ValueError('自制特性需要唯一 STUDIO_大写标识，不能覆盖原生特性')
    if not isinstance(value,dict) or set(value)!={'name','description','rules'}:raise ValueError('特性需要 name / description / rules')
    for key,limit in [('name',18),('description',34)]:
        text=value[key]
        if not isinstance(text,str) or not 1<=len(text)<=limit or any(not 32<=ord(c)<=126 for c in text):raise ValueError(f'{key} 需要 1–{limit} 个游戏可显示的 ASCII 字符')
    validate_rules(root,value['rules'])

def validate_rules(root,rules):
    types=set(json.loads((root/'assets/pokedex.json').read_text())['types'])
    if not isinstance(rules,list) or not 1<=len(rules)<=8:raise ValueError('自制特性需要 1–8 条效果规则')
    weather_count=0
    for r in rules:
        if isinstance(r,dict) and r.get('kind') in ('entry_stat','turn_end_stat'):
            if set(r)!={'kind','stat','stages','hp_at_most'} or r['stat'] not in ('attack','defense','speed','sp_atk','sp_def','accuracy','evasion'):raise ValueError('能力规则需要 kind / stat / stages / hp_at_most，stat 必须为有效能力')
            if type(r['stages']) is not int or r['stages']==0 or not -6<=r['stages']<=6:raise ValueError('能力变化需要 -6 至 6 的非零整数')
            if type(r['hp_at_most']) is not int or not 1<=r['hp_at_most']<=100:raise ValueError('能力规则 HP 阈值需要 1–100%')
            continue
        if isinstance(r,dict) and r.get('kind')=='entry_weather':
            weather_count+=1
            if weather_count>1:raise ValueError('每个特性最多一条登场天气规则')
            if set(r)!={'kind','weather','turns'} or r['weather'] not in ('rain','sun','sandstorm','hail'):raise ValueError('天气规则需要 kind / weather / turns，天气为 rain / sun / sandstorm / hail')
            if type(r['turns']) is not int or not 0<=r['turns']<=8:raise ValueError('天气持续回合需要 0–8；0 为持续至被其他天气替换')
            continue
        if isinstance(r,dict) and r.get('kind') in ('entry_heal','turn_end_heal'):
            if set(r)-{'self_status'}!={'kind','hp_at_most','percent'}:raise ValueError('回复规则需要 kind / hp_at_most / percent，可选 self_status')
            if 'self_status' in r and r['self_status'] not in ('any','healthy','afflicted','poison','burn','paralysis','sleep','freeze'):raise ValueError('回复异常状态条件无效')
            if any(type(r[k]) is not int or not 1<=r[k]<=100 for k in ('hp_at_most','percent')):raise ValueError('回复规则的 HP 阈值和最大 HP 回复比例需要 1–100%')
            continue
        if not isinstance(r,dict) or set(r)-{'weather','self_status','opponent_status','opponent_hp_at_least','opponent_hp_at_most'}!={'kind','move_type','category','hp_at_most','percent'}:raise ValueError('伤害规则字段无效')
        low,high=r.get('opponent_hp_at_least',0),r.get('opponent_hp_at_most',100)
        if type(low) is not int or type(high) is not int or not 0<=low<=high<=100 or high<1:raise ValueError('对手 HP 范围需要整数百分比：0–100% 下限、1–100% 上限，且下限不高于上限')
        for field in ('self_status','opponent_status'):
            if field in r and r[field] not in ('any','healthy','afflicted','poison','burn','paralysis','sleep','freeze'):raise ValueError('异常状态条件无效：'+field)
        if 'weather' in r and r['weather'] not in ('any','clear','rain','sun','sandstorm','hail'):raise ValueError('伤害天气条件无效')
        if r['kind'] not in ('damage_dealt','damage_taken') or r['move_type'] is not None and (not isinstance(r['move_type'],str) or r['move_type'] not in types) or r['category'] not in ('any','physical','special'):raise ValueError('伤害规则的时机、属性或类别无效')
        if type(r['hp_at_most']) is not int or not 1<=r['hp_at_most']<=100 or type(r['percent']) is not int or not 1<=r['percent']<=400:raise ValueError('HP 阈值需要 1–100%，伤害倍率需要 1–400%')


def validate_aliases(root,state):
    doc=state['docs'][path(root)];aliases=doc.get('aliases',{})
    if not isinstance(aliases,dict):raise ValueError('特性别名需要对象')
    for old,new in aliases.items():
        if not isinstance(old,str) or not re.fullmatch(r'STUDIO_[A-Z0-9_]{1,64}',old) or old in doc['abilities'] or old in native_ids(root) or not isinstance(new,str) or new not in set(doc['abilities'])|native_ids(root):
            raise ValueError('特性旧存档别名必须直接指向现有特性，旧标识不能复用')


def _migrate(root,state,old,new,remove=False):
    import copy
    import studio_species
    rows=state['tables']['abilities'];doc=state['docs'][path(root)];aliases=doc.setdefault('aliases',{})
    if old not in rows:raise ValueError('仅现有自制特性可迁移')
    if remove:
        if not isinstance(new,str) or new==old or new in aliases or new not in native_ids(root) and not re.fullmatch(r'STUDIO_[A-Z0-9_]{1,64}',new):raise ValueError('删除特性必须指定有效且不同的替代特性')
    else:
        validate(root,new,rows[old])
        if new in rows or new in aliases:raise ValueError('特性标识已存在或保留为旧存档别名')
    targets={old}|{name for name,target in aliases.items() if target==old}
    if not remove:targets.add(new)
    def mentions(value):
        if isinstance(value,str):return value in targets
        if isinstance(value,list):return any(mentions(v) for v in value)
        if isinstance(value,dict):return any(k in targets or mentions(v) for k,v in value.items())
        return False
    # Reject unknown dependencies before moving anything; prose is not a typed reference.
    for source,value in state['docs'].items():
        if source in (path(root),root/'assets/text/lines.json',root/'assets/pokedex_entries.json'):continue
        scan=copy.deepcopy(value)
        if source==root/'assets/pokedex.json':
            for mon in scan['species']:mon.pop('abilities',None)
        if mentions(scan):raise ValueError('特性仍被未支持迁移的资源引用：'+str(source.relative_to(root)))
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs']:continue
        value=json.loads(source.read_text())
        if mentions(value):raise ValueError('特性仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any(match.group(1) in targets for match in re.finditer(r'"(STUDIO_[A-Z0-9_]+)"',text)):raise ValueError('特性仍被引擎代码引用：'+str(source.relative_to(root)))
    changed={('abilities',old),('abilities',new)}
    for mon in state['tables']['species']:
        if old in mon['abilities']:
            mon['abilities']=[new if a==old else a for a in mon['abilities']];changed.add(('pokemon',mon['name']))
    value=rows.pop(old)
    if not remove:rows[new]=value
    for key,value in list(aliases.items()):
        if value==old:aliases[key]=new
    aliases[old]=new
    state['tables']['pokemon']={r['name']:studio_species.record(root,state,r['name']) for r in state['tables']['species'] if not r.get('studio_retired')}
    if not remove:validate_aliases(root,state)
    return changed


def rename(root,state,old,new):
    return _migrate(root,state,old,new)


def delete(root,state,id,replacement):
    return _migrate(root,state,id,replacement,remove=True)


# Transaction authoring and record editors retain independent validated APIs.
def __getattr__(name):
    import studio_abilities_records as records
    return getattr(records,name)

_transaction_path = path
def path(*args, **kwargs):
    import studio_abilities_records as records
    if bool(args) and hasattr(args[0], 'ROOT'):
        return records.path(*args, **kwargs)
    return _transaction_path(*args, **kwargs)

_transaction_validate = validate
def validate(*args, **kwargs):
    import studio_abilities_records as records
    if len(args)>=3 and isinstance(args[2],dict) and 'on_entry' in args[2] and not hasattr(args[0],'ROOT'):
        from types import SimpleNamespace
        return records.validate(SimpleNamespace(ROOT=args[0]),args[1],args[2],**kwargs)
    if bool(args) and hasattr(args[0], 'ROOT'):
        return records.validate(*args, **kwargs)
    return _transaction_validate(*args, **kwargs)
