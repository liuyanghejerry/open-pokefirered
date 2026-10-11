"""Relationships between authored records, without guessing from display names."""
import json
import re


def strings(value):
    if isinstance(value, str): yield value
    elif isinstance(value, dict):
        for child in value.values(): yield from strings(child)
    elif isinstance(value, list):
        for child in value: yield from strings(child)


def trainer_usage(root):
    path = root/'assets/scripts/objects.json'
    if not path.exists(): return set()
    scripts = json.loads(path.read_text()).get('scripts', {})
    return {v for v in strings(scripts) if v.startswith('TRAINER_')}


def trainer_summary(root, value, used):
    referenced = ('TRAINER_' + value['id']) in used
    party = value.get('party', [])
    # This is a data-pattern annotation, not proof that an unreferenced trainer
    # is unused: rematches and special battle modes can refer to it indirectly.
    placeholder = bool(party) and all(m.get('species') == 'EKANS' and m.get('level') == 5 and not m.get('moves') for m in party)
    return dict(referenced=referenced, placeholder=placeholder,
                note='队伍符合原作 DUMMY_TRAINER_MON 占位格式（5 级阿柏蛇）。' if placeholder else '')


def context(studio, map_name, group, index):
    if group not in ('objects','warps','coord_events','bg_events'): raise ValueError('未知事件类型')
    record = studio.read_record('events', map_name)
    events = record['value'].get(group, [])
    if not 0 <= index < len(events): raise ValueError('未知事件')
    event = events[index]
    result = [dict(table='events', id=map_name, label='事件属性', path=[group,index], **record)]
    scripts = studio.table_root('scripts')[3]
    texts = studio.table_root('texts')[3]
    owners = {label:key for key,row in scripts.items() for label in row.get('stmts', {})}
    queue = [event.get('script')];seen=set();text_ids=set()
    while queue:
        label=queue.pop();key=label if label in scripts else owners.get(label)
        if key is None or key in seen: continue
        seen.add(key)
        row=scripts[key]
        for operand in strings(row):
            if operand in texts: text_ids.add(operand)
            if operand in scripts or operand in owners: queue.append(operand)
        result.append(dict(table='scripts',id=key,label='绑定脚本 · '+key,path=[],**studio.read_record('scripts',key)))
    for key in sorted(text_ids):
        result.append(dict(table='texts',id=key,label='关联对话 · '+key,path=[],**studio.read_record('texts',key)))
    return dict(records=result)
