"""Explicit symbolic script operands shared by manual editing and AI validation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from studio_pending_dependencies import OPERANDS, PREFIXES, TEXT_OPERANDS
TABLES={'items','species','moves','trainers','menus'}
LABELS={'items':'道具','species':'种族','moves':'招式','trainers':'训练师','menus':'菜单'}

def catalog(studio,overrides=None):
    overrides=overrides or {};result={};identities={}
    for table in sorted(TABLES):
        field='id' if table=='trainers' else 'name'
        source=studio.table_root(table)[3];rows={str(k):v for k,v in (enumerate(source) if isinstance(source,list) else source.items())}
        aliases={}
        for key,row in rows.items():
            if not isinstance(row,dict):continue
            stable=str(row.get(field) or key);prefix=PREFIXES[table]
            token=stable if stable.startswith(prefix) else prefix+stable
            aliases[key]=aliases[stable]=token
        identities[table]=aliases
        for (kind,key),value in overrides.items():
            if kind!=table:continue
            # Display names are not record selectors, especially trainer names.
            for existing,row in list(rows.items()):
                if str(key) in {existing,str(row.get(field))}:rows.pop(existing)
            rows[str(key)]=value
        pool={}
        for key,row in rows.items():
            if not isinstance(row,dict) or row.get('_studio_delete') or row.get('studio_retired'):continue
            name=row.get(field) or key;prefix=PREFIXES[table]
            token=str(name) if str(name).startswith(prefix) else prefix+str(name)
            pool[token]=str(row.get('display') or row.get('name') or name)
        result[table]=pool
    return dict(choices=result,identities=identities)

def choices(studio,overrides=None):
    return catalog(studio,overrides)['choices']


def metadata():
    return {op:{str(index):table for table,index in refs if table in TABLES} for op,refs in OPERANDS.items() if any(table in TABLES for table,_ in refs)}

def validate(value,old,pools,texts):
    if not isinstance(value,dict) or value.get('_studio_delete'):return
    old=old or {};prefixes=tuple(PREFIXES[t] for t in TABLES)
    for label,rows in value.get('stmts',{}).items():
        previous=old.get('stmts',{}).get(label,[])
        for index,row in enumerate(rows):
            if index<len(previous) and row==previous[index]:continue
            if not isinstance(row,list) or len(row)!=2:continue # structural validation reports this
            op,args=row
            if not isinstance(args,list):continue
            for table,position in OPERANDS.get(op,()):
                if table not in TABLES or position>=len(args):continue
                token=args[position]
                # Runtime numeric/variable operands retain their existing semantics.
                # Only explicit typed symbols are resolved here, never arbitrary text.
                if isinstance(token,str) and token.startswith(prefixes) and token not in pools[table]:
                    raise ValueError(f'{label} 第 {index+1} 条 {op} 参数 {position+1} 的{LABELS[table]}标识不存在：{token}')
            for position in TEXT_OPERANDS.get(op,()):
                if position<len(args) and args[position] not in texts:
                    raise ValueError(f'{label} 第 {index+1} 条 {op} 对话文本标签不存在：{args[position]}')

def validate_scopes(studio,overrides,targets=None):
    scripts=[(t,k,v) for (t,k),v in overrides.items() if (targets is None or (t,k) in targets) and t in studio.studio_script_flow.TABLES and isinstance(v,dict) and not v.get('_studio_delete')]
    if not scripts:return
    pools=choices(studio,overrides);texts=set(studio.table_root('texts')[3])
    for (table,key),value in overrides.items():
        if table=='texts':
            if isinstance(value,dict) and value.get('_studio_delete'):texts.discard(key)
            else:texts.add(key)
    for table,key,value in scripts:
        previous=studio.table_root(table)[3].get(key)
        validate(value,previous,pools,texts)
