"""Unified species/dex/growth authoring without shifting existing species IDs."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_abilities
import copy
import json
import re

TRANSACTION_FILES=('growth.json','tmhm_learnsets.json','editor/species.json')
# Public dependency closure covers both transaction metadata and appended art.
FILES=tuple(dict.fromkeys((*TRANSACTION_FILES,*__import__('studio_species_records').FILES)))
DEFAULT={'version':1,'species':{}}

def attach(root,state,digest):
    for name in TRANSACTION_FILES:
        path=root/'assets'/name
        raw=path.read_bytes() if path.exists() else json.dumps(DEFAULT).encode()
        state['docs'][path]=json.loads(raw);digest.update(name.encode()+raw)
    state['tables']['pokemon']={s['name']:record(root,state,s['name']) for s in state['tables']['species'] if not s.get('studio_retired')}
    validate_aliases(root,state)

def record(root,state,id):
    species=next((s for s in state['tables']['species'] if s['name']==id),None)
    if species is None or species.get('studio_retired'):raise ValueError('物种不存在或已删除：'+id)
    growth=state['docs'][root/'assets/growth.json'];meta=state['docs'][root/'assets/editor/species.json']['species'].get(id,{})
    return copy.deepcopy(dict(**{key:meta[key] for key in ('display_name','habitat') if key in meta},species=species,dex=state['tables']['dex'].get(id,{}),growth_rate=growth['growth_rate'].get(id,'GROWTH_MEDIUM_FAST'),learnset=growth['learnsets'].get(id,[]),evolutions=growth['evolutions'].get(id,[]),machines=state['docs'][root/'assets/tmhm_learnsets.json'].get(id,[]),graphics_source=meta.get('graphics_source',id),cry_source=meta.get('cry_source',id)))

def template(root,state,id,new_id):
    value=record(root,state,id);value['species']['name']=new_id
    return value

def apply(root,state,id,value,create):
    if id in state['docs'][root/'assets/editor/species.json'].get('aliases',{}) or id in state['docs'][root/'assets/editor/species.json'].get('retired',{}):raise ValueError('物种标识已保留为旧存档别名，不能复用')
    if not isinstance(value,dict) or set(value)-{'display_name','habitat'}!={'species','dex','growth_rate','learnset','evolutions','machines','graphics_source','cry_source'}:raise ValueError('宝可梦记录需要物种、图鉴、成长与素材来源字段')
    if not isinstance(value['species'],dict) or value['species'].get('name')!=id or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',id):raise ValueError('物种标识须与内容一致，使用大写字母、数字和下划线')
    rows=state['tables']['species'];index=next((i for i,s in enumerate(rows) if s['name']==id),None)
    if create!=(index is None):raise ValueError('物种创建或修改目标状态不符')
    if value['species'].get('studio_retired'):raise ValueError('不能直接创建删除占位记录')
    v=copy.deepcopy(value);machines=v['machines']
    if not isinstance(machines,list) or any(type(n) is not int or not 1<=n<=58 for n in machines) or len(set(machines))!=len(machines):raise ValueError('招式机器需要不重复的 1–58 编号')
    v['species']['tmhm']=[sum(1<<(n-1) for n in machines if n<=32),sum(1<<(n-33) for n in machines if n>32)]
    if index is None:
        if len(rows)>=65536:raise ValueError('物种编号空间已满')
        rows.append(v['species'])
    else:rows[index]=v['species']
    state['tables']['dex'][id]=v['dex']
    growth=state['docs'][root/'assets/growth.json']
    for key,field in [('learnsets','learnset'),('evolutions','evolutions'),('growth_rate','growth_rate')]:growth[key][id]=v[field]
    state['docs'][root/'assets/tmhm_learnsets.json'][id]=machines
    meta=state['docs'][root/'assets/editor/species.json']['species'];old=meta.get(id,{})
    meta[id]=dict(graphics_source=v['graphics_source'],cry_source=v['cry_source'],custom=bool(create or old.get('custom')))
    for key in ('display_name','habitat'):
        if key in v:meta[id][key]=v[key]
    state['tables']['pokemon'][id]=v

def validate(root,state,id):
    v=state['tables']['pokemon'][id];s=v['species'];d=v['dex']
    if v.get('habitat') is not None and (type(v['habitat']) is not int or not 0<=v['habitat']<9):raise ValueError('图鉴生境需要0–8分类或null恢复默认')
    label=v.get('display_name')
    if label is not None:
        from studio_ui import font
        glyphs=font(root)
        if not isinstance(label,str) or not 1<=len(label)<=10 or label!=label.strip() or any(c not in glyphs for c in label):
            raise ValueError('宝可梦显示名需要游戏字体支持的 1–10 个字符，首尾不留空白；null 恢复默认')
        if sum(glyphs[c]['width'] for c in label)>60:raise ValueError('宝可梦显示名超过 60 像素，请缩短名称')
    native=json.loads((root/'assets/pokedex.json').read_text());types=set(native['types']);abilities=studio_abilities.native_ids(root)|set(state['tables']['abilities']);eggs={a for r in native['species'] for a in r['egg_groups']}
    def integer(value,lo,hi,label):
        if type(value) is not int or not lo<=value<=hi:raise ValueError(label+f' 需要 {lo}–{hi}')
    for key in ('base_hp','base_atk','base_def','base_speed','base_spatk','base_spdef'):integer(s.get(key),1,255,key)
    for key in ('catch_rate','flee_rate','gender_ratio','base_friendship'):integer(s.get(key),0,255,key)
    integer(s.get('exp_yield'),0,65535,'经验收益');integer(s.get('egg_cycles'),1,65535,'孵化周期')
    for key,valid,count in [('types',types,2),('abilities',abilities,2),('egg_groups',eggs,2)]:
        if not isinstance(s.get(key),list) or len(s[key])!=count or any(a not in valid for a in s[key]):raise ValueError(key+' 需要两个已注册值')
    if not isinstance(s.get('ev_yield'),list) or len(s['ev_yield'])!=6:raise ValueError('努力值收益需要六项')
    for n in s['ev_yield']:integer(n,0,3,'努力值收益')
    if not isinstance(d,dict) or any(not isinstance(d.get(k),str) or len(d[k])>4096 for k in ('category','desc')):raise ValueError('图鉴需要分类及说明文本')
    for key in ('height','weight','pokemon_scale','trainer_scale'):integer(d.get(key),1,65535,'图鉴 '+key)
    for key in ('pokemon_offset','trainer_offset'):integer(d.get(key),-32768,32767,'图鉴 '+key)
    growth=json.loads((root/'assets/growth.json').read_text());rates=set(growth['growth_rate'].values());kinds={e['kind'] for es in growth['evolutions'].values() for e in es}
    if v['growth_rate'] not in rates:raise ValueError('未知成长曲线')
    moves={r['name'] for r in state['tables']['moves']};species={r['name'] for r in state['tables']['species']};items={r['name'] for r in state['tables']['items']}
    if not isinstance(v['learnset'],list) or not 1<=len(v['learnset'])<=512:raise ValueError('学习表需要 1–512 项')
    last=0
    for row in v['learnset']:
        if not isinstance(row,list) or len(row)!=2 or row[1] not in moves:raise ValueError('学习表招式无效')
        integer(row[0],1,100,'学习等级')
        if row[0]<last:raise ValueError('学习表应按等级递增排列')
        last=row[0]
    if not isinstance(v['evolutions'],list) or len(v['evolutions'])>16:raise ValueError('最多 16 条进化路线')
    for e in v['evolutions']:
        if not isinstance(e,dict) or e.get('kind') not in kinds or e.get('to') not in species or not isinstance(e.get('param'),str):raise ValueError('进化方法、目标或参数无效')
        if e['to']==id:raise ValueError('不能进化为自身')
        if e['kind'].startswith('EVO_LEVEL'):
            if not e['param'].isdigit() or not 1<=int(e['param'])<=100:raise ValueError('进化等级需要 1–100')
        elif e['kind'] in ('EVO_ITEM','EVO_TRADE_ITEM'):
            if e['param'].removeprefix('ITEM_') not in items:raise ValueError('进化道具不存在')
        elif not e['param'].isdigit() or not 0<=int(e['param'])<=255:raise ValueError('进化参数需要 0–255')
    native_names={r['name'] for r in native['species']}
    metadata=state['docs'][root/'assets/editor/species.json']['species']
    for field in ('graphics_source','cry_source'):
        source=v[field]
        if not isinstance(source,str):raise ValueError('素材来源必须是字符串标识')
        if field=='cry_source' and source in state['tables'].get('audio',{}):
            if state['tables']['audio'][source].get('kind')!='cry':raise ValueError('宝可梦叫声来源必须是 cry 音频')
            continue
        if source not in native_names or metadata.get(source,{}).get('custom'):raise ValueError('素材来源请选择已有原生物种；自制图像通过像素素材绑定')

def paths(root):return [root/'assets'/p for p in ('pokedex.json','pokedex_entries.json',*TRANSACTION_FILES)]


def validate_aliases(root,state):
    doc=state['docs'][root/'assets/editor/species.json']
    aliases=doc.get('aliases',{})
    if not isinstance(aliases,dict):raise ValueError('物种别名目录必须是对象')
    names={s['name'] for s in state['tables']['species']}
    retired=doc.get('retired',{})
    if not isinstance(retired,dict):raise ValueError('已删除物种目录必须是对象')
    rows=state['tables']['species'];active={s['name'] for s in rows if not s.get('studio_retired') and s['name']!='NONE'}
    rates={'GROWTH_MEDIUM_FAST','GROWTH_ERRATIC','GROWTH_FLUCTUATING','GROWTH_MEDIUM_SLOW','GROWTH_FAST','GROWTH_SLOW'}
    for name,policy in retired.items():
        if not isinstance(name,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',name) or not doc['species'].get(name,{}).get('custom'):
            raise ValueError('仅自制物种可以保留删除策略')
        if not isinstance(policy,dict) or set(policy)!={'index','replacement','growth_rate'}:raise ValueError('物种删除策略字段无效')
        index=policy['index'];target=policy['replacement']
        if type(index) is not int or not 0<=index<len(rows) or rows[index]['name']!=name or not rows[index].get('studio_retired'):
            raise ValueError('已删除物种必须保留原编号的占位记录')
        if not isinstance(target,str) or target not in active or target in aliases or target in retired:raise ValueError('替代物种必须为现有非删除物种，不能为NONE或形成迁移链')
        if not isinstance(policy['growth_rate'],str) or policy['growth_rate'] not in rates:raise ValueError('原物种成长曲线无效')
    if any(s.get('studio_retired') and s['name'] not in retired for s in rows):raise ValueError('物种占位记录缺少删除策略')

    for old,new in aliases.items():
        if not isinstance(old,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',old):raise ValueError('旧物种标识无效')
        if old in names or not isinstance(new,str) or new not in names or new in aliases:
            raise ValueError('物种别名必须直接指向现有物种，旧标识不可复用')
        if not doc['species'].get(new,{}).get('custom'):
            raise ValueError('物种改名别名仅支持自制物种')


# Transaction authoring and record editors retain independent validated APIs.
def __getattr__(name):
    import studio_species_records as records
    return getattr(records,name)

_transaction_validate = validate
def validate(*args, **kwargs):
    import studio_species_records as records
    if bool(args) and hasattr(args[0], 'ROOT'):
        return records.validate(*args, **kwargs)
    return _transaction_validate(*args, **kwargs)
