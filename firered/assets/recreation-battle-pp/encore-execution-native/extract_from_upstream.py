#!/usr/bin/env python3
from pathlib import Path
import argparse,hashlib,json,re,subprocess
parser=argparse.ArgumentParser(description='Optional re-extraction from the pinned upstream checkout; normal reproduce.py does not need upstream.')
parser.add_argument('--upstream',type=Path,required=True)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args();REF=args.upstream.resolve();OUT=args.output.resolve()
HERE=Path(__file__).resolve().parent
if OUT==HERE or HERE in OUT.parents:
    raise ValueError('output must be outside the preserved fixture directory')
OUT.mkdir(parents=True,exist_ok=False);(OUT/'source').mkdir()
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
paths=['src/battle_main.c','src/battle_util.c','src/battle_script_commands.c','src/battle_anim_mons.c','src/random.c','src/data/battle_moves.h','include/battle.h','include/random.h','include/constants/moves.h','include/constants/battle.h','include/constants/pokemon.h','include/constants/battle_move_effects.h','include/constants/abilities.h','include/battle_util.h','include/constants/global.h','data/battle_scripts_1.s']
assert subprocess.run(['git','rev-parse','HEAD'],cwd=REF,text=True,capture_output=True,check=True).stdout.strip()==PIN
sources={p:(REF/p).read_text() for p in paths};used=[]
expected_sources=json.loads((HERE/'provenance.json').read_text())['source_sha256']
for name,raw in sources.items():
    if hashlib.sha256(raw.encode()).hexdigest()!=expected_sources[name]:
        raise ValueError('pinned upstream source content differs: '+name)
(OUT/'source'/'battle_scripts_1.s').write_text(sources['data/battle_scripts_1.s'])
def sha(s):return hashlib.sha256(s.encode() if isinstance(s,str)else s).hexdigest()
def function(path,name,compiled=True):
 raw=sources[path];m=re.search(r'(?m)^(?:static\s+)?(?:[A-Za-z_][\w]*\s+)+(?:\*\s*)?'+re.escape(name)+r'\s*\([^;]*?\)\s*\{',raw)
 assert m,(path,name);start=m.start();end=raw.index('{',start)+1;depth=1
 while depth:depth+=(raw[end]=='{')-(raw[end]=='}');end+=1
 body=raw[start:end]+'\n';(OUT/'source'/(name+'.c')).write_text(body)
 used.append({'path':path,'symbol':name,'start_line':raw.count('\n',0,start)+1,'end_line':raw.count('\n',0,end)+1,'sha256':sha(body),'compiled_in_oracle':compiled});return body
# Complete surrounding expiry/order functions are frozen as precise source
# evidence, not an invented host implementation of those engines.
for p,n in [('src/battle_util.c','DoBattlerEndTurnEffects'),('src/battle_main.c','GetWhoStrikesFirst'),('src/battle_main.c','SetActionsAndBattlersTurnOrder'),('src/battle_util.c','CheckMoveLimitations'),('src/battle_util.c','AreAllMovesUnusable'),('src/battle_script_commands.c','SetMoveEffect'),('src/battle_script_commands.c','Cmd_moveend')]:function(p,n,False)
raw=sources['include/battle.h'];a=raw.index('struct DisableStruct\n');b=raw.index('\n};',a)+3;disable=raw[a:b]
(OUT/'source'/'DisableStruct.h').write_text(disable+'\n')
# Preserve original constants verbatim; recursively include dependencies.
defs={}
for raw in sources.values():
 for line in raw.splitlines():
  m=re.match(r'#define\s+([A-Za-z_]\w*)\s+(.+)',line)
  if m and not m.group(2).endswith('\\'):defs[m[1]]=line
needed=set();macros=[]
def require(name):
 if name in needed:return
 needed.add(name)
 if name not in defs:raise ValueError('missing native constant '+name)
 line=defs[name];value=line.split(None,2)[2].split('//')[0]
 for dep in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',value):
  if dep!=name and dep in defs:require(dep)
 macros.append(line)
