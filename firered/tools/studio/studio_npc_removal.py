"""NPC deletion retains identities and checks authoring-time object references."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
import studio_links

# Commands taking an object handle first. Variable handles require manual review
# unless they mean the currently interacting object or the player.
OBJECT_COMMANDS={'applymovement','waitmovement','removeobject','addobject','setobjectxy','setobjectxyperm','setobjectmovementtype','turnobject','faceobject','setobjectpriority','resetobjectpriority','setobjectsubpriority','resetobjectsubpriority','showobjectat','hideobjectat','removeobjectat','addobjectat','setobjectinvisibility','setobjectfacing'}

def references(studio,map_name,events,event,number,scopes=None):
    scopes=scopes or {}
    rows={};bindings=[]
    for filename in ('objects.json','map_scripts.json','triggers.json'):
        path=studio.ROOT/'assets/scripts'/filename
        if not path.exists():continue
        doc=json.loads(path.read_text())
        if filename=='map_scripts.json':bindings.extend(studio_links.strings(doc.get('maps',{}).get(map_name,{})))
        for source in (doc.get('scripts',{}),doc.get('engine',{}).get('scripts',{})):
            for key,row in source.items():
                for label,commands in row.get('stmts',{}).items():rows[label]=(filename,key,commands)
    # Pending scripts replace their saved owner, including removed branches.
    files={'scripts':'objects.json','map-scripts':'map_scripts.json','trigger-scripts':'triggers.json'}
    for (table,key),row in scopes.items():
        if table not in files:continue
        filename=files[table]
        rows={label:entry for label,entry in rows.items() if entry[:2]!=(filename,key)}
        if isinstance(row,dict) and not row.get('_studio_delete'):
            for label,commands in row.get('stmts',{}).items():rows[label]=(filename,key,commands)
    hooks=scopes.get(('map-bindings',map_name))
    if hooks is not None:bindings=list(studio_links.strings(hooks)) if not hooks.get('_studio_delete') else []
    elif scopes and hasattr(studio,'read_record'):
        try:bindings=list(studio_links.strings(studio.read_record('map-bindings',map_name)['value']))
        except ValueError:pass
    bindings.extend(e.get('script') for group in ('objects','coord_events','bg_events') for e in events.get(group,[]))
    reachable=set();queue=list(bindings)
    while queue:
        label=queue.pop()
        if label not in rows or label in reachable:continue
        reachable.add(label);queue.extend(studio_links.strings(rows[label][2]))
    found=[];local=event['local_id']
    ids_path=studio.ROOT/'assets/local_ids.json'
    native=ids_path.exists() and local in json.loads(ids_path.read_text()).get('local_ids',{})
    for label,(filename,key,commands) in rows.items():
        for index,command in enumerate(commands):
            if not isinstance(command,list) or len(command)!=2:continue
            opcode,args=command
            tokens=list(studio_links.strings(args))
            named=local in tokens
            handle=tokens[0] if tokens else ''
            numeric=label in reachable and opcode in OBJECT_COMMANDS and (handle==str(number) or (handle.startswith('VAR_') and handle!='VAR_LAST_TALKED'))
            # Opaque engine specials can reach map objects indirectly.
            opaque=native and label in reachable and opcode in ('special','specialvar','callnative')
            if named or numeric or opaque:found.append(f'{filename}:{label}[{index}] {opcode}')
    # Handwritten story scenes also address objects through names/script labels.
    for path in (studio.ROOT/'crates/firered-app/src').glob('*.rs'):
        source=path.read_text()
        if any('"'+token+'"' in source for token in (local,event.get('script','')) if token):
            found.append(str(Path('crates/firered-app/src')/path.name)+'（引擎剧情引用）')
    return sorted(set(found))


def shape(studio,map_name,old,value):
    before=old.get('objects',[]);after=value.get('objects',[])
    if not isinstance(after,list):raise ValueError('NPC 列表格式错误')
    names=[n.get('local_id') for n in after]
    removed=[(i,n) for i,n in enumerate(before) if n.get('local_id') not in names]
    if not removed:return copy.deepcopy(old)
    if any(not n.get('local_id') for n in before):raise ValueError('请先为没有名称的 NPC 建立稳定身份')
    if len(names)!=len(set(names)):raise ValueError('NPC 名称不能重复')
    kept=[n for n in before if n.get('local_id') in names]
    if [n['local_id'] for n in kept]!=[n for n in names if n in {v['local_id'] for v in before}]:raise ValueError('删除时不能重排剩余 NPC')
    retired=copy.deepcopy(old.get('retired_objects',[]))
    for index,event in removed:
        number=event.get('object_id',index+1)
        refs=references(studio,map_name,old,event,number)
        if refs:raise ValueError('NPC '+event['local_id']+' 仍被引用，请先处理：'+'；'.join(refs[:12]))
        retired.append(dict(local_id=event['local_id'],object_id=number))
    result=copy.deepcopy(old)
    result['objects']=[dict(n,object_id=n.get('object_id',i+1)) for i,n in enumerate(before) if n['local_id'] in names]
    result['retired_objects']=sorted(retired,key=lambda n:n['object_id'])
    return result


def remove(studio,map_name,local_id,value,baseline,scopes=None):
    baseline=baseline or {}
    if not isinstance(local_id,str):raise ValueError('需要 NPC local_id')
    if not any(n.get('local_id')==local_id for n in value.get('objects',[])):raise ValueError('NPC 不存在')
    if not any(n.get('local_id')==local_id for n in baseline.get('objects',[])):
        matches=[n for n in value.get('objects',[]) if n.get('local_id')==local_id]
        if len(matches)!=1:raise ValueError('NPC 标识不唯一')
        event=matches[0];number=event.get('object_id')
        if type(number)is not int or not 1<=number<=254:raise ValueError('新增 NPC 缺少稳定编号')
        refs=references(studio,map_name,value,event,number,scopes)
        if refs:raise ValueError('未保存 NPC '+local_id+' 仍被引用，请先处理：'+'；'.join(refs[:12]))
        result=copy.deepcopy(value);result['objects']=[n for n in result['objects'] if n.get('local_id')!=local_id]
        return result

    result=copy.deepcopy(value);result['objects']=[n for n in result['objects'] if n.get('local_id')!=local_id]
    expected=shape(studio,map_name,baseline,result)
    ids={n['local_id']:n['object_id'] for n in expected['objects']}
    for n in result['objects']:
        if n['local_id'] in ids:n['object_id']=ids[n['local_id']]
    result['retired_objects']=expected['retired_objects']
    return result
