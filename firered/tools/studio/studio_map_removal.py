"""Remove an authored map after checking incoming references; preserve native maps."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,hashlib,json,re

FILES=('editor/map-layouts.json','editor/map-settings.json','editor/regions.json',
       'editor/world-maps.json','scripts/map_scripts.json','encounters.json','movements.json','prizes.json')

def paths(studio):return [studio.ROOT/'assets'/name for name in FILES]

def proposal(studio,name):
    layer=studio.studio_layouts.entry(studio.ROOT,name)
    if not layer or not layer.get('template_map') or name in studio.map_registry(native_only=True):
        raise ValueError('当前只能删除编辑器新建地图；原作及生成器地图需要迁移其引擎定义')
    return {'_studio_delete':True,'map_removal_revision':cleanup_revision(studio,name)}

def cleaned(studio,name):
    result={}
    for path in paths(studio):
        if not path.exists():continue
        doc=json.loads(path.read_text())
        if path.name in ('map-layouts.json','map-settings.json','encounters.json','movements.json'):
            doc.get('maps',{}).pop(name,None)
        elif path.name=='prizes.json':doc.pop(name,None)
        elif path.name=='map_scripts.json':
            doc.get('maps',{}).pop(name,None);doc.get('studio_bindings',{}).pop(name,None)
            for tag in studio.studio_map_bindings.CONDITIONS:
                doc.get('studio_conditions',{}).pop(studio.studio_map_bindings.condition_label(name,tag),None)
        elif path.name=='regions.json':
            for region in doc.get('regions',[]):region.get('positions',{}).pop(name,None)
        elif path.name=='world-maps.json':
            for region in doc.get('regions',[]):
                for location in region.get('locations',[]):location['maps']=[m for m in location.get('maps',[]) if m!=name]
        result[path]=doc
    return result

def cleanup_revision(studio,name):
    removed=[]
    def diff(before,after,path):
        if before==after:return
        if isinstance(before,dict) and isinstance(after,dict):
            for key,value in before.items():
                if key not in after:removed.append((path+'/'+key,value))
                else:diff(value,after[key],path+'/'+key)
        elif isinstance(before,list) and isinstance(after,list) and len(before)==len(after):
            for i,(a,b) in enumerate(zip(before,after)):diff(a,b,path+f'[{i}]')
        else:removed.append((path,before))
    for path,doc in cleaned(studio,name).items():diff(json.loads(path.read_text()),doc,str(path.relative_to(studio.ROOT)))
    return hashlib.sha256(json.dumps(removed,sort_keys=True).encode()).hexdigest()


def references(studio,name,overrides=None):
    proposal(studio,name);overrides=overrides or {};found=[];names={name,'MAP_'+name.upper()}
    def scan(value,where):
        if isinstance(value,dict):
            for key,item in value.items():scan(item,where+'/'+str(key))
        elif isinstance(value,list):
            for i,item in enumerate(value):scan(item,where+f'[{i}]')
        elif isinstance(value,str):
            if value in names:found.append(where+' → '+value)
            elif value.startswith(('{','[')):
                try:scan(json.loads(value),where)
                except ValueError:pass
    registry=studio.map_registry();layers=studio.studio_layouts.document(studio.ROOT)['maps']
    for key,info in registry.items():
        if key==name:continue
        scan(overrides.get(('events',key),json.loads(layers.get(key,{}).get('events_json') or info['events'].read_text())),'events:'+key)
    documents=cleaned(studio,name)
    heal_path,_,heal_doc,_=studio.table_root('heal-locations');heal_doc=copy.deepcopy(heal_doc);heal_doc['locations']=studio.studio_heal_locations.rows(studio,overrides);documents[heal_path]=heal_doc
    port_path,_,port_doc,_=studio.table_root('ferry-ports');port_doc=copy.deepcopy(port_doc);port_doc['ports']=studio.studio_ferry_ports.effective(studio,overrides);documents[port_path]=port_doc
    startup=studio.ROOT/'assets/editor/new-game.json'
    if ('new-game','overview') in overrides:documents[startup]={'version':1,'settings':overrides['new-game','overview']}
    # Apply current script drafts for an accurate final-state reference audit.
    for table in studio.studio_script_flow.TABLES:
        path,_,doc,_=studio.table_root(table);doc=copy.deepcopy(documents.get(path,doc))
        for (t,key),value in overrides.items():
            if t==table:
                if studio.studio_record_removal.pending(value):doc['scripts'].pop(key,None)
                else:doc['scripts'][key]=value
        documents[path]=doc
    for folder in ('assets','assets/editor','assets/text'):
        for path in (studio.ROOT/folder).glob('*.json'):
            if path not in documents:
                value=overrides.get(('credits-timeline','overview')) if path==studio.ROOT/'assets/credits_timeline.json' else None
                scan(value if value is not None else json.loads(path.read_text()),str(path.relative_to(studio.ROOT)))
    for path,doc in documents.items():scan(doc,str(path.relative_to(studio.ROOT)))
    for (table,key),value in overrides.items():
        if (table,key)==('maps',name):continue
        if key==name and table in ('events','map-settings','map-bindings','encounters'):
            found.append(f'同组仍在编辑待删除地图：{table}:{key}')
        elif table=='movements' and key.startswith(name+'/'):
            found.append(f'同组仍在编辑待删除地图动作：{key}')
        elif table not in studio.studio_script_flow.TABLES:scan(value,f'同组 {table}:{key}')
    pattern=re.compile(r'(?<![A-Za-z0-9_])(?:'+'|'.join(re.escape(n) for n in names)+r')(?![A-Za-z0-9_])')
    for crate in ('firered-data','firered-app'):
        for path in (studio.ROOT/'crates'/crate/'src').rglob('*.rs'):
            for line,text in enumerate(path.read_text().splitlines(),1):
                if pattern.search(text):found.append(f'{path.relative_to(studio.ROOT)}:{line}（引擎引用）')
    return sorted(set(found))

def validate(studio,name,value,overrides=None):
    if not isinstance(value,dict) or set(value)!={'_studio_delete','map_removal_revision'} or value['_studio_delete'] is not True:raise ValueError('无效地图删除草稿')
    if value['map_removal_revision']!=cleanup_revision(studio,name):raise FileExistsError('地图关联内容已变化，请重新预览删除')
    refs=references(studio,name,overrides)
    if refs:raise ValueError('地图仍被引用，请先迁移连接、出口或剧情：\n'+'\n'.join(refs[:30]))

def save(studio,name,value,expected,overrides=None):
    if studio.map_revision(studio.map_info(name))!=expected:raise FileExistsError('地图已变化，请重新预览')
    validate(studio,name,value,overrides)
    changed=cleaned(studio,name);backups={p:p.read_bytes() for p in changed}
    try:
        for path,doc in changed.items():
            raw=(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode()
            if raw!=backups[path]:studio.write_checked(path,raw,studio.revision(backups[path]))
    except Exception:
        for path,raw in backups.items():path.write_bytes(raw)
        raise
