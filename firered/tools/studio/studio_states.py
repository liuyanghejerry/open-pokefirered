"""Document named story state without editing the player's current save."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import re
import studio_map_callbacks


def path(root):return root/'assets/editor/story-state.json'

def attach(root,state,digest):
    source=path(root);raw=source.read_bytes() if source.exists() else b''
    doc=json.loads(raw) if raw else {'version':1,'states':{}}
    if doc.get('version')!=1 or not isinstance(doc.get('states'),dict):raise ValueError('剧情状态目录格式无效')
    state['docs'][source]=doc;state['tables']['states']=doc['states'];digest.update(str(source).encode()+raw)

def kind(id):
    if not isinstance(id,str) or not re.fullmatch(r'(FLAG|VAR)_[A-Za-z0-9_]+',id):raise ValueError('剧情状态标识需要 FLAG_ 或 VAR_ 前缀')
    return 'flag' if id.startswith('FLAG_') else 'variable'

def template(id):return dict(kind=kind(id),label=id,description='')

def validate(id,value):
    expected=kind(id)
    if not isinstance(value,dict) or set(value)!={'kind','label','description'} or value['kind']!=expected:raise ValueError('剧情状态类型必须与标识前缀一致，字段为 kind / label / description')
    if not isinstance(value['label'],str) or not 1<=len(value['label'])<=120:raise ValueError('剧情状态名称需要 1–120 字符')
    if not isinstance(value['description'],str) or len(value['description'])>4000:raise ValueError('剧情状态说明最多 4000 字符')

def catalog(state,strings):
    ids=set(state['tables']['states'])
    for data in (state['tables'],state['events']):
        for _,text in strings(data):
            if re.fullmatch(r'(FLAG|VAR)_[A-Za-z0-9_]+',text):ids.add(text)
    return [dict(id=id,**state['tables']['states'].get(id,template(id)),documented=id in state['tables']['states']) for id in sorted(ids)]


def lifetime(id):
    kind(id)
    if id.startswith(('VAR_TEMP_', 'FLAG_TEMP_')):return 'temporary'
    if id.startswith(('VAR_0x8', 'VAR_FACING', 'VAR_RESULT', 'VAR_LAST_TALKED')):return 'special'
    return 'saved'


def rename(root,state,old,new,references):
    """Return affected records; retain flattened old-save aliases permanently."""
    if kind(old)!=kind(new) or lifetime(old)!=lifetime(new):raise ValueError('重命名不能改变状态类型或生命周期')
    if lifetime(old)!='saved':raise ValueError('临时或特殊状态暂不支持重命名')
    doc=state['docs'][path(root)];rows=state['tables']['states'];aliases=doc.setdefault('aliases',{})
    if old not in rows:raise ValueError('请先登记需要重命名的状态')
    if old==new or new in rows or new in aliases or references(state,new):raise ValueError('新状态标识已存在、被引用或已保留为存档别名')
    for source in (root/'assets/editor').glob('*.json'):
        if source==path(root) or source.name in ('map-layouts.json','ui-scenes.json','map-settings.json'):continue
        def contains(value):
            if isinstance(value,dict):return any(contains(v) for v in value.values())
            if isinstance(value,list):return any(contains(v) for v in value)
            return value==old
        if contains(json.loads(source.read_text())):raise ValueError('状态仍被尚未接入迁移的编辑器资源引用：'+str(source))
    if old.startswith(('FLAG_DEFEATED_', 'FLAG_BADGE')):raise ValueError('引擎派生状态暂不支持重命名')
    refs=references(state,old);editable=[]
    for ref in refs:
        table=ref.get('table');at=ref.get('path',[])
        if table=='scripts' and len(at)==5 and at[0]=='stmts' and at[3]==1:
            editable.append(ref)
        elif table=='events' and at and at[-1] in ('var','flag'):
            editable.append(ref)
        elif table=='ui_scenes' and len(at)==4 and at[0]=='buttons' and at[2:]==['condition','id']:
            editable.append(ref)
        elif table=='ui_scenes' and len(at)==5 and at[:2]==['layout','layers'] and at[3:]==['binding','var']:
            editable.append(ref)
        elif table=='map_settings' and studio_map_callbacks.reference_kind(at)=='states':
            editable.append(ref)
        elif table in ('texts','states'):
            continue  # Prose is never rewritten as an operand.
        else:raise ValueError('状态仍被引擎或不支持迁移的资源引用：'+str(ref))
    affected=set()
    for ref in editable:
        table,id,at=ref['table'],ref['id'],ref['path']
        value=state['events'][id] if table=='events' else state['tables'][table][id]
        for key in at[:-1]:value=value[key]
        value[at[-1]]=new;affected.add((table,id))
    rows[new]=rows.pop(old)
    for source,target in list(aliases.items()):
        if target==old:aliases[source]=new
    aliases[old]=new
    return affected|{('states',old),('states',new)}


def validate_aliases(root,state,strings):
    doc=state['docs'][path(root)];aliases=doc.get('aliases',{});rows=state['tables']['states']
    if not isinstance(aliases,dict):raise ValueError('剧情存档别名需要对象')
    for old,new in aliases.items():
        if kind(old)!=kind(new) or lifetime(old)!='saved' or lifetime(new)!='saved' or old in rows or new not in rows or new in aliases:
            raise ValueError('剧情存档别名必须直接指向同类型的现有持久状态')
    for data in (state['tables']['scripts'],state['tables'].get('ui_scenes',{}),state['events'],state.get('world_map',{}),state.get('region_layout',{})):
        for at,text in strings(data):
            if text in aliases:raise ValueError('脚本或事件仍引用已重命名状态：'+text)
