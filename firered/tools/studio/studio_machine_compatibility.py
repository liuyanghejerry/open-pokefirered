"""Independent TM/HM species lists; template compatibility remains the default."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,re
FIELD='machine_compatibility'
def is_machine(value):
    name=value.get('behavior') or value.get('name','')
    return isinstance(name,str) and bool(re.fullmatch(r'(?:TM(?:0[1-9]|[1-4][0-9]|50)|HM0[1-8])',name))
def with_default(value):
    value=copy.deepcopy(value)
    if is_machine(value):value.setdefault(FIELD,dict(mode='template',species=[]))
    return value

def validate(studio,value,extra_species=()):
    if FIELD not in value:return
    if not is_machine(value):raise ValueError('只有技能机或秘传机可以配置兼容名单')
    config=value[FIELD]
    if not isinstance(config,dict) or set(config)!={'mode','species'} or config['mode'] not in ('template','list'):raise ValueError('技能机兼容性需要 template 或 list 模式及 species 名单')
    names=config['species'];known={s['name'] for s in studio.table_root('species')[3] if s['name']!='NONE' and not s.get('studio_retired')}|set(extra_species)
    if not isinstance(names,list) or len(names)>len(known) or any(not isinstance(s,str) or s not in known for s in names) or len(set(names))!=len(names):raise ValueError('技能机兼容名单需要不重复的有效宝可梦标识')
    if config['mode']=='template' and names:raise ValueError('沿用模板模式的兼容名单需要为空')

def shape(old,value):
    result=copy.deepcopy(old)
    if FIELD in value:result[FIELD]=copy.deepcopy(value[FIELD])
    return result
