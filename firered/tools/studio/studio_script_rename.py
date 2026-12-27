"""Rename a saved script and its owned labels with all editable static bindings."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json


def operations(studio,target,new,records):
    table,old=target.split(':',1) if ':' in target else ('scripts',target)
    if table not in studio.studio_script_flow.TABLES:raise ValueError('脚本目标使用 scripts/map-scripts/trigger-scripts:标签')
    studio.validate_text_label(new)
    saved=studio.table_root(table)[3]
    if old not in saved:raise ValueError('只能重命名已保存的脚本')
    source=records.get((table,old),{}).get('value',saved[old])
    if not isinstance(source,dict) or not source.get('runnable') or source.get('gap') is not None or studio.studio_record_removal.pending(source):raise ValueError('只能重命名可执行且未删除的脚本')
    labels={old:new}
    for label in source['stmts']:
        if label!=old:labels[label]=new+label[len(old):] if label.startswith(old+'_') else new+'_'+label
    known=set(studio.studio_script_flow.owners(studio.ROOT))
    for (t,key),record in records.items():
        if t in studio.studio_script_flow.TABLES:
            known.add(key);known.update((record.get('value') or {}).get('stmts',{}))
    for label in labels.values():
        studio.validate_text_label(label)
        if label in known:raise ValueError('新脚本或分支标签已存在：'+label)
    if len(set(labels.values()))!=len(labels):raise ValueError('改名后的分支标签冲突')
    def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
    def rewrite(value):
        result=copy.deepcopy(value)
        for commands in result.get('stmts',{}).values():
            for command in commands:
                index=studio.studio_script_flow.target_index(command)
                if command[0]=='map_script_2' and command[1]:index=len(command[1])-1
                if index is not None and command[1][index] in labels:command[1][index]=labels[command[1][index]]
        return result
    body=rewrite(source)
    body['stmts']={labels[k]:v for k,v in body['stmts'].items()}
    trainer=studio.studio_dialogue.trainer_template(old,source) if table=='scripts' else None
    if trainer:
        identity,texts,double=trainer
        args=dict(trainer=identity,intro=texts[0],defeat=texts[1],after=texts[2])
        if double:args['not_enough']=texts[3]
        result=[op('script.trainer',new,**args)]
    else:result=[op('script.program',table+':'+new,stmts=body['stmts'])]
    for t in studio.studio_script_flow.TABLES:
        rows=copy.deepcopy(studio.table_root(t)[3])
        rows.update({key:r['value'] for (rt,key),r in records.items() if rt==t})
        for key,value in rows.items():
            if (t,key)==(table,old) or studio.studio_record_removal.pending(value):continue
            changed=rewrite(value)
            if changed!=value:result.append(op('record.patch',t+':'+key,path=[],value=changed))
    registry=studio.map_registry();layers=studio.studio_layouts.document(studio.ROOT)['maps']
    for name in sorted(set(registry)|{key for t,key in records if t=='events'}):
        value=records.get(('events',name),{}).get('value')
        if value is None:value=json.loads(layers.get(name,{}).get('events_json') or registry[name]['events'].read_text())
        for group in ('objects','coord_events','bg_events'):
            for index,event in enumerate(value.get(group,[])):
                if event.get('script') not in labels:continue
                if group=='objects':
                    args=dict(index=index,script=labels[event['script']])
                    if event.get('trainer_type') in ('1','3','TRAINER_TYPE_NORMAL','TRAINER_TYPE_DOUBLE'):
                        args['sight']=int(event.get('trainer_sight_or_berry_tree_id','0'))
                    result.append(op('npc.bind-script',name,**args))
                else:result.append(op('event.update',name,group=group,index=index,changes=dict(script=labels[event['script']])))
    doc=studio.table_root('map-bindings')[2]
    for name in sorted(set(doc['maps'])|{key for t,key in records if t=='map-bindings'}):
        value=records.get(('map-bindings',name),{}).get('value',studio.studio_map_bindings.effective(doc,name))
        changed=copy.deepcopy(value)
        for tag,binding in changed.items():
            if isinstance(binding,str) and binding in labels:changed[tag]=labels[binding]
            elif isinstance(binding,list):
                for row in binding:
                    if row.get('script') in labels:row['script']=labels[row['script']]
        for tag,binding in changed.items():
            if binding==value.get(tag):continue
            if isinstance(binding,list):result.append(op('map.set-conditions',name,tag=tag,rows=binding))
            elif tag in studio.studio_map_bindings.CONDITIONS:result.append(op('map.set-conditions',name,tag=tag,source=binding))
            else:result.append(op('map.bind-script',name,tag=tag,script=binding))
    result.append(op('record.remove',table+':'+old))
    # The existing final-state deletion audit rejects engine and unknown operands.
    return result
