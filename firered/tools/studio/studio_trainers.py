"""Trainer identities and typed migrations shared by Studio and AI transactions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import re
from studio_map_rename import contains


def path(root):return root/'assets/editor/trainers.json'

def valid(name):return isinstance(name,str) and not name.startswith('TRAINER_') and re.fullmatch(r'[A-Z][A-Z0-9_]{0,119}',name)

def attach(root,state,digest):
    source=path(root);raw=source.read_bytes() if source.exists() else b''
    state['docs'][source]=json.loads(raw) if raw else dict(version=1,custom_trainers=[],aliases={})
    digest.update(raw);validate(root,state)

def validate(root,state):
    doc=state['docs'][path(root)]
    if not isinstance(doc,dict) or doc.get('version')!=1:raise ValueError('训练师身份目录版本无效')
    custom=doc.get('custom_trainers',[]);aliases=doc.get('aliases',{})
    rows=state['tables']['trainers'];names={r['id'] for r in rows};retired=doc.get('retired',{})
    if not isinstance(retired,dict):raise ValueError('已删除训练师目录必须是对象')
    for name,policy in retired.items():
        if not valid(name) or name in custom or not isinstance(policy,dict) or set(policy)!={'index','save_policy'} or policy['save_policy']!='forget':raise ValueError('已删除训练师策略无效')
        index=policy['index']
        if type(index) is not int or not 0<=index<len(rows) or rows[index]!=tombstone(name):raise ValueError('已删除训练师必须保留原编号占位')
    if any(r.get('studio_retired') and r['id'] not in retired for r in rows):raise ValueError('训练师占位缺少删除策略')
    if not isinstance(custom,list) or any(not valid(n) or n not in names for n in custom) or len(set(custom))!=len(custom):raise ValueError('自制训练师登记需要不重复的现有标识')
    if not isinstance(aliases,dict):raise ValueError('训练师别名目录必须是对象')
    for old,new in aliases.items():
        if not valid(old) or old in names or not isinstance(new,str) or new not in set(custom)|set(retired) or new in aliases:raise ValueError('训练师别名必须直接指向现有自制训练师，旧标识不可复用')

    for script in state['tables'].get('scripts',{}).values():reject_legacy('scripts',script,dict(aliases,**{n:n for n in retired}))
    for events in state.get('events',{}).values():reject_legacy('events',events,dict(aliases,**{n:n for n in retired}))

def register(root,state,id,create):
    name=id.removeprefix('TRAINER_');doc=state['docs'][path(root)]
    if name in set(doc.get('aliases',{}))|set(doc.get('retired',{})):raise ValueError('训练师标识已保留为旧存档别名')
    if create:
        if not valid(name):raise ValueError('自制训练师标识需要大写字母开头，最长120字符')
        if name not in doc['custom_trainers']:doc['custom_trainers'].append(name)

# Only operands whose runtime meaning is a trainer identity are migrated.
TRAINER_OPERANDS={'trainerbattle_rematch':0,'trainerbattle_rematch_double':0,'trainerbattle_single':0,'trainerbattle_no_intro':0,'trainerbattle_double':0,'trainerbattle':1,'settrainerflag':0,'cleartrainerflag':0,'checktrainerflag':0}

def flag_tokens(names):
    tokens=set()
    for name in names:
        parts=name.split('_')
        for i in range(len(parts)):
            flag='FLAG_DEFEATED_'+'_'.join(parts[i:]);tokens.update((flag,'hidden:'+flag))
    return tokens

def rename(root,state,old,new,event_before):
    doc=state['docs'][path(root)];old_name=old.removeprefix('TRAINER_')
    if not old.startswith('TRAINER_') or old_name not in doc['custom_trainers']:raise ValueError('仅已登记的自制训练师可重命名')
    if not isinstance(new,str) or not new.startswith('TRAINER_') or not valid(new[8:]):raise ValueError('新训练师标识需要TRAINER_前缀及大写字母标识')
    new_name=new[8:];rows=state['tables']['trainers']
    if new_name in {r['id'] for r in rows}|set(doc['aliases']):raise ValueError('训练师标识已存在或保留为旧存档别名')
    derived=flag_tokens({old_name})
    for source,content in state['docs'].items():
        if source not in (root/'assets/text/lines.json',root/'assets/pokedex_entries.json') and any(contains(content,t) for t in derived):raise ValueError('训练师仍被胜利条件引用，请先显式修改条件')
    if any(contains(events,t) for events in state['events'].values() for t in derived):raise ValueError('训练师仍被事件胜利条件引用')
    affected={('trainers',new)}
    next(r for r in rows if r['id']==old_name)['id']=new_name
    for owner,script in state['tables']['scripts'].items():
        for commands in script.get('stmts',{}).values():
            for command,args in commands:
                i=TRAINER_OPERANDS.get(command)
                if i is not None and i<len(args) and args[i]==old:
                    args[i]=new;affected.add(('scripts',owner))
    for owner,events in state['events'].items():
        before=copy.deepcopy(events)
        for npc in events.get('objects',[]):
            if npc.get('trainer_id') in (old_name,old):npc['trainer_id']=new_name
        if before!=events:event_before.setdefault(owner,before);affected.add(('events',owner))
    # The chain key is the base trainer identity; later slots are independent trainers.
    chains=state['tables'].get('rematches',{})
    if old_name in chains:
        if new_name in chains:raise ValueError('目标训练师已有再战配置，不能覆盖')
        chains[new_name]=chains.pop(old_name)
        affected.add(('rematches',new_name))
    for owner,chain in chains.items():
        stages=chain.get('stages')
        if isinstance(stages,list) and old_name in stages:
            chain['stages']=[new_name if stage==old_name else stage for stage in stages]
            affected.add(('rematches',owner))
    # Preserve user-visible names and prose. Unknown references require explicit handling.
    for source,content in state['docs'].items():
        if source in (path(root),root/'assets/text/lines.json',root/'assets/pokedex_entries.json'):continue
        scan=copy.deepcopy(content)
        if source==root/'assets/trainers.json':
            for row in scan:row.pop('name',None)
        if any(contains(scan,n) for n in {old,old_name}|derived):raise ValueError('训练师仍被未支持迁移的资源引用：'+str(source.relative_to(root)))
    for owner,events in state['events'].items():
        if any(contains(events,n) for n in {old,old_name}|derived):raise ValueError('训练师仍被未支持迁移的事件引用：'+owner)
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or source==root/'assets/editor/map-layouts.json' or '/maps/' in str(source):continue
        if any(contains(json.loads(source.read_text()),n) for n in {old,old_name}|derived):raise ValueError('训练师仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in {old,old_name}|derived):raise ValueError('训练师仍被引擎代码引用：'+str(source.relative_to(root)))
    doc['custom_trainers'][doc['custom_trainers'].index(old_name)]=new_name
    for name,target in list(doc['aliases'].items()):
        if target==old_name:doc['aliases'][name]=new_name
    doc['aliases'][old_name]=new_name;validate(root,state)
    return affected

def reject_legacy(table,value,aliases):
    if not isinstance(value,dict) or not aliases:return
    if table in ('scripts','events') and any(contains(value,t) for t in flag_tokens(aliases)):raise ValueError('内容使用已迁移或已删除训练师的胜利条件')
    if table=='scripts':
        for statements in value.get('stmts',{}).values():
            for command,args in statements:
                index=TRAINER_OPERANDS.get(command)
                if index is not None and index<len(args) and isinstance(args[index],str) and args[index].removeprefix('TRAINER_') in aliases:raise ValueError('脚本使用已迁移的训练师标识')
    if table=='events':
        for npc in value.get('objects',[]):
            name=npc.get('trainer_id')
            if isinstance(name,str) and name.removeprefix('TRAINER_') in aliases:raise ValueError('事件使用已迁移的训练师标识')

def validate_standalone(root,table,value):
    source=path(root)
    if source.exists():
        doc=json.loads(source.read_text());retired=doc.get('retired',{})
        if table=='trainers' and (value.get('studio_retired') or value.get('id') in retired):raise ValueError('已删除训练师占位不可编辑')
        reject_legacy(table,value,dict(doc.get('aliases',{}),**{n:n for n in retired}))
        if table=='scripts':reject_numeric(value,{v['index'] for v in retired.values()})


def tombstone(name):
    return dict(id=name,name='',class_display='',pic='',money_mult=0,party=[],studio_retired=True,**{'class':''})

def reject_numeric(script,indices):
    for commands in script.get('stmts',{}).values():
        for cmd,args in commands:
            operand=TRAINER_OPERANDS.get(cmd)
            if operand is None or operand>=len(args):continue
            try:value=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
            except (ValueError,TypeError):continue
            if value in indices:raise ValueError('训练师仍被脚本数字编号引用')

def ensure_unreferenced(root,state,name,index):
    doc=state['docs'][path(root)]
    identities={name}|{old for old,new in doc['aliases'].items() if new==name}
    tokens=identities|{'TRAINER_'+n for n in identities}
    # has_flag also accepts trainer suffixes, including hidden: wrappers.
    for n in identities:
        parts=n.split('_')
        for i in range(len(parts)):
            flag='FLAG_DEFEATED_'+'_'.join(parts[i:]);tokens.update((flag,'hidden:'+flag))
    used=lambda value:any(contains(value,t) for t in tokens)
    for source,content in state['docs'].items():
        if source in (path(root),root/'assets/text/lines.json',root/'assets/pokedex_entries.json'):continue
        scan=copy.deepcopy(content)
        if source==root/'assets/trainers.json':
            scan=[r for r in scan if r['id']!=name]
            for row in scan:row.pop('name',None)
        if used(scan):raise ValueError('训练师仍被引用，请先解除关联：'+str(source.relative_to(root)))
    for events in state['events'].values():
        if used(events):raise ValueError('训练师仍被地图事件引用')
    for script in state['tables']['scripts'].values():reject_numeric(script,{index})
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or source==root/'assets/editor/map-layouts.json' or '/maps/' in str(source):continue
        if used(json.loads(source.read_text())):raise ValueError('训练师仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in tokens):raise ValueError('训练师仍被引擎代码引用：'+str(source.relative_to(root)))

def delete(root,state,id,policy):
    name=id.removeprefix('TRAINER_');doc=state['docs'][path(root)]
    if not id.startswith('TRAINER_') or name not in doc['custom_trainers']:raise ValueError('仅已登记的自制训练师可删除')
    if policy!='forget':raise ValueError('删除需要明确 forget 旧存档胜利与再战记录策略')
    rows=state['tables']['trainers'];index=next(i for i,r in enumerate(rows) if r['id']==name)
    ensure_unreferenced(root,state,name,index)
    rows[index]=tombstone(name);doc['custom_trainers'].remove(name)
    doc.setdefault('retired',{})[name]=dict(index=index,save_policy=policy)
    validate(root,state)
