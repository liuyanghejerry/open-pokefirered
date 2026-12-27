"""Author complete encounter tables while preserving native slot probabilities."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json

SLOTS={'land':12,'water':5,'fishing':10,'rock_smash':5}

def validate(studio,name,value,extra_species=(),extra_maps=()):
    if name not in studio.map_registry() and name not in extra_maps:raise ValueError('遭遇表所属地图不存在')
    if not isinstance(value,dict) or not {'rate','mons'}<=set(value) or set(value)-{'rate','mons','water','fishing','rock_smash'}:raise ValueError('遭遇表字段无效')
    known={s['name'] for s in studio.table_root('species')[3]}|set(extra_species)
    for kind,count in SLOTS.items():
        table=value if kind=='land' else value.get(kind)
        if table is None:continue
        if not isinstance(table,dict) or kind!='land' and set(table)!={'rate','mons'}:raise ValueError('遭遇分组需要 rate 和 mons')
        rate=table.get('rate');rows=table.get('mons')
        if type(rate) is not int or not 0<=rate<=255:raise ValueError('遭遇率应为 0–255')
        if not isinstance(rows,list) or len(rows) not in ((0,count) if kind=='land' else (count,)):raise ValueError(f'{kind} 遭遇需要 {count} 个概率槽')
        if not rows and rate:raise ValueError('没有草地遭遇时遭遇率应为 0')
        for row in rows:
            if not isinstance(row,dict) or set(row)!={'species','min_level','max_level'}:raise ValueError('遭遇槽字段无效')
            if not isinstance(row['species'],str) or row['species'] not in known:raise ValueError('未知遭遇宝可梦')
            lo,hi=row['min_level'],row['max_level']
            if any(type(n) is not int for n in (lo,hi)) or not 1<=lo<=hi<=100:raise ValueError('遭遇等级应为 1–100，最低不高于最高')

def save(studio,name,value,expected):
    validate(studio,name,value)
    path,raw,doc,rows=studio.table_root('encounters')
    if name in rows:
        if expected!=studio.revision(raw):raise FileExistsError('遭遇表已变化，请重新载入')
    elif expected!='new':raise FileExistsError('遭遇表不存在，请重新载入')
    rows[name]=copy.deepcopy(value)
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))
