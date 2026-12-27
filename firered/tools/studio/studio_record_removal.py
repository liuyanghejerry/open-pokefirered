"""Delete dialogue/scripts or retire trainers after auditing final references."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
import studio_ability_removal
import studio_species_removal
import studio_move_removal
import studio_item_removal
import studio_map_removal
import studio_asset_removal
import studio_assets
import studio_audio_removal
import studio_ferry_removal
from pathlib import Path
MARKER='_studio_delete'
SYMBOLIC={'texts','scripts','map-scripts','trigger-scripts'}
TABLES=SYMBOLIC|{'trainers','trades','menus','trade-mail','movements','heal-locations','ferry-ports','ferry-routes'}

def target_identity(studio,table,key):
    """Numeric and symbolic trainer selectors address the same saved record."""
    if table in ('trainers','items','moves','species'):
        rows=studio.table_root(table)[3]
        if str(key).isdigit() and 0<=int(key)<len(rows):key=rows[int(key)]['id' if table=='trainers' else 'name']
    return table,str(key)

def trainer_index(rows,key):
    index=int(key) if str(key).isdigit() else next((i for i,r in enumerate(rows) if r['id']==key),-1)
    if not 0<=index<len(rows) or rows[index].get('studio_retired'):raise ValueError('训练师不存在或已删除')
    return index

def pending(value):return isinstance(value,dict) and value.get(MARKER) is True

def proposal(studio,table,key):
    if table in ('ferry-ports','ferry-routes'):
        studio_ferry_removal.existing(studio,table,key);return {MARKER:True}
    if table=='heal-locations':
        studio.studio_heal_locations.removable(studio,key);return {MARKER:True}
    if table=='audio':
        studio_audio_removal.existing(studio,key);return {MARKER:True}
    if table=='abilities':
        studio_ability_removal.existing(studio,key);return {MARKER:True}
    if table=='species':
        studio_species_removal.index(studio,key);return {MARKER:True}
    if table=='moves':
        studio_move_removal.index(studio,key);return {MARKER:True}
    if table=='items':
        studio_item_removal.index(studio,key);return {MARKER:True}
    if table=='assets':
        studio_assets.read(studio.ROOT,key)
        return {MARKER:True}
    if table=='maps':return studio_map_removal.proposal(studio,key)
    if table=='trade-mail':
        studio.studio_trade_mail.removable(studio,key);return {MARKER:True}
    if table=='menus':
        studio.studio_menus.removable(studio,key);return {MARKER:True}
    if table=='trades':
        studio.studio_trades.removable(studio,key);return {MARKER:True}
    if table not in TABLES:raise ValueError('此数据表暂不支持删除')
    _,_,_,rows=studio.table_root(table)
    if table=='trainers':trainer_index(rows,key)
    elif key not in rows:raise ValueError('只能删除已保存记录')
    return {MARKER:True}

def trainer_display_name(source):
    return source.endswith('/name') and source.startswith(('trainers.json/','assets/trainer_tower.json/','assets/trainer_tower_speech.json/'))

def engine_reference(pattern,text):
    # Full-line Rust line comments describe many names without referencing IDs.
    # Keep code/string matches, including bare IDs used by engine lookups.
    return not text.lstrip().startswith('//') and bool(pattern.search(text))

def references(studio,table,key,overrides=None):
    if table in ('ferry-ports','ferry-routes'):return studio_ferry_removal.references(studio,table,key,overrides)
    if table=='audio':return studio_audio_removal.references(studio,key,overrides)
    if table=='abilities':return studio_ability_removal.references(studio,key,overrides)
    if table=='species':return studio_species_removal.references(studio,key,overrides)
    if table=='moves':return studio_move_removal.references(studio,key,overrides)
    if table=='items':return studio_item_removal.references(studio,key,overrides)
    if table=='trade-mail':return studio.studio_trade_mail.references(studio,key,overrides)
    if table=='menus':return studio.studio_menus.references(studio,key,overrides)
    if table=='trades':return studio.studio_trades.references(studio,key,overrides)
    proposal(studio,table,key);overrides=overrides or {};_,_,_,rows=studio.table_root(table)
    if table=='movements':
        scope,label=studio.studio_movements.identity(studio,key,check_scope=False);removed={label}
    elif table=='trainers':
        identity=rows[trainer_index(rows,key)]['id'];removed={identity,'TRAINER_'+identity}
    elif table=='heal-locations':removed={key,'HEAL_LOCATION_'+key}
    else:removed={key}|(set(rows[key].get('stmts',{})) if table!='texts' else set())
    found=[]
    def scan(node,source):
        if isinstance(node,dict):
            for k,v in node.items():
                if k in removed:found.append(f'{source}/{k}（标签定义）')
                scan(v,f'{source}/{k}')
        elif isinstance(node,list):
            for i,v in enumerate(node):scan(v,f'{source}[{i}]')
        elif isinstance(node,str):
            if node in removed:
                if not (table=='trainers' and node==identity and trainer_display_name(source)):found.append(f'{source} → {node}')
            elif node.startswith(('{','[')):
                try:scan(json.loads(node),source)
                except (ValueError,TypeError):pass
    # All symbolic script tables (including native engine entries and map hooks).
    for t in SYMBOLIC:
        path,_,doc,records=studio.table_root(t);doc=copy.deepcopy(doc)
        target=doc['lines'] if t=='texts' else doc['scripts']
        for (ot,oid),value in overrides.items():
            if ot==t:
                if pending(value):target.pop(oid,None)
                else:target[oid]=value
        if t=='map-scripts':
            for (ot,oid),value in overrides.items():
                if ot=='map-bindings':
                    doc.setdefault('maps',{})[oid]=value
                    for tag in studio.studio_map_bindings.CONDITIONS:doc.get('studio_conditions',{}).pop(studio.studio_map_bindings.condition_label(oid,tag),None)
        if t==table:target.pop(key,None)
        if t=='texts':doc.pop('labels',None)
        if t=='scripts' and 'studio_authored_scripts' in doc:
            # This dispatch index describes the effective records, not a call
            # to a deleted entry. Keep real script operands in the audit.
            doc['studio_authored_scripts']=[name for name in doc['studio_authored_scripts'] if name in target]
        scan(doc,str(path.relative_to(studio.ROOT)))
    trainer_path,_,_,trainers=studio.table_root('trainers')
    active={r['id']:r for r in trainers if not r.get('studio_retired')}
    for (t,oid),value in overrides.items():
        if t=='trainers':
            if pending(value):
                try:active.pop(trainers[trainer_index(trainers,oid)]['id'],None)
                except ValueError:pass
            elif value:active[value['id']]=value
    if table=='trainers':active.pop(identity,None)
    scan(active,'trainers.json')
    for (t,oid),value in overrides.items():
        if t not in TABLES and not pending(value):scan(value,f'同组 {t}:{oid}')
    # Use effective events: a saved overlay replaces the native event body.
    registry=studio.map_registry()
    for name,info in registry.items():
        if pending(overrides.get(('maps',name))):continue
        value=overrides.get(('events',name))
        if value is None:
            layer=studio.studio_layouts.entry(studio.ROOT,name) or {}
            value=json.loads(layer.get('events_json') or info['events'].read_text())
        scan(value,f'events:{name}')
    # Non-script content may embed symbolic references too; omit art draft logs.
    ignored={studio.table_root(t)[0].resolve() for t in TABLES}
    for directory in (studio.ROOT/'assets',studio.ROOT/'assets/text',studio.ROOT/'assets/scripts',studio.ROOT/'assets/editor'):
        for path in directory.glob('*.json'):
            if path.resolve() in ignored or path.name=='map-layouts.json':continue
            doc=json.loads(path.read_text())
            if path.name=='map_scripts.json':continue
            scan(doc,str(path.relative_to(studio.ROOT)))
    pattern=re.compile(r'(?<![A-Za-z0-9_])(?:'+'|'.join(re.escape(s) for s in removed)+r')(?![A-Za-z0-9_])')
    for crate in ('firered-app','firered-data'):
        for path in (studio.ROOT/'crates'/crate/'src').rglob('*.rs'):
            for line,text in enumerate(path.read_text().splitlines(),1):
                if engine_reference(pattern,text):found.append(f'{path.relative_to(studio.ROOT)}:{line}（引擎引用）')
    return sorted(set(found))

def validate(studio,table,key,value,overrides=None):
    if table in ('ferry-ports','ferry-routes'):return studio_ferry_removal.validate(studio,table,key,value,overrides)
    if table=='audio':return studio_audio_removal.validate(studio,key,value,overrides)
    if table=='species':return studio_species_removal.validate(studio,key,value,overrides)
    if table=='moves':return studio_move_removal.validate(studio,key,value,overrides)
    if table=='items':return studio_item_removal.validate(studio,key,value,overrides)
    if table=='assets':
        if value!={MARKER:True}:raise ValueError('无效删除草稿')
        refs=studio_asset_removal.references(studio.ROOT,key,overrides)
        if refs:raise ValueError('不能删除仍被引用的素材集，请先解除引用：\n'+'\n'.join(refs[:30]))
        return
    if table=='maps':return studio_map_removal.validate(studio,key,value,overrides)
    if value!={MARKER:True}:raise ValueError('无效删除草稿')
    refs=references(studio,table,key,overrides)
    if refs:raise ValueError('不能删除仍被引用的记录：\n'+'\n'.join(refs[:30]))

def save(studio,table,key,value,expected,overrides=None):
    if table in ('ferry-ports','ferry-routes'):return studio_ferry_removal.save(studio,table,key,value,expected,overrides)
    if table=='audio':return studio_audio_removal.save(studio,key,value,expected,overrides)
    if table=='abilities':return studio_ability_removal.save(studio,key,value,expected,overrides)
    if table=='species':return studio_species_removal.save(studio,key,value,expected,overrides)
    if table=='moves':return studio_move_removal.save(studio,key,value,expected,overrides)
    if table=='items':return studio_item_removal.save(studio,key,value,expected,overrides)
    if table=='assets':
        validate(studio,table,key,value,overrides)
        return studio_asset_removal.remove(studio.ROOT,key,expected)
    if table=='maps':return studio_map_removal.save(studio,key,value,expected,overrides)
    path,raw,doc,rows=studio.table_root(table)
    if studio.revision(raw)!=expected:raise FileExistsError('删除目标的数据表已变化，请重新预览')
    validate(studio,table,key,value,overrides)
    if table=='trainers':
        index=trainer_index(rows,key);rows[index]={**rows[index],'studio_retired':True}
        return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
    if table=='movements':
        scope,label=studio.studio_movements.identity(studio,key,check_scope=False)
        target=doc['common'] if scope=='common' else doc['maps'][scope]
        del target[label]
        if scope!='common' and not target:del doc['maps'][scope]
        return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)
    del rows[key]
    if table=='scripts' and 'studio_authored_scripts' in doc:
        doc['studio_authored_scripts']=[name for name in doc['studio_authored_scripts'] if name in rows]
    if table in ('trades','menus'):doc['count']=len(rows)
    elif table=='trade-mail':pass
    elif table=='texts':
        if 'labels' in doc:doc['labels']=len(rows)
    else:
        if table=='scripts':doc['objects']=len(rows)
        if table=='trigger-scripts':doc['triggers']=len(rows)
        doc['compiled']=len(rows);doc['runnable']=sum(bool(s.get('runnable')) for s in rows.values())
    return studio.write_checked(path,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),expected)


def validate_trainer_references(studio,value):
    retired={'TRAINER_'+r['id'] for r in studio.table_root('trainers')[3] if r.get('studio_retired')}
    def walk(node):
        if isinstance(node,dict):
            for item in node.values():walk(item)
        elif isinstance(node,list):
            for item in node:walk(item)
        elif isinstance(node,str) and node in retired:raise ValueError('训练师已删除，不能重新绑定：'+node)
    walk(value)


def reject_retired_references(studio,table,value):
    # Text, palettes and UI labels are not entity references. Keep their editors
    # usable independently from the gameplay tables.
    if table not in {'items','moves','species','trainers','trades','events','scripts','map-scripts','trigger-scripts','growth','encounters'} or not isinstance(value,(dict,list)):
        return
    studio_audio_removal.reject_retired(studio,value)
    if table=='species':studio_ability_removal.reject_retired(studio,value)
    studio_item_removal.reject_retired(studio,value)
    studio_move_removal.reject_retired(studio,value)
    studio_species_removal.reject_retired(studio,value)
