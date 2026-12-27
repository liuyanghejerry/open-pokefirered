"""Rename registered custom moves without changing numeric move slots."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re
import json
import studio_moves
import studio_species
from studio_map_rename import contains
from studio_species_rename import VALUE_OPERANDS

MOVE_OPERANDS={'setmonmove':2,'checkpartymove':0,'buffermovename':1}

def move_operand(cmd,index,arg):
    if not isinstance(arg,str):return False
    if MOVE_OPERANDS.get(cmd)==index:return arg.startswith('MOVE_') or cmd=='checkpartymove'
    return index in VALUE_OPERANDS.get(cmd,set()) and arg.startswith('MOVE_')

def reject_legacy_script_moves(value,aliases):
    if not isinstance(value,dict) or not isinstance(value.get('stmts'),dict):return
    for statements in value['stmts'].values():
        if not isinstance(statements,list):continue
        for stmt in statements:
            if not isinstance(stmt,list) or len(stmt)!=2 or not isinstance(stmt[0],str) or not isinstance(stmt[1],list):continue
            for i,arg in enumerate(stmt[1]):
                if move_operand(stmt[0],i,arg) and arg.removeprefix('MOVE_') in aliases:
                    raise ValueError('脚本使用已迁移的招式标识，请改用现有招式：'+arg)

def apply(root,state,old,new):
    anims=state['docs'][root/'assets/move_anims.json'];custom=anims.get('custom_moves',[]);aliases=anims.setdefault('aliases',{})
    rows=state['tables']['moves'];names={row['name'] for row in rows}
    if old not in custom or old not in names:raise ValueError('仅已登记的自制招式可重命名，原生或旧版未登记招式暂不支持')
    if not isinstance(new,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',new):raise ValueError('招式标识需要大写字母开头，最长64字符')
    if new in names or new in aliases:raise ValueError('招式标识已存在或已保留为旧存档别名')
    changed={('moves',new)}
    for row in rows:
        if row['name']==old:row['name']=new
        if row.get('animation_source')==old:row['animation_source']=new;changed.add(('moves',row['name']))
    custom[custom.index(old)]=new
    if old in anims['moves']:anims['moves'][new]=anims['moves'].pop(old)
    growth=state['docs'][root/'assets/growth.json']
    for species,learnset in growth['learnsets'].items():
        for entry in learnset:
            if entry[1]==old:entry[1]=new;changed.add(('pokemon',species))
    pokedex=state['docs'][root/'assets/pokedex.json']
    pokedex['tmhm_moves'][:]=[new if name==old else name for name in pokedex['tmhm_moves']]
    for trainer in state['tables']['trainers']:
        for mon in trainer['party']:
            if old in mon.get('moves',[]):
                mon['moves']=[new if name==old else name for name in mon['moves']]
                changed.add(('trainers','TRAINER_'+trainer['id'].removeprefix('TRAINER_')))
    for name,start in state['tables']['starts'].items():
        for mon in start.get('party') or []:
            if old in (mon.get('moves') or []):
                mon['moves']=[new if move==old else move for move in mon['moves']];changed.add(('starts',name))
    for item in state['tables']['items']:
        effect=item.get('studio_effect',{})
        if effect.get('kind')=='teach' and effect.get('move_name')==old:
            effect['move_name']=new
            if item.get('teach')==old:item['teach']=new
            changed.add(('items',item['name']))
    for name,script in state['tables']['scripts'].items():
        for statements in script.get('stmts',{}).values():
            for cmd,args in statements:
                for i,arg in enumerate(args):
                    if arg in (old,'MOVE_'+old) and move_operand(cmd,i,arg):
                        args[i]=('MOVE_' if arg.startswith('MOVE_') else '')+new;changed.add(('scripts',name))
    state['tables']['pokemon']={row['name']:studio_species.record(root,state,row['name']) for row in state['tables']['species']}
    ignored={root/'assets/text/lines.json',root/'assets/pokedex_entries.json',root/'assets/move_anims.json',root/'assets/trainers.json'}
    for source,doc in state['docs'].items():
        if source not in ignored and any(contains(doc,n) for n in (old,'MOVE_'+old)):
            raise ValueError('招式仍被未支持迁移的资源引用：'+str(source.relative_to(root)))
    if any(contains(anims['labels'],n) for n in (old,'MOVE_'+old)):raise ValueError('招式仍被未支持迁移的动画指令引用')
    for name,events in state['events'].items():
        if any(contains(events,n) for n in (old,'MOVE_'+old)):raise ValueError('招式仍被地图事件引用：'+name)
    for source in (root/'assets').rglob('*.json'):
        if source in state['docs'] or '/maps/' in str(source):continue
        if any(contains(json.loads(source.read_text()),n) for n in (old,'MOVE_'+old)):
            raise ValueError('招式仍被外部资源引用：'+str(source.relative_to(root)))
    for source in (root/'crates').glob('*/src/**/*.rs'):
        text=source.read_text()
        if any('"'+n+'"' in text for n in (old,'MOVE_'+old)):raise ValueError('招式仍被引擎代码引用：'+str(source.relative_to(root)))
    for name,target in list(aliases.items()):
        if target==old:aliases[name]=new
    aliases[old]=new
    studio_moves.validate_identities(root,state)
    return changed
