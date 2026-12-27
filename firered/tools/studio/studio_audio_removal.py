"""Retire authored audio only after checking effective final content references."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
import studio_audio_import as audio
MARKER='_studio_delete'
AUDIO_COMMANDS={'playse','playfanfare','playbgm','setmapmusic','savebgm','fadenewbgm'}

def existing(studio,key):
    row=audio.read(studio.ROOT,key)['value']
    if row is None:raise ValueError('只能删除已保存的自制音频；原生音频受保护')
    return row

def hits(value,name,number,where):
    found=[]
    def scan(v,path):
        if isinstance(v,dict):
            for k,x in v.items():scan(x,path+'/'+str(k))
        elif isinstance(v,list):
            if len(v)==2 and isinstance(v[0],str) and v[0] in AUDIO_COMMANDS and isinstance(v[1],list) and v[1]:
                arg=v[1][0]
                if type(arg) is int and arg==number or isinstance(arg,str) and re.fullmatch(r'(?:[0-9]+|0[xX][0-9a-fA-F]+)',arg) and int(arg,16 if arg.lower().startswith('0x') else 10)==number:found.append(path+'（音频数字编号引用）')
            for i,x in enumerate(v):scan(x,path+'/'+str(i))
        elif isinstance(v,str):
            if v==name:found.append(path+' → '+name)
            if v.startswith(('{','[')):
                try:scan(json.loads(v),path)
                except (ValueError,TypeError):pass
    scan(value,where);return found

def references(studio,key,overrides=None):
    row=existing(studio,key);overrides=overrides or {};docs={};root=studio.ROOT.resolve()
    def document(p):
        p=p.resolve()
        if p not in docs:docs[p]=json.loads(p.read_text())
        return docs[p]
    for directory in ('','scripts','text','editor'):
        for p in (studio.ROOT/'assets'/directory).glob('*.json'):
            if p==audio.path(studio.ROOT):continue
            document(p)
    for (table,identity),value in overrides.items():
        if table not in studio.TABLES or table=='movements':continue
        path=studio.table_root(table)[0];doc=document(path)
        if table in ('credits-timeline','credits-scenes','credits'):
            docs[path.resolve()]=copy.deepcopy(value);continue
        rows=doc
        for part in studio.TABLES[table][2]:rows=rows[part]
        if isinstance(rows,list):
            field='id' if table=='trainers' else 'name'
            at=int(identity) if str(identity).isdigit() else next((i for i,r in enumerate(rows) if isinstance(r,dict) and r.get(field)==identity),len(rows))
            replacement=None if isinstance(value,dict) and value.get(MARKER) else copy.deepcopy(value)
            if at<len(rows):rows[at]=replacement
            else:rows.append(replacement)
        elif isinstance(value,dict) and value.get(MARKER):rows.pop(identity,None)
        else:rows[identity]=copy.deepcopy(value)
    import studio_audio_bindings
    binding_path=studio_audio_bindings.path(studio.ROOT).resolve()
    if ('audio-bindings','overview') in overrides:docs[binding_path]=copy.deepcopy(overrides['audio-bindings','overview'])
    # Deleting a custom map also removes its owned header settings.
    for (table,name),value in overrides.items():
        if table=='maps' and isinstance(value,dict) and value.get(MARKER):
            settings=studio.table_root('map-settings')[0].resolve()
            if settings in docs:docs[settings].get('maps',{}).pop(name,None)
    # Saved map overlays replace, rather than supplement, original event bodies.
    layouts=studio.studio_layouts.path(studio.ROOT).resolve()
    if layouts in docs:
        for entry in docs[layouts].get('maps',{}).values():entry.pop('events_json',None)
    found=[]
    for p,doc in docs.items():found.extend(hits(doc,key,row['id'],str(p.relative_to(root)) if p.is_relative_to(root) else p.name))
    for name,info in studio.map_registry().items():
        if isinstance(overrides.get(('maps',name)),dict) and overrides[('maps',name)].get(MARKER):continue
        value=overrides.get(('events',name))
        if value is None:
            layer=studio.studio_layouts.entry(studio.ROOT,name) or {}
            value=json.loads(layer.get('events_json') or info['events'].read_text())
        found.extend(hits(value,key,row['id'],'events:'+name))
    for (table,identity),value in overrides.items():
        if table not in studio.TABLES and table not in ('audio','events','audio-bindings'):
            found.extend(hits(value,key,row['id'],'pending '+table+':'+identity))
    pattern=re.compile(r'(?<![A-Za-z0-9_])'+re.escape(key)+r'(?![A-Za-z0-9_])')
    for crate in ('firered-app','firered-data'):
        for p in (studio.ROOT/'crates'/crate/'src').rglob('*.rs'):
            for line,text in enumerate(p.read_text().splitlines(),1):
                if pattern.search(text):found.append(f'{p.relative_to(studio.ROOT)}:{line}（引擎引用）')
    return sorted(set(found))

def validate(studio,key,value,overrides=None):
    if value!={MARKER:True}:raise ValueError('无效删除草稿')
    refs=references(studio,key,overrides)
    if refs:raise ValueError('音频仍被引用，请先迁移引用：\n'+'\n'.join(refs[:30]))

def reject_retired(studio,value):
    for row in audio.library(studio.ROOT).get('retired',[]):
        if hits(value,row['name'],row['id'],'内容'):raise ValueError('音频已删除，不能重新引用：'+row['name'])

def save(studio,key,value,expected,overrides=None):
    validate(studio,key,value,overrides)
    current=audio.read(studio.ROOT,key)
    if expected!=current['revision']:raise FileExistsError('音频资源已变化，请重新载入')
    doc=copy.deepcopy(audio.library(studio.ROOT));row=current['value'];doc['sounds']=[r for r in doc['sounds'] if r['name']!=key]
    doc.setdefault('retired',[]).append(dict(name=key,id=row['id'],kind=row['kind']))
    path=audio.path(studio.ROOT);wav=audio.wav_path(studio.ROOT,key);before=path.read_bytes();raw=wav.read_bytes();tmp=path.with_suffix('.tmp')
    try:
        tmp.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n');wav.unlink();tmp.replace(path)
    except Exception:
        wav.write_bytes(raw);path.write_bytes(before);raise
    finally:tmp.unlink(missing_ok=True)
    return audio.read(studio.ROOT,key)['revision']
