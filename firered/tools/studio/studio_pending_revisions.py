"""Rebase pending record revisions only when their actual source row stayed unchanged.

Call commit under the same lock as the write. No draft values are trusted or saved.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json

# These records use the complete table file's SHA-256 revision. Other resource
# kinds keep their own revision/validation rules and are deliberately not inferred.
TABLES={'species','moves','items','trainers','texts','scripts','map-scripts','trigger-scripts','dex','ability-text','menus','trades','trade-mail','encounters','map-settings','map-bindings','abilities','ferry-routes','ferry-ports','heal-locations'}

def descriptors(value):
    if not isinstance(value,list) or len(value)>1000:raise ValueError('待处理草稿标识需要列表，最多 1000 项')
    result=[];seen=set()
    for row in value:
        if not isinstance(row,dict) or any(not isinstance(row.get(k),str) or not 1<=len(row[k])<=256 for k in ('table','id','revision')):raise ValueError('待处理草稿标识或版本无效')
        identity=(row['table'],row['id'])
        if identity in seen:raise ValueError('待处理草稿标识重复')
        seen.add(identity);result.append({k:row[k] for k in ('table','id','revision')})
    return result

def snapshot(studio,rows):
    cache={};aux={};result={}
    def load(name):
        if name not in aux:
            path=studio.ROOT/'assets'/name;aux[name]=json.loads(path.read_text()) if path.exists() else {}
        return aux[name]
    for row in rows:
        table,key=row['table'],row['id']
        if table=='move-animations':
            try:data=studio.studio_move_animations.read(studio,key)
            except ValueError:continue
            result[table,key]=dict(value=data['value'],revision=data['revision']);continue
        if table=='growth':
            if 'growth' not in cache:
                raw,docs=studio.studio_growth.snapshot(studio);cache['growth']=(studio.studio_growth.version(studio,raw),docs)
            revision,docs=cache['growth']
            try:value=studio.studio_growth.record_value(key,docs)
            except ValueError:continue
            result[table,key]=dict(value=value,revision=revision);continue
        if table not in TABLES:continue
        if table not in cache:cache[table]=studio.table_root(table)
        _,raw,_,records=cache[table]
        if isinstance(records,list):
            if key.isdigit():record=records[int(key)] if 0<=int(key)<len(records) else None
            else:record=next((r for r in records if isinstance(r,dict) and r.get('id' if table=='trainers' else 'name')==key),None)
        else:record=records.get(key)
        if record is not None:
            record=copy.deepcopy(record)
            if table=='items':record=studio.studio_items.with_icon(studio,record,load('item_icons.json').get('items',{}))
            elif table=='moves':
                record=studio.studio_moves.with_description(studio,record,load('summary/move_text.json'));record.setdefault('animation',record['name'])
            elif table=='species':
                record.setdefault('cry',record['name'])
                for field in studio.studio_species.studio_species_art.FIELDS:record.setdefault(field,'')
            elif table=='trainers':
                for mon in record.get('party',[]):mon.setdefault('held_item','NONE')
            result[table,key]=dict(value=record,revision=studio.revision(raw))
    return result

def commit(studio,pending,write):
    rows=descriptors(pending);before=snapshot(studio,rows);result=write();after=snapshot(studio,rows);rebased=[]
    for row in rows:
        a=before.get((row['table'],row['id']));b=after.get((row['table'],row['id']))
        if a and b and a['revision']==row['revision'] and a['value']==b['value'] and a['revision']!=b['revision']:
            rebased.append(dict(table=row['table'],id=row['id'],previous_revision=a['revision'],revision=b['revision']))
    return {**result,'rebased':rebased}
