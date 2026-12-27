"""Movement sequence authoring using the existing runtime instruction format."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
DIRECTIONS={'up':('上',0,-1),'down':('下',0,1),'left':('左',-1,0),'right':('右',1,0)}


def options():
    out=[]
    for family,label,frames,distance in [('face','面向',0,0),('walk','行走',16,1),('walk_slow','慢走',24,1),('walk_slower','缓步',32,1),('walk_slowest','极慢走',160,1),('walk_fast','快走',8,1),('walk_faster','快速移动',4,1),('walk_in_place','原地踏步',16,0),('walk_in_place_slow','原地慢踏步',32,0),('walk_in_place_fast','原地快踏步',8,0),('jump','跳跃',16,1),('jump_2','跳两格',32,2),('jump_in_place','原地跳跃',16,0),('slide','滑动',2,1),('player_run','跑步',8,1)]:
        for d,(title,dx,dy) in DIRECTIONS.items():out.append(dict(id=f'{family}_{d}',label=f'{label} · {title}',frames=frames,dx=dx*distance,dy=dy*distance))
    # Include native aliases as well: opening an existing sequence must not
    # require replacing a supported runtime instruction with a different name.
    for d,(title,dx,dy) in DIRECTIONS.items():
        for family,label,frames in [('walk_in_place_normal','原地踏步',16),('walk_in_place_faster','原地快速踏步',4),('walk_in_place_slower','原地缓踏步',32),('walk_in_place_slowest','原地极慢踏步',32)]:
            out.append(dict(id=f'{family}_{d}',label=f'{label} · {title}',frames=frames,dx=0,dy=0))
        out.append(dict(id=f'face_{d}_fast',label=f'立即面向 · {title}',frames=0,dx=0,dy=0))
        out.append(dict(id=f'player_run_{d}_slow',label=f'跑步（慢动画） · {title}',frames=8,dx=dx,dy=dy))
        for turn,(turn_title,_,_) in DIRECTIONS.items():
            out.append(dict(id=f'jump_in_place_{d}_{turn}',label=f'原地跳跃 · {title} → {turn_title}',frames=16,dx=0,dy=0))
    for id,label,frames in [('nurse_joy_bow','护士鞠躬',48),('cut_tree','树木砍断动画',56),('rock_smash_break','岩石碎裂动画',64)]:
        out.append(dict(id=id,label=label,frames=frames,dx=0,dy=0))
    for n in range(256):out.append(dict(id=f'delay_{n}',label=f'停顿 {n} 帧',frames=n,dx=0,dy=0))
    for id,label in [('face_player','面向玩家'),('face_away_player','背向玩家'),('face_original_direction','恢复原朝向'),('emote_exclamation_mark','感叹号'),('emote_question_mark','问号'),('emote_double_exclamation_mark','双感叹号'),('emote_smile','微笑'),('emote_x','叉号'),('set_invisible','隐藏'),('set_visible','显示'),('disable_anim','暂停行走动画'),('restore_anim','恢复行走动画'),('step_end','结束')]:
        out.append(dict(id=id,label=label,frames=0,dx=0,dy=0))
    return out


def labels(root,state):
    doc=state['docs'][root/'assets/movements.json']
    return set(doc['common'])|{id for values in doc['maps'].values() for id in values}


def validate(root,state,id,value):
    if any(id in values for values in state['docs'][root/'assets/movements.json']['maps'].values()):raise ValueError('公共移动序列不能与地图专用序列同名')
    validate_sequence(value)


def validate_sequence(value):
    if not isinstance(value,list) or not 1<=len(value)<=1024 or any(not isinstance(v,str) for v in value):raise ValueError('移动序列需要 1–1024 条动作')
    allowed={v['id'] for v in options()}
    if any(v not in allowed for v in value):raise ValueError('移动序列包含尚未支持编辑的动作')
    if value[-1]!='step_end' or 'step_end' in value[:-1]:raise ValueError('移动序列必须以唯一的 step_end 结束')


def validate_map(root,state,map_id,value,deleted=False):
    import json,re
    if map_id not in state['registry'] and not deleted:raise ValueError('地图专用移动序列需要存在的地图')
    if not isinstance(value,dict) or len(value)>1024:raise ValueError('地图移动序列需要标识到动作列表，最多1024组')
    before=json.loads((root/'assets/movements.json').read_text())['maps'].get(map_id,{})
    common=state['docs'][root/'assets/movements.json']['common']
    for label,sequence in value.items():
        if not isinstance(label,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',label):raise ValueError('移动序列标识无效')
        if label in common and label not in before:raise ValueError('地图移动序列不能遮蔽公共序列')
        # Preserve untouched native instructions that Studio cannot yet author.
        if sequence!=before.get(label):validate_sequence(sequence)
    removed=set(before)-set(value)
    if removed:
        # Conservative for cross-map scripts: a shared branch may execute in
        # several maps. Keep referenced local labels unless callers are edited
        # in the same transaction, rather than silently falling back elsewhere.
        import studio_authoring
        for path,doc in state['docs'].items():
            if path==root/'assets/movements.json':continue
            for _,text in studio_authoring.strings(doc):
                if text in removed:raise ValueError('地图移动序列仍被引用：'+text)
        for events in state['events'].values():
            for _,text in studio_authoring.strings(events):
                if text in removed:raise ValueError('地图移动序列仍被引用：'+text)


# Transaction authoring and record editors retain independent validated APIs.
def __getattr__(name):
    import studio_movements_records as records
    return getattr(records,name)

_transaction_validate = validate
def validate(*args, **kwargs):
    import studio_movements_records as records
    if len(args) == 1 and not kwargs:
        return records.validate(*args, **kwargs)
    return _transaction_validate(*args, **kwargs)


def read(studio,key):
    import studio_movements_records as records
    return records.read(studio,key if '/' in key else 'common/'+key)


def save(studio,key,value,expected):
    import studio_movements_records as records
    return records.save(studio,key if '/' in key else 'common/'+key,value,expected)
