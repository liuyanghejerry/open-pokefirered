"""Append-only NPC authoring preserves existing object indices and script identities."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import re
from itertools import permutations
import studio_dialogue
import studio_resources
import studio_ow

MOVEMENT_LABELS={'MOVEMENT_TYPE_FACE_'+d:'固定朝向 · '+label for d,label in [('DOWN','下'),('UP','上'),('LEFT','左'),('RIGHT','右')]}
MOVEMENT_LABELS.update({'MOVEMENT_TYPE_'+name:label for name,label in [
    ('LOOK_AROUND','原地环顾'),('ROTATE_CLOCKWISE','原地顺时针转向'),('ROTATE_COUNTERCLOCKWISE','原地逆时针转向'),
    ('WANDER_AROUND','范围内随机走动'),('WANDER_UP_AND_DOWN','纵向随机走动 · 先向上'),('WANDER_DOWN_AND_UP','纵向随机走动 · 先向下'),
    ('WANDER_LEFT_AND_RIGHT','横向随机走动 · 先向左'),('WANDER_RIGHT_AND_LEFT','横向随机走动 · 先向右'),
    ('WALK_UP_AND_DOWN','向上往返至出生点'),('WALK_DOWN_AND_UP','向下往返至出生点'),
    ('WALK_LEFT_AND_RIGHT','向左往返至出生点'),('WALK_RIGHT_AND_LEFT','向右往返至出生点')]})
MOVEMENT_LABELS.update({'MOVEMENT_TYPE_WALK_SEQUENCE_'+'_'.join(route):'巡线路径 · '+' → '.join({'UP':'上','RIGHT':'右','DOWN':'下','LEFT':'左'}[d] for d in route) for route in permutations(('UP','RIGHT','DOWN','LEFT'))})
MOVEMENTS=list(MOVEMENT_LABELS)


def identify(events):
    """Explicitly add missing authoring names and preserve runtime template IDs."""
    result=copy.deepcopy(events);objects=result.get('objects',[]);retired=result.get('retired_objects',[])
    if not isinstance(objects,list) or any(not isinstance(n,dict) for n in objects):raise ValueError('NPC 列表格式错误')
    numbers=[n.get('object_id') if n.get('object_id') is not None else i+1 for i,n in enumerate(objects)]
    retired_numbers=[n.get('object_id') for n in retired]
    if any(type(n) is not int or not 1<=n<=254 for n in numbers+retired_numbers) or len(set(numbers+retired_numbers))!=len(numbers+retired_numbers):raise ValueError('NPC 编号冲突或超出 1–254；不能通过重编号修复')
    names=[n.get('local_id') for n in objects+retired if n.get('local_id') not in (None,'')]
    if any(not isinstance(name,str) for name in names) or len(set(names))!=len(names):raise ValueError('已有 NPC 标识无效或重复')
    used=set(names)
    for number,event in zip(numbers,objects):
        if event.get('local_id') in (None,''):
            base=f'LOCALID_STUDIO_NATIVE_{number}';name=base;suffix=2
            while name in used:name=f'{base}_{suffix}';suffix+=1
            event['local_id']=name;used.add(name)
        if event.get('object_id') is None:event['object_id']=number
    return result


def identity_shape(old,value):
    """Allow only the deterministic identity addition; normal fields stay guarded."""
    before=old.get('objects',[]);after=value.get('objects',[])
    if not isinstance(after,list):raise ValueError('NPC 列表格式错误')
    adding_names=any(a.get('local_id') in (None,'') and b.get('local_id') not in (None,'') for a,b in zip(before,after))
    adding_numbers=len(after)>=len(before) and any(a.get('object_id') is None and b.get('object_id') is not None for a,b in zip(before,after))
    adding=adding_names or adding_numbers
    if not adding:return copy.deepcopy(old)
    if len(after)<len(before):raise ValueError('请先保存 NPC 稳定标识，再执行删除')
    expected=identify(old)
    for original,event in zip(expected.get('objects',[]),after):
        if any(original.get(k)!=event.get(k) for k in ('local_id','object_id')):raise ValueError('NPC 标识必须按原编号建立，不能改名或重编号')
    return expected

def ranges(args):
    values={k:args.get(k,0) for k in ('movement_range_x','movement_range_y')}
    if any(type(v) is not int or not 0<=v<=255 for v in values.values()):raise ValueError('NPC 活动范围需要 0–255 的整数')
    return values

def visibility_flag(value):
    if value=='0':return value
    if not isinstance(value,str) or not re.fullmatch(r'FLAG_[A-Z0-9_]{1,100}',value):raise ValueError('NPC 隐藏标记需要 FLAG_ 名称，或 0（始终出现）')
    return value

def graphics(root,bundles=()):
    source=(root/'crates/firered-data/src/sprites_gen.rs').read_text()
    return ['OBJ_EVENT_GFX_'+name.upper() for name in re.findall(r'name: "([^"]+)"',source)
            if (root/'assets/sprites'/(name+'.bin')).is_file()]+['OBJ_EVENT_GFX_'+n.upper() for n in studio_ow.sheets(root,bundles)]

def options(root,bundles=()):
    ids=graphics(root,bundles)
    cards=studio_resources.npc_sprites(root,dict(objects=[dict(graphics_id=g,x=0,y=0,movement_type=MOVEMENTS[0]) for g in ids]),bundles)
    return dict(graphics=[dict(id=g,**card) for g,card in zip(ids,cards)],movements=MOVEMENTS,movement_labels=MOVEMENT_LABELS)

def next_object_id(objects,retired=()):
    ids=[n.get('object_id',i+1) for i,n in enumerate(objects)]+[n['object_id'] for n in retired]
    if any(type(v) is not int or not 1<=v<=254 for v in ids) or len(set(ids))!=len(ids):
        raise ValueError('NPC 编号必须为互不重复的 1–254 整数')
    result=max(ids,default=0)+1
    if result>254:raise ValueError('NPC 编号空间已满')
    return result

def create(root,args,layout,events,scripts,bundles=(),preserve_id=False):
    local=studio_dialogue.label(args.get('local_id'))
    if local in ('LOCALID_PLAYER','LOCALID_NONE'):raise ValueError('此 NPC 标识保留给玩家或空对象')
    objects=events.get('objects',[])
    if len(objects)>=254:raise ValueError('地图最多 254 个 NPC，保留玩家对象编号')
    if any(n.get('local_id')==local for n in objects):raise ValueError('NPC local_id 已存在')
    if any(n.get('local_id')==local for n in events.get('retired_objects',[])):raise ValueError('此 NPC 名称已退役，请使用新名称')
    x,y=args.get('x'),args.get('y')
    if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('NPC 坐标超出地图')
    if any((e.get('x'),e.get('y'))==(x,y) for group in ('objects','warps') for e in events.get(group,[])):raise ValueError('NPC 位置与已有角色或出口重叠')
    block=layout['blocks'][y*layout['width']+x]
    if block&0xC00:raise ValueError('NPC 必须放在可通行的地面')
    gfx=args.get('graphics_id')
    if gfx not in graphics(root,bundles):raise ValueError('未知 NPC 外观')
    movement=args.get('movement_type',MOVEMENTS[0])
    if movement not in MOVEMENTS:raise ValueError('未知或未支持的 NPC 移动方式')
    script=args.get('script');studio_dialogue.label(script)
    if script not in scripts or not scripts[script].get('runnable'):raise ValueError('NPC 必须绑定已存在且可执行的脚本')
    elevation=args.get('elevation',block>>12)
    if type(elevation) is not int or not 0<=elevation<=15:raise ValueError('NPC 高度应为 0–15')
    number=next_object_id(objects,events.get('retired_objects',[]))
    if preserve_id:
        requested=args.get('object_id',number)
        if type(requested)is not int or not number<=requested<=254:raise ValueError('新增 NPC 编号冲突、重排或越界')
        number=requested
    result=dict(local_id=local,object_id=number,type='object',graphics_id=gfx,x=x,y=y,elevation=elevation,
                movement_type=movement,**ranges(args),
                trainer_type='TRAINER_TYPE_NONE',trainer_sight_or_berry_tree_id='0',script=script,flag=visibility_flag(args.get('flag','0')))

    if args.get('prize_counter') is not None:
        if args['prize_counter'] not in ('mons','tms','items'):raise ValueError('未知奖品柜台类型')
        result['prize_counter']=args['prize_counter']
    sight=args.get('sight',int(args.get('trainer_sight_or_berry_tree_id','0')))
    binding=studio_dialogue.trainer_binding(script,scripts[script],sight)
    if sight and not binding:raise ValueError('主动挑战需要训练师战斗模板')
    result.update(binding)
    return result
