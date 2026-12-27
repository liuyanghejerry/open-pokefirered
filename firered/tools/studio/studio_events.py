"""Append map interactions without renumbering existing events."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re

GROUPS={'sign':'bg_events','trigger':'coord_events'}

def update(group,index,changes,layout,events,scripts):
    kinds={'bg_events':('sign','studio_sign'),'coord_events':('trigger','studio_trigger')}
    if group not in kinds:raise ValueError('只支持告示牌或踩格事件更新')
    rows=events.get(group,[])
    if type(index) is not int or not 0<=index<len(rows):raise ValueError('事件编号不存在')
    old=rows[index];native,authored=kinds[group]
    if old.get('type') not in (native,authored):raise ValueError('该事件类型需要专用编辑器')
    allowed={'x','y','script','elevation'}|({'var','var_value'} if group=='coord_events' else set())
    if not isinstance(changes,dict) or not changes or set(changes)-allowed or set(changes)-set(old):raise ValueError('事件修改字段无效')
    event={**old,**changes}
    x,y=event.get('x'),event.get('y')
    if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('事件坐标超出地图')
    if any(i!=index and (e.get('x'),e.get('y'))==(x,y) for i,e in enumerate(rows)):raise ValueError('同类事件位置重叠')
    if group=='coord_events' and (x,y)!=(old.get('x'),old.get('y')) and layout['blocks'][y*layout['width']+x]&0xC00:raise ValueError('坐标触发器必须放在可通行地面')
    if 'elevation' in event and (type(event['elevation']) is not int or not 0<=event['elevation']<=15):raise ValueError('高度应为 0–15')
    if 'script' in changes or old.get('type')==authored:
        known={**events,group:rows[:index]+rows[index+1:]}
        _,checked=create(dict(event,kind=native),layout,known,scripts)
        event['type']=authored
        # Preserve native metadata; only the binding/condition/position changes.
        for key in ('script','var','var_value','elevation'):
            if key in checked:event[key]=checked[key]
    elif group=='coord_events':
        if 'var' in changes and (not isinstance(event['var'],str) or event['var'] and not re.fullmatch(r'VAR_[A-Z0-9_]{1,100}',event['var'])):raise ValueError('无效触发变量')
        if 'var_value' in changes and (not isinstance(event['var_value'],str) or not event['var_value'].isascii() or not event['var_value'].isdigit() or not 0<=int(event['var_value'])<=65535):raise ValueError('无效触发值')
    return event

def validate_updated(shape,value,layout,scripts):
    for group in ('bg_events','coord_events'):
        for index,(old,event) in enumerate(zip(shape.get(group,[]),value.get(group,[]))):
            changes={k:event[k] for k in ('x','y','script','elevation','var','var_value') if k in event and old.get(k)!=event[k]}
            if old.get('type') not in ('sign','studio_sign','trigger','studio_trigger'):
                if old.get('type')!=event.get('type'):raise ValueError('特殊事件类型不能转换')
                continue
            if old.get('type') in ('sign','trigger') and event.get('type')=='studio_'+old['type']:
                changes['script']=event.get('script')
            expected=old
            # Update must start from the saved identity, not the submitted binding.
            if changes:
                base={**value,group:[dict(e) for e in value[group]]};base[group][index]=dict(old)
                expected=update(group,index,changes,layout,base,scripts)
            if expected.get('type')!=event.get('type'):raise ValueError('事件类型只能随显式脚本绑定转换')
            old['script']=expected.get('script');old['type']=expected.get('type')
    return shape

def create(args,layout,events,scripts):
    kind=args.get('kind')
    if kind not in GROUPS:raise ValueError('事件类型应为 sign 或 trigger')
    group=GROUPS[kind];x,y=args.get('x'),args.get('y')
    if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:
        raise ValueError('事件坐标超出地图')
    if len(events.get(group,[]))>=255:raise ValueError('同类事件最多 255 个')
    if any((e.get('x'),e.get('y'))==(x,y) for e in events.get(group,[])):
        raise ValueError('同类事件位置重叠')
    script=args.get('script')
    if not isinstance(script,str) or script not in scripts or not scripts[script].get('runnable') or any(op=='map_script_2' for rows in scripts[script].get('stmts',{}).values() for op,args in rows):
        raise ValueError('事件必须绑定已存在且可执行的脚本')
    if kind=='sign':
        return group,dict(type='studio_sign',x=x,y=y,script=script,text='')
    block=layout['blocks'][y*layout['width']+x]
    if block&0xC00:raise ValueError('坐标触发器必须放在可通行地面')
    if any((e.get('x'),e.get('y'))==(x,y) for g in ('warps','objects') for e in events.get(g,[])):
        raise ValueError('坐标触发器与 NPC 或出口重叠')
    elevation=args.get('elevation',block>>12)
    if type(elevation) is not int or not 0<=elevation<=15:raise ValueError('高度应为 0–15')
    var=args.get('var','');value=args.get('var_value','0')
    if not isinstance(var,str) or (var and not re.fullmatch(r'VAR_[A-Z0-9_]{1,100}',var)):
        raise ValueError('触发变量应为 VAR_ 标识或留空')
    if not isinstance(value,str) or not value.isascii() or not value.isdigit() or not 0<=int(value)<=65535:
        raise ValueError('触发值应为 0–65535 的十进制文本')
    return group,dict(type='studio_trigger',x=x,y=y,elevation=elevation,var=var,var_value=value,script=script)

def validate_added(old,value,layout,scripts,hidden_create=None):
    shape={k:v.copy() if isinstance(v,list) else v for k,v in old.items()}
    for kind,group in GROUPS.items():
        rows=value.get(group,[]);count=len(old.get(group,[]))
        if group not in shape and group in value:shape[group]=[]
        for i,event in enumerate(rows[count:],count):
            known={**value,group:rows[:i]}
            if group=='bg_events' and event.get('type')=='hidden_item' and hidden_create:
                expected=hidden_create(event,known)
            else:_,expected=create(dict(event,kind=kind),layout,known,scripts)
            if event!=expected:raise ValueError('新增事件字段不符合模板')
            shape[group].append(event.copy())
    return shape

def warp(x,y,elevation,destination,index,layout,events):
    if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:
        raise ValueError('出口坐标超出地图')
    if type(elevation) is not int or not 0<=elevation<=15:raise ValueError('出口高度应为 0–15')
    if type(index) is not int or not 0<=index<255:raise ValueError('目标出口编号应为 0–254')
    if not isinstance(destination,str) or not destination:raise ValueError('出口需要目标地图')
    if len(events.get('warps',[]))>=255:raise ValueError('地图最多 255 个出口')
    if any((e.get('x'),e.get('y'))==(x,y) for group in ('objects','warps','coord_events') for e in events.get(group,[])):
        raise ValueError('出口与已有角色、出口或踩格事件重叠')
    return dict(x=x,y=y,elevation=elevation,dest_map_name=destination,dest_warp_id=index)

def validate_warps(shape,value,layout,resolve):
    old_count=len(shape.get('warps',[]));rows=value.get('warps',[])
    for i,event in enumerate(rows[old_count:],old_count):
        expected=warp(event.get('x'),event.get('y'),event.get('elevation'),event.get('dest_map_name'),event.get('dest_warp_id'),layout,{**value,'warps':rows[:i]})
        if expected!=event:raise ValueError('新增出口字段不符合模板')
        target=resolve(event['dest_map_name'])
        if event['dest_warp_id']>=len(target.get('warps',[])):raise ValueError('目标出口编号不存在')
        shape.setdefault('warps',[]).append(event.copy())
    return shape


def removable(group,event):
    return event.get('type') in {'bg_events':('sign','studio_sign','hidden_item'),'coord_events':('trigger','studio_trigger')}.get(group,())


def validate_deletions(old,value):
    """Match unchanged survivors; never guess anonymous event identities."""
    import copy
    shape=copy.deepcopy(old)
    for group in ('bg_events','coord_events'):
        before=old.get(group,[]);after=value.get(group,[])
        if not isinstance(after,list):raise ValueError('事件列表格式错误')
        if len(after)>=len(before):continue
        cursor=0
        for event in before:
            if cursor<len(after) and event==after[cursor]:cursor+=1
            elif not removable(group,event):raise ValueError('此类事件的删除需要专用引用处理')
            elif event.get('type')=='hidden_item':
                shape.setdefault('retired_hidden_flags',[]).append(event['flag'])
        if cursor!=len(after):raise ValueError('删除事件时请先保存其他事件的修改；保留事件不能同时改动或重排')
        shape[group]=copy.deepcopy(after)
    return shape


def remove(group,index,value,baseline):
    import copy
    rows=value.get(group,[])
    if type(index) is not int or not 0<=index<len(rows):raise ValueError('事件编号不存在')
    if not removable(group,rows[index]):raise ValueError('此类型需要专用删除工具')
    if len(rows)>len(baseline.get(group,[])):raise ValueError('请先保存新增事件，再删除已有事件')
    result=copy.deepcopy(value);result[group].pop(index)
    shape=validate_deletions(baseline,result)
    if 'retired_hidden_flags' in shape:result['retired_hidden_flags']=shape['retired_hidden_flags']
    return result
