"""Hidden map items with stable collection flags and ordinary bag semantics."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import hashlib
import re

FIELDS={'x','y','item','quantity','underfoot'}

def validate(event,layout,events,items,index=None):
    x,y=event.get('x'),event.get('y')
    if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('隐藏道具坐标超出地图')
    if any(i!=index and (e.get('x'),e.get('y'))==(x,y) for i,e in enumerate(events.get('bg_events',[]))):raise ValueError('此处已有背景交互或隐藏道具')
    if event.get('item') not in {'ITEM_'+n for n in items if n!='NONE'}:raise ValueError('隐藏道具需要有效道具')
    if type(event.get('quantity')) is not int or not 1<=event['quantity']<=99:raise ValueError('隐藏道具数量需要 1–99')
    if type(event.get('underfoot')) is not bool:raise ValueError('拾取方式需要布尔值')
    if event['underfoot'] and layout['blocks'][y*layout['width']+x]&0xC00:raise ValueError('站立拾取点必须可通行')
    if event['underfoot'] and any((w.get('x'),w.get('y'))==(x,y) for w in events.get('warps',[])):raise ValueError('站立拾取点不能与传送出口重叠')

def create(map_name,args,layout,events,items):
    identity=args.get('id')
    if not isinstance(identity,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,79}',identity):raise ValueError('拾取标识需要 1–80 个字母、数字或下划线')
    flag='FLAG_STUDIO_HIDDEN_'+hashlib.sha256((map_name+':'+identity).encode()).hexdigest()[:24].upper()
    if flag in events.get('retired_hidden_flags',[]) or any(e.get('flag')==flag for e in events.get('bg_events',[])):raise ValueError('拾取标识已存在或已退役，请使用新标识')
    if len(events.get('bg_events',[]))>=255:raise ValueError('背景事件最多 255 个')
    item=args.get('item','')
    if isinstance(item,str) and not item.startswith('ITEM_'):item='ITEM_'+item
    event=dict(type='hidden_item',id=identity,x=args.get('x'),y=args.get('y'),item=item,quantity=args.get('quantity',1),underfoot=args.get('underfoot',False),flag=flag)
    validate(event,layout,events,items)
    return event

def update(index,changes,layout,events,items):
    rows=events.get('bg_events',[])
    if type(index) is not int or not 0<=index<len(rows) or rows[index].get('type')!='hidden_item':raise ValueError('隐藏道具不存在')
    if not isinstance(changes,dict) or not changes or set(changes)-FIELDS:raise ValueError('隐藏道具只能修改位置、道具、数量和拾取方式')
    result={**rows[index],**changes}
    if isinstance(result.get('item'),str) and not result['item'].startswith('ITEM_'):result['item']='ITEM_'+result['item']
    validate(result,layout,events,items,index)
    return result

def validate_updates(shape,value,layout,items):
    for i,(old,event) in enumerate(zip(shape.get('bg_events',[]),value.get('bg_events',[]))):
        if old.get('type')!='hidden_item':continue
        changes={k:event[k] for k in FIELDS if k in event and old.get(k)!=event[k]}
        if changes:
            known={**value,'bg_events':[dict(e) for e in value['bg_events']]};known['bg_events'][i]=dict(old)
            shape['bg_events'][i]=update(i,changes,layout,known,items)
    return shape

def options(studio):
    result=[]
    for item in studio.table_root('items')[3]:
        if item['name']=='NONE' or item.get('studio_retired'):continue
        cards=studio.studio_resources.record_resources(studio.ROOT,'items',item['name'],item)['cards']
        result.append(dict(id=item['name'],label=item.get('display',item['name']),image=cards[0].get('image') if cards else None))
    return dict(items=result)
