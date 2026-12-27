"""Reconcile region-owned connections/warps with event snapshots before atomic save."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json

def same(a,b):return sorted(json.dumps(r,sort_keys=True) for r in a)==sorted(json.dumps(r,sort_keys=True) for r in b)
def links(source,rows):return [dict(source=source,target=r.get('map_name'),direction=r['direction'],offset=r['offset']) for r in rows]

def prepare(studio,drafts,read):
    regions=[d for d in drafts if d.get('table')=='regions' and not studio.studio_record_removal.pending(d.get('value'))]
    if not regions:return drafts
    if len(regions)!=1:raise ValueError('每组只允许一份区域总览草稿')
    result=copy.deepcopy(drafts);known={(d['table'],d['id']):d for d in result};region=known[('regions','overview')]
    if not isinstance(region.get('value'),dict) or any(not isinstance(region.get(k,{}),dict) for k in ('warp_bases','connection_bases')):raise ValueError('区域草稿与关联事件基线需要对象')
    fresh=read('regions','overview')
    if region['revision']!=fresh['revision']:raise FileExistsError('区域源版本已变化；整组未保存')
    event_sources={}
    def current(name):
        if name not in event_sources:
            try:info=studio.map_info(name)
            except ValueError:source=dict(table='events',id=name,value=None,revision='new')
            else:
                layout=studio.studio_layouts.effective(studio.ROOT,name,info);raw=(layout.get('events_json') or info['events'].read_text()).encode()
                source=dict(table='events',id=name,value=json.loads(raw),revision=studio.revision(raw))
            if source['value'] is None:
                parent=known.get(('maps',name),{}).get('value')
                if not parent or studio.studio_record_removal.pending(parent):raise ValueError('区域引用未知地图：'+name)
                source['value']=json.loads(parent.get('events_json') or '{}')
                for k in ('objects','warps','coord_events','bg_events','connections'):source['value'].setdefault(k,[])
            event_sources[name]=source
        original=event_sources[name];pending=known.get(('events',name))
        return original,pending['value'] if pending else original['value']
    def edit_events(name):
        key=('events',name)
        if key not in known:
            original,value=current(name);entry=dict(table='events',id=name,revision=original['revision'],before=copy.deepcopy(original['value']),value=copy.deepcopy(value));result.append(entry);known[key]=entry
        return known[key]['value']
    warp_bases=region.get('warp_bases',{})
    for name,wanted in region['value'].get('warps',{}).items():
        original,pending=current(name);before=original['value'].get('warps',[]);now=pending.get('warps',[])
        if wanted==now:continue
        captured=warp_bases.get(name)
        if captured is not None and captured!=now or captured is None and now!=before:raise ValueError('出入口草稿冲突：'+name+'；请撤回一边的修改后重新编辑入口')
        edit_events(name)['warps']=copy.deepcopy(wanted)
    baseline=fresh['value']['links'];wanted=region['value']['links'];connection_bases=region.get('connection_bases',{})
    changed={r['source'] for r in baseline+wanted if not same([l for l in baseline if l['source']==r['source']],[l for l in wanted if l['source']==r['source']])}
    changed|={name for (table,name),entry in known.items() if table=='events' and isinstance(entry.get('value'),dict) and 'connections' in entry['value']}
    for name in sorted(changed):
        original,pending=current(name);before=[l for l in baseline if l['source']==name];now=links(name,pending.get('connections',[]));requested=[l for l in wanted if l['source']==name]
        if same(requested,before) and not same(now,before):
            wanted[:]=[l for l in wanted if l['source']!=name]+copy.deepcopy(now);continue
        if same(requested,now):continue
        captured=connection_bases.get(name)
        if captured is not None and not same(links(name,captured),now) or captured is None and not same(now,before):raise ValueError('边界通路草稿冲突：'+name+'；请撤回一边的修改后重新编辑连接')
        # Region save owns connection topology; event saves keep their native shape.
    for (table,name),entry in known.items():
        if table=='events' and isinstance(entry.get('value'),dict) and 'connections' in entry['value']:
            original,_=current(name);entry['value']['connections']=copy.deepcopy(original['value'].get('connections',[]))
    if len(result)>100:raise ValueError('关联整组超过100项，请分组保存')
    return result
