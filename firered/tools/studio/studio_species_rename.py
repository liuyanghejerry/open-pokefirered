"""Typed species identity migration; numeric species positions remain stable."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import re
import studio_species
from studio_map_rename import contains


# Only operands resolved as a species ID by the actual script interpreter.
SPECIES_OPERANDS={'giveegg':0,'givemon':0,'showmonpic':0,'playmoncry':0,'bufferspeciesname':1,'setwildbattle':0,'seteventmon':0}
VALUE_OPERANDS={'setvar':{1},'setorcopyvar':{1},'addvar':{1},'subvar':{1}}
for _prefix in ('goto_if_','call_if_'):
    for _comparison in ('eq','ne','lt','le','gt','ge'):
        VALUE_OPERANDS[_prefix+_comparison]={0,1}


def species_operand(command,index,argument):
    if not isinstance(argument,str):return False
    if SPECIES_OPERANDS.get(command)==index:
        return argument.startswith('SPECIES_') or command=='setwildbattle'
    return index in VALUE_OPERANDS.get(command,set()) and argument.startswith('SPECIES_')


def reject_legacy_script_species(value,aliases):
    if not isinstance(value,dict) or not isinstance(value.get('stmts'),dict):return
    for statements in value['stmts'].values():
        if not isinstance(statements,list):continue
        for statement in statements:
            if not isinstance(statement,list) or len(statement)!=2:continue
            command,args=statement
            if not isinstance(command,str) or not isinstance(args,list):continue
            for index,arg in enumerate(args):
                if species_operand(command,index,arg) and arg.removeprefix('SPECIES_') in aliases:
                    raise ValueError('脚本使用已迁移的物种标识，请改用现有物种：'+arg)


def apply(root,state,old,new):
    meta=state['docs'][root/'assets/editor/species.json']
    aliases=meta.setdefault('aliases',{})
    if old not in state['tables']['pokemon'] or not meta['species'].get(old,{}).get('custom'):
        raise ValueError('目前仅可重命名自制物种；原生物种仍有引擎依赖')
    if not isinstance(new,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',new):raise ValueError('物种标识使用大写字母开头，最长64字符')
    if new in state['tables']['pokemon'] or new in aliases:raise ValueError('物种标识已存在或已保留为旧存档别名')
    changed={('pokemon',new)}
    for row in state['tables']['species']:
        if row['name']==old:row['name']=new
    state['tables']['dex'][new]=state['tables']['dex'].pop(old)
    growth=state['docs'][root/'assets/growth.json']
    for key in ('growth_rate','learnsets','evolutions'):
        if old in growth[key]:growth[key][new]=growth[key].pop(old)
    machines=state['docs'][root/'assets/tmhm_learnsets.json']
    if old in machines:machines[new]=machines.pop(old)
    meta['species'][new]=meta['species'].pop(old)
    for owner,evolutions in growth['evolutions'].items():
        for evolution in evolutions:
            if evolution.get('to')==old:evolution['to']=new;changed.add(('pokemon',owner))
    for trainer in state['tables']['trainers']:
        for mon in trainer['party']:
            if mon['species']==old:
                mon['species']=new;changed.add(('trainers','TRAINER_'+trainer['id'].removeprefix('TRAINER_')))
    for name,encounter in state['tables']['encounters'].items():
        for mon in [*encounter.get('mons',[]),*(m for key in ('water','fishing','rock_smash') for m in (encounter.get(key) or {}).get('mons',[]))]:
            if mon['species']==old:mon['species']=new;changed.add(('encounters',name))
    for name,start in state['tables']['starts'].items():
        for mon in start.get('party') or []:
            if mon['species']==old:mon['species']=new;changed.add(('starts',name))
    for item in state['tables']['items']:
        effect=item.get('studio_effect',{})
        if effect.get('kind')=='teach' and old in effect.get('species',[]):
            effect['species']=[new if name==old else name for name in effect['species']]
            changed.add(('items',item['name']))
    for bundle in state['assets']['tilesets']:
        for sprite in bundle.get('sprites',[]):
            binding=sprite.get('resource',{})
            if binding.get('kind') in ('battle_front','battle_back','species_icon') and binding.get('target')==old:
                binding['target']=new;changed.add(('assets',bundle['id']))
    for name,script in state['tables']['scripts'].items():
        for statements in script.get('stmts',{}).values():
            for command,args in statements:
                for index,arg in enumerate(args):
                    if arg not in (old,'SPECIES_'+old):continue
                    if species_operand(command,index,arg):
                        args[index]=('SPECIES_' if arg.startswith('SPECIES_') else '')+new
                        changed.add(('scripts',name))
    # Refresh the unified records after moving the underlying indexed tables.
    state['tables']['pokemon']={row['name']:studio_species.record(root,state,row['name']) for row in state['tables']['species'] if not row.get('studio_retired')}
    # Fail closed on unsupported operands/resources instead of rewriting prose.
    ignored={root/'assets/text/lines.json',root/'assets/pokedex_entries.json',root/'assets/editor/species.json',root/'assets/trainers.json'}
    for source,doc in state['docs'].items():
        # Trainer registry identifiers belong to a separate namespace. Keep
        # scanning unknown extension fields rather than ignoring the whole file.
        if source==root/'assets/editor/trainers.json':
            doc={k:v for k,v in doc.items() if k not in ('version','custom_trainers','aliases','retired')}
        if source not in ignored and any(contains(doc,name) for name in (old,'SPECIES_'+old)):
            raise ValueError('物种仍被未支持迁移的资源引用：'+str(source.relative_to(root)))
    for name,events in state['events'].items():
        if any(contains(events,n) for n in (old,'SPECIES_'+old)):raise ValueError('物种仍被未支持迁移的地图事件引用：'+name)
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or source==root/'assets/editor/tilesets.json' or '/maps/' in str(source):continue
        if any(contains(json.loads(source.read_text()),n) for n in (old,'SPECIES_'+old)):
            raise ValueError('物种仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in (old,'SPECIES_'+old)):
            raise ValueError('物种仍被引擎代码引用：'+str(source.relative_to(root)))
    for name,target in list(aliases.items()):
        if target==old:aliases[name]=new
    aliases[old]=new
    studio_species.validate_aliases(root,state)
    return changed
