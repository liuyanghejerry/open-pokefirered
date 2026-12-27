"""Species progression records spanning growth, TM lists and compatibility bitmaps."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json
FILES=('growth.json','tmhm_learnsets.json','pokedex.json','egg_moves.json','tutor_learnsets.json')
RATES=('GROWTH_ERRATIC','GROWTH_FAST','GROWTH_FLUCTUATING','GROWTH_MEDIUM_FAST','GROWTH_MEDIUM_SLOW','GROWTH_SLOW')
KINDS=('EVO_BEAUTY','EVO_FRIENDSHIP','EVO_FRIENDSHIP_DAY','EVO_FRIENDSHIP_NIGHT','EVO_ITEM','EVO_LEVEL','EVO_LEVEL_ATK_EQ_DEF','EVO_LEVEL_ATK_GT_DEF','EVO_LEVEL_ATK_LT_DEF','EVO_LEVEL_CASCOON','EVO_LEVEL_NINJASK','EVO_LEVEL_SHEDINJA','EVO_LEVEL_SILCOON','EVO_TRADE','EVO_TRADE_ITEM')

def snapshot(studio):
    raw={n:(studio.ROOT/'assets'/n).read_bytes() for n in FILES}
    return raw,{n:json.loads(v) for n,v in raw.items()}

def version(studio,raw):return studio.revision(b''.join(studio.revision(raw[n]).encode() for n in FILES))

def record_value(name,docs):
    g=docs['growth.json']
    if not any(s['name']==name and not s.get('studio_retired') for s in docs['pokedex.json']['species']):raise ValueError('未知宝可梦')
    if name not in g['learnsets'] or name not in g['growth_rate']:raise ValueError('缺少成长数据')
    return dict(rate=g['growth_rate'][name],
        learnset=[dict(level=level,move=move) for level,move in g['learnsets'][name]],
        evolutions=copy.deepcopy(g['evolutions'].get(name,[])),
        machines=copy.deepcopy(docs['tmhm_learnsets.json'].get(name,[])),
        egg_moves=copy.deepcopy(docs['egg_moves.json'].get(name,[])),
        tutors=[int(k) for k in sorted(docs['tutor_learnsets.json']['moves'],key=int) if docs['tutor_learnsets.json']['learnsets'].get(name,0)&(1<<int(k))])

def read(studio,name):
    raw,docs=snapshot(studio)
    return dict(value=record_value(name,docs),
        revision=version(studio,raw),source='assets/growth.json + assets/tmhm_learnsets.json + assets/egg_moves.json + assets/tutor_learnsets.json',
        choices=dict(rate=list(RATES),move=[m['name'] for m in docs['pokedex.json']['moves'] if not m.get('studio_retired')],
                     kind=list(KINDS),item={'ITEM_'+i['name']:i.get('display') or i['name'] for i in studio.table_root('items')[3] if i['name']!='NONE' and not i.get('studio_retired')},tutor=copy.deepcopy(docs['tutor_learnsets.json']['moves']),
                     to=[s['name'] for s in docs['pokedex.json']['species'] if not s.get('studio_retired')]),resources=dict(cards=[]))

def validate(studio,name,value,extra_moves=(),extra_species=(),extra_items=()):
    if not isinstance(value,dict) or not {'rate','learnset','evolutions','machines'}<=set(value)<= {'rate','learnset','evolutions','machines','egg_moves','tutors'}:raise ValueError('成长数据字段不正确')
    dex=studio.table_root('species')[3]
    species={s['name'] for s in dex if not s.get('studio_retired')}|set(extra_species)
    if name not in species:raise ValueError('未知宝可梦')
    choices=dict(rate=RATES,kind=KINDS,to=species,move=[m['name'] for m in studio.table_root('moves')[3] if not m.get('studio_retired')])
    if value['rate'] not in choices['rate']:raise ValueError('未知成长曲线')
    moves=set(choices['move'])|set(extra_moves);species=set(choices['to'])|set(extra_species)
    eggs=value.get('egg_moves',[])
    if not isinstance(eggs,list) or len(eggs)>512 or any(not isinstance(m,str) or m=='NONE' or m not in moves for m in eggs) or len(set(eggs))!=len(eggs):raise ValueError('遗传招式需要最多 512 个不重复的有效招式')
    tutors=value.get('tutors',[])
    known_tutors={int(k) for k in json.loads((studio.ROOT/'assets/tutor_learnsets.json').read_text())['moves']}
    if not isinstance(tutors,list) or any(type(t) is not int or not 0<=t<32 or t not in known_tutors for t in tutors) or len(set(tutors))!=len(tutors):raise ValueError('教学招式需要不重复的有效教学编号')
    rows=value['learnset']
    if not isinstance(rows,list) or len(rows)>512:raise ValueError('等级招式最多 512 项')
    previous=0;seen=set()
    for row in rows:
        if not isinstance(row,dict) or set(row)!={'level','move'}:raise ValueError('等级招式需要等级和招式')
        level=row['level'];move=row['move']
        if type(level) is not int or not 1<=level<=100 or level<previous:raise ValueError('等级招式需按 1–100 级升序排列')
        if not isinstance(move,str) or move not in moves:raise ValueError('未知等级招式')
        if (level,move) in seen:raise ValueError('同一等级不能重复学习同一招式')
        previous=level;seen.add((level,move))
    evos=value['evolutions']
    if not isinstance(evos,list) or len(evos)>16:raise ValueError('进化分支最多 16 项')
    items={'ITEM_'+i['name'] for i in studio.table_root('items')[3] if not i.get('studio_retired')}|{'ITEM_'+name for name in extra_items}
    for e in evos:
        if not isinstance(e,dict) or set(e)!={'kind','param','to'}:raise ValueError('进化需要条件、参数和目标')
        if not isinstance(e['kind'],str) or e['kind'] not in choices['kind']:raise ValueError('未知进化条件')
        if not isinstance(e['to'],str) or e['to'] not in species or e['to']==name:raise ValueError('无效进化目标')
        p=e['param'];kind=e['kind']
        if not isinstance(p,str):raise ValueError('进化参数需要文本')
        if kind in ('EVO_ITEM','EVO_TRADE_ITEM'):
            if p not in items:raise ValueError('未知进化道具')
        elif kind.startswith('EVO_LEVEL'):
            if not p.isascii() or not p.isdigit() or not 1<=int(p)<=100:raise ValueError('进化等级需要 1–100')
        elif kind=='EVO_BEAUTY':
            if not p.isascii() or not p.isdigit() or not 0<=int(p)<=255:raise ValueError('美丽度需要 0–255')
        elif p!='0':raise ValueError('此进化条件的参数应为 0')
    machines=value['machines']
    if not isinstance(machines,list) or len(machines)>58 or any(type(n) is not int or not 1<=n<=58 for n in machines) or len(set(machines))!=len(machines):raise ValueError('技能机编号为 1–58，不能重复')

def save(studio,name,value,expected):
    validate(studio,name,value)
    raw,docs=snapshot(studio)
    if version(studio,raw)!=expected:raise FileExistsError('成长或宝可梦数据已变化，请重新载入')
    g=docs['growth.json'];g['growth_rate'][name]=value['rate'];g['learnsets'][name]=[[r['level'],r['move']] for r in value['learnset']]
    g['evolutions'][name]=copy.deepcopy(value['evolutions'])
    docs['tmhm_learnsets.json'][name]=sorted(value['machines'])
    if 'egg_moves' in value:docs['egg_moves.json'][name]=copy.deepcopy(value['egg_moves'])
    if 'tutors' in value:docs['tutor_learnsets.json']['learnsets'][name]=sum(1<<t for t in value['tutors'])
    bits=[0,0]
    for n in value['machines']:bits[(n-1)//32]|=1<<((n-1)%32)
    next(s for s in docs['pokedex.json']['species'] if s['name']==name)['tmhm']=bits
    payload={n:(json.dumps(v,ensure_ascii=False,indent=2)+'\n').encode() for n,v in docs.items() if (n!='egg_moves.json' or 'egg_moves' in value) and (n!='tutor_learnsets.json' or 'tutors' in value)};written=[]
    try:
        for n in payload:studio.write_checked(studio.ROOT/'assets'/n,payload[n],studio.revision(raw[n]));written.append(n)
    except Exception:
        for n in reversed(written):
            path=studio.ROOT/'assets'/n
            if path.read_bytes()==payload[n]:path.write_bytes(raw[n])
        raise
    return version(studio,{**raw,**payload})
