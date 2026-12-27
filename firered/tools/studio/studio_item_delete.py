"""Retire custom items after explicit reference cleanup, keeping numeric slots."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import studio_items
from studio_map_rename import contains
from studio_item_rename import ITEM_OPERANDS

def apply(root,state,name,policy):
    meta=state['docs'][studio_items.identity_path(root)]
    if name not in meta.get('custom_items',[]):raise ValueError('仅已登记的自制道具可删除')
    if not isinstance(policy,dict) or set(policy)!={'save_policy','capture_ball'} or policy['save_policy']!='discard' or policy['capture_ball'] not in studio_items.BALL_ART:
        raise ValueError('删除需明确 discard 旧存档道具并指定原生 capture_ball')
    rows=state['tables']['items'];index=next(i for i,r in enumerate(rows) if r['name']==name)
    ensure_unreferenced(root,state,name,index)
    rows[index]=studio_items.tombstone(name);meta['custom_items'].remove(name)
    meta.setdefault('retired',{})[name]=dict(index=index,**policy)
    studio_items.validate_identities(root,state)


def ensure_unreferenced(root,state,name,index):
    meta=state['docs'][studio_items.identity_path(root)]
    identities={name}|{old for old,target in meta.get('aliases',{}).items() if target==name}
    tokens=identities|{'ITEM_'+n for n in identities}
    def used(value):return any(contains(value,n) for n in tokens)
    # All references must be removed in the same transaction; never silently rewrite gameplay.
    for source,doc in state['docs'].items():
        if source in (studio_items.identity_path(root),root/'assets/text/lines.json',root/'assets/pokedex_entries.json'):continue
        scan=copy.deepcopy(doc)
        if source==root/'assets/items.json':
            scan=[r for r in scan if r['name']!=name]
            for row in scan:
                for key in ('description','display'):row.pop(key,None)
        if source==root/'assets/trainers.json':
            for row in scan:
                for key in ('id','name'):row.pop(key,None)
        if used(scan):raise ValueError('道具仍被引用，请先解除关联：'+str(source.relative_to(root)))
    for owner,events in state['events'].items():
        if used(events):raise ValueError('道具仍被地图事件引用：'+owner)
    for bundle in state['assets']['tilesets']:
        for sprite in bundle.get('sprites',[]):
            binding=sprite.get('resource',{})
            if binding.get('kind')=='item_icon' and binding.get('target') in identities:raise ValueError('道具仍有图标绑定，请先解除：'+bundle['id'])
    # Numeric item operands also retain the original slot; deleting their target is unsafe.
    for owner,script in state['tables']['scripts'].items():
        for statements in script.get('stmts',{}).values():
            for cmd,args in statements:
                operand=ITEM_OPERANDS.get(cmd)
                if operand is None or operand>=len(args):continue
                try:number=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
                except (ValueError,TypeError):continue
                if number==index:raise ValueError('道具仍被脚本数字编号引用：'+owner)
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or source==root/'assets/editor/tilesets.json' or '/maps/' in str(source):continue
        if used(json.loads(source.read_text())):raise ValueError('道具仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in tokens):raise ValueError('道具仍被引擎代码引用：'+str(source.relative_to(root)))


def validate_standalone(root,table,value):
    """Protect legacy single-record editors, which bypass the project transaction."""
    path=studio_items.identity_path(root)
    if not path.exists() or table in ('texts','dex'):return
    meta=json.loads(path.read_text());retired=meta.get('retired',{})
    if not retired:return
    names=set(retired)|{old for old,target in meta.get('aliases',{}).items() if target in retired}
    normalized={studio_items.normalized_id(n) for n in names}
    def visit(value):
        if isinstance(value,str):
            if studio_items.normalized_id(value.removeprefix('ITEM_')) in normalized:
                raise ValueError('内容引用已删除道具，请先解除关联：'+value)
        elif isinstance(value,list):
            for child in value:visit(child)
        elif isinstance(value,dict):
            for key,child in value.items():
                if key in ('display','description','text','name','id','local_id'):continue
                visit(child)
    visit(value)
    if table=='scripts' and isinstance(value,dict):
        indices={p['index'] for p in retired.values()}
        for statements in value.get('stmts',{}).values():
            for cmd,args in statements:
                operand=ITEM_OPERANDS.get(cmd)
                if operand is None or operand>=len(args):continue
                try:number=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
                except (ValueError,TypeError):continue
                if number in indices:raise ValueError('脚本道具数字编号已删除')
