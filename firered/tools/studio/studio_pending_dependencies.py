"""Typed references to new workspace records; never match arbitrary dialogue strings."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
SCRIPT_TABLES={'scripts','map-scripts','trigger-scripts'}
PREFIXES={'items':'ITEM_','moves':'MOVE_','species':'SPECIES_','trainers':'TRAINER_','abilities':'ABILITY_','menus':'MULTICHOICE_','maps':'MAP_'}
TEXT_OPERANDS={'msgbox':(0,),'message':(0,),'messageautoscroll':(0,),'braillemessage':(0,),'giveitem_msg':(0,),'msgreceiveditem':(0,),'trainerbattle_single':(1,2),'trainerbattle_double':(1,2,3)}
OPERANDS={
 'givemon':(('species',0),('items',2)), 'setwildbattle':(('species',0),('items',2)),
 'showmonpic':(('species',0),),
 'setmonmove':(('moves',2),), 'checkpartymove':(('moves',0),),
 'trainerbattle_single':(('trainers',0),), 'trainerbattle_double':(('trainers',0),),
 'multichoice':(('menus',2),), 'multichoicedefault':(('menus',2),), 'multichoicegrid':(('menus',2),),
 'giveitem_msg':(('items',1),),'msgreceiveditem':(('items',1),),
 'bufferitemname':(('items',1),),'bufferitemnameplural':(('items',1),),'buffermovename':(('moves',1),),'bufferspeciesname':(('species',1),),
 'warp':(('maps',0),),'setdynamicwarp':(('maps',0),),'setescapewarp':(('maps',0),),
}
for command in ('giveitem','finditem','additem','removeitem','checkitem','checkitemspace','checkitemtype'):OPERANDS[command]=(('items',0),)

def references(table,key,value,local):
    import studio_ow
    new={}
    for candidate,draft in local.items():
        row=draft.get('value')
        if draft.get('revision')=='new' and row is not None and not (isinstance(row,dict) and row.get('_studio_delete')):new[candidate]=row
    result=set()
    def record(kind,token):
        if not isinstance(token,(str,int)) or isinstance(token,bool):return
        token=str(token);prefix=PREFIXES.get(kind,'');normalized=token.removeprefix(prefix) if prefix else token
        for candidate,row in new.items():
            if candidate[0]!=kind:continue
            ids={str(candidate[1])}
            if isinstance(row,dict):ids.update(str(row[field]) for field in ('name','id') if row.get(field) is not None)
            if token in ids or normalized in ids:result.add(candidate)
    def script(label,include_existing=False):
        if not isinstance(label,str):return
        rows={candidate:draft.get('value') for candidate,draft in local.items() if not isinstance(draft.get('value'),dict) or not draft['value'].get('_studio_delete')} if include_existing else new
        for candidate,row in rows.items():
            if candidate[0] in SCRIPT_TABLES and isinstance(row,dict) and label in ({candidate[1]}|set(row.get('stmts',{}))):result.add(candidate)
    def art(token,include_existing=False):
        if not isinstance(token,str):return
        token=token.removeprefix('OBJ_EVENT_GFX_').removeprefix('TRAINER_PIC_').lower()
        rows={candidate:draft.get('value') for candidate,draft in local.items()} if include_existing else new
        for candidate,row in rows.items():
            if candidate[0]=='assets' and isinstance(row,dict) and any(token==studio_ow.name(row['id'],s['id']) for s in row.get('sprites',[])):result.add(candidate)
    def related(kind,token):
        if not isinstance(token,str):return
        for candidate,draft in local.items():
            if candidate[0]!=kind:continue
            row=draft.get('value');ids={str(candidate[1])}
            if isinstance(row,dict):ids.update(str(row[k]) for k in ('name','id') if row.get(k))
            if token in ids:result.add(candidate)
    if table=='maps' and isinstance(value,dict):
        for b in [*value.get('custom_tilesets',[]),*(value.get('source_document') or {}).get('custom_tilesets',[])]:
            if isinstance(b,dict):record('assets',b.get('id'))
    if table=='credits-timeline' and isinstance(value,dict):
        slots=set();pages=set();legacy=False
        for command in value.get('commands',[]):
            kind=command.get('kind')
            if kind in ('staff','legacy'):pages.add(command.get('page'))
            if kind=='legacy':legacy=True
            if kind=='map':
                related('maps',command.get('map'))
                avatar=command.get('avatar');ground=command.get('ground')
                if avatar=='player':slots.update(['credits_scene_player_male','credits_scene_player_female'])
                elif avatar and avatar!='none':slots.add('credits_scene_'+avatar)
                if ground and ground!='none':slots.add('credits_ground_'+ground)
            if kind=='closing':slots.add('credits_'+str(command.get('screen')))
            if kind=='mon':
                for art_row in [command,*command.get('layers',[])]:
                    source=art_row.get('sprite','')
                    if source.startswith('species:'):
                        species=source[8:];related('species',species)
                        import firered_studio as studio
                        row=next((d.get('value') for k,d in local.items() if k in result and k[0]=='species' and isinstance(d.get('value'),dict) and d['value'].get('name')==species),None)
                        if row is None:row=studio.read_record('species',species)['value']
                        if isinstance(row,dict):art(row.get('front_sprite'),True)
                    elif source.startswith('asset:'):related('assets',source[6:].split('/')[0])
                    elif source=='white_circle':slots.add('credits_circle')
                    elif source!='none':slots.add('credits_scene_'+source)
                if command.get('backdrop')=='ring':slots.add('credits_circle')
                if command.get('backdrop')=='ball':slots.add('credits_scene_pokeball')
                if command.get('cry_species') not in (None,'none'):related('species',command['cry_species'])
        pending=local.get(('credits','overview'))
        if pages and pending:
            import firered_studio as studio
            saved={p['id']:p for p in studio.studio_credits.read(studio,'overview')['value']['pages']};current={p.get('id'):p for p in (pending.get('value') or {}).get('pages',[])}
            if any(saved.get(id)!=current.get(id) for id in pages):result.add(('credits','overview'))
        if legacy and ('credits-scenes','overview') in local:result.add(('credits-scenes','overview'))
        for candidate,draft in local.items():
            row=draft.get('value')
            if candidate[0]=='assets' and isinstance(row,dict) and any(slot in slots or legacy and slot.startswith('credits_') for slot in row.get('screen_layers',{})):result.add(candidate)
    if table in ('events','encounters','map-settings','map-bindings'):record('maps',key)
    if table=='map-bindings' and isinstance(value,dict):
        for binding in value.values():
            if isinstance(binding,str):script(binding)
            elif isinstance(binding,list):
                for row in binding:
                    if isinstance(row,dict):script(row.get('script'))
    elif table=='events' and isinstance(value,dict):
        for group in ('objects','bg_events','coord_events'):
            for row in value.get(group,[]):
                if isinstance(row,dict):script(row.get('script'),include_existing=True);art(row.get('graphics_id'),include_existing=True)
    elif table in SCRIPT_TABLES and isinstance(value,dict):
        import studio_script_flow
        for rows in value.get('stmts',{}).values():
            for command,args in rows:
                for index in TEXT_OPERANDS.get(command,()):
                    if index<len(args):record('texts',args[index])
                for kind,index in OPERANDS.get(command,()):
                    if index<len(args):record(kind,args[index])
                if command in ('setvar','setorcopyvar') and len(args)>1:
                    for kind,prefix in PREFIXES.items():
                        if args[1].startswith(prefix):record(kind,args[1])
                script(studio_script_flow.target([command,args]))
    elif table=='moves' and isinstance(value,dict):record('move-animations',value.get('animation',key))
    elif table=='move-animations' and isinstance(value,dict):record('moves',key)
    elif table=='trainers' and isinstance(value,dict):
        art(value.get('pic'))
        for mon in value.get('party',[]):
            record('species',mon.get('species'));record('items',mon.get('held_item'))
            for move in mon.get('moves',[]):record('moves',move)
    elif table=='species' and isinstance(value,dict):
        record('growth',key);record('audio',value.get('cry'))
        for ability in value.get('abilities',[]):record('abilities',ability)
        for field in ('front_sprite','back_sprite','icon_sprite','footprint_sprite'):art(value.get(field))
    elif table=='growth' and isinstance(value,dict):
        record('species',key)
        for row in value.get('learnset',[]):record('moves',row.get('move'))
        for move in value.get('egg_moves',[]):record('moves',move)
        for row in value.get('evolutions',[]):
            record('species',row.get('to'))
            if row.get('kind') in ('EVO_ITEM','EVO_TRADE_ITEM'):record('items',row.get('param'))
    elif table=='items' and isinstance(value,dict):
        record('moves',value.get('teach'));art(value.get('icon'))
    elif table=='map-settings' and isinstance(value,dict):record('audio',value.get('music'))
    return result
