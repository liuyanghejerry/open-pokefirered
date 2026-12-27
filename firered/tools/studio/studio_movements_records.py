"""Edit the runtime's existing global and per-map movement sequences."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re

def actions():
    directions=('down','up','left','right')
    result={'step_end','lock_facing_direction','unlock_facing_direction','face_player','face_away_player','face_original_direction','set_invisible','set_visible','disable_anim','restore_anim','nurse_joy_bow','cut_tree','rock_smash_break'}
    for prefix in ('face','walk','walk_slowest','walk_slower','walk_slow','walk_fast','walk_faster','walk_in_place','walk_in_place_slowest','walk_in_place_slower','walk_in_place_slow','walk_in_place_normal','walk_in_place_fast','walk_in_place_faster','jump','jump_2','jump_in_place','slide','player_run'):
        result.update(prefix+'_'+d for d in directions)
    result.update('face_'+d+'_fast' for d in directions)
    result.update('player_run_'+d+'_slow' for d in directions)
    result.update('jump_in_place_'+a+'_'+b for a in directions for b in directions)
    result.update('delay_'+str(n) for n in range(256))
    result.update('emote_'+e for e in ('exclamation_mark','question_mark','x','double_exclamation_mark','smile'))
    return sorted(result)

def flatten(doc):
    return {**{'common/'+k:v for k,v in doc['common'].items()},**{scope+'/'+k:v for scope,rows in doc['maps'].items() for k,v in rows.items()}}

def identity(studio,key,extra_maps=(),check_scope=True):
    if not isinstance(key,str) or key.count('/')!=1:raise ValueError('动作目标使用 common/标签 或 地图名/标签')
    scope,label=key.split('/')
    studio.validate_text_label(label)
    studio.validate_text_label(scope)
    if check_scope and scope!='common' and scope not in extra_maps and scope not in studio.map_registry():raise ValueError('动作所属地图不存在')
    return scope,label

def validate(value):
    if not isinstance(value,list) or not 1<=len(value)<=1024 or any(not isinstance(v,str) or v not in actions() for v in value):raise ValueError('动作序列需要 1–1024 条受支持指令')
    if value[-1]!='step_end' or 'step_end' in value[:-1]:raise ValueError('动作序列必须且只能在末尾使用 step_end')

def read(studio,key):
    identity(studio,key,check_scope=False);path,raw,doc,rows=studio.table_root('movements')
    return dict(value=rows.get(key),revision=studio.revision(raw) if key in rows else 'new',source=str(path.relative_to(studio.ROOT)),choices=dict(actions=actions(),scopes=['common',*studio.map_registry()]),resources=dict(cards=[]))

def save(studio,key,value,expected):
    scope,label=identity(studio,key);validate(value);path,raw,doc,rows=studio.table_root('movements')
    if (studio.revision(raw) if key in rows else 'new')!=expected:raise FileExistsError('动作序列已变化，请重新载入')
    target=doc['common'] if scope=='common' else doc['maps'].setdefault(scope,{})
    target[label]=copy.deepcopy(value)
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))


def validate_scopes(studio,overrides):
    """Resolve authored script movement labels in the maps that bind those scripts."""
    script_tables=studio.studio_script_flow.TABLES
    changed={key for key in overrides if key[0] in script_tables}
    affected_maps={key for table,key in overrides if table in ('events','map-bindings')}
    if not changed and not affected_maps:return
    scripts={};owners={};originals={}
    for table in script_tables:
        originals[table]=studio.table_root(table)[3]
        rows=dict(originals[table])
        rows.update({key:value for (t,key),value in overrides.items() if t==table})
        for key,value in rows.items():
            if not isinstance(value,dict) or not isinstance(value.get('stmts'),dict) or studio.studio_record_removal.pending(value):continue
            scripts[table,key]=value
            for label in {key}|set(value.get('stmts',{})):owners[label]=(table,key)
    movement_keys=set(studio.table_root('movements')[3])
    for (table,key),value in overrides.items():
        if table=='movements':
            if studio.studio_record_removal.pending(value):movement_keys.discard(key)
            elif value:movement_keys.add(key)
    registry=studio.map_registry();maps=set(registry)|affected_maps
    bindings_doc=studio.table_root('map-bindings')[2]
    layouts=studio.studio_layouts.document(studio.ROOT)['maps'];chains={}
    for map_name in maps:
        if not changed and map_name not in affected_maps:continue
        events=overrides.get(('events',map_name))
        if events is None:
            layer=layouts.get(map_name,{})
            events=json.loads(layer.get('events_json') or registry[map_name]['events'].read_text()) if map_name in registry else {}
        roots=[e.get('script') for group in ('objects','coord_events','bg_events') for e in events.get(group,[])]
        bindings=overrides.get(('map-bindings',map_name),studio.studio_map_bindings.effective(bindings_doc,map_name))
        for value in bindings.values():
            if isinstance(value,str):roots.append(value)
            elif isinstance(value,list):roots.extend(row.get('script') for row in value if isinstance(row,dict))
        for root in roots:
            if root is None:continue
            if not isinstance(root,str):raise ValueError('事件或地图回调的脚本标识需要文本')
            queue=[] if root in chains else [root];seen=set(chains.get(root,()))
            while queue:
                owner=owners.get(queue.pop())
                if owner is None or owner in seen:continue
                seen.add(owner);value=scripts[owner]
                for rows in value.get('stmts',{}).values():
                    for command in rows:
                        target=studio.studio_script_flow.target(command)
                        if target:queue.append(target)
                        if command[0]=='map_script_2' and command[1]:queue.append(command[1][-1])
            chains[root]=seen
            if map_name not in affected_maps and not seen&changed:continue
            for owner in seen:
                value=scripts[owner]
                # Existing native scenes may include unresolved imported actions.
                # Validate authored programs and changed native movement operands.
                previous=originals[owner[0]].get(owner[1],{})
                for label,rows in value.get('stmts',{}).items():
                    old=previous.get('stmts',{}).get(label,[])
                    for i,(command,args) in enumerate(rows):
                        if command!='applymovement' or len(args)<2:continue
                        if not value.get('studio_flow') and i<len(old) and old[i]==[command,args]:continue
                        target=args[1]
                        if map_name+'/'+target not in movement_keys and 'common/'+target not in movement_keys:
                            raise ValueError(f'地图 {map_name} 的脚本 {owner[1]} 引用不可用动作：{target}；请创建本地图或 common 全局序列')
