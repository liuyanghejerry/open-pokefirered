"""Retire custom abilities while retaining old party identity and behavior."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
import studio_abilities
MARKER='_studio_delete'

def existing(studio,key):
    value=studio_abilities.library(studio)['abilities'].get(key)
    if not value or value.get('studio_retired'):raise ValueError('只能删除未退役的自定义特性')
    return value

def references(studio,key,overrides=None):
    existing(studio,key);overrides=overrides or {};found=[]
    rows=copy.deepcopy(studio.table_root('species')[3])
    for (table,id),value in overrides.items():
        if table!='species':continue
        at=int(id) if str(id).isdigit() else next((i for i,r in enumerate(rows) if r['name']==id),len(rows))
        if at<len(rows):rows[at]=value
        else:rows.append(value)
    for row in rows:
        if not isinstance(row,dict) or row.get(MARKER) or row.get('studio_retired'):continue
        if key in row.get('abilities',[]):found.append('species:'+row['name']+' → '+key)
    pattern=re.compile(r'(?<![A-Za-z0-9_])'+re.escape(key)+r'(?![A-Za-z0-9_])')
    for crate in ('firered-app','firered-data'):
        for path in (studio.ROOT/'crates'/crate/'src').rglob('*.rs'):
            for line,text in enumerate(path.read_text().splitlines(),1):
                if pattern.search(text):found.append(f'{path.relative_to(studio.ROOT)}:{line}（引擎引用）')
    return sorted(set(found))

def save(studio,key,value,expected,overrides=None):
    if value!={MARKER:True}:raise ValueError('无效删除草稿')
    refs=references(studio,key,overrides)
    if refs:raise ValueError('特性仍被引用，请先迁移引用：\n'+'\n'.join(refs[:30]))
    path=studio_abilities.path(studio);raw=path.read_bytes();doc=json.loads(raw)
    if studio.revision(raw)!=expected:raise FileExistsError('特性数据已变化，请重新预览')
    doc['abilities'][key]['studio_retired']=True
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)

def reject_retired(studio,value):
    retired={k for k,v in studio_abilities.library(studio)['abilities'].items() if v.get('studio_retired')}
    if isinstance(value,dict) and any(a in retired for a in value.get('abilities',[])):
        raise ValueError('特性已退役，不能重新分配')
