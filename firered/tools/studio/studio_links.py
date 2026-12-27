"""Relationships between authored records, without guessing from display names."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import re


def strings(value):
    if isinstance(value, str): yield value
    elif isinstance(value, dict):
        for child in value.values(): yield from strings(child)
    elif isinstance(value, list):
        for child in value: yield from strings(child)


def trainer_usage(root):
    used=set()
    for name in ('objects.json','map_scripts.json','triggers.json'):
        path = root/'assets/scripts'/name
        if path.exists():
            used.update(v for v in strings(json.loads(path.read_text())) if v.startswith('TRAINER_'))
    return used


def trainer_summary(root, value, used):
    referenced = ('TRAINER_' + value['id']) in used
    party = value.get('party', [])
    # This is a data-pattern annotation, not proof that an unreferenced trainer
    # is unused: rematches and special battle modes can refer to it indirectly.
    placeholder = bool(party) and all(m.get('species') == 'EKANS' and m.get('level') == 5 and not m.get('moves') for m in party)
    return dict(referenced=referenced, placeholder=placeholder,
                note='队伍符合原作 DUMMY_TRAINER_MON 占位格式（5 级阿柏蛇）。' if placeholder else '')


def context(studio, map_name, group, index, drafts=None):
    from studio_draft_links import DraftLinks
    view=DraftLinks(studio,drafts)
    if group not in ('map','objects','warps','coord_events','bg_events'): raise ValueError('未知事件类型')
    record = view.read('events', map_name)
    events = record['value'].get(group, [])
    if group!='map' and not 0 <= index < len(events): raise ValueError('未知事件')
    event = {} if group=='map' else events[index]
    result = [] if group=='map' else [dict(table='events', id=map_name, label='事件属性', path=[group,index], **record)]
    if group=='map':result.append(dict(table='map-settings',id=map_name,label='地图属性',path=[],**view.read('map-settings',map_name)))
    if group=='map':result.append(dict(table='map-bindings',id=map_name,label='地图剧情绑定',path=[],**view.read('map-bindings',map_name)))
    tables={table:view.rows(table) for table in ('scripts','map-scripts','trigger-scripts')
            if (studio.ROOT/'assets'/studio.TABLES[table][1]).exists()}
    texts = view.rows('texts')
    owners={}
    for table,scripts in tables.items():
        for key,row in scripts.items():
            for label in {key}|set(row.get('stmts',{})):owners.setdefault(label,(table,key))
    queue=[(event.get('script'),'绑定脚本')]
    # Entry scripts can relocate or hide this NPC before any interaction.
    path=studio.ROOT/'assets/scripts/map_scripts.json'
    if path.exists():
        bindings=view.read('map-bindings',map_name)['value']
        for tag,target in bindings.items():
            if isinstance(target,list):queue.extend((row['script'],'地图条件 · '+tag) for row in target)
            else:queue.append((target,'地图入场 · '+tag))
    seen=set();text_ids=set();trainer_ids=[]
    while queue:
        label,reason=queue.pop(0);owner=owners.get(label)
        if owner is None or owner in seen:continue
        seen.add(owner);table,key=owner;row=tables[table][key]
        for operand in strings(row):
            if operand in texts:text_ids.add(operand)
            if operand.startswith('TRAINER_') and operand.removeprefix('TRAINER_') not in trainer_ids:trainer_ids.append(operand.removeprefix('TRAINER_'))
            if operand in owners:queue.append((operand,'关联脚本'))
        result.append(dict(table=table,id=key,label=reason+' · '+key,path=[],**view.read(table,key)))
    for key in sorted(text_ids):
        result.append(dict(table='texts',id=key,label='关联对话 · '+key,path=[],**view.read('texts',key)))
    movement_rows=view.rows('movements')
    movement_ids=set()
    for record in result:
        if record['table'] not in tables:continue
        for commands in record['value'].get('stmts',{}).values():
            for command,args in commands:
                if command=='applymovement' and len(args)>1:
                    for candidate in (map_name+'/'+args[1],'common/'+args[1]):
                        if candidate in movement_rows:
                            movement_ids.add(candidate);break
    for key in sorted(movement_ids):
        result.append(dict(table='movements',id=key,label='关联动作 · '+key,path=[],**view.read('movements',key)))
    trainers={trainer['id']:(key,trainer) for key,trainer in view.rows('trainers').items() if not trainer.get('studio_retired')}
    for trainer_id in trainer_ids:
        if trainer_id in trainers:
            index,trainer=trainers[trainer_id]
            result.append(dict(table='trainers',id=str(index),label='关联训练师 · '+trainer['name'],path=[],**view.read('trainers',str(index))))
    if any(r.get('draft') for r in result):
        for r in result:r['requires_workspace']=True
    return dict(records=result,script_choices=[key for key,row in tables.get('scripts',{}).items() if studio.studio_map_bindings.executable(row)])


def assistant_focus(studio, selector, drafts=None):
    """Resolve an inspector selection against current drafts, without trusting cached links."""
    if not isinstance(selector,dict):raise ValueError('事件选择格式无效')
    map_name=selector.get('map');group=selector.get('group');index=selector.get('index',0)
    if not isinstance(map_name,str) or group not in ('map','objects','warps','coord_events','bg_events'):raise ValueError('事件选择无效')
    if type(index) is not int or index<0:raise ValueError('事件编号无效')
    from studio_draft_links import DraftLinks
    view=DraftLinks(studio,drafts);record=view.read('events',map_name)
    local_id=selector.get('local_id')
    if group=='objects' and local_id is not None:
        matches=[i for i,event in enumerate(record['value'].get('objects',[])) if event.get('local_id')==local_id]
        if len(matches)!=1:raise ValueError('选中的 NPC 已删除或标识不唯一，请重新选择')
        index=matches[0]
    data=context(studio,map_name,group,index,drafts)
    focus=dict(map=map_name,group=group,index=index)
    if group!='map':focus['event']=record['value'][group][index]
    # Do not put image/audio data URLs or enormous choice lists into the model prompt.
    related=[{k:r[k] for k in ('table','id','label','path','value','revision') if k in r} for r in data['records']]
    return dict(focus=focus,related_records=related)
