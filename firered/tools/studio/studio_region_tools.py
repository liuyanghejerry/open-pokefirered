"""Stage region edits against saved maps plus pending map/event drafts."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_regions as regions

def current(drafts):
    result=regions.read();nodes={n['id']:n for n in result['nodes']}
    for (table,name),draft in drafts.items():
        if table!='maps' or not draft.get('value'):continue
        value=draft['value']
        if name not in nodes:
            template=nodes.get(value.get('template_map'))
            if not template:raise ValueError('新地图缺少原生模板')
            nodes[name]=dict(template,id=name,custom=True,connections=[],warps=[])
        nodes[name].update(width=value['width'],height=value['height'])
    for (table,name),draft in drafts.items():
        if table=='events' and name in nodes and draft.get('value'):
            nodes[name].update(connections=draft['value'].get('connections',[]),warps=draft['value'].get('warps',[]))
    result['nodes']=list(nodes.values())
    return result

def connect(value,source,args,drafts):
    if any(k in args and type(args[k]) is not bool for k in ('bidirectional','align','replace')):raise ValueError('连接选项需要布尔值')
    state=current(drafts);nodes={n['id']:n for n in state['nodes']}
    target=args.get('target');direction=args.get('direction');offset=args.get('offset',0)
    if source not in nodes or target not in nodes or source==target:raise ValueError('连接需要两张不同的已知地图')
    if direction not in regions.DIRECTIONS or type(offset) is not int:raise ValueError('连接方向或偏移无效')
    # Complete membership for maps created earlier in this proposal.
    known={n for r in value['regions'] for n in r['positions']}
    for name,node in nodes.items():
        if name not in known:
            region=next((r for r in value['regions'] if r['id']==node['region']),value['regions'][0])
            region['positions'][name]=dict(x=0,y=0)
    updates=[dict(source=source,target=target,direction=direction,offset=offset)]
    if args.get('bidirectional',True):updates.append(dict(source=target,target=source,direction=regions.DIRECTIONS[direction],offset=-offset))
    for update in updates:
        existing=[l for l in value['links'] if (l['source'],l['direction'])==(update['source'],update['direction'])]
        if existing and existing!=[update] and not args.get('replace',False):raise ValueError('该方向已有连接；明确 replace=true 才可替换')
        if args.get('replace',False):
            for old in existing:
                if old==update:continue
                reverse=dict(source=old['target'],target=old['source'],direction=regions.DIRECTIONS[old['direction']],offset=-old['offset'])
                value['links']=[l for l in value['links'] if l!=reverse]
        value['links']=[l for l in value['links'] if (l['source'],l['direction'])!=(update['source'],update['direction'])]+[update]
    if args.get('align',True):
        owner=next(r for r in value['regions'] if source in r['positions']);p=owner['positions'][source];a,b=nodes[source],nodes[target]
        x=p['x']+(offset if direction in ('up','down') else a['width'] if direction=='right' else -b['width'])
        y=p['y']+(offset if direction in ('left','right') else a['height'] if direction=='down' else -b['height'])
        for region in value['regions']:region['positions'].pop(target,None)
        owner['positions'][target]=dict(x=x,y=y)
    regions.validate(value,state)
    return value


def place(value,source,args,drafts):
    """Place a map in a region without creating a runtime connection."""
    if set(args)!={'region','x','y'} or not isinstance(args['region'],str) or any(type(args[k])is not int or not -10000<=args[k]<=10000 for k in ('x','y')):raise ValueError('地图放置需要区域标识及-10000–10000的整数坐标')
    state=current(drafts)
    if source not in {n['id'] for n in state['nodes']}:raise ValueError('待放置地图不存在')
    target=next((r for r in value['regions'] if r['id']==args['region']),None)
    if target is None:raise ValueError('目标区域不存在')
    for region in value['regions']:region['positions'].pop(source,None)
    target['positions'][source]=dict(x=args['x'],y=args['y'])
    # Full membership is checked after the entire proposal, allowing several
    # new maps to receive explicit positions in successive operations.
    return value
