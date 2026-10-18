#!/usr/bin/env python3
from pathlib import Path
import re,hashlib,json,subprocess,argparse
HERE=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description='Optional re-extraction from the pinned original checkout')
parser.add_argument('--upstream',type=Path,required=True)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args();REF=args.upstream.resolve();OUT=args.output.resolve()
if OUT==HERE or HERE in OUT.parents:raise ValueError('use a new output outside the preserved fixture')
OUT.mkdir(parents=True,exist_ok=False)
OLD=HERE
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=REF,text=True).strip()==PIN
expected=json.loads((HERE/'provenance.json').read_text())
for path,digest in expected['upstream_inputs_sha256'].items():
 if hashlib.sha256((REF/path).read_bytes()).hexdigest()!=digest:raise ValueError('pinned source content differs: '+path)
if hashlib.sha256((HERE/'upstream-adapter-seed.c').read_bytes()).hexdigest()!=expected['upstream_adapter_seed_sha256']:raise ValueError('adapter seed differs')
(OUT/'source').mkdir(exist_ok=True)
used=[]
def sha(x):return hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()
def function(path,name,compiled=True):
 raw=(REF/path).read_text();m=re.search(r'(?m)^(?:static\s+)?(?:[A-Za-z_]\w*\s+)+(?:\*\s*)?'+re.escape(name)+r'\s*\([^;]*?\)\s*\{',raw);assert m,(path,name)
 a=m.start();i=raw.index('{',a)+1;d=1
 while d:d+=(raw[i]=='{')-(raw[i]=='}');i+=1
 body=raw[a:i]+'\n';(OUT/'source'/(name+'.c')).write_text(body);used.append(dict(path=path,symbol=name,start_line=raw.count('\n',0,a)+1,end_line=raw.count('\n',0,i)+1,sha256=sha(body),compiled_in_called_oracle=compiled));return body
raw=(OLD/'upstream-adapter-seed.c').read_text();core=raw[:raw.index('int main(void)')]
core=core.replace('u16 hp;u8 ability;', 'u16 hp,maxHP;u8 ability;')
core=core.replace('u8 noValidMoves;', 'u8 noValidMoves,notFirstStrike;')
core=core.replace('u8 lightningRodRedirected;', 'u8 lightningRodRedirected,ppNotAffectedByPressure;')
# Preserve original metadata initializers for every newly reachable called move.
move_names=['MEAN_LOOK','SWORDS_DANCE','MORNING_SUN','SYNTHESIS','MOONLIGHT','REST','SWALLOW','STOCKPILE','HEAL_BELL','AROMATHERAPY','WISH','INGRAIN','SLEEP_TALK']
moves=(REF/'src/data/battle_moves.h').read_text();extra=[]
for name in move_names:
 m=re.search(r'    \[MOVE_'+name+r'\]\s*=\s*\{.*?\n    \},',moves,re.S);assert m,name;extra.append(m[0])
a=core.index('static const struct {u8 effect');b=core.index('\n};',a)
core=core[:b]+'\n'+'\n'.join(extra)+core[b:]
# Add original native macros recursively, with complete multi-line definitions.
defs={}
for p in sorted((REF/'include').rglob('*.h')):
 for m in re.finditer(r'(?m)^#define[ \t]+([A-Za-z_]\w*)(?:[^\n]*\\\n)*[^\n]*',p.read_text()):defs[m[1]]=m[0]
for p in [REF/'src/battle_script_commands.c',REF/'src/battle_util.c']:
 for m in re.finditer(r'(?m)^#define[ \t]+([A-Za-z_]\w*)(?:[^\n]*\\\n)*[^\n]*',p.read_text()):defs[m[1]]=m[0]
existing=set(re.findall(r'(?m)^#define\s+(\w+)',core));need=[]
def require(name):
 if name in existing or name not in defs:return
 existing.add(name)
 for dep in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',defs[name].split(None,2)[2]):require(dep)
 need.append(defs[name])
