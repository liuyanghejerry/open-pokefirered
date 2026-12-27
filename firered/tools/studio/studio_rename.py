"""Scoped narrative renames; prose and unrelated local script labels stay intact."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_map_callbacks


def operand_kind(command,args,index):
    if command in ('msgbox','message','messageautoscroll','braillemessage') and index==0:return 'texts'
    if command=='trainerbattle_single':
        if index in (1,2):return 'texts'
        if index==3 and args[index] not in ('','TRUE','FALSE'):return 'scripts'
    if command.startswith(('goto','call')) and index==len(args)-1:return 'scripts'
    return None


def apply(root,state,table,old,new,references,strings):
    rows=state['tables'][table]
    if old not in rows:raise ValueError('重命名目标不存在')
    if old==new or new in rows or references(state,new):raise ValueError('新标识已存在或已被引用')
    # Engine closures are outside the editable script table.
    for doc in state['docs'].values():
        engine=doc.get('engine',{}) if isinstance(doc,dict) else {}
        if old in engine or any(text==old for _,text in strings(engine)):raise ValueError('内容仍被原生引擎脚本引用，暂不支持重命名')
    for source in (root/'assets/editor').glob('*.json'):
        if source.name in ('map-layouts.json','story-state.json','map-settings.json'):continue
        if any(text==old for _,text in strings(json.loads(source.read_text()))):raise ValueError('内容仍被未支持迁移的编辑器资源引用：'+str(source))
    editable=[]
    for ref in references(state,old):
        owner,at=ref.get('table'),ref.get('path',[])
        if owner in ('texts','states'):continue
        if owner=='scripts' and len(at)==5 and at[0]=='stmts' and at[3]==1:
            script=state['tables']['scripts'][ref['id']]
            command,args=script['stmts'][at[1]][at[2]]
            if operand_kind(command,args,at[4])!=table:raise ValueError('脚本参数的引用类型不支持迁移：'+str(ref))
            if table=='scripts':
                if ref['id']!=old and old in script['stmts']:continue  # A local label shadows the external entry.
                if new in script['stmts']:raise ValueError('新脚本名与调用者的局部分支冲突：'+ref['id'])
            editable.append(ref)
        elif owner=='events' and at and at[-1]==('script' if table=='scripts' else 'text'):
            editable.append(ref)
        elif owner=='map_settings' and table=='scripts' and studio_map_callbacks.reference_kind(at)=='scripts':
            editable.append(ref)
        elif owner=='heal_locations' and table=='scripts' and at==['recovery_script']:
            editable.append(ref)
        else:raise ValueError('内容仍被引擎或不支持迁移的资源引用：'+str(ref))
    if table=='scripts' and new in rows[old]['stmts']:raise ValueError('新脚本名与现有分支冲突')
    affected=set()
    for ref in editable:
        owner,key,at=ref['table'],ref['id'],ref['path']
        value=state['events'][key] if owner=='events' else state['tables'][owner][key]
        for part in at[:-1]:value=value[part]
        value[at[-1]]=new;affected.add((owner,key))
    value=rows.pop(old)
    if table=='scripts':value['stmts']={(new if k==old else k):v for k,v in value['stmts'].items()}
    rows[new]=value
    return affected|{(table,old),(table,new)}
