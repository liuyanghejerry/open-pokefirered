#!/usr/bin/env python3
from pathlib import Path
import re,json,hashlib,subprocess,argparse
PACKAGE=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description='Optional literal source re-extraction from the pinned upstream checkout')
parser.add_argument('--upstream',type=Path,required=True)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args();REF=args.upstream.resolve();HERE=args.output.resolve()
if HERE==PACKAGE or PACKAGE in HERE.parents:raise ValueError('output must be external')
HERE.mkdir(parents=True,exist_ok=False);(HERE/'source').mkdir()
BASE=PACKAGE/'upstream-command-prefix-seed.c'
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=REF,text=True).strip()==PIN
sha=lambda b:hashlib.sha256(b.encode() if isinstance(b,str) else b).hexdigest()
records=[]
def function(path,name):
    raw=(REF/path).read_text()
    m=re.search(r'(?m)^(?:static\s+)?(?:[A-Za-z_]\w*\s+)+(?:\*\s*)?'+re.escape(name)+r'\s*\([^;]*?\)\s*\{',raw);assert m,(path,name)
    a=m.start();i=raw.index('{',a)+1;depth=1
    while depth:depth+=(raw[i]=='{')-(raw[i]=='}');i+=1
    body=raw[a:i]+'\n';(HERE/'source'/(name+'.c')).write_text(body)
    records.append(dict(path=path,symbol=name,start_line=raw.count('\n',0,a)+1,end_line=raw.count('\n',0,i)+1,sha256=sha(body)))
    return body
functions=[]
for path,name in [('src/battle_util.c','PressurePPLose')]+[('src/battle_script_commands.c',n) for n in ['Cmd_trysetmagiccoat','Cmd_trysetsnatch','Cmd_various','Cmd_snatchsetbattlers','Cmd_swapattackerwithtarget','Cmd_orword','ChangeStatBuffs','Cmd_statbuffchange']]:
    functions.append(function(path,name))
base=BASE.read_text();base=base[:base.index('int main(void)')]
base=base.replace('static void PressurePPLose(u8 a,u8 b,u16 m){(void)a;(void)b;(void)m;unexpected("Coat/Snatch PP adapter");}', 'void PressurePPLose(u8 target,u8 attacker,u16 move);')
base=base.replace('ppNotAffectedByPressure,restoredBattlerSprite;', 'ppNotAffectedByPressure,restoredBattlerSprite,intimidatedMon,traced,statLowered;')
base=base.replace('absentBattlerFlags,atkCancellerTracker,', 'expGetterMonId,absentBattlerFlags,atkCancellerTracker,')
base=base.replace('moveendState,animTurn;', 'moveendState,animTurn,statChanger;')
base=base.replace('followmeTimer,followmeTarget;', 'followmeTimer,followmeTarget,mistTimer;')
raw=(REF/'src/data/battle_moves.h').read_text();extra=[]
for name in ['THUNDER_WAVE','MAGIC_COAT','SNATCH']:
    m=re.search(r'    \[MOVE_'+name+r'\]\s*=\s*\{.*?\n    \},',raw,re.S);assert m;extra.append(m[0]);(HERE/'source'/('metadata_'+name+'.c')).write_text(m[0]+'\n')
a=base.index('static const struct {u8 effect');b=base.index('\n};',a)
base=base[:b]+'\n'+'\n'.join(extra)+base[b:]
script=(REF/'data/battle_scripts_1.s').read_text();blocks=[]
for label in ['BattleScript_EffectMetronome','BattleScript_EffectMagicCoat','BattleScript_EffectSnatch','BattleScript_MagicCoatBounce','BattleScript_SnatchedMove','BattleScript_EffectAttackUp2','BattleScript_EffectStatUp','BattleScript_EffectStatUpAfterAtkCanceler','BattleScript_EffectParalyze']:
    m=re.search(r'(?m)^'+label+r'::?\n',script);assert m,label
    after=re.search(r'(?m)^\S[^\n]*::?\n',script[m.end():]);end=m.end()+after.start() if after else len(script)
    body=script[m.start():end];blocks.append(dict(label=label,start_line=script.count('\n',0,m.start())+1,source=body,sha256=sha(body)))
(HERE/'script-prefixes.json').write_text(json.dumps(blocks,indent=2)+'\n')
# Newly referenced names use verbatim native macros, recursively including their
# original dependencies. No hand-assigned move/flag/opcode numeric values.
defs={}
for p in list(sorted((REF/'include').rglob('*.h')))+[REF/'src/battle_script_commands.c',REF/'src/battle_util.c']:
    for m in re.finditer(r'(?m)^#define[ \t]+([A-Za-z_]\w*)(?:[^\n]*\\\n)*[^\n]*',p.read_text()):defs[m[1]]=m[0]