move_names=['MOVE_NONE','MOVE_TACKLE','MOVE_GROWL','MOVE_RECOVER','MOVE_SPLASH','MOVE_ENCORE','MOVE_STRUGGLE','MOVE_MIRROR_MOVE','MOVE_HYPER_BEAM','MOVE_SKULL_BASH','MOVE_THRASH','MOVE_THUNDERBOLT','MOVE_PROTECT','MOVE_METRONOME']
move_entries=[]
for name in move_names:
 m=re.search(r'    \['+name+r'\]\s*=\s*\{.*?\n    \},',sources['src/data/battle_moves.h'],re.S)
 assert m,name;entry=m[0];move_entries.append(entry)
 for token in re.findall(r'\b(?:MOVE_|EFFECT_|TYPE_|FLAG_)[A-Z_0-9]+\b',entry):require(token)
for name in ['MOVES_COUNT','HITMARKER_ATTACKSTRING_PRINTED','MAX_BATTLERS_COUNT','MAX_MON_MOVES','B_ACTION_FINISHED','B_ACTION_EXEC_SCRIPT','STATUS2_MULTIPLETURNS','STATUS2_RECHARGE','HITMARKER_NO_PPDEDUCT','NO_TARGET_OVERRIDE','B_SIDE_PLAYER','B_SIDE_OPPONENT','BIT_SIDE','BIT_FLANK','BATTLE_TYPE_DOUBLE','B_POSITION_PLAYER_LEFT','B_POSITION_PLAYER_RIGHT','B_POSITION_OPPONENT_LEFT','B_POSITION_OPPONENT_RIGHT','MOVE_TARGET_SELECTED','MOVE_TARGET_DEPENDS','MOVE_TARGET_BOTH','MOVE_TARGET_FOES_AND_ALLY','MOVE_TARGET_OPPONENTS_FIELD','MOVE_TARGET_RANDOM','MOVE_TARGET_USER_OR_SELECTED','MOVE_TARGET_USER','TYPE_ELECTRIC','ABILITY_LIGHTNING_ROD','ABILITYEFFECT_COUNT_OTHER_SIDE']:
 require(name)
macros += ['#define MISS_TYPE 6','#define TRUE 1','#define FALSE 0','#define GET_BATTLER_SIDE2(id) (gBattlerPositions[(id)] & BIT_SIDE)','#define GET_BATTLER_POSITION(id) (gBattlerPositions[(id)])','#define ISO_RANDOMIZE1(val) (1103515245u * (val) + 24691u)']
raw=sources['src/battle_script_commands.c'];a=raw.index('static const u16 sMovesForbiddenToCopy[]');b=raw.index('};',a)+2;forbidden=raw[a:b]
for token in re.findall(r'\b(?:MOVE_|MIMIC_|METRONOME_)[A-Z_0-9]+\b',forbidden):require(token)
# Input seeds are searched only to select a first-call Metronome outcome; all
# resulting moves/slots/targets/RNG values still come from literal C execution.
def seed_for(move):
 for seed in range(65536):
  if (((seed*1103515245+24691)&0xffffffff)>>16)&511==move-1:return seed
 raise ValueError(move)
