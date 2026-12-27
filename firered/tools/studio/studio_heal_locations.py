"""Authored heal/whiteout destinations and guarded map-entry activation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,hashlib,json,re
FIELDS={'map','x','y','center','respawn','healer'}

def identity(key):
    if not isinstance(key,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',key) or key.startswith('HEAL_LOCATION_'):raise ValueError('治疗点使用大写后缀标识，不含 HEAL_LOCATION_ 前缀')
def rows(studio,overrides=None):
    result=copy.deepcopy(studio.table_root('heal-locations')[3])
    for (table,key),value in (overrides or {}).items():
        if table=='heal-locations':
            if studio.studio_record_removal.pending(value):result.pop(key,None)
            else:result[key]=copy.deepcopy(value)
    return result

def events(studio,name,overrides):
    if ('events',name) in overrides:return overrides['events',name]
    if ('maps',name) in overrides and overrides['maps',name].get('events_json'):return json.loads(overrides['maps',name]['events_json'])
    info=studio.map_info(name);layer=studio.studio_layouts.entry(studio.ROOT,name) or {}
    return json.loads(layer.get('events_json') or info['events'].read_text())

def layout(studio,name,overrides):
    v=overrides.get(('maps',name))
    if studio.studio_record_removal.pending(v):raise ValueError('治疗点仍引用待删除地图：'+name)
    if v is None:v=studio.studio_layouts.effective(studio.ROOT,name,studio.map_info(name))
    if v.get('source_document'):
        import studio_cave_model as model
        v=model.source_layout(v,v['source_document'])
    return v

def landing(studio,name,x,y,overrides):
    if not isinstance(name,str):raise ValueError('治疗点需要地图标识')
    v=layout(studio,name,overrides)
    if type(x) is not int or type(y) is not int or not 0<=x<v['width'] or not 0<=y<v['height']:raise ValueError('治疗／重生落点超出地图范围：'+name)
    if v['blocks'][y*v['width']+x]&0xC00:raise ValueError('治疗／重生落点不能位于阻挡图块：'+name)

def validate(studio,key,value,overrides=None):
    identity(key);overrides=overrides or {}
    if not isinstance(value,dict) or set(value)!=FIELDS:raise ValueError('治疗点需要 map、x、y、center、respawn 和 healer')
    if not isinstance(value['respawn'],list) or len(value['respawn'])!=2:raise ValueError('重生坐标需要 [x,y]')
    if not isinstance(value['healer'],str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',value['healer']):raise ValueError('请选择治疗 NPC 的 local_id')
    landing(studio,value['map'],value['x'],value['y'],overrides);landing(studio,value['center'],*value['respawn'],overrides)
    objects=events(studio,value['center'],overrides).get('objects',[])
    if not any(n.get('local_id')==value['healer'] for n in objects):raise ValueError('治疗 NPC 不在重生中心地图中：'+value['healer'])
    if any((n.get('x'),n.get('y'))==tuple(value['respawn']) for n in objects):raise ValueError('重生落点不能与 NPC 初始位置重叠')
    for other,row in rows(studio,overrides).items():
        if other!=key and row.get('center')==value['center']:raise ValueError('同一个重生中心不能对应多个治疗点，请修改已有记录：'+other)
    return value

def read(studio,key):
    identity(key);path,raw,_,source=studio.table_root('heal-locations');value=copy.deepcopy(source.get(key));healers=[]
    if value:
        healers=[dict(id=n['local_id'],x=n['x'],y=n['y']) for n in events(studio,value['center'],{}).get('objects',[]) if n.get('local_id')]
    return dict(value=value,revision=studio.revision(raw) if value is not None else 'new',source=str(path.relative_to(studio.ROOT)),choices=dict(maps=list(studio.map_registry()),healers=healers),resources=dict(cards=[]))

def save(studio,key,value,expected,overrides=None):
    current=read(studio,key)
    if expected!=current['revision']:raise FileExistsError('治疗点数据已变化，请重新载入')
    if current['value'] is None and not key.startswith('STUDIO_'):raise ValueError('新治疗点标识需要以 STUDIO_ 开头')
    validate(studio,key,value,overrides);path,raw,doc,source=studio.table_root('heal-locations');source[key]=copy.deepcopy(value)
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))

def removable(studio,key):
    identity(key)
    if not key.startswith('STUDIO_') or key not in studio.table_root('heal-locations')[3]:raise ValueError('只能删除已保存的自制治疗点；原作治疗点受保护')

def validate_scopes(studio,overrides):
    if not any(table in {'heal-locations','maps','events',*studio.studio_script_flow.TABLES} for table,key in overrides):return
    effective=rows(studio,overrides)
    changed_maps={key for table,key in overrides if table=='maps'}
    changed_events={key for table,key in overrides if table=='events'}
    for key,value in effective.items():
        if ('heal-locations',key) in overrides or value.get('map') in changed_maps or value.get('center') in changed_maps|changed_events:validate(studio,key,value,overrides)
    for (table,key),value in overrides.items():
        if table not in studio.studio_script_flow.TABLES or not isinstance(value,dict) or studio.studio_record_removal.pending(value):continue
        for label,commands in value.get('stmts',{}).items():
            for op,args in commands:
                if op=='setrespawn' and args and (not isinstance(args[0],str) or args[0].removeprefix('HEAL_LOCATION_') not in effective):raise ValueError('剧情引用了不存在的治疗点：'+str(args[0]))

def activation(studio,map_name,args,context):
    if not isinstance(args,dict) or set(args)!={'location'}:raise ValueError('激活治疗点需要 location 标识')
    key=args['location'];identity(key);values={k:d['value'] for k,d in context.items()};value=rows(studio,values).get(key)
    if not value or value.get('center')!=map_name:raise ValueError('进入时激活的地图必须是此治疗点的重生中心')
    script='StudioHeal_'+key[:50]+'_'+hashlib.sha256(map_name.encode()).hexdigest()[:8]
    old=studio.studio_map_bindings.read(studio,map_name)['value'] if map_name in studio.map_registry() else {}
    if ('map-bindings',map_name) in values:old=values['map-bindings',map_name]
    if old.get('on_transition') not in (None,script):raise ValueError('此地图已有进入脚本，请在原脚本中添加 setrespawn，保留现有逻辑')
    commands=[['setrespawn',['HEAL_LOCATION_'+key]],['end',[]]]
    existing=values.get(('map-scripts',script),studio.table_root('map-scripts')[3].get(script))
    if existing and existing.get('stmts')!={script:commands}:raise ValueError('治疗点激活脚本已有其他内容，未覆盖')
    op=lambda tool,target,body:dict(tool=tool,target=target,args_json=json.dumps(body))
    result=[op('script.program','map-scripts:'+script,dict(stmts={script:commands},**({'replace':True} if existing else {}))),op('map.bind-script',map_name,dict(tag='on_transition',script=script))]
    if ('heal-locations',key) in context:result.insert(0,op('heal.location',key,dict(value=value)))
    return result
