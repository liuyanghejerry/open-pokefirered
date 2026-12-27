"""Editable direct lifecycle hooks, sharing the engine's native map-script table."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
CONDITIONS={'on_frame':'每帧检查','on_warp_into_map':'传送进入后检查'}
TAGS={'on_transition':'进入地图','on_load':'加载地图','on_resume':'恢复地图','on_return_to_field':'返回地图画面'}

def executable(value):return bool(value.get('runnable')) and not any(op=='map_script_2' for rows in value.get('stmts',{}).values() for op,args in rows)

def scripts(studio):
    result={}
    for table in ('map-scripts','scripts'):
        for key,value in studio.table_root(table)[3].items():
            if executable(value):result[key]=value
    return result


def read(studio,key):
    studio.validate_text_label(key)
    path,raw,doc,rows=studio.table_root('map-bindings')
    value=effective(doc,key)
    return dict(value=value,revision=studio.revision(raw),source=str(path.relative_to(studio.ROOT)),choices=dict(hooks=TAGS,conditions=CONDITIONS,condition_sources=list(condition_sources(studio)),script=list(scripts(studio))),resources=dict(cards=[]))


def validate(studio,key,value,old,extra_maps=(),extra_scripts=None):
    if key not in studio.map_registry() and key not in extra_maps:raise ValueError('地图不存在：'+key)
    if not isinstance(value,dict) or any(not isinstance(k,str) or not isinstance(v,(str,list)) for k,v in value.items()):raise ValueError('地图脚本绑定需要标签到脚本名称的对象')
    available={**scripts(studio),**(extra_scripts or {})}
    for tag in set(value)|set(old):
        if value.get(tag)==old.get(tag):continue
        if tag in CONDITIONS:
            if tag in value:
                if isinstance(value[tag],str):
                    if value[tag] not in condition_sources(studio):raise ValueError('原作条件表不存在：'+value[tag])
                else:validate_rows(value[tag],available)
            continue
        if tag not in TAGS:raise ValueError('未知生命周期：'+tag)
        if tag in value and (value[tag] not in available or not executable(available[value[tag]])):raise ValueError('绑定目标不是可执行脚本：'+value[tag])
    return value


def save(studio,key,value,expected):
    path,raw,doc,rows=studio.table_root('map-bindings')
    if studio.revision(raw)!=expected:raise FileExistsError('地图脚本绑定已变化，请重新载入')
    old=effective(doc,key)
    validate(studio,key,value,old)
    changed={tag for tag in {*TAGS,*CONDITIONS} if old.get(tag)!=value.get(tag)}
    authored=set(doc.setdefault('studio_bindings',{}).get(key,[]))|changed
    # Restoring a native table also restores its native dispatch policy.
    authored-={tag for tag in CONDITIONS if isinstance(value.get(tag),str)}
    doc['studio_bindings'][key]=sorted(authored)
    stored=dict(value)
    conditions=doc.setdefault('studio_conditions',{})
    for tag in CONDITIONS:
        label=condition_label(key,tag)
        if isinstance(value.get(tag),list):conditions[label]=value[tag];stored[tag]=label
        else:conditions.pop(label,None)
    rows[key]=stored
    import json
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)


def condition_label(key,tag):return '@studio-map-hook:'+key+':'+tag


def effective(doc,key):
    import copy
    value=copy.deepcopy(doc['maps'].get(key,{}))
    for tag,label in list(value.items()):
        if tag in CONDITIONS and label in doc.get('studio_conditions',{}):value[tag]=copy.deepcopy(doc['studio_conditions'][label])
    return value


def validate_rows(rows,available):
    import re
    if not isinstance(rows,list) or len(rows)>64:raise ValueError('条件表最多 64 行')
    def operand(v):
        if not isinstance(v,str):return False
        if re.fullmatch(r'VAR_[A-Z0-9_]{1,100}',v):return True
        try:return bool(re.fullmatch(r'(?:[0-9]+|0x[0-9a-fA-F]+)',v)) and 0<=int(v,16 if v.startswith('0x') else 10)<=65535
        except ValueError:return False
    for row in rows:
        if not isinstance(row,dict) or set(row)!={'var','value','script'}:raise ValueError('条件行需要 var、value、script')
        if not operand(row['var']) or not operand(row['value']):raise ValueError('条件两侧需要 VAR_变量名或 0–65535 整数')
        if not isinstance(row['script'],str) or row['script'] not in available or not executable(available[row['script']]):raise ValueError('条件目标不是可执行脚本：'+str(row['script']))


def condition_sources(studio):
    return {key:value for key,value in studio.table_root('map-scripts')[3].items() if any(op=='map_script_2' for rows in value.get('stmts',{}).values() for op,args in rows)}