hyper_seed=seed_for(63);skull_seed=seed_for(130)
header=r'''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;typedef u8 bool8;typedef u32 bool32;
'''+ '\n'.join(macros)+'\n'+disable+r'''
static struct DisableStruct gDisableStructs[4];
static struct {u16 moves[4];u8 pp[4];u32 status2;u16 hp;u8 ability;}gBattleMons[4];
static struct {u8 noValidMoves;}gProtectStructs[4];
static struct {u8 lightningRodRedirected;}gSpecialStatuses[4];
static struct {u8 absentBattlerFlags,atkCancellerTracker,chosenMovePositions[4],moveTarget[4];}h_battle,*gBattleStruct=&h_battle;
static struct {u8 dmgMultiplier;}gBattleScripting;
static struct {u16 lastUsedMovePlayer,lastUsedMoveOpponent;}gBattleResults;
static struct {u8 followmeTimer,followmeTarget;}gSideTimers[2];
static const struct {u8 effect,power,type,accuracy,pp,secondaryEffectChance,target;int8_t priority;u32 flags;}gBattleMoves[355]={
'''+ '\n'.join(move_entries)+r'''
};
static u8 gBattlerAttacker,gBattlerTarget,gActiveBattler,gBattlersCount,gCurrentTurnActionNumber,gCurrMovePos,gChosenMovePos,gCurrentActionFuncId;
static u8 gBattlerByTurnOrder[4],gBattlerPositions[4],gAbsentBattlerFlags,gBattleCommunication[32],gCritMultiplier,gMoveResultFlags,gMultiHitCounter;
static u16 gCalledMove,gCurrentMove,gChosenMove,gChosenMoveByBattler[4],gLockedMoves[4],gLastMoves[4];
static u32 gHitMarker,gBattleTypeFlags,gRngValue;
static const u32 gBitTable[4]={1,2,4,8};
static u8 scripts[256][1],selection_script[8],fail_script[1];
static const u8 *gBattleScriptsForMoveEffects[256],*gBattlescriptCurrInstr;
static unsigned random_count,target_calls,ability_records,random_count_before_action,target_calls_before_action;
static u32 rng_before_action;
static u16 random_values[64];
static u32 target_seed_before,target_seed_after;
static u8 target_from_get;
#define T1_READ_PTR(p) (fail_script)
static void RecordAbilityBattle(u8 battler,u8 ability){(void)battler;(void)ability;ability_records++;}
u8 GetBattlerSide(u8);u8 GetBattlerPosition(u8);u8 GetBattlerAtPosition(u8);u8 GetBattlerTurnOrderNum(u8);
'''
code=header+function('src/random.c','Random')
code+=r'''
static u16 TraceRandom(void){u16 value=Random();if(random_count>=64)abort();random_values[random_count++]=value;return value;}
#define Random TraceRandom
'''
for p,n in [('src/battle_anim_mons.c','GetBattlerSide'),('src/battle_anim_mons.c','GetBattlerPosition'),('src/battle_anim_mons.c','GetBattlerAtPosition'),('src/battle_script_commands.c','GetBattlerTurnOrderNum')]:code+=function(p,n)
# This narrow side-count leaf is copied verbatim from the original full ability
# handler case; all non-count ability cases are outside this oracle boundary.
code+=r'''
static u8 AbilityBattleEffects(u8 caseID,u8 battler,u8 ability,u8 special,u16 moveArg){
    u8 side,i,effect=0,gLastUsedAbility=0;(void)special;(void)moveArg;(void)gLastUsedAbility;
    if(caseID!=ABILITYEFFECT_COUNT_OTHER_SIDE)abort();
    side = GetBattlerSide(battler);
    for (i = 0; i < gBattlersCount; i++)
    {
        if (GetBattlerSide(i) != side && gBattleMons[i].ability == ability)
        {
            gLastUsedAbility = ability;
            effect++;
        }
    }
    return effect;
}
#define GetMoveTarget Original_GetMoveTarget
'''+function('src/battle_util.c','GetMoveTarget')+r'''
#undef GetMoveTarget
static u8 GetMoveTarget(u16 move,u8 target){target_calls++;target_seed_before=gRngValue;target_from_get=Original_GetMoveTarget(move,target);target_seed_after=gRngValue;return target_from_get;}
'''
code+=forbidden+'\n'
code+=function('src/battle_script_commands.c','Cmd_jumptocalledmove')
code+=function('src/battle_script_commands.c','Cmd_metronome')
code+=function('src/battle_script_commands.c','Cmd_trysetencore')
code+=function('src/battle_main.c','HandleAction_UseMove')
code+=r'''
static void run_action(void){rng_before_action=gRngValue;random_count_before_action=random_count;target_calls_before_action=target_calls;HandleAction_UseMove();}
static void reset(u8 count,u8 actor,u32 seed){
 memset(gDisableStructs,0,sizeof(gDisableStructs));memset(gBattleMons,0,sizeof(gBattleMons));memset(gProtectStructs,0,sizeof(gProtectStructs));memset(gSpecialStatuses,0,sizeof(gSpecialStatuses));memset(&h_battle,0,sizeof(h_battle));memset(gSideTimers,0,sizeof(gSideTimers));memset(&gBattleResults,0,sizeof(gBattleResults));memset(gChosenMoveByBattler,0,sizeof(gChosenMoveByBattler));memset(gLockedMoves,0,sizeof(gLockedMoves));memset(gLastMoves,0,sizeof(gLastMoves));
 gBattlersCount=count;gBattleTypeFlags=count==4?BATTLE_TYPE_DOUBLE:0;gRngValue=seed;random_count=target_calls=ability_records=random_count_before_action=target_calls_before_action=0;rng_before_action=0;target_seed_before=target_seed_after=target_from_get=0;gHitMarker=0;gAbsentBattlerFlags=0;gCurrentActionFuncId=255;gCurrentMove=gChosenMove=MOVE_NONE;gCurrMovePos=gChosenMovePos=255;gCurrentTurnActionNumber=actor;
 for(unsigned i=0;i<4;i++){gBattlerByTurnOrder[i]=gBattlerPositions[i]=i;gBattleMons[i].hp=100;for(unsigned j=0;j<4;j++)gBattleMons[i].pp[j]=10;}
 for(unsigned i=0;i<256;i++){scripts[i][0]=i;gBattleScriptsForMoveEffects[i]=scripts[i];}
 gBattlescriptCurrInstr=selection_script;gBattleMons[actor].moves[0]=MOVE_GROWL;gBattleMons[actor].moves[1]=MOVE_RECOVER;gBattleMons[actor].moves[2]=MOVE_SPLASH;gBattleMons[actor].moves[3]=MOVE_TACKLE;
 gBattleStruct->chosenMovePositions[actor]=2;gChosenMoveByBattler[actor]=MOVE_SPLASH;gBattleStruct->moveTarget[actor]=actor;gLastMoves[actor]=MOVE_RECOVER;
}
static int encore(u8 actor){gBattlerAttacker=actor^1;gBattlerTarget=actor;gBattlescriptCurrInstr=selection_script;Cmd_trysetencore();return gBattlescriptCurrInstr==selection_script+5;}
static void row(const char*name,u8 actor,int applied,u32 start){
 printf("{\"case\":\"%s\",\"actor\":%u,\"applied\":%s,\"current_move\":%u,\"chosen_move\":%u,\"curr_slot\":%u,\"chosen_slot\":%u,\"selection_move\":%u,\"selection_slot\":%u,\"stored_target\":%u,\"final_target\":%u,\"get_target_calls\":%u,\"action_target_calls\":%u,\"get_target_result\":%u,\"get_target_seed_before\":%u,\"get_target_seed_after\":%u,\"encore_move\":%u,\"encore_slot\":%u,\"encore_timer\":%u,\"timer_start\":%u,\"hit_marker\":%u,\"action\":%u,\"rng_before\":%u,\"rng_after\":%u,\"rng_state_before_action\":%u,\"rng_calls_before_action\":%u,\"rng_values\":[",name,actor,applied?"true":"false",gCurrentMove,gChosenMove,gCurrMovePos,gChosenMovePos,gChosenMoveByBattler[actor],gBattleStruct->chosenMovePositions[actor],gBattleStruct->moveTarget[actor],gBattlerTarget,target_calls,target_calls-target_calls_before_action,target_from_get,target_seed_before,target_seed_after,gDisableStructs[actor].encoredMove,gDisableStructs[actor].encoredMovePos,gDisableStructs[actor].encoreTimer,gDisableStructs[actor].encoreTimerStartValue,gHitMarker,gCurrentActionFuncId,start,gRngValue,rng_before_action,random_count_before_action);
 for(unsigned i=0;i<random_count;i++){printf("%s%u",i?",":"",random_values[i]);}printf("],\"pp\":[%u,%u,%u,%u],\"turn_order\":[%u,%u,%u,%u],\"lightning_rod\":[%u,%u,%u,%u],\"ability_records\":%u}\n",gBattleMons[actor].pp[0],gBattleMons[actor].pp[1],gBattleMons[actor].pp[2],gBattleMons[actor].pp[3],gBattlerByTurnOrder[0],gBattlerByTurnOrder[1],gBattlerByTurnOrder[2],gBattlerByTurnOrder[3],gSpecialStatuses[0].lightningRodRedirected,gSpecialStatuses[1].lightningRodRedirected,gSpecialStatuses[2].lightningRodRedirected,gSpecialStatuses[3].lightningRodRedirected,ability_records);
}
int main(void){
 u32 seed=0x12345678;int applied;u8 a=1;
 reset(2,a,seed);run_action();row("single-ordinary",a,0,seed);
 reset(2,a,seed);applied=encore(a);run_action();row("single-same-turn-recover",a,applied,seed);
 reset(2,a,seed);gLastMoves[a]=MOVE_GROWL;applied=encore(a);run_action();row("single-same-turn-growl",a,applied,seed);
 reset(2,a,seed);gLastMoves[a]=MOVE_TACKLE;applied=encore(a);run_action();row("single-same-turn-selected",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=MOVE_GROWL;gLastMoves[a]=MOVE_GROWL;applied=encore(a);run_action();row("single-duplicate-first-slot",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=MOVE_GROWL;gBattleMons[a].pp[0]=0;gLastMoves[a]=MOVE_GROWL;applied=encore(a);run_action();row("single-duplicate-first-zero-pp",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gBattleMons[a].moves[1]=MOVE_TACKLE;run_action();row("single-encore-slot-overwritten",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gBattleMons[a].moves[1]=MOVE_TACKLE;gBattleMons[a].moves[3]=MOVE_RECOVER;run_action();row("single-encore-moved-to-other-slot",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[2]=MOVE_TACKLE;run_action();row("single-pending-slot-overwritten",a,0,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_SKULL_BASH;applied=encore(a);gBattleMons[a].status2=STATUS2_MULTIPLETURNS;gLockedMoves[a]=MOVE_SKULL_BASH;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_SKULL_BASH;gBattleStruct->moveTarget[a]=0;run_action();row("single-natural-charge-priority",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_HYPER_BEAM;applied=encore(a);gBattleMons[a].status2=STATUS2_RECHARGE;gLockedMoves[a]=MOVE_HYPER_BEAM;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_HYPER_BEAM;gBattleStruct->moveTarget[a]=0;run_action();row("single-natural-recharge-priority",a,applied,seed);
 reset(2,a,seed);for(unsigned j=0;j<4;j++)gBattleMons[a].pp[j]=0;applied=encore(a);gProtectStructs[a].noValidMoves=1;run_action();row("single-all-pp-zero-struggle",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gProtectStructs[a].noValidMoves=1;gBattleMons[a].status2=STATUS2_MULTIPLETURNS;gLockedMoves[a]=MOVE_SKULL_BASH;run_action();row("structural-no-valid-wins-all",a,applied,seed);
 reset(2,a,seed);applied=encore(a);gDisableStructs[a].encoreTimer=0;run_action();row("structural-encore-id-not-timer-guard",a,applied,seed);
 reset(2,a,seed);gBattleMons[a].pp[1]=1;applied=encore(a);gBattleMons[a].pp[1]=0;run_action();row("single-encore-pp-depleted-before-execution",a,applied,seed);
 for(unsigned n=0;n<3;n++){reset(2,a,seed);gLastMoves[a]=n==0?MOVE_STRUGGLE:n==1?MOVE_ENCORE:MOVE_MIRROR_MOVE;applied=encore(a);run_action();row(n==0?"encore-excludes-struggle":n==1?"encore-excludes-encore":"encore-excludes-mirror-move",a,applied,seed);}
 reset(2,a,seed);gDisableStructs[a].encoredMove=MOVE_GROWL;gDisableStructs[a].encoredMovePos=0;gDisableStructs[a].encoreTimer=2;applied=encore(a);run_action();row("encore-already-present-fails-without-rng",a,applied,seed);
 a=0;
 for(unsigned s=1;s<=4;s++){char name[80];reset(4,a,s);gLastMoves[a]=MOVE_TACKLE;applied=encore(a);run_action();snprintf(name,sizeof(name),"double-selected-seed%u",s);row(name,a,applied,s);}
 for(unsigned s=1;s<=4;s++){char name[80];reset(4,a,s);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_THRASH;applied=encore(a);run_action();snprintf(name,sizeof(name),"double-random-two-stage-seed%u",s);row(name,a,applied,s);}
 reset(4,a,1);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_THRASH;gSideTimers[1].followmeTimer=1;gSideTimers[1].followmeTarget=3;applied=encore(a);run_action();row("double-random-follow-me-late-reroll",a,applied,1);
 reset(4,a,1);gBattleMons[a].moves[1]=gLastMoves[a]=MOVE_THUNDERBOLT;gBattleMons[3].ability=ABILITY_LIGHTNING_ROD;applied=encore(a);run_action();row("double-selected-lightning-rod",a,applied,1);
 reset(4,a,seed);gLastMoves[a]=MOVE_TACKLE;gSideTimers[1].followmeTimer=1;gSideTimers[1].followmeTarget=3;applied=encore(a);run_action();row("double-selected-follow-me-no-target-rng",a,applied,seed);
 reset(4,a,seed);gLastMoves[a]=MOVE_GROWL;gAbsentBattlerFlags=gBattleStruct->absentBattlerFlags=2;applied=encore(a);run_action();row("double-both-left-absent",a,applied,seed);
 reset(4,a,seed);gLastMoves[a]=MOVE_TACKLE;gAbsentBattlerFlags=gBattleStruct->absentBattlerFlags=2;applied=encore(a);run_action();row("double-selected-left-absent",a,applied,seed);
 reset(2,1,HYPER_SEED);a=1;gBattleMons[a].moves[1]=MOVE_METRONOME;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_METRONOME;run_action();Cmd_metronome();row("metronome-calls-hyper-beam-identity",a,0,HYPER_SEED);
 // Intermediate state is supplied at the source-proven SetMoveEffect/MoveEnd
 // boundary, not a claim that this host oracle runs the full damage/script VM.
 gLastMoves[a]=gChosenMove;gBattleMons[a].status2|=STATUS2_RECHARGE;gDisableStructs[a].rechargeTimer=2;gLockedMoves[a]=gCurrentMove;applied=encore(a);run_action();row("source-derived-metronome-encore-vs-hyper-lock",a,applied,HYPER_SEED);
 reset(2,1,SKULL_SEED);a=1;gBattleMons[a].moves[1]=MOVE_METRONOME;gBattleStruct->chosenMovePositions[a]=1;gChosenMoveByBattler[a]=MOVE_METRONOME;run_action();Cmd_metronome();row("metronome-calls-skull-bash-identity",a,0,SKULL_SEED);
 gLastMoves[a]=gChosenMove;gBattleMons[a].status2|=STATUS2_MULTIPLETURNS;gLockedMoves[a]=gCurrentMove;applied=encore(a);run_action();row("source-derived-metronome-encore-vs-skull-lock",a,applied,SKULL_SEED);
 reset(2,1,seed);a=1;gCurrentMove=gChosenMove=MOVE_METRONOME;gCalledMove=MOVE_HYPER_BEAM;selection_script[1]=1;Cmd_jumptocalledmove();row("jump-called-true-keeps-chosen",a,0,seed);
 reset(2,1,seed);a=1;gCurrentMove=gChosenMove=MOVE_METRONOME;gCalledMove=MOVE_HYPER_BEAM;selection_script[1]=0;Cmd_jumptocalledmove();row("jump-called-false-rewrites-chosen",a,0,seed);
 return 0;
}
'''
code=code.replace('HYPER_SEED',str(hyper_seed)).replace('SKULL_SEED',str(skull_seed))
(OUT/'oracle.c').write_text(code)
subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra',str(OUT/'oracle.c'),'-o',str(OUT/'oracle')],check=True)
result=subprocess.run([str(OUT/'oracle')],capture_output=True,check=True).stdout
rows=[json.loads(line) for line in result.decode().splitlines()]
(OUT/'trace.jsonl').write_bytes(result)
provenance={'source_commit':PIN,'source_sha256':{p:sha(r)for p,r in sources.items()},'functions':used,'struct_disable_source_sha256':sha(disable),'oracle_sha256':sha(code),'trace_sha256':sha(result),'cases':len(rows),'scope':'Complete literal original HandleAction_UseMove, GetMoveTarget, Cmd_trysetencore, Cmd_metronome, Cmd_jumptocalledmove, position/turn-order leaves and Random. Host globals are field-compatible semantic adapters, not GBA byte layout. Real LCG calls are logged; remaining attack scripts/PP/accuracy/damage/controller work is not executed. Ability count branch is frozen from original case16; other ability engine effects are outside scope. Full expiry/order functions are frozen source evidence, not compiled or modeled expectations. Structural-prefixed cases intentionally test branch precedence on controlled struct combinations, without claiming a retail gameplay route. Source-derived Metronome lock cases execute original called-move selection and original next action entry, but the intermediate SetMoveEffect/MoveEnd state is supplied from frozen complete source evidence; it is not a full prior-turn damage/accuracy/PP/controller execution or its complete RNG stream.'}
(OUT/'provenance.json').write_text(json.dumps(provenance,indent=2)+'\n')
print(json.dumps({'cases':len(rows),'oracle_sha256':sha(code),'trace_sha256':sha(result)},indent=2))
