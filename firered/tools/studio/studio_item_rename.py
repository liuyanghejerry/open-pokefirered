"""Typed custom-item migration; keep item table positions and saved quantities."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
import studio_items
import studio_species
from studio_map_rename import contains
from studio_species_rename import VALUE_OPERANDS

ITEM_OPERANDS={'giveitem':0,'additem':0,'removeitem':0,'checkitem':0,'checkitemspace':0,'givemon':2,'setwildbattle':2,'seteventmon':2,'bufferitemname':1,'bufferitemnameplural':1}

def item_operand(cmd,index,arg):
    return isinstance(arg,str) and arg.startswith('ITEM_') and (ITEM_OPERANDS.get(cmd)==index or index in VALUE_OPERANDS.get(cmd,set()))

def reject_legacy_script_items(value,aliases):
    if not isinstance(value,dict) or not isinstance(value.get('stmts'),dict):return
    for statements in value['stmts'].values():
        if not isinstance(statements,list):continue
        for stmt in statements:
            if not isinstance(stmt,list) or len(stmt)!=2 or not isinstance(stmt[0],str) or not isinstance(stmt[1],list):continue
            for i,arg in enumerate(stmt[1]):
                if item_operand(stmt[0],i,arg) and arg[5:] in aliases:raise ValueError('脚本使用已迁移的道具标识：'+arg)

def apply(root,state,old,new,event_before):
    meta=state['docs'][studio_items.identity_path(root)];custom=meta.get('custom_items',[]);aliases=meta.setdefault('aliases',{})
    rows=state['tables']['items'];names={r['name'] for r in rows}
    if old not in custom or old not in names:raise ValueError('仅已登记的自制道具可重命名')
    if not isinstance(new,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',new):raise ValueError('道具标识需要大写字母开头，最长64字符')
    if studio_items.normalized_id(new) in {studio_items.normalized_id(n) for n in names|set(aliases)}:raise ValueError('道具标识已存在或已保留为旧存档别名')
    changed={('items',new)}
    def renamed(value):return new if value==old else 'ITEM_'+new if value=='ITEM_'+old else value
    for row in rows:
        if row['name']==old:row['name']=new
    custom[custom.index(old)]=new
    for trainer in state['tables']['trainers']:
        before=copy.deepcopy(trainer)
        trainer['items']=[renamed(n) for n in trainer.get('items',[])]
        for mon in trainer['party']:
            if 'held_item' in mon:mon['held_item']=renamed(mon['held_item'])
        if before!=trainer:changed.add(('trainers','TRAINER_'+trainer['id'].removeprefix('TRAINER_')))
    for owner,start in state['tables']['starts'].items():
        before=copy.deepcopy(start)
        for mon in start.get('party') or []:
            if 'held_item' in mon:mon['held_item']=renamed(mon['held_item'])
        for slot in start.get('bag') or []:slot['item']=renamed(slot['item'])
        if before!=start:changed.add(('starts',owner))
    for owner,evolutions in state['docs'][root/'assets/growth.json']['evolutions'].items():
        for evo in evolutions:
            if evo.get('kind') in ('EVO_ITEM','EVO_TRADE_ITEM') and evo.get('param') in (old,'ITEM_'+old):
                evo['param']=renamed(evo['param']);changed.add(('pokemon',owner))
    for owner,events in state['events'].items():
        before=copy.deepcopy(events)
        if 'mart' in events:events['mart']=[renamed(n) for n in events['mart']]
        for stock in events.get('marts',{}).values():stock[:]=[renamed(n) for n in stock]
        for event in events.get('bg_events',[]):
            if event.get('type')=='hidden_item':event['item']=renamed(event.get('item'))
        if before!=events:event_before.setdefault(owner,before);changed.add(('events',owner))
    for bundle in state['assets']['tilesets']:
        for sprite in bundle.get('sprites',[]):
            binding=sprite.get('resource',{})
            if binding.get('kind')=='item_icon' and binding.get('target')==old:
                binding['target']=new;changed.add(('assets',bundle['id']))
    for owner,script in state['tables']['scripts'].items():
        for statements in script.get('stmts',{}).values():
            for cmd,args in statements:
                for i,arg in enumerate(args):
                    if arg=='ITEM_'+old and item_operand(cmd,i,arg):args[i]='ITEM_'+new;changed.add(('scripts',owner))
    state['tables']['pokemon']={r['name']:studio_species.record(root,state,r['name']) for r in state['tables']['species']}
    ignored={root/'assets/text/lines.json',root/'assets/pokedex_entries.json',studio_items.identity_path(root)}
    for source,doc in state['docs'].items():
        if source in ignored:continue
        scan=copy.deepcopy(doc)
        if source==root/'assets/items.json':
            for row in scan:
                for key in ('display','description'):row.pop(key,None)
        if source==root/'assets/trainers.json':
            for row in scan:
                for key in ('id','name'):row.pop(key,None)
        if any(contains(scan,n) for n in (old,'ITEM_'+old)):raise ValueError('道具仍被未支持迁移的资源引用：'+str(source.relative_to(root)))
    for owner,events in state['events'].items():
        if any(contains(events,n) for n in (old,'ITEM_'+old)):raise ValueError('道具仍被未支持迁移的地图事件引用：'+owner)
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or source==root/'assets/editor/tilesets.json' or '/maps/' in str(source):continue
        if any(contains(json.loads(source.read_text()),n) for n in (old,'ITEM_'+old)):raise ValueError('道具仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in (old,'ITEM_'+old)):raise ValueError('道具仍被引擎代码引用：'+str(source.relative_to(root)))
    for name,target in list(aliases.items()):
        if target==old:aliases[name]=new
    aliases[old]=new;studio_items.validate_identities(root,state)
    return changed
