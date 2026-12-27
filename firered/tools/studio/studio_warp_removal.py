"""Plan and revalidate atomic cross-map warp removal/reindexing."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
import studio_links

MARKER='_studio_warp_removal'

def snapshot(studio):
    layers=studio.studio_layouts.document(studio.ROOT)['maps']
    return {name:json.loads(layers.get(name,{}).get('events_json') or info['events'].read_text()) for name,info in studio.map_registry().items()}

def script_references(studio,name):
    normalize=lambda v:re.sub('[^a-z0-9]','',v.removeprefix('MAP_').lower())
    target=normalize(name);found=[]
    for path in (studio.ROOT/'assets/scripts').glob('*.json'):
        doc=json.loads(path.read_text())
        for source in (doc.get('scripts',{}),doc.get('engine',{}).get('scripts',{})):
            for key,row in source.items():
                for label,commands in row.get('stmts',{}).items():
                    for index,command in enumerate(commands):
                        if any(normalize(token)==target for token in studio_links.strings(command)):
                            found.append(f'{path.name}:{label}[{index}]')
    for path in (studio.ROOT/'crates/firered-app/src').glob('*.rs'):
        if '"'+name+'"' in path.read_text():found.append(path.name+'（引擎地图引用）')
    return found

def prepare(studio,name,args,events=None):
    events=events if events is not None else snapshot(studio)
    if name not in events:raise ValueError('请先保存要删除出口的地图')
    if set(args)-{'index','replacement'}:raise ValueError('出口删除参数无效')
    index=args.get('index');rows=events[name].get('warps',[])
    if type(index) is not int or not 0<=index<len(rows):raise ValueError('出口编号不存在')
    replacement=args.get('replacement')
    if replacement is not None and (type(replacement) is not int or not 0<=replacement<len(rows) or replacement==index):raise ValueError('替代出口必须是本地图另一已有出口的原编号')
    refs=script_references(studio,name)
    if refs:raise ValueError('此地图有脚本或引擎引用，请先处理出口编号：'+'；'.join(refs[:12]))
    result={name:copy.deepcopy(rows)};result[name].pop(index);incoming=[]
    for source,document in events.items():
        warps=result[name] if source==name else copy.deepcopy(document.get('warps',[]))
        changed=source==name
        for i,warp in enumerate(warps):
            if warp.get('dest_map_name')!=name:continue
            dest=warp.get('dest_warp_id')
            if type(dest) is not int or dest in (-1,255):continue
            if dest==index:
                if replacement is None:incoming.append(f'{source} 出口 {i}');continue
                dest=replacement
            if dest>index:dest-=1
            if dest!=warp.get('dest_warp_id'):warp['dest_warp_id']=dest;changed=True
        if changed:result[source]=warps
    if incoming:raise ValueError('仍有入口指向被删出口，请指定替代出口：'+'；'.join(incoming[:12]))
    return result

def validate_batch(studio,drafts):
    requests=[d for d in drafts if d['table']=='events' and MARKER in d['value']]
    if not requests:return {}
    if len(requests)!=1:raise ValueError('每组只能删除一个出口；请先保存本组')
    request=requests[0];name=request['id'];expected=prepare(studio,name,request['value'][MARKER])
    supplied={d['id']:d['value'] for d in drafts if d['table']=='events'}
    for source,warps in expected.items():
        if source not in supplied or supplied[source].get('warps',[])!=warps:
            raise ValueError('出口引用已变化或缺少关联地图，请重新预览整组：'+source)
    # Other submitted event maps may not introduce references using stale indices.
    current=snapshot(studio)
    for source,value in supplied.items():
        if source not in expected and value.get('warps',[])!=current.get(source,{}).get('warps',[]):
            raise ValueError('出口删除不能混合其他出口修改，请分组保存')
    return {name:expected[name]}
