#!/usr/bin/env python3
from pathlib import Path
import re,json,hashlib
R=Path('/tmp/open-pokefirered-audit-reference');O=Path(__file__).resolve().parent;manifest=[];macros=[]
sha=lambda s:hashlib.sha256(s.encode()).hexdigest()
def take(file,name,kind='function'):
 s=(R/file).read_text()
 if kind=='function':pat=r'^(?:static )?(?:void|u8|u16|bool8) '+re.escape(name)+r'\([^;\n]*\)[^\n]*\n\{'
 elif kind=='struct':pat=r'^struct '+re.escape(name)+r'\n\{'
 elif kind=='callbacktable':pat=r'^static void \(\*const '+re.escape(name)+r'\[\]\)\(void\) =\n\{'
 elif kind=='table':pat=r'^const (?:u8|struct BattleMove) '+re.escape(name)+r'\[[^\n]*\] =\n\{'
 m=re.search(pat,s,re.M);assert m,(file,name);depth=0
 for end in range(s.index('{',m.start()),len(s)):
  if s[end]=='{':depth+=1
  elif s[end]=='}':
   depth-=1
   if depth==0:break
 if kind!='function':assert s[end+1]==';';end+=1
 text=s[m.start():end+1];manifest.append({'file':file,'symbol':name,'kind':kind,'line':s[:m.start()].count('\n')+1,'sha256':sha(text),'bytes':len(text.encode())});return text
headers=['include/constants/pokemon.h','include/constants/battle.h','include/constants/battle_move_effects.h','include/constants/moves.h','include/constants/battle_script_commands.h','include/battle_main.h','include/battle.h','include/battle_message.h','include/battle_util.h','include/random.h','include/global.h','include/gba/defines.h','include/constants/global.h','src/battle_util.c']
def macro(name):
 for f in headers:
  lines=(R/f).read_text().splitlines()
  for i,line in enumerate(lines):
   if re.match(r'#define\s+'+re.escape(name)+r'\b',line):
    e=i
    while lines[e].rstrip().endswith('\\'):e+=1
    text='\n'.join(lines[i:e+1]);macros.append({'file':f,'symbol':name,'line':i+1,'sha256':sha(text)});return text+'\n'
 raise ValueError(name)
names=['RAND_MULT','ISO_RANDOMIZE1','IS_BATTLER_OF_TYPE','SET_BATTLER_TYPE','TYPE_EFFECT_ATK_TYPE','TYPE_EFFECT_DEF_TYPE','TYPE_EFFECT_MULTIPLIER','TYPE_MUL_NO_EFFECT','TYPE_MUL_NOT_EFFECTIVE','TYPE_MUL_NORMAL','TYPE_MUL_SUPER_EFFECTIVE','TYPE_FORESIGHT','TYPE_ENDTABLE','MOVE_EFFECT_BYTE','ACTIONS_CONFIRMED_COUNT','MOVES_COUNT','FAINTED_ACTIONS_MAX_CASE','PREPARE_TYPE_BUFFER','B_BUFF_PLACEHOLDER_BEGIN','B_BUFF_TYPE','B_BUFF_EOS','T1_READ_32','TRUE','FALSE','PARTY_SIZE','ABILITYEFFECT_INTIMIDATE1','ABILITYEFFECT_TRACE','ABILITYEFFECT_FORECAST','ITEMEFFECT_NORMAL','BIT_SIDE','BIT_FLANK','B_SIDE_OPPONENT']
for f,prefix in [('include/constants/pokemon.h','TYPE_'),('include/constants/pokemon.h','FLAG_'),('include/constants/battle_move_effects.h','EFFECT_'),('include/constants/moves.h','MOVE_'),('include/constants/battle.h','STATUS2_'),('include/constants/battle.h','HITMARKER_'),('include/constants/battle.h','BATTLE_TYPE_'),('include/constants/battle.h','B_OUTCOME_'),('include/battle.h','B_ACTION_'),('include/battle.h','MOVE_TARGET_')]:names+=re.findall(r'^#define\s+('+prefix+r'\w+)\b',(R/f).read_text(),re.M)
names=list(dict.fromkeys(names));constants=''.join(macro(n)for n in names)
structs='\n\n'.join(take(f,n,'struct')for f,n in [('include/battle.h','SpecialStatus'),('include/pokemon.h','BattleMove')])
tables='\n\n'.join(take(f,n,'table')for f,n in [('src/battle_main.c','gTypeEffectiveness'),('src/data/battle_moves.h','gBattleMoves')])
endtable=take('src/battle_main.c','sEndTurnFuncsTable','callbacktable')
functions=[]
for f,n in [('src/random.c','Random'),('src/battle_script_commands.c','IsTwoTurnsMove'),('src/battle_script_commands.c','Cmd_settypetorandomresistance'),('src/battle_main.c','SpecialStatusesClear'),('src/battle_main.c','HandleAction_NothingIsFainted'),('src/battle_main.c','HandleAction_ActionFinished'),('src/battle_main.c','HandleAction_TryFinish'),('src/battle_main.c','RunTurnActionsFunctions'),('src/battle_util.c','BattleScriptExecute'),('src/battle_util.c','HandleFaintedMonActions'),('src/battle_util.c','OpponentSwitchInResetSentPokesToOpponentValue')]:functions.append((n,take(f,n)))
(O/'original-macros.h').write_text(constants);(O/'original-structs.h').write_text(structs+'\n');(O/'original-tables.h').write_text(tables+'\n');(O/'original-functions.c').write_text('\n\n'.join(v for _,v in functions)+'\n')
# Assemble original bodies unchanged. Random's symbol is renamed only by the
# preprocessor; all call sites are counted by a declared host observation leaf.
source=(O/'host-prefix.c').read_text()+'\n'+constants+'\n'+structs+'\n'+(O/'host-globals.c').read_text()+'\n'+tables+'\n'+endtable+'\n'
source+='#define Random NativeRandom\n'+dict(functions)['Random']+'\n#undef Random\n'+(O/'host-leaves.c').read_text()+'\n#define Random OracleRandom\n'
order=['IsTwoTurnsMove','Cmd_settypetorandomresistance','SpecialStatusesClear','HandleAction_NothingIsFainted','HandleAction_ActionFinished','BattleScriptExecute','OpponentSwitchInResetSentPokesToOpponentValue','HandleFaintedMonActions','HandleAction_TryFinish','RunTurnActionsFunctions']
source+='\n\n'.join(dict(functions)[n]for n in order)+'\n#undef Random\n'+(O/'host-driver.c').read_text()
(O/'oracle.c').write_text(source);(O/'functions.json').write_text(json.dumps({'reference_commit':'037335f4c725d7c9aecdac87066f2002b4bd7e14','literal_sources':manifest,'literal_macros':macros},indent=2)+'\n')
