"""Retire authored species identities without renumbering runtime or save data."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
MARKER='_studio_delete'
SPECIES_ARGUMENTS={'bufferspeciesname':1,'givemon':0,'giveegg':0,'playmoncry':0,'showmonpic':0,'setwildbattle':0}
def numeric_species(node):
    if not isinstance(node,list) or len(node)!=2 or not isinstance(node[0],str) or node[0] not in SPECIES_ARGUMENTS or not isinstance(node[1],list):return None
    at=SPECIES_ARGUMENTS[node[0]]
    if at>=len(node[1]):return None
    text=node[1][at]
    if not isinstance(text,str) or not re.fullmatch(r'(?:[0-9]+|0[xX][0-9a-fA-F]+)',text):return None
    return int(text,16 if text.lower().startswith('0x') else 10)

def index(studio,key):
    rows=studio.table_root('species')[3]
    i=int(key) if str(key).isdigit() else next((i for i,r in enumerate(rows) if r['name']==key),-1)
    if not 0<=i<len(rows) or rows[i].get('studio_retired'):raise ValueError('宝可梦不存在或已退役')
    if not rows[i].get('template_species'):raise ValueError('只能删除自制宝可梦，原生宝可梦受保护')
    return i

def reject_retired(studio,value):
    rows=studio.table_root('species')[3]
    retired_indices={i for i,r in enumerate(rows) if r.get('studio_retired')}
    names={n for r in rows if r.get('studio_retired') for n in (r['name'],'SPECIES_'+r['name'])}
    def scan(v):
        if isinstance(v,dict):
            for x in v.values():scan(x)
        elif isinstance(v,list):
            if numeric_species(v) in retired_indices:raise ValueError('宝可梦编号已退役，不能重新引用')
            for x in v:scan(x)
        elif isinstance(v,str) and v in names:raise ValueError('宝可梦已退役，不能重新引用：'+v)
    if names:scan(value)

def references(studio,key,overrides=None):
    i=index(studio,key);name=studio.table_root('species')[3][i]['name'];names={name,'SPECIES_'+name};overrides=overrides or {};docs={};found=[]
    def document(path):
        path=path.resolve()
        if path not in docs:docs[path]=json.loads(path.read_text())
        return docs[path]
    # Apply edits to source documents first, so references reflect the entire final batch.
    for directory in ('','scripts','text','editor'):
        for path in (studio.ROOT/'assets'/directory).glob('*.json'):document(path)
    for (table,identity),value in overrides.items():
        if table not in studio.TABLES or table=='movements':continue
        path=studio.table_root(table)[0]
        if table=='new-game':document(path)['settings']=copy.deepcopy(value);continue
        if table=='credits-timeline':docs[path.resolve()]=copy.deepcopy(value);continue
        doc=document(path);rows=doc
        for part in studio.TABLES[table][2]:rows=rows[part]
        if isinstance(rows,list):
            field='id' if table=='trainers' else 'name'
            at=int(identity) if str(identity).isdigit() else next((j for j,r in enumerate(rows) if r and r.get(field)==identity),len(rows))
            replacement=None if isinstance(value,dict) and value.get(MARKER) else copy.deepcopy(value)
            if at<len(rows):rows[at]=replacement
            else:rows.append(replacement)
        elif isinstance(value,dict) and value.get(MARKER):rows.pop(identity,None)
        else:rows[identity]=copy.deepcopy(value)
    document(studio.table_root('species')[0])['species'][i]=None
    # The species owns its dex entry; retaining that entry is not an incoming reference.
    document(studio.ROOT/'assets/pokedex_entries.json').pop(name,None)
    growth=studio.ROOT/'assets/growth.json'
    if growth.exists():
        for (table,identity),value in overrides.items():
            if table=='growth':
                document(growth)['evolutions'][identity]=copy.deepcopy(value['evolutions'])
    def scan(v,where):
        if isinstance(v,dict):
            for k,x in v.items():scan(x,where+'/'+str(k))
        elif isinstance(v,list):
            if numeric_species(v)==i:found.append(where+'（宝可梦数字编号引用）')
            for j,x in enumerate(v):scan(x,where+'/'+str(j))
        elif isinstance(v,str):
            if v in names or v=='species:'+name:found.append(where+' → '+v)
            if v.startswith(('{','[')):
                try:scan(json.loads(v),where)
                except (ValueError,TypeError):pass
    # Embedded map events are scanned once using the effective overlay.
    layouts=studio.studio_layouts.path(studio.ROOT).resolve()
    if layouts in docs:
        for entry in docs[layouts].get('maps',{}).values():entry.pop('events_json',None)
    # Prize roster identities are dictionary keys, unlike most references.
    for path,doc in docs.items():
        if path.name=='prizes.json':
            for room,prizes in doc.items():
                if isinstance(prizes,dict):
                    for kind in ('mons',):
                        if name in prizes.get(kind,{}):found.append(f'assets/prizes.json/{room}/{kind}/{name}')
    for path,doc in docs.items():scan(doc,str(path.relative_to(studio.ROOT.resolve())) if path.is_relative_to(studio.ROOT.resolve()) else path.name)
    registry=studio.map_registry()
    for map_name in set(registry)|{k for t,k in overrides if t=='events'}:
        value=overrides.get(('events',map_name))
        if value is None:
            layer=studio.studio_layouts.entry(studio.ROOT,map_name) or {}
            value=json.loads(layer.get('events_json') or registry[map_name]['events'].read_text())
        scan(value,'events:'+map_name)
    for (table,identity),value in overrides.items():
        if table not in studio.TABLES and table not in ('events','growth'):scan(value,'pending '+table+':'+identity)
    pattern=re.compile(r'(?<![A-Za-z0-9_])(?:'+'|'.join(re.escape(n) for n in names)+r')(?![A-Za-z0-9_])')
    for crate in ('firered-app','firered-data'):
        for path in (studio.ROOT/'crates'/crate/'src').rglob('*.rs'):
            for line,text in enumerate(path.read_text().splitlines(),1):
                if pattern.search(text):found.append(f'{path.relative_to(studio.ROOT)}:{line}（引擎引用）')
    return sorted(set(found))

def validate(studio,key,value,overrides=None):
    if value!={MARKER:True}:raise ValueError('无效删除草稿')
    refs=references(studio,key,overrides)
    if refs:raise ValueError('宝可梦仍被引用，请先迁移引用：\n'+'\n'.join(refs[:30]))

def save(studio,key,value,expected,overrides=None):
    validate(studio,key,value,overrides);path,raw,doc,rows=studio.table_root('species')
    if studio.revision(raw)!=expected:raise FileExistsError('宝可梦表已变化，请重新预览')
    rows[index(studio,key)]['studio_retired']=True
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
