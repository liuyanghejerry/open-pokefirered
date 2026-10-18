from pathlib import Path
import re,hashlib,json,subprocess,argparse
PACKAGE=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description='Optional literal NaturePower re-extraction from pinned upstream')
parser.add_argument('--upstream',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
a=parser.parse_args();REF=a.upstream.resolve();HERE=a.output.resolve()
if HERE==PACKAGE or PACKAGE in HERE.parents:raise ValueError('fresh external output required')
HERE.mkdir(parents=True,exist_ok=False)
old=PACKAGE/'upstream-command-prefix-seed.c'
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=REF,text=True).strip()=='037335f4c725d7c9aecdac87066f2002b4bd7e14'
base=old.read_text();base=base[:base.index('int main(void)')]
raw=(REF/'src/battle_script_commands.c').read_text();a=raw.index('static void Cmd_callterrainattack(void)\n{');i=raw.index('{',a)+1;d=1
while d:d+=(raw[i]=='{')-(raw[i]=='}');i+=1
body=raw[a:i]+'\n';(HERE/'Cmd_callterrainattack.c').write_text(body)
a=raw.index('static const u16 sNaturePowerMoves[]');b=raw.index('};',a)+2;table=raw[a:b]+'\n';(HERE/'sNaturePowerMoves.c').write_text(table)
raw=(REF/'src/data/battle_moves.h').read_text();meta=[]
for name in ['NATURE_POWER','STUN_SPORE']:
 m=re.search(r'    \[MOVE_'+name+r'\]\s*=\s*\{.*?\n    \},',raw,re.S);assert m;meta.append(m[0])
a=base.index('static const struct {u8 effect');b=base.index('\n};',a);base=base[:b]+'\n'+'\n'.join(meta)+base[b:]
defs={}
for p in list(sorted((REF/'include').rglob('*.h')))+[REF/'src/battle_script_commands.c',REF/'src/battle_util.c']:
 for m in re.finditer(r'(?m)^#define[ \t]+([A-Za-z_]\w*)(?:[^\n]*\\\n)*[^\n]*',p.read_text()):defs[m[1]]=m[0]
seen=set();need=[]
def req(n):
 if n in seen or n not in defs:return
 seen.add(n)
 for v in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',defs[n].split(None,2)[2]):req(v)
 need.append(defs[n])
for n in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',body+table+'\n'.join(meta)):req(n)
base='\n'.join(need)+'\n'+base+'\nstatic u8 gBattleTerrain;\n'+table+body
base+=r'''
int main(void){
 setup(MOVE_NATURE_POWER,0);gCurrentMove=gChosenMove=MOVE_NATURE_POWER;gCurrMovePos=gChosenMovePos=2;
 gBattleMons[0].moves[0]=MOVE_STUN_SPORE;gBattleMons[0].pp[0]=11;gBattleMons[0].moves[2]=MOVE_NATURE_POWER;gBattleMons[0].pp[2]=7;
 gBattlerTarget=1;gBattleMons[3].ability=ABILITY_PRESSURE;gBattleTerrain=BATTLE_TERRAIN_GRASS;
 gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();Cmd_attackstring();gBattleControllerExecFlags=0;
 gRngValue=1363;random_count=target_calls=0;emitrow("nature-power-grass-later-slot-called-target-pressure","parent-prefix-no-pp",0);
 Cmd_callterrainattack();emitrow("nature-power-grass-later-slot-called-target-pressure","original-callterrainattack",0);
 gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();emitrow("nature-power-grass-later-slot-called-target-pressure","called-prefix-original-ppreduce",0);
 native_last_only();emitrow("nature-power-grass-later-slot-called-target-pressure","native-update-last-phase-only",0);
 u16 next=Random();printf("{\"case\":\"next-native-Random-only-not-accuracy-command\",\"value\":%u,\"rng_after\":%u}\n",next,gRngValue);
 return 0;
}
'''
(HERE/'nature_power.c').write_text(base)
