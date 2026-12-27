"""Executable authored consumables; native table indices remain stable."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
import firered_studio as studio
import studio_abilities

KINDS=['none','heal','cure','revive','pp','vitamin','pp_up','x_stat','ball','teach','evolution','repel','escape','level_up']
STATUSES=['ALL','POISON','BURN','FREEZE','SLEEP','PARALYSIS']
BALL_ART=['POKE_BALL','GREAT_BALL','ULTRA_BALL','MASTER_BALL','SAFARI_BALL','NET_BALL','DIVE_BALL','NEST_BALL','REPEAT_BALL','TIMER_BALL','LUXURY_BALL','PREMIER_BALL']
BALL_RULES=['fixed','net','nest','repeat','timer']
STATS=['attack','defense','speed','sp_atk','accuracy']

def template(state,id,new_id):
    row=next((r for r in state['tables']['items'] if r['name']==id),None)
    if row is None or row.get('studio_retired'):raise ValueError('道具模板不存在或已删除')
    row=copy.deepcopy(row);row['name']=new_id;row['icon_source']=row.get('icon_source',id)
    if 'studio_effect' not in row:
        effect=dict(kind='none')
        if row.get('heal') or id=='MAX_POTION':effect=dict(kind='heal',amount=row.get('heal',1),full=id in ('FULL_RESTORE','MAX_POTION'),cure_all=id=='FULL_RESTORE')
        if row.get('cures'):effect=dict(kind='cure',status=row['cures'])
        if id in ('REVIVE','MAX_REVIVE'):effect=dict(kind='revive',full=id=='MAX_REVIVE')
        if id in ('ETHER','MAX_ETHER','ELIXIR','MAX_ELIXIR'):effect=dict(kind='pp',amount=10,full=id.startswith('MAX_'),all='ELIXIR' in id)
        if id in ('PP_UP','PP_MAX'):effect=dict(kind='pp_up',max=id=='PP_MAX')
        vitamins=['HP_UP','PROTEIN','IRON','CARBOS','CALCIUM','ZINC']
        if id in vitamins:effect=dict(kind='vitamin',stat=vitamins.index(id))
        x=['X_ATTACK','X_DEFEND','X_SPEED','X_SPECIAL','X_ACCURACY']
        if id in x:effect=dict(kind='x_stat',stat=STATS[x.index(id)])
        if row.get('pocket')=='POKE_BALLS':effect=dict(kind='ball',base=row.get('ball_bonus',10),bonus=40 if id in ('TIMER_BALL','NEST_BALL') else 30,rule={'NET_BALL':'net','REPEAT_BALL':'repeat','NEST_BALL':'nest','TIMER_BALL':'timer'}.get(id,'fixed'),guaranteed=id=='MASTER_BALL',art_source=id if id in BALL_ART else 'POKE_BALL')
        if row.get('teach'):
            machine=int(id[2:])+(50 if id.startswith('HM') else 0) if re.fullmatch(r'(TM|HM)\d{2}',id) else None
            compatible=[name for name,nums in state['docs'][studio.ROOT/'assets/tmhm_learnsets.json'].items() if machine in nums]
            effect=dict(kind='teach',move_name=row['teach'],all_species=False,species=compatible,consume=not id.startswith('HM'))
        if id.endswith('_STONE') or id=='THUNDERSTONE':effect=dict(kind='evolution',consume=True,force=True)
        if id in ('REPEL','SUPER_REPEL','MAX_REPEL'):effect=dict(kind='repel',steps={'REPEL':100,'SUPER_REPEL':200,'MAX_REPEL':250}[id],consume=True)
        if id=='ESCAPE_ROPE':effect=dict(kind='escape',all_maps=False,maps=[m['name'] for m in json.loads((studio.ROOT/'assets/maps/index.json').read_text())['maps'] if m.get('map_type')=='MAP_TYPE_UNDERGROUND'],consume=True)
        if id=='RARE_CANDY':effect=dict(kind='level_up',consume=True)
        row['studio_effect']=effect
    return row

def validate_held(root,id,held,consume=False):
    if type(consume) is not bool:raise ValueError('携带回复后消耗开关需要布尔值')
    if consume and (not isinstance(held,list) or not any(isinstance(r,dict) and r.get('kind') in ('turn_end_heal','after_hit_heal') for r in held)):raise ValueError('消耗式携带道具需要回复规则')
    if not isinstance(held,list):raise ValueError('携带效果需要规则列表')
    if held:
        if not id.startswith('STUDIO_'):raise ValueError('自制携带效果需要 STUDIO_ 道具标识，避免叠加原生硬编码效果')
        studio_abilities.validate_rules(root,[dict(r,kind='turn_end_heal') if isinstance(r,dict) and r.get('kind')=='after_hit_heal' else r for r in held])
        if any(r['kind'] not in ('damage_dealt','damage_taken','turn_end_heal','after_hit_heal') for r in held):raise ValueError('携带规则支持伤害倍率、受击回复和回合末回复')


def validate(state,id):
    rows=state['tables']['items'];v=next(r for r in rows if r.get('name')==id)
    if not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',id):raise ValueError('道具标识需要大写字母、数字和下划线')
    normalized=lambda s:re.sub(r"[_ '\"]",'',s).upper()
    if sum(normalized(r['name'])==normalized(id) for r in rows)>1:raise ValueError('道具标识与已有名称归一化后重复')
    for key,limit in [('display',128),('description',4096)]:
        if not isinstance(v.get(key),str) or not 1<=len(v[key])<=limit:raise ValueError('道具'+key+'不能为空或过长')
    if type(v.get('price')) is not int or not 0<=v['price']<=65535:raise ValueError('道具价格需要 0–65535')
    source=v.get('icon_source');donor=next((r for r in studio.table_root('items')[3] if r['name']==source),None)
    if donor is None or donor.get('icon_source'):raise ValueError('道具图标来源需要原生道具')
    validate_held(studio.ROOT,id,v.get('studio_held',[]),v.get('studio_held_consume',False))
    rule=v.get('studio_effect')
    if not isinstance(rule,dict) or rule.get('kind') not in KINDS:raise ValueError('道具行为类型无效')
    kind=rule['kind'];fields={'none':[],'heal':['amount','full','cure_all'],'cure':['status'],'revive':['full'],'pp':['amount','full','all'],'vitamin':['stat'],'pp_up':['max'],'x_stat':['stat'],'ball':['base','bonus','rule','guaranteed','art_source'],'teach':['move_name','all_species','species','consume'],'evolution':['consume','force'],'repel':['steps','consume'],'escape':['all_maps','maps','consume'],'level_up':['consume']}[kind]
    if set(rule)!={'kind',*fields}:raise ValueError('道具行为字段不完整或多余')
    for key in ('full','all','max','cure_all','guaranteed','all_species','consume','force','all_maps'):
        if key in rule and type(rule[key]) is not bool:raise ValueError('道具行为开关必须是布尔值')
    if 'amount' in rule and (type(rule['amount']) is not int or not 1<=rule['amount']<=65535):raise ValueError('恢复数量需要 1–65535')
    if kind=='cure' and rule['status'] not in STATUSES:raise ValueError('治疗状态无效')
    if kind=='vitamin' and (type(rule['stat']) is not int or not 0<=rule['stat']<=5):raise ValueError('努力值属性无效')
    if kind=='x_stat' and rule['stat'] not in STATS:raise ValueError('战斗提升属性无效')
    if kind=='ball':
        if any(type(rule[k]) is not int or not 1<=rule[k]<=255 for k in ('base','bonus')):raise ValueError('捕获倍率需要 1–255（十分之一倍）')
        if rule['rule'] not in BALL_RULES or rule['art_source'] not in BALL_ART:raise ValueError('精灵球规则或动画来源无效')
        if rule['rule']!='fixed' and rule['bonus']<rule['base']:raise ValueError('条件倍率上限不能小于基础倍率')
    if kind=='teach':
        if rule['move_name'] not in [m['name'] for m in state['tables']['moves']]:raise ValueError('教学招式不存在')
        if not isinstance(rule['species'],list) or any(not isinstance(n,str) or n not in [m['name'] for m in state['tables']['species']] for n in rule['species']):raise ValueError('教学兼容物种不存在')
        if len(set(rule['species']))!=len(rule['species']):raise ValueError('教学兼容物种重复')
        if not rule['all_species'] and not rule['species']:raise ValueError('教学道具至少需要一种兼容物种')
    if kind=='repel' and (type(rule['steps']) is not int or not 1<=rule['steps']<=65535):raise ValueError('驱虫持续步数需要 1–65535')
    if kind=='escape':
        if not isinstance(rule['maps'],list) or any(not isinstance(n,str) or n not in state['registry'] for n in rule['maps']):raise ValueError('逃脱道具地图不存在')
        if len(set(rule['maps']))!=len(rule['maps']):raise ValueError('逃脱地图重复')
        if not rule['all_maps'] and not rule['maps']:raise ValueError('逃脱道具至少需要一个允许地图')
    # Derived routes are owned by the behavior, never copied from an unrelated template.
    v.update(item_type='BAG_MENU' if kind in ('none','x_stat') else 'PARTY_MENU',field_use_func='FieldUseFunc_OakStopsYou' if kind in ('none','x_stat') else 'FieldUseFunc_Medicine',pocket='ITEMS',battle_usage=0 if kind in ('none','vitamin','pp_up') else 1)
    for key in ('heal','cures','ball_bonus','teach'):v.pop(key,None)
    if kind=='heal':v['heal']=999 if rule['full'] else rule['amount']
    if kind=='cure':v['cures']=rule['status']

    if kind=='ball':v.update(pocket='POKE_BALLS',item_type='BAG_MENU',field_use_func='FieldUseFunc_OakStopsYou',battle_usage=2,ball_bonus=rule['base'])

    if kind in ('teach','evolution'):
        v.update(battle_usage=0,field_use_func='FieldUseFunc_EvoItem' if kind=='evolution' else None)
        if kind=='teach':v['teach']=rule['move_name']

    if kind in ('repel','escape'):v.update(item_type='FIELD',battle_usage=0,field_use_func='FieldUseFunc_Repel' if kind=='repel' else 'FieldUseFunc_EscapeRope')
    if kind=='level_up':v.update(battle_usage=0,field_use_func='FieldUseFunc_RareCandy')


def identity_path(root):return root/'assets/editor/items.json'

def attach(root,state,digest):
    path=identity_path(root);raw=path.read_bytes() if path.exists() else b''
    state['docs'][path]=json.loads(raw) if raw else dict(version=1,custom_items=[],aliases={})
    digest.update(raw);validate_identities(root,state)

def normalized_id(name):return re.sub(r"[_ '\"]",'',name).upper()

def register_identity(root,state,id,create):
    doc=state['docs'][identity_path(root)]
    if any(normalized_id(id)==normalized_id(old) for old in set(doc.get('aliases',{}))|set(doc.get('retired',{}))):
        raise ValueError('道具标识已保留为旧存档别名或已删除标识，不能复用')
    if create:
        custom=doc.setdefault('custom_items',[])
        if id not in custom:custom.append(id)

def validate_identities(root,state):
    doc=state['docs'][identity_path(root)]
    if not isinstance(doc,dict) or doc.get('version')!=1:raise ValueError('道具身份目录版本无效')
    names={row['name'] for row in state['tables']['items']}
    custom=doc.get('custom_items',[]);aliases=doc.get('aliases',{});retired=doc.get('retired',{})
    valid=lambda name:isinstance(name,str) and re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',name)
    if not isinstance(custom,list) or any(not valid(name) or name not in names for name in custom) or len(set(custom))!=len(custom):
        raise ValueError('自制道具登记需要不重复的现有道具标识')
    if not isinstance(aliases,dict):raise ValueError('道具别名目录必须是对象')
    if not isinstance(retired,dict):raise ValueError('已删除道具目录必须是对象')
    rows=state['tables']['items']
    for name,policy in retired.items():
        if not valid(name) or name in custom or not isinstance(policy,dict) or set(policy)!={'index','save_policy','capture_ball'}:
            raise ValueError('已删除道具策略无效')
        index=policy['index']
        if type(index) is not int or not 0<=index<len(rows) or rows[index]!=tombstone(name):
            raise ValueError('已删除道具必须保留原编号的空记录')
        if policy['save_policy']!='discard' or policy['capture_ball'] not in BALL_ART:
            raise ValueError('删除需明确丢弃旧存档道具并指定原生捕获球外观')
    if any(row.get('studio_retired') and row['name'] not in retired for row in rows):raise ValueError('删除占位记录缺少迁移策略')
    reserved=set();current={normalized_id(name) for name in names}

    for old,new in aliases.items():
        if not valid(old):raise ValueError('旧道具标识无效')
        key=normalized_id(old)
        if key in current or key in reserved or not isinstance(new,str) or new not in set(custom)|set(retired) or new in aliases:
            raise ValueError('道具别名必须直接指向现有自制道具，旧标识不可复用或冲突')
        reserved.add(key)


def tombstone(name):
    return dict(name=name,display='???',price=0,battle_usage=0,item_type='UNUSED',field_use_func=None,pocket=None,description='',studio_retired=True)


# Transaction authoring and record editors retain independent validated APIs.
def __getattr__(name):
    import studio_items_records as records
    return getattr(records,name)

_transaction_validate = validate
def validate(*args, **kwargs):
    import studio_items_records as records
    if bool(args) and hasattr(args[0], 'ROOT'):
        return records.validate(*args, **kwargs)
    return _transaction_validate(*args, **kwargs)
