"""Move creation preserves indices and registers an existing animation script."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
import studio_move_animation

FLAGS=('protect_affected','makes_contact','target_user','magic_coat','snatch','mirror_move','kings_rock')

def attach(root,state,digest):
    path=root/'assets/move_anims.json';raw=path.read_bytes()
    state['docs'][path]=json.loads(raw);digest.update(raw)
    validate_identities(root,state)

def options(root,state):
    rows=state['tables']['moves'];anims=state['docs'][root/'assets/move_anims.json']
    return dict(delayed_attack_runtime=dict(effect='EFFECT_FUTURE_SIGHT',double_battle=True,counter=3,per_target_slot=True,damage='stored at use',held_conditions='current at landing',observation='future_attacks'),multi_hit_runtime=dict(double_battle=True,effects=['EFFECT_MULTI_HIT','EFFECT_DOUBLE_HIT','EFFECT_TWINEEDLE','EFFECT_TRIPLE_KICK'],variable_hits=[2,3,4,5],variable_weights=[3,3,1,1],triple_kick_power='base power times strike number',triple_kick_accuracy='each strike',ordinary_accuracy='first strike only',pp='once per move',stop=['faint','endured lethal hit'],single_battle_strikes=True,single_battle_visuals="per-strike target HP, ROUGH_SKIN attacker damage and SHELL_BELL/held recovery snapshots; animation and replay verified",single_battle_observation="hp_display",single_battle_complete=False),animation_sequence=studio_move_animation.schema(state['assets']),custom_moves=list(anims.get('custom_moves',[])),types=state['docs'][root/'assets/pokedex.json']['types'],effects=sorted({m['effect'] for m in rows}),animations=sorted(anims['moves']))

def template(root,state,id,new_id):
    row=next((r for r in state['tables']['moves'] if r['name']==id),None)
    if row is None or row.get('studio_retired'):raise ValueError('招式模板不存在或已删除')
    row=copy.deepcopy(row);row['name']=new_id;row['animation_source']=row.get('animation_source',id)
    return row

def validate(root,state,id):
    rows=state['tables']['moves'];v=next(r for r in rows if r.get('name')==id)
    if not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',id):raise ValueError('招式标识需要大写字母、数字和下划线')
    required={'name','power','move_type','type_id','accuracy','pp','effect','secondary_effect_chance','priority','target',*FLAGS}
    if not required<=set(v) or set(v)-required-{'animation_source','animation_steps','display_name','description'}:raise ValueError('招式字段不完整或含未知字段')
    label=v.get('display_name')
    if label is not None:
        from studio_ui import font
        glyphs=font(root)
        if not isinstance(label,str) or not 1<=len(label)<=12 or label!=label.strip() or any(c not in glyphs for c in label):
            raise ValueError('招式显示名需要游戏字体支持的 1–12 个字符，首尾不留空白；null 恢复默认')
        if sum(glyphs[c]['width'] for c in label)>72:raise ValueError('招式显示名超过 72 像素，请缩短名称')
    description=v.get('description')
    if description is not None:
        from studio_ui import font
        glyphs=font(root)
        if not isinstance(description,str) or len(description)>512 or not 1<=len(description.split('\n'))<=4:
            raise ValueError('招式说明最多 4 行')
        if any(any(c not in glyphs for c in line) or sum(glyphs[c]['width'] for c in line)>104 for line in description.split('\n')):
            raise ValueError('招式说明每行最多 104 像素，且必须使用游戏字体')
    for key,lo,hi in [('power',0,255),('accuracy',0,100),('pp',1,255),('secondary_effect_chance',0,100),('priority',-128,127)]:
        if type(v[key]) is not int or not lo<=v[key]<=hi:raise ValueError(f'招式 {key} 需要 {lo}–{hi}')
    if any(type(v[k]) is not bool for k in FLAGS):raise ValueError('招式开关需要布尔值')
    types=state['docs'][root/'assets/pokedex.json']['types']
    if not isinstance(v['move_type'],str) or v['move_type'] not in types or v['type_id']!=types[v['move_type']] or type(v['type_id']) is not int:raise ValueError('招式属性与属性编号不一致')
    native=json.loads((root/'assets/pokedex.json').read_text())['moves']
    if not isinstance(v['effect'],str) or v['effect'] not in {r['effect'] for r in native}:raise ValueError('招式效果尚未注册')
    if type(v['target']) is not int or v['target'] not in (0,1,2,4,8,16,32,64):raise ValueError('招式目标类型无效')
    anims=state['docs'][root/'assets/move_anims.json'];source=v.get('animation_source',id)
    if 'animation_steps' in v:
        anims['moves'][id]=studio_move_animation.register(root,state,v)
        return
    # Resolve from the saved registry so operation order cannot alter the source.
    original=json.loads((root/'assets/move_anims.json').read_text())
    def resolve(name,seen):
        if not isinstance(name,str) or name in seen:raise ValueError('招式动画来源不存在或循环引用')
        if name in anims.get('aliases',{}):raise ValueError('动画来源使用已迁移的旧招式标识')
        authored=next((r for r in rows if r['name']==name and 'animation_steps' in r),None)
        if authored is not None:return studio_move_animation.register(root,state,authored)
        entry=original['moves'].get(name)
        if entry:return entry
        for previous,target in anims.get('aliases',{}).items():
            if target==name and previous in original['moves']:return original['moves'][previous]
        row=next((row for row in rows if row['name']==name),None)
        if row is None or row.get('animation_source',name)==name:raise ValueError('招式动画来源不存在')
        return resolve(row.get('animation_source'),seen|{name})
    entry=resolve(source,set())
    if entry['entry'] not in anims['labels']:raise ValueError('招式动画来源不存在')
    anims['moves'][id]=dict(id=next(i for i,r in enumerate(rows) if r['name']==id),entry=entry['entry'])


def register_identity(root,state,id,create):
    doc=state['docs'][root/'assets/move_anims.json']
    if id in doc.get('aliases',{}) or id in doc.get('retired',{}):raise ValueError('招式标识已保留为旧存档别名，不能复用')
    if create:
        custom=doc.setdefault('custom_moves',[])
        if id not in custom:custom.append(id)


def validate_identities(root,state):
    doc=state['docs'][root/'assets/move_anims.json']
    custom=doc.get('custom_moves',[]);aliases=doc.get('aliases',{});retired=doc.get('retired',{})
    names={row['name'] for row in state['tables']['moves']}
    if not isinstance(custom,list) or any(not isinstance(name,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',name) or name not in names for name in custom) or len(set(custom))!=len(custom):
        raise ValueError('自制招式登记需要不重复的现有招式标识')
    if not isinstance(aliases,dict):raise ValueError('招式别名目录必须是对象')
    if not isinstance(retired,dict):raise ValueError('已删除招式目录必须是对象')
    rows=state['tables']['moves']
    for name,policy in retired.items():
        if not isinstance(name,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',name) or name in custom or not isinstance(policy,dict) or set(policy)!={'index','save_policy'}:
            raise ValueError('已删除招式策略无效')
        index=policy['index']
        if type(index) is not int or not 0<=index<len(rows) or rows[index]!=tombstone(name):raise ValueError('已删除招式必须保留原编号的空记录')
        if policy['save_policy']!='forget':raise ValueError('删除招式需要明确 forget 旧存档策略')
        if name in doc.get('moves',{}):raise ValueError('已删除招式不能保留动画绑定')
    if any(row.get('studio_retired') and row['name'] not in retired for row in rows):raise ValueError('招式占位记录缺少删除策略')
    for old,new in aliases.items():
        if not isinstance(old,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',old):raise ValueError('旧招式标识无效')
        if old in names or not isinstance(new,str) or new not in set(custom)|set(retired) or new in aliases:
            raise ValueError('招式别名必须直接指向现有自制招式，旧标识不可复用')


def tombstone(name):
    return dict(name=name,power=0,move_type='TYPE_NORMAL',type_id=0,accuracy=0,pp=0,effect='EFFECT_HIT',secondary_effect_chance=0,priority=0,target=0,studio_retired=True,**{key:False for key in FLAGS})


# Transaction authoring and record editors retain independent validated APIs.
def __getattr__(name):
    import studio_moves_records as records
    return getattr(records,name)

_transaction_validate = validate
def validate(*args, **kwargs):
    import studio_moves_records as records
    if bool(args) and hasattr(args[0], 'ROOT'):
        return records.validate(*args, **kwargs)
    return _transaction_validate(*args, **kwargs)
