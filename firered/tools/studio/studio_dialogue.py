"""Executable dialogue templates shared by the editor and AI proposals."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re
import studio_gifts

def label(value):
    if not isinstance(value,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',value):
        raise ValueError('脚本和文本标签需要 1–128 个英文字母、数字或下划线，不能以数字开头')
    return value

def script(name,text):
    label(name);label(text)
    return dict(gap=None,runnable=True,stmts={name:[
        ['lock',[]],['faceplayer',[]],['msgbox',[text,'MSGBOX_DEFAULT']],['release',[]],['end',[]]
    ]})

def validate(name,value,texts):
    label(name)
    try:text=value['stmts'][name][2][1][0]
    except (KeyError,IndexError,TypeError):raise ValueError('新脚本必须使用完整的 NPC 对话模板') from None
    if value!=script(name,text):raise ValueError('新脚本必须使用完整的 NPC 对话模板')
    if text not in texts:raise ValueError('对话文本标签不存在：'+text)
    return value


def trainer_script(name,trainer,intro,defeat,after,not_enough=None):
    for value in (name,trainer,intro,defeat,after):label(value)
    args=['TRAINER_'+trainer,intro,defeat]
    if not_enough is not None:label(not_enough);args.append(not_enough)
    return dict(gap=None,runnable=True,stmts={name:[
        ['lock',[]],['faceplayer',[]],
        ['trainerbattle_double' if not_enough is not None else 'trainerbattle_single',args],
        ['msgbox',[after,'MSGBOX_DEFAULT']],['release',[]],['end',[]]
    ]})


def trainer_template(name,value):
    try:
        commands=value['stmts'][name];cmd,args=commands[2]
        if cmd not in ('trainerbattle_single','trainerbattle_double'):return None
        if len(args)!=(4 if cmd=='trainerbattle_double' else 3):return None
        ref,intro,defeat=args[:3];trainer=ref.removeprefix('TRAINER_');after=commands[3][1][0]
        not_enough=args[3] if cmd=='trainerbattle_double' else None
        if value!=trainer_script(name,trainer,intro,defeat,after,not_enough):return None
        return trainer,[intro,defeat,after]+([not_enough] if not_enough is not None else []),not_enough is not None
    except (KeyError,IndexError,ValueError,TypeError,AttributeError):return None


def state_actions(actions):
    if not isinstance(actions,list) or len(actions)>32:raise ValueError('每个分支最多 32 个剧情状态动作')
    commands=[]
    for action in actions:
        if not isinstance(action,dict):raise ValueError('剧情动作格式无效')
        kind=action.get('kind');name=action.get('name')
        if kind not in ('setvar','setflag','clearflag'):raise ValueError('不支持的剧情动作')
        if set(action)!=({'kind','name','value'} if kind=='setvar' else {'kind','name'}):raise ValueError('剧情动作字段无效')
        prefix='VAR_' if kind=='setvar' else 'FLAG_'
        if not isinstance(name,str) or not re.fullmatch(prefix+r'[A-Z0-9_]{1,100}',name):raise ValueError('剧情变量或标记名称无效')
        args=[name]
        if kind=='setvar':
            number=action['value']
            if type(number) is not int or not 0<=number<=65535:raise ValueError('剧情变量值需要 0–65535')
            args.append(str(number))
        commands.append([kind,args])
    return commands

def decode_actions(commands):
    actions=[]
    for kind,args in commands:
        action=dict(kind=kind,name=args[0])
        if kind=='setvar':action['value']=int(args[1])
        actions.append(action)
    if state_actions(actions)!=commands:raise ValueError('剧情动作指令无效')
    return actions

def choice_script(name,question,yes,no,yes_actions=None,no_actions=None):
    for ref in (name,name+'_Yes',name+'_No',question,yes,no):label(ref)
    end=lambda text,actions:[['msgbox',[text,'MSGBOX_DEFAULT']],*state_actions(actions if actions is not None else []),['release',[]],['end',[]]]
    return dict(gap=None,runnable=True,stmts={name:[['lock',[]],['faceplayer',[]],
        ['msgbox',[question,'MSGBOX_YESNO']],['goto_if_eq',['VAR_RESULT','1',name+'_Yes']],
        ['goto',[name+'_No']]],name+'_Yes':end(yes,yes_actions),name+'_No':end(no,no_actions)})

def choice_template(name,value):
    try:
        question=value['stmts'][name][2][1][0]
        yes=value['stmts'][name+'_Yes'][0][1][0];no=value['stmts'][name+'_No'][0][1][0]
        yes_actions=decode_actions(value['stmts'][name+'_Yes'][1:-2]);no_actions=decode_actions(value['stmts'][name+'_No'][1:-2])
        if value==choice_script(name,question,yes,no,yes_actions,no_actions):return [question,yes,no]
    except (KeyError,IndexError,TypeError,ValueError):pass
    return None


def condition_script(name,condition,matched,otherwise):
    for ref in (name,name+'_Match',name+'_Else',matched,otherwise):label(ref)
    if not isinstance(condition,dict):raise ValueError('需要剧情条件')
    kind=condition.get('kind')
    if kind=='flag':
        if set(condition)!={'kind','name'}:raise ValueError('标记条件字段无效')
        state_actions([dict(kind='setflag',name=condition.get('name'))])
        jump=['goto_if_set',[condition['name'],name+'_Match']]
    elif kind=='variable':
        if set(condition)!={'kind','name','value'}:raise ValueError('变量条件字段无效')
        state_actions([dict(kind='setvar',name=condition.get('name'),value=condition.get('value'))])
        jump=['goto_if_eq',[condition['name'],str(condition['value']),name+'_Match']]
    else:raise ValueError('条件类型需要 flag 或 variable')
    end=lambda text:[['msgbox',[text,'MSGBOX_DEFAULT']],['release',[]],['end',[]]]
    return dict(gap=None,runnable=True,stmts={name:[['lock',[]],['faceplayer',[]],jump,['goto',[name+'_Else']]],name+'_Match':end(matched),name+'_Else':end(otherwise)})

def condition_template(name,value):
    try:
        kind,args=value['stmts'][name][2]
        if kind=='goto_if_set':condition=dict(kind='flag',name=args[0])
        elif kind=='goto_if_eq':condition=dict(kind='variable',name=args[0],value=int(args[1]))
        else:return None
        matched=value['stmts'][name+'_Match'][0][1][0];otherwise=value['stmts'][name+'_Else'][0][1][0]
        if value==condition_script(name,condition,matched,otherwise):return [matched,otherwise]
    except (KeyError,IndexError,TypeError,ValueError):pass
    return None


def validate_script(name,value,texts,trainers,items=()):
    choice=choice_template(name,value) or condition_template(name,value)
    if choice:
        for text in choice:
            if text not in texts:raise ValueError("对话文本标签不存在："+text)
        return value
    gift=studio_gifts.template(name,value)
    if gift:
        item,quantity,labels=gift
        if item not in {i['name'] for i in items}:raise ValueError('赠送道具不存在：'+item)
        for text in labels:
            if text not in texts:raise ValueError('对话文本标签不存在：'+text)
        return value
    template=trainer_template(name,value)
    if template:
        trainer,labels,double=template
        row=next((t for t in trainers if t['id']==trainer and not t.get('studio_retired')),None)
        if row is None:raise ValueError('训练师不存在：'+trainer)
        if bool(row.get('double_battle'))!=double:raise ValueError('战斗模板与训练师单双打设置不一致')
        if double and len(row.get('party',[]))<2:raise ValueError('双打训练师至少需要两只宝可梦')
        for text in labels:
            if text not in texts:raise ValueError('对话文本标签不存在：'+text)
        return value
    return validate(name,value,texts)


def trainer_binding(name,value,sight=0):
    if type(sight) is not int or not 0<=sight<=15:raise ValueError('训练师视线距离需要 0–15 格')
    template=trainer_template(name,value)
    if not template:return {}
    return dict(trainer_id=template[0],trainer_type='TRAINER_TYPE_NORMAL' if sight else 'TRAINER_TYPE_NONE',trainer_sight_or_berry_tree_id=str(sight))
