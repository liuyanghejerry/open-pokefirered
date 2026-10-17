"""Remove unused saved pixel bundles without orphaning game bindings."""
import copy,json,re
import studio_assets,studio_ow


def references(root,key,overrides=None):
    bundle=studio_assets.read(root,key)['value']
    names={studio_ow.name(key,s['id']) for s in bundle.get('sprites',[])}
    names.update('asset:'+key+'/'+s['id'] for s in bundle.get('sprites',[]))
    graphics={'OBJ_EVENT_GFX_'+name.upper() for name in names}
    refs=[]
    # Bindings stored on the bundle are runtime consumers too. Deleting the
    # whole bundle must not silently revert an actively used game resource.
    binding_labels = {
        'tileset_animations': '地图动画', 'player_sheets': '主角动作', 'battle_backgrounds': '战斗背景',
        'screen_layers': '界面图片', 'window_frames': '窗口边框', 'title_layers': '标题图层',
        'intro_portraits': '开场立绘', 'ui_icons': '界面图标', 'ui_tile_banks': '界面图块',
    }
    for field, label in binding_labels.items():
        for slot in bundle.get(field, {}):
            refs.append(f'游戏绑定/{label}/{slot}（请先解除绑定并保存）')
    def visit(value,where):
        if isinstance(value,dict):
            for field,child in value.items():
                if field=='custom_tilesets' and isinstance(child,list):
                    for mounted in child:
                        if isinstance(mounted,dict) and mounted.get('id')==key:refs.append(where+'/custom_tilesets/'+key)
                visit(child,where+'/'+str(field))
        elif isinstance(value,list):
            for i,child in enumerate(value):visit(child,where+'/'+str(i))
        elif isinstance(value,str):
            if value in names or value in graphics:refs.append(where+' → '+value)
            # Custom maps store their event JSON inline.
            if where.endswith('/events_json'):
                try:visit(json.loads(value),where)
                except json.JSONDecodeError:pass
    for name in ('pokedex.json','trainers.json','item_icons.json','editor/map-layouts.json','credits_timeline.json'):
        path=root/'assets'/name
        if path.exists():visit(json.loads(path.read_text()),name)
    for path in (root/'assets/johto/editor').glob('*.json'):visit(json.loads(path.read_text()),str(path.relative_to(root/'assets')))
    for directory in ('maps','johto'):
        for path in (root/'assets'/directory).glob('*/events.json'):
            visit(json.loads(path.read_text()),str(path.relative_to(root/'assets')))
    if overrides:
        replacements={}
        trainers_path=root/'assets/trainers.json'
        trainers=json.loads(trainers_path.read_text()) if trainers_path.exists() else []
        for (table,identity),value in overrides.items():
            if table not in ('items','species','trainers','events','maps','credits-timeline') or not isinstance(value,dict) or value.get('_studio_delete'):continue
            identity=str(identity)
            if table=='trainers' and not identity.isdigit():
                identity=next((str(i) for i,row in enumerate(trainers) if row.get('id')==identity),identity)
            replacements[(table,identity)]=value
        refs[:]=[ref for ref in refs if not ((target:=reference_target(ref)) and (target['table'],target['id']) in replacements)]
        for (table,identity),value in replacements.items():visit(value,'pending/'+table+'/'+identity)
    return sorted(set(refs))


def reference_target(ref):
    if ref.startswith('johto/editor/slowpoke-well.json/') :return dict(table='maps',id='Johto_Azalea_SlowpokeWell_B1F')
    if ref.startswith('credits_timeline.json/'):
        match=re.match(r'^credits_timeline\.json/commands/(\d+)',ref)
        return dict(table='credits-timeline',id='overview',**({'index':int(match[1])} if match else {}))
    for pattern,table in ((r'^pokedex\.json/species/(\d+)/','species'),(r'^trainers\.json/(\d+)/','trainers'),(r'^item_icons\.json/items/([^/ ]+)','items'),(r'^(?:maps|johto)/([^/]+)/events\.json/','events')):
        match=re.match(pattern,ref)
        if match:return dict(table=table,id=match[1])
    match=re.match(r'^editor/map-layouts\.json/maps/([^/]+)/([^/]+)',ref)
    if match:return dict(table='events' if match[2]=='events_json' else 'maps',id=match[1])
    return None


def locations(root,key):
    """Editor destinations for saved references, preserving exact source evidence."""
    return [dict(source=ref,target=reference_target(ref)) for ref in references(root,key)]


def remove(root,key,expected):
    document=studio_assets.library(root)
    bundle=next((b for b in document['tilesets'] if b['id']==key),None)
    if bundle is None:raise ValueError('未知素材集')
    if studio_assets.revision(bundle)!=expected:raise FileExistsError('素材集已变化，请重新载入')
    refs=references(root,key)
    if refs:raise ValueError('不能删除仍被引用的素材集：\n'+'\n'.join(refs[:30]))
    document['tilesets']=[b for b in document['tilesets'] if b['id']!=key]
    path=studio_assets.path(root);temporary=path.with_suffix('.tmp')
    temporary.write_text(json.dumps(document,ensure_ascii=False,indent=2)+'\n');temporary.replace(path)
    return dict(deleted=key)