pp=function('src/battle_script_commands.c','Cmd_ppreduce')
mark=function('src/battle_util.c','MarkBattlerForControllerExec')
transfer=function('src/battle_controllers.c','PrepareBufferDataTransfer')
emit=function('src/battle_controllers.c','BtlController_EmitSetMonData')
# Original battle-controller enum is required by the original packet emitter.
h=(REF/'include/battle_controllers.h').read_text();controller_enum=next(m[0] for m in re.finditer(r'enum\s*\{.*?\};',h,re.S) if 'CONTROLLER_GETMONDATA' in m[0])
# All original ability count/check case bodies are kept byte-for-byte. This is
# a deliberately partial dispatcher, not a claim of the complete ability engine.
ut=(REF/'src/battle_util.c').read_text();leaves=[]
for name in ['ABILITYEFFECT_COUNT_OTHER_SIDE','ABILITYEFFECT_COUNT_ON_FIELD','ABILITYEFFECT_CHECK_ON_FIELD']:
 a=ut.index('        case '+name+':');b=ut.index('\n            break;',a)+len('\n            break;');leaves.append(ut[a:b])
leaf='\n'.join(leaves)+'\n';(OUT/'source/ability_count_check_leaves.c').write_text(leaf)
start=core.index('static u8 AbilityBattleEffects(');end=core.index('#define GetMoveTarget Original_GetMoveTarget',start)
core=core[:start]+'''static u8 gLastUsedAbility;
static unsigned ability_calls;
static u8 AbilityBattleEffects(u8 caseID,u8 battler,u8 ability,u8 special,u16 moveArg){
 u8 side,i,effect=0;(void)special;(void)moveArg;ability_calls++;
 switch(caseID){
'''+leaf+'''\n default:abort();}\n return effect;\n}\n'''+core[end:]
# The target wrapper observes actual calls; it never changes the native LCG.
core=core.replace('static u32 target_seed_before,target_seed_after;', 'static u32 target_seed_before,target_seed_after;\nstatic unsigned target_random_before,target_random_after;')
core=core.replace('target_calls++;target_seed_before=gRngValue;target_from_get=Original_GetMoveTarget(move,target);target_seed_after=gRngValue;', 'target_calls++;target_seed_before=gRngValue;target_random_before=random_count;target_from_get=Original_GetMoveTarget(move,target);target_random_after=random_count;target_seed_after=gRngValue;')
extra_globals='''
static u32 gBattleControllerExecFlags;
static u8 gBattleBufferA[4][1024],gBattleBufferB[4][1024],sBattleBuffersTransferData[1024];
static void PrepareBufferDataTransferLink(u8 bufferId,u16 size,u8 *data){(void)bufferId;(void)size;(void)data;abort();}
'''
body=core+'\n'+extra_globals+transfer+emit+mark+pp
cases=r'''
static void setup_call(u8 actor,u32 seed,u8 slot){
 reset(4,actor,seed);gBattlerAttacker=actor;gBattlerTarget=GetBattlerAtPosition((GetBattlerPosition(actor)&BIT_SIDE)^BIT_SIDE);
 gCurrentMove=gChosenMove=MOVE_METRONOME;gCurrMovePos=gChosenMovePos=slot;
 gBattleMons[actor].moves[slot]=MOVE_METRONOME;
 gBattleStruct->chosenMovePositions[actor]=slot;gChosenMoveByBattler[actor]=MOVE_METRONOME;
 gBattleStruct->moveTarget[actor]=gBattlerTarget;gBattleControllerExecFlags=0;
 memset(gBattleBufferA,0,sizeof(gBattleBufferA));memset(gBattleBufferB,0,sizeof(gBattleBufferB));
 gBattleMons[actor].pp[0]=9;gBattleMons[actor].pp[1]=5;gBattleMons[actor].pp[2]=7;
 gHitMarker=HITMARKER_ATTACKSTRING_PRINTED;ability_calls=0;target_random_before=target_random_after=0;
}
static void output(const char *name,const char *stage,u8 actor,u32 seed){
 printf("{\"case\":\"%s\",\"stage\":\"%s\",\"actor\":%u,\"seed\":%u,\"current_move\":%u,\"chosen_move\":%u,\"current_slot\":%u,\"chosen_slot\":%u,\"stored_target\":%u,\"actual_target\":%u,\"rng_after\":%u,\"random_values\":[",name,stage,actor,seed,gCurrentMove,gChosenMove,gCurrMovePos,gChosenMovePos,gBattleStruct->moveTarget[actor],gBattlerTarget,gRngValue);
 for(unsigned i=0;i<random_count;i++)printf("%s%u",i?",":"",random_values[i]);
 printf("],\"chooser_calls\":%u,\"target_calls\":%u,\"target_rng_calls\":%u,\"target_rng_before\":%u,\"target_rng_after\":%u,\"pp\":[%u,%u,%u,%u],\"redirected\":[%u,%u,%u,%u],\"ability_records\":%u,\"hit_marker\":%u,\"controller_exec\":%u,\"controller_request\":%u,\"controller_pp_value\":%u}\n",target_random_before,target_calls,target_random_after-target_random_before,target_seed_before,target_seed_after,gBattleMons[actor].pp[0],gBattleMons[actor].pp[1],gBattleMons[actor].pp[2],gBattleMons[actor].pp[3],gSpecialStatuses[0].lightningRodRedirected,gSpecialStatuses[1].lightningRodRedirected,gSpecialStatuses[2].lightningRodRedirected,gSpecialStatuses[3].lightningRodRedirected,ability_records,gHitMarker,gBattleControllerExecFlags,gBattleBufferA[actor][1],gBattleBufferA[actor][3]);
}
static u32 native_seed_for(u16 called){for(u32 s=0;s<65536;s++){setup_call(0,s,0);Cmd_metronome();if(gCurrentMove==called)return s;}abort();}
int main(void){
 char name[128];
 for(u8 a=0;a<4;a++){
  setup_call(a,1016,2);Cmd_metronome();snprintf(name,sizeof(name),"meta-mean-look-actor%u",a);output(name,"called-selection",a,1016);
  setup_call(a,26,2);Cmd_metronome();snprintf(name,sizeof(name),"meta-thrash-actor%u",a);output(name,"called-selection",a,26);
 }
 setup_call(0,1016,2);gSideTimers[1].followmeTimer=1;gSideTimers[1].followmeTarget=3;Cmd_metronome();output("meta-mean-look-follow-me3","called-selection",0,1016);
 setup_call(0,126,2);gBattleMons[1].ability=ABILITY_LIGHTNING_ROD;Cmd_metronome();output("meta-thunderbolt-lightning-rod1","called-selection",0,126);
 setup_call(2,126,2);gBattleMons[1].ability=ABILITY_LIGHTNING_ROD;Cmd_metronome();output("meta-thunderbolt-actor2-lightning-rod1","called-selection",2,126);
 setup_call(0,304,2);Cmd_metronome();output("meta-splash-self","called-selection",0,304);
 setup_call(0,1016,0);gBattleMons[0].moves[2]=MOVE_MEAN_LOOK;gBattleMons[1].ability=gBattleMons[3].ability=ABILITY_PRESSURE;Cmd_metronome();output("meta-mean-look-pressure-caller-slot0","before-original-ppreduce",0,1016);Cmd_ppreduce();output("meta-mean-look-pressure-caller-slot0","after-original-ppreduce",0,1016);
 setup_call(0,1016,2);gBattleMons[0].moves[0]=MOVE_METRONOME;gBattleMons[0].moves[1]=MOVE_MEAN_LOOK;gBattleMons[0].pp[1]=11;gBattleMons[1].ability=gBattleMons[3].ability=ABILITY_PRESSURE;Cmd_metronome();output("meta-later-duplicate-slot2-pressure","before-original-ppreduce",0,1016);Cmd_ppreduce();output("meta-later-duplicate-slot2-pressure","after-original-ppreduce",0,1016);
 setup_call(0,1363,0);gBattleMons[0].pp[0]=10;gBattleMons[0].moves[2]=MOVE_MEAN_LOOK;gBattleMons[3].ability=ABILITY_PRESSURE;Cmd_metronome();output("meta-pressure-initial1-none-called3-pressure","before-original-ppreduce",0,1363);Cmd_ppreduce();output("meta-pressure-initial1-none-called3-pressure","after-original-ppreduce",0,1363);
 const u16 heals[]={MOVE_SYNTHESIS,MOVE_REST,MOVE_SWALLOW};const char *labels[]={"synthesis","rest","swallow"};
 for(unsigned i=0;i<3;i++){
  u32 seed=native_seed_for(heals[i]);setup_call(0,seed,2);gBattleMons[0].moves[0]=heals[i];gBattleMons[1].ability=gBattleMons[3].ability=ABILITY_PRESSURE;Cmd_metronome();snprintf(name,sizeof(name),"meta-%s-physical-caller2-self-pressure",labels[i]);output(name,"before-original-ppreduce",0,seed);Cmd_ppreduce();output(name,"after-original-ppreduce",0,seed);
 }
 return 0;
}
'''
for token in re.findall(r'\b[A-Z_][A-Z_0-9]*\b','\n'.join(extra)+pp+mark+transfer+emit+leaf+cases):require(token)
enums=[controller_enum]
for p in sorted((REF/'include').rglob('*.h')):
 for m in re.finditer(r'enum(?:\s+\w+)?\s*\{.*?\};',p.read_text(),re.S):
  if any(t in m[0] for t in ['BUFFER_A,','REQUEST_PPMOVE1_BATTLE']):
   if m[0] not in enums:enums.append(m[0])
