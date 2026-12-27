"""Wrap terrain and explicit map events together without changing identities."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy

MARKER='_studio_map_shift'
GROUPS=('objects','warps','coord_events','bg_events')

def offsets(args,width,height):
    if not isinstance(args,dict) or set(args)!={'dx','dy'} or any(type(args[k]) is not int or abs(args[k])>10000 for k in ('dx','dy')):raise ValueError('地图位移需要 -10000 至 10000 的整数 dx、dy')
    return args['dx']%width,args['dy']%height

def move_events(events,width,height,dx,dy):
    result=copy.deepcopy(events)
    for group in GROUPS:
        for event in result.get(group,[]):
            x,y=event.get('x'),event.get('y')
            # Native off-map objects are script sentinels, not visible content.
            if type(x) is int and type(y) is int and 0<=x<width and 0<=y<height:
                event['x'],event['y']=(x+dx)%width,(y+dy)%height
    return result

def shift(value,events,args):
    if value.get('source_document'):raise ValueError('此洞穴源包含固定剧情锚点，暂不支持整图位移；普通图块地图可用')
    width,height=value['width'],value['height'];dx,dy=offsets(args,width,height)
    result=copy.deepcopy(value);blocks=[0]*(width*height)
    for y in range(height):
        for x in range(width):blocks[((y+dy)%height)*width+(x+dx)%width]=value['blocks'][y*width+x]
    result['blocks']=blocks
    return result,move_events(events,width,height,dx,dy)

def validate_batch(studio,drafts):
    requests=[d for d in drafts if isinstance(d.get('value'),dict) and MARKER in d['value']]
    grouped={(d['table'],d['id']):d for d in drafts};result={}
    for request in requests:
        name=request['id'];map_draft=grouped.get(('maps',name));event_draft=grouped.get(('events',name))
        if not map_draft or not event_draft:raise ValueError('整图位移必须同时保存地图和事件：'+name)
        args=map_draft['value'].get(MARKER)
        if args!=event_draft['value'].get(MARKER):raise ValueError('地图和事件位移参数不一致')
        if name in result:continue
        info=studio.map_info(name);layout=studio.studio_layouts.effective(studio.ROOT,name,info)
        w,h=layout['width'],layout['height'];dx,dy=offsets(args,w,h)
        if (map_draft['value']['width'],map_draft['value']['height'])!=(w,h):raise ValueError('请先保存尺寸修改，再执行整图位移')
        if studio.source_project(name):raise ValueError('固定锚点洞穴源暂不支持整图位移')
        expected=move_events(studio.read_record('events',name)['value'],w,h,dx,dy)
        submitted={k:v for k,v in event_draft['value'].items() if k!=MARKER}
        if submitted!=expected:raise ValueError('事件位移草稿已改变，请重新预览整组：'+name)
        result[name]=(dx,dy)
    return result
