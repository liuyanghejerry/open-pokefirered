#!/usr/bin/env python3
"""Extract and execute original opponent replacement + damage arithmetic.

The extracted controller/selection/type/damage functions are unchanged. Host
services expose declared records; FIELD_SPORT retains its original switch arm.
No live game, save, ROM or network is modified.
"""
from pathlib import Path
import argparse, hashlib, json, re, subprocess

PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'assets/opponent_switch_native'

def function(source,name):
    m=re.search(r'^(?:static )?(?:u8|u16|u32|s32|void) '+name+r'\([^;]*?\)\s*(?://[^\n]*)?\n\{',source,re.M)
    assert m,name
    depth=0
    for end in range(source.index('{',m.start()),len(source)):
        if source[end]=='{':depth+=1
        elif source[end]=='}':
            depth-=1
            if depth==0:return source[m.start():end+1]
    raise AssertionError(name)

def table(source,name):
    m=re.search(r'^(?:static )?const u8 '+name+r'\[.*?\n\};',source,re.M|re.S)
    assert m,name
    return m[0]

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('reference',type=Path)
    args=p.parse_args();ref=args.reference
    assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ref,text=True).strip()==PIN
    OUT.mkdir(exist_ok=True)
    files={};bodies=[]
    for path,names in [
        ('src/pokemon.c',['CalculateBaseDamage','CountAliveMonsInBattle']),
        ('src/battle_script_commands.c',['AI_CalcDmg','AttacksThisTurn','ModulateDmgByType2','TypeCalc']),
        ('src/battle_ai_switch_items.c',['ModulateByTypeEffectiveness','GetMostSuitableMonToSwitchInto']),
        ('src/battle_controller_opponent.c',['OpponentHandleChoosePokemon'])]:
        text=(ref/path).read_text()
        for name in names:
            body=function(text,name);bodies.append(body)
            files[name]=dict(path=path,line=text[:text.index(body)].count('\n')+1,sha256=hashlib.sha256(body.encode()).hexdigest())
    # Reuse only the independently archived constants, stat/type/item tables.
    old=(ROOT/'assets/recreation-battle-pp/present-damage-native/present-damage.original.c').read_text()
    prefix=old[:old.index('struct BattlePokemon')]
    item_start=old.index('static const struct {u8 holdEffect,holdEffectParam;}gItems')
    items=old[item_start:old.index('};',item_start)+2]
    item_funcs='\n'.join(function(old,n) for n in ['SanitizeItemId','ItemId_GetHoldEffect','ItemId_GetHoldEffectParam'])
    ratios=table(old,'gStatStageRatios')
    hold=table((ref/'src/pokemon.c').read_text(),'sHoldEffectToType')
    chart=table((ref/'src/battle_main.c').read_text(),'gTypeEffectiveness')
    extra='\n'.join(line for path in ['include/battle_main.h','include/battle.h','include/constants/global.h','include/battle_util.h','include/pokemon.h'] for line in (ref/path).read_text().splitlines()
        if re.match(r'#define (?:GET_BATTLER_SIDE\(|PARTY_SIZE|MAX_MON_MOVES|TYPE_(?:MUL_|FORESIGHT|ENDTABLE)|MOVE_TARGET_|ABILITYEFFECT_|BATTLE_ALIVE_)',line)
        and not any(line.split()[1]==v for v in ['MOVE_TARGET_BOTH','MOVE_TARGET_SELECTED']))
    moves_text=(ref/'src/data/battle_moves.h').read_text()
    move_rows=[];move_names=[]
    for m in re.finditer(r'\[(MOVE_\w+)\]\s*=\s*\{(.*?)\n    \}',moves_text,re.S):
        name,block=m.groups();fields={k:re.search(r'\.'+k+r'\s*=\s*([^,\n]+)',block)[1] for k in ['power','type','effect','target']}
        move_rows.append('['+name+']={'+','.join('.'+k+'='+v for k,v in fields.items())+'},');move_names.append(name)
    assert len(move_rows)==355,len(move_rows)
    tables=items+'\n'+item_funcs+'\n'+ratios+'\n'+hold+'\n'+chart+'\n'
    tables+='static const struct {u8 power,type,effect,target;}gBattleMoves[MOVES_COUNT]={\n'+'\n'.join(move_rows)+'\n};\n'
    names=set(re.findall(r'\b(?:ABILITY|HOLD_EFFECT|TYPE|SPECIES|MOVE|EFFECT|STATUS[123]|BATTLE_TYPE|B_WEATHER|SIDE_STATUS|HITMARKER|MOVE_RESULT)_\w+',
        (ROOT/'crates/firered-data/src/opponent_switch.rs').read_text()+(ROOT/'crates/firered-data/src/opponent_switch_damage.rs').read_text()))
    names-={'TYPE_EFFECTIVENESS','HOLD_EFFECT_TO_TYPE'}
    headers='\n'.join((ref/path).read_text() for path in ['include/constants/abilities.h','include/constants/battle_move_effects.h'])
    ability_names=re.findall(r'^#define (ABILITY_\w+)\s+\d+',headers,re.M)
    effect_names=re.findall(r'^#define (EFFECT_\w+)\s+\d+',headers,re.M)
    names.update(ability_names+effect_names)
    native_items=json.loads((ref/'src/data/items.json').read_text())
    if isinstance(native_items,dict):native_items=native_items['items']
    # Native item constants/fields are projected by the original item-data generator.
    item_names=[x['itemId'] for x in native_items]
    printer='int main(void){printf("{\\"constants\\":{");\n'
    printer+='\n'.join(f'printf("{"," if i else ""}\\"{n}\\":%u",(unsigned){n});' for i,n in enumerate(sorted(names)))
    printer+='puts("},\\"moves\\":{");\n'
    printer+='\n'.join(f'printf("{"," if i else ""}\\"{n[5:]}\\":[%u,%u,%u,%u,%u]",{n},gBattleMoves[{n}].power,gBattleMoves[{n}].type,gBattleMoves[{n}].effect,gBattleMoves[{n}].target);' for i,n in enumerate(move_names))
    printer+='puts("},\\"items\\":{");\n'
    printer+='\n'.join(f'printf("{"," if i else ""}\\"{n[5:]}\\":[%u,%u]",ItemId_GetHoldEffect({n}),ItemId_GetHoldEffectParam({n}));' for i,n in enumerate(item_names))
    printer+='puts("},\\"types\\":[");for(unsigned i=0;i<sizeof(gTypeEffectiveness);i++)printf("%s%u",i?",":"",gTypeEffectiveness[i]);'
    printer+='puts("],\\"hold_types\\":[");for(unsigned i=0;i<sizeof(sHoldEffectToType)/2;i++)printf("%s[%u,%u]",i?",":"",sHoldEffectToType[i][0],sHoldEffectToType[i][1]);puts("]}");}\n'
    catalog_c=prefix+extra+'\n'+tables+printer
    (OUT/'catalog.c').write_text(catalog_c)
    subprocess.run(['cc','-std=c11','-O2',str(OUT/'catalog.c'),'-o',str(OUT/'catalog')],check=True)
    catalog=json.loads(subprocess.check_output([str(OUT/'catalog')]))
    (OUT/'catalog.json').write_text(json.dumps(catalog,indent=2)+'\n')
    lines=['//! Generated from original constants/tables; see opponent_switch_native/provenance.json.','#![allow(dead_code)]']
    for n,v in catalog['constants'].items():
        kind='u32' if n.startswith(('STATUS','BATTLE_TYPE','HITMARKER')) else 'u16' if n.startswith(('SPECIES_','MOVE_','B_WEATHER','SIDE_STATUS')) and not n.startswith(('MOVE_RESULT','MOVE_TARGET')) else 'u8'
        lines.append(f'pub const {n}: {kind} = {v};')
    rows=[catalog['types'][i:i+3] for i in range(0,len(catalog['types']),3)]
    lines.append(f'pub const TYPE_EFFECTIVENESS: [[u8;3];{len(rows)}] = '+repr(rows)+';')
    lines.append('pub const HOLD_EFFECT_TO_TYPE: [[u8;2];17] = '+repr(catalog['hold_types'])+';')
    for function_name,records,ret,default in [
        ('ability_id',{n[8:]:catalog['constants'][n] for n in ability_names},'u8','0'),
        ('effect_id',{n:catalog['constants'][n] for n in effect_names},'u8','0'),
        ('item_effect',catalog['items'],'[u8;2]','[0;2]')]:
        lines.append(f'pub fn {function_name}(name: &str) -> {ret} '+'{ match name {')
        for name,value in records.items():
            if value==[0,0]:continue
            lines.append(f'    "{name}" => {value},')
        lines.append(f'    _ => {default},'+'} }')
    lines.append('pub fn move_id(name:&str) -> u16 { match name {')
    lines.extend(f'    "{name}" => {row[0]},' for name,row in catalog['moves'].items())
    lines.append('    _ => 0,} }')
    (ROOT/'crates/firered-data/src/opponent_switch_native.rs').write_text('\n'.join(lines)+'\n')

    util=(ref/'src/battle_util.c').read_text()
    start=util.index('        case ABILITYEFFECT_FIELD_SPORT: // 14')
    arm=util[start:util.index('        case ABILITYEFFECT_CHECK_ON_FIELD:',start)]
    facade=(OUT/'host.c').read_text().replace('/* ORIGINAL_FIELD_SPORT */',arm)
    source=prefix+extra+'\n'+facade.split('/* TABLES */')[0]+tables+facade.split('/* TABLES */')[1].split('/* FUNCTIONS */')[0]
    source+='\n'.join(bodies)+facade.split('/* FUNCTIONS */')[1]
    (OUT/'oracle.c').write_text(source)
    subprocess.run(['cc','-std=c11','-O2','-fwrapv','-Wall','-Wextra','-Wno-unused-parameter','-Wno-unused-but-set-variable',str(OUT/'oracle.c'),'-o',str(OUT/'oracle')],check=True)
    manifest=dict(reference=PIN,functions=files,field_sport=dict(path='src/battle_util.c',sha256=hashlib.sha256(arm.encode()).hexdigest()),
        limits='Host projects declared native records and item effects, battler IDs/positions, flags, and controlled Random values. It is not a complete GBA CPU or a ROM execution.',
        files={n:hashlib.sha256((OUT/n).read_bytes()).hexdigest() for n in ['oracle.c','host.c','catalog.c','catalog.json']})
    (OUT/'provenance.json').write_text(json.dumps(manifest,indent=2)+'\n')
    print(json.dumps(dict(status='built',functions=len(files),moves=len(catalog['moves']))))

if __name__=='__main__':main()