existing=set(re.findall(r'(?m)^#define\s+(\w+)',base));need=[]
def require(n):
    if n in existing or n not in defs:return
    existing.add(n)
    for dep in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',defs[n].split(None,2)[2]):require(dep)
    need.append(defs[n])
for n in re.findall(r'\b[A-Z_][A-Z_0-9]*\b','\n'.join(functions+extra))+'STAT_ATK SET_STATCHANGER'.split():require(n)
new_scripts=sorted(set(re.findall(r'\bBattleScript_[A-Za-z0-9_]+\b','\n'.join(functions)))-set(re.findall(r'\bBattleScript_[A-Za-z0-9_]+\b',base)))
addon=r'''
typedef int8_t s8;
static u8 gBattleTextBuff2[32];
static void BtlController_EmitReturnMonToBall(u8 a,bool8 b){(void)a;(void)b;unexpected("unexercised various recall");}
static bool8 IsFanfareTaskInactive(void){unexpected("unexercised various fanfare");return 0;}
static bool8 JumpIfMoveAffectedByProtect(u8 a){(void)a;unexpected("unexercised negative stat branch");return 0;}
// This adapter only resolves the one original gHitMarker OR destination.
// Native byte loads, flag OR and PC advancement remain in complete Cmd_orword.
static void *replay_address(const u8 *p){u32 address=T2_READ_32(p);if(address==0x1001)return &gHitMarker;unexpected("unmapped replay RAM pointer");return NULL;}
#undef T2_READ_PTR
#define T2_READ_PTR(p) replay_address(p)
'''
meta_need=[];meta_seen=set()
def require_meta(n):
    if n in meta_seen or n not in defs:return
    meta_seen.add(n)
    for dep in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',defs[n].split(None,2)[2]):require_meta(dep)
    meta_need.append(defs[n])
