"""Retire custom species with explicit replacement of saved individuals."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from studio_map_rename import contains
from studio_species_rename import SPECIES_OPERANDS
import studio_species


def apply(root,state,name,policy):
    meta=state['docs'][root/'assets/editor/species.json']
    if name in meta.get('retired',{}) or not meta['species'].get(name,{}).get('custom'):
        raise ValueError('仅现有自制物种可删除')
    if not isinstance(policy,dict) or set(policy)!={'replacement'}:
        raise ValueError('删除物种需要明确 replacement 旧存档替代物种')
    target=policy['replacement'];rows=state['tables']['species']
    active={r['name'] for r in rows if not r.get('studio_retired')}
    if not isinstance(target,str) or target not in active or target in (name,'NONE') or target in meta.get('aliases',{}):
        raise ValueError('替代物种必须为另一现有非删除物种')
    index=next((i for i,r in enumerate(rows) if r['name']==name),None)
    if index is None:raise ValueError('待删除物种不存在')
    ensure_unreferenced(root,state,name,index)
    growth=state['docs'][root/'assets/growth.json']
    rate=growth['growth_rate'][name]
    rows[index]['studio_retired']=True
    for field in ('learnsets','evolutions','growth_rate'):growth[field].pop(name,None)
    state['tables']['dex'].pop(name,None)
    state['docs'][root/'assets/tmhm_learnsets.json'].pop(name,None)
    state['tables']['pokemon'].pop(name,None)
    # Keep required metadata fields loadable while excluding the retired identity.
    meta['species'][name]['studio_retired']=True
    meta.setdefault('retired',{})[name]=dict(index=index,replacement=target,growth_rate=rate)
    studio_species.validate_aliases(root,state)


def ensure_unreferenced(root,state,name,index):
    meta=state['docs'][root/'assets/editor/species.json']
    identities={name}|{old for old,target in meta.get('aliases',{}).items() if target==name}
    tokens=identities|{'SPECIES_'+n for n in identities}
    def used(value):return any(contains(value,n) for n in tokens)
    for source,doc in state['docs'].items():
        if source in (root/'assets/text/lines.json',root/'assets/pokedex_entries.json'):continue
        scan=copy.deepcopy(doc)
        if source==root/'assets/pokedex.json':scan['species']=[r for r in scan['species'] if r['name']!=name]
        elif source==root/'assets/growth.json':
            for field in ('learnsets','evolutions','growth_rate'):scan[field].pop(name,None)
        elif source==root/'assets/tmhm_learnsets.json':scan.pop(name,None)
        elif source==root/'assets/editor/species.json':
            scan['species'].pop(name,None);scan.pop('aliases',None)
            scan.get('retired',{}).pop(name,None)
        elif source==root/'assets/trainers.json':
            for row in scan:
                for key in ('id','name'):row.pop(key,None)
        if used(scan):raise ValueError('物种仍被引用，请先解除关联：'+str(source.relative_to(root)))
    for owner,events in state['events'].items():
        if used(events):raise ValueError('物种仍被地图事件引用：'+owner)
    # Pixel bindings live outside state.docs.
    for bundle in state['assets']['tilesets']:
        for sprite in bundle.get('sprites',[]):
            binding=sprite.get('resource',{})
            if binding.get('kind') in ('battle_front','battle_back','species_icon') and binding.get('target') in identities:
                raise ValueError('物种仍被像素素材绑定：'+bundle['id'])
    for owner,script in state['tables']['scripts'].items():
        for statements in script.get('stmts',{}).values():
            for cmd,args in statements:
                operand=SPECIES_OPERANDS.get(cmd)
                if operand is None or operand>=len(args):continue
                try:number=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
                except (ValueError,TypeError):continue
                if number==index:raise ValueError('物种仍被脚本数字编号引用：'+owner)
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or source==root/'assets/editor/tilesets.json' or '/maps/' in str(source):continue
        if used(json.loads(source.read_text())):raise ValueError('物种仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in tokens):raise ValueError('物种仍被引擎代码引用：'+str(source.relative_to(root)))


def validate_standalone(root,table,value):
    path=root/'assets/editor/species.json'
    if not path.exists() or table in ('texts','dex'):return
    meta=json.loads(path.read_text());retired=meta.get('retired',{})
    if not retired:return
    names=set(retired)|{old for old,target in meta.get('aliases',{}).items() if target in retired}
    def visit(v):
        if isinstance(v,str):
            if v.removeprefix('SPECIES_') in names:raise ValueError('内容引用已删除物种：'+v)
        elif isinstance(v,list):
            for child in v:visit(child)
        elif isinstance(v,dict):
            for key,child in v.items():
                if key not in ('display','description','text','name','id','local_id'):visit(child)
    visit(value)
    if table=='scripts' and isinstance(value,dict):
        indices={p['index'] for p in retired.values()}
        for statements in value.get('stmts',{}).values():
            for cmd,args in statements:
                operand=SPECIES_OPERANDS.get(cmd)
                if operand is None or operand>=len(args):continue
                try:number=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
                except (ValueError,TypeError):continue
                if number in indices:raise ValueError('脚本物种数字编号已删除')