header='\n'.join(need)+'\n'+'\n'.join(enums)+'\n'
body=body.replace('static struct DisableStruct gDisableStructs[4];',header+'static struct DisableStruct gDisableStructs[4];')+cases
(OUT/'called_selection.c').write_text(body)
# Freeze complete provenance even when a function is not executed here.
for path,name in [('src/battle_script_commands.c','Cmd_metronome'),('src/battle_util.c','GetMoveTarget'),('src/battle_main.c','HandleAction_UseMove')]:function(path,name,True)
for path,name in [('src/battle_controller_player.c','HandleInputChooseMove'),('src/battle_controller_player.c','HandleInputChooseTarget'),('src/battle_main.c','HandleTurnActionSelectionState'),('src/battle_util.c','TrySetCantSelectMoveBattleScript'),('src/battle_script_commands.c','Cmd_attackcanceler'),('src/battle_util.c','AtkCanceller_UnableToUseMove'),('src/battle_script_commands.c','Cmd_attackstring'),('src/battle_script_commands.c','Cmd_recoverbasedonsunlight'),('src/battle_script_commands.c','Cmd_trysetrest'),('src/battle_script_commands.c','Cmd_jumpifcantmakeasleep'),('src/battle_script_commands.c','UproarWakeUpCheck'),('src/battle_script_commands.c','Cmd_stockpile'),('src/battle_script_commands.c','Cmd_stockpiletohpheal'),('src/battle_script_commands.c','Cmd_healpartystatus'),('src/battle_script_commands.c','Cmd_trywish'),('src/battle_script_commands.c','Cmd_trysetroots'),('src/battle_script_commands.c','Cmd_datahpupdate'),('src/battle_util.c','AbilityBattleEffects')]:function(path,name,False)
(OUT/'source/battle_scripts_1.s').write_text((REF/'data/battle_scripts_1.s').read_text())
subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra',str(OUT/'called_selection.c'),'-o',str(OUT/'called_selection')],check=True)
trace=subprocess.check_output([str(OUT/'called_selection')]);(OUT/'called-selection.trace.jsonl').write_bytes(trace)
(OUT/'called-selection.provenance.json').write_text(json.dumps({'source_commit':PIN,'functions':used,'c_sha256':sha(body),'trace_sha256':sha(trace),'rows':len(trace.splitlines()),'ability_dispatch':'Only exact original COUNT_OTHER_SIDE/COUNT_ON_FIELD/CHECK_ON_FIELD case bodies. Other ability-engine branches not compiled.','scope':'Complete original Cmd_metronome/GetMoveTarget/Cmd_ppreduce and original nonlink controller packet emitter/MarkBattlerForControllerExec. Command entry state supplied explicitly; not complete prior battle/action/controller/accuracy execution. Called-script PPreduce rows are the actual original command at the source-proven called script prefix, without running a full script VM. Current/Chosen and caller physical positions are preserved. LCG is the original complete Random function, with call logging.'},indent=2)+'\n')
print(json.dumps({'rows':len(trace.splitlines()),'c_sha256':sha(body),'trace_sha256':sha(trace)},indent=2))
