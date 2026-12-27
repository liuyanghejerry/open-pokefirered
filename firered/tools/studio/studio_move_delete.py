"""Retire custom moves after explicit reference cleanup, keeping numeric slots."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import studio_moves
from studio_map_rename import contains
from studio_move_rename import MOVE_OPERANDS

def apply(root,state,name,policy):
    meta=state['docs'][(root/'assets/move_anims.json')]
    if name not in meta.get('custom_moves',[]):raise ValueError('仅已登记的自制招式可删除')
    if policy!='forget':raise ValueError('删除需要明确 forget 旧存档招式策略')
    rows=state['tables']['moves'];index=next(i for i,r in enumerate(rows) if r['name']==name)
    ensure_unreferenced(root,state,name,index)
    rows[index]=studio_moves.tombstone(name);meta['custom_moves'].remove(name)
    meta.setdefault('retired',{})[name]=dict(index=index,save_policy=policy)
    meta['moves'].pop(name,None)
    studio_moves.validate_identities(root,state)


def ensure_unreferenced(root,state,name,index):
    meta=state['docs'][(root/'assets/move_anims.json')]
    identities={name}|{old for old,target in meta.get('aliases',{}).items() if target==name}
    tokens=identities|{'MOVE_'+n for n in identities}
    def used(value):return any(contains(value,n) for n in tokens)
    # All references must be removed in the same transaction; never silently rewrite gameplay.
    for source,doc in state['docs'].items():
        if source in ((root/'assets/move_anims.json'),root/'assets/text/lines.json',root/'assets/pokedex_entries.json'):continue
        scan=copy.deepcopy(doc)
        if source==root/'assets/pokedex.json':
            scan['moves']=[r for r in scan['moves'] if r['name']!=name]
        if source==root/'assets/trainers.json':
            for row in scan:
                for key in ('id','name'):row.pop(key,None)
        if used(scan):raise ValueError('招式仍被引用，请先解除关联：'+str(source.relative_to(root)))
    for owner,events in state['events'].items():
        if used(events):raise ValueError('招式仍被地图事件引用：'+owner)
    if used(meta.get('labels',{})):raise ValueError('招式仍被动画指令引用')
    # Numeric item operands also retain the original slot; deleting their target is unsafe.
    for owner,script in state['tables']['scripts'].items():
        for statements in script.get('stmts',{}).values():
            for cmd,args in statements:
                operand=MOVE_OPERANDS.get(cmd)
                if operand is None or operand>=len(args):continue
                try:number=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
                except (ValueError,TypeError):continue
                if number==index:raise ValueError('招式仍被脚本数字编号引用：'+owner)
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or source==root/'assets/editor/tilesets.json' or '/maps/' in str(source):continue
        if used(json.loads(source.read_text())):raise ValueError('招式仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in tokens):raise ValueError('招式仍被引擎代码引用：'+str(source.relative_to(root)))

def validate_standalone(root,table,value):
    """Protect legacy single-record editors, which bypass the project transaction."""
    path=root/'assets/move_anims.json'
    if not path.exists() or table in ('texts','dex'):return
    meta=json.loads(path.read_text());retired=meta.get('retired',{})
    if not retired:return
    names=set(retired)|{old for old,target in meta.get('aliases',{}).items() if target in retired}
    normalized=names
    def visit(value):
        if isinstance(value,str):
            if value.removeprefix('MOVE_') in normalized:
                raise ValueError('内容引用已删除招式，请先解除关联：'+value)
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
                operand=MOVE_OPERANDS.get(cmd)
                if operand is None or operand>=len(args):continue
                try:number=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
                except (ValueError,TypeError):continue
                if number in indices:raise ValueError('脚本招式数字编号已删除')