for n in re.findall(r'\b[A-Z_][A-Z_0-9]*\b','\n'.join(extra)):require_meta(n)
base='\n'.join(meta_need)+'\n'+base+'\n'+'\n'.join(need)+'\n'+'\n'.join('static const u8 '+n+'[1]={0};' for n in new_scripts)+'\n'+addon+'\n'+'\n'.join(functions)+'\n'
main=r'''
static void emit_replay(const char *label,const char *stage){
 printf("{\"case\":\"%s\",\"stage\":\"%s\",\"attacker\":%u,\"target\":%u,\"effect_battler\":%u,\"script_battler\":%u,\"current\":%u,\"chosen\":%u,\"slot\":%u,\"caller_pp\":%u,\"interceptor_pp\":%u,\"bounce\":%u,\"snatch\":%u,\"pressure_ignore\":[%u,%u],\"marker\":%u,\"stack_size\":%u,\"atk_stages\":[%u,%u,%u,%u],\"target_calls\":%u,\"random_values\":[",label,stage,gBattlerAttacker,gBattlerTarget,gEffectBattler,gBattleScripting.battler,gCurrentMove,gChosenMove,gCurrMovePos,gBattleMons[0].pp[0],gBattleMons[1].pp[0],gProtectStructs[1].bounceMove,gProtectStructs[1].stealMove,gSpecialStatuses[0].ppNotAffectedByPressure,gSpecialStatuses[1].ppNotAffectedByPressure,gHitMarker,stack_storage.size,gBattleMons[0].statStages[STAT_ATK],gBattleMons[1].statStages[STAT_ATK],gBattleMons[2].statStages[STAT_ATK],gBattleMons[3].statStages[STAT_ATK],target_calls);
 for(unsigned i=0;i<random_count;i++)printf("%s%u",i?",":"",random_values[i]);
 printf("],\"rng_after\":%u,\"script\":\"%s\"}\n",gRngValue,gBattlescriptCurrInstr==BattleScript_MagicCoatBounce?"native-bounce":gBattlescriptCurrInstr==BattleScript_SnatchedMove?"native-snatch":gBattlescriptCurrInstr==fail_script?"fail":"advance-or-other");
}
static void marker_or(void){
 u32 address=0x1001,flags=HITMARKER_ATTACKSTRING_PRINTED|HITMARKER_NO_PPDEDUCT|HITMARKER_ALLOW_NO_PP;
 memcpy(selection_script+1,&address,4);memcpy(selection_script+5,&flags,4);gBattlescriptCurrInstr=selection_script;Cmd_orword();
}
int main(void){
 for(unsigned mode=0;mode<5;mode++){
  const bool8 snatch=(mode==2||mode==4);const char *label=snatch?"meta-swords-dance-snatch-pressure":"meta-thunder-wave-coat";
  if(mode==1)label="meta-thunder-wave-coat-return-follow-me";
  if(mode==3)label="meta-thunder-wave-coat-both-pressure";if(mode==4)label="meta-swords-dance-snatch-both-pressure";
  setup(MOVE_METRONOME,0);for(u8 b=0;b<4;b++)for(u8 st=0;st<8;st++)gBattleMons[b].statStages[st]=6;
  gBattleMons[0].moves[0]=MOVE_METRONOME;gBattleMons[0].moves[2]=MOVE_MEAN_LOOK;gBattleMons[0].pp[0]=10;
  gBattleMons[1].moves[0]=snatch?MOVE_SNATCH:MOVE_MAGIC_COAT;gBattleMons[1].pp[0]=gBattleMoves[gBattleMons[1].moves[0]].pp;gBattleMons[1].ability=ABILITY_PRESSURE;if(mode>=3)gBattleMons[0].ability=ABILITY_PRESSURE;
  // Prior fast setup action: admitted before its native script prefix, four
  // conscious battlers, original turn index0, no obedience/cancellation blocker.
  gBattlerAttacker=1;gBattlerTarget=0;gCurrentMove=gChosenMove=gBattleMons[1].moves[0];gCurrMovePos=gChosenMovePos=0;gCurrentTurnActionNumber=0;
  gBattleStruct->chosenMovePositions[1]=0;gBattleStruct->atkCancellerTracker=0;gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();
  gBattlescriptCurrInstr=selection_script;if(snatch)Cmd_trysetsnatch();else Cmd_trysetmagiccoat();
  gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();emit_replay(label,"setup-original-tryset-attackstring-pp");
  // Boundary between distinct queued actions. Reset only action-local fields
  // which the complete battle engine normally initializes; preserve native arm.
  gBattlerAttacker=0;gBattlerTarget=1;gActiveBattler=0;gCurrentMove=gChosenMove=MOVE_METRONOME;gCurrMovePos=gChosenMovePos=0;gCurrentTurnActionNumber=1;
  gBattleStruct->chosenMovePositions[0]=0;gBattleStruct->atkCancellerTracker=0;gHitMarker=HITMARKER_OBEYS;gBattleControllerExecFlags=0;
  gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;
  gRngValue=snatch?266:318;random_count=target_calls=0;emit_replay(label,"meta-prefix-no-pp");
  Cmd_metronome();emit_replay(label,"original-metronome-called-target");
  Cmd_attackcanceler();emit_replay(label,"original-called-canceller-handoff");
  // Native interception scripts in original command order. Visual/pause/text
  // commands are omitted and not claimed to execute. Stack/OR/target commands
  // execute complete literal bodies, not host-assigned handoff results.
  gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();
  emit_replay(label,"interceptor-script-original-caller-pp");
  if(snatch){gBattlescriptCurrInstr=selection_script;Cmd_snatchsetbattlers();marker_or();gBattlescriptCurrInstr=selection_script;Cmd_swapattackerwithtarget();}
  else{marker_or();if(mode==1){gSideTimers[0].followmeTimer=1;gSideTimers[0].followmeTarget=2;}selection_script[1]=BS_ATTACKER;selection_script[2]=VARIOUS_SET_MAGIC_COAT_TARGET;gBattlescriptCurrInstr=selection_script;Cmd_various();}
  gBattlescriptCurrInstr=selection_script;Cmd_return();emit_replay(label,"native-replay-target-return");
  Cmd_attackcanceler();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();emit_replay(label,"returned-called-prefix-no-second-pp");
  if(snatch){SET_STATCHANGER(STAT_ATK,2,FALSE);selection_script[1]=MOVE_EFFECT_AFFECTS_USER|STAT_CHANGE_ALLOW_PTR;gBattlescriptCurrInstr=selection_script;Cmd_statbuffchange();emit_replay(label,"native-snatched-statbuffchange");}
 }
 return 0;
}
'''
base+=main
(HERE/'replay_handoff.c').write_text(base)
provenance=dict(source_commit=PIN,base_sha256=sha(BASE.read_bytes()),compiled_additional_complete_functions=records,translation_unit_sha256=sha(base),metadata=[dict(name=n,sha256=sha((HERE/'source'/('metadata_'+n+'.c')).read_bytes())) for n in ['THUNDER_WAVE','MAGIC_COAT','SNATCH']],source_script_sha256=sha(script))
(HERE/'provenance.json').write_text(json.dumps(provenance,indent=2)+'\n')
