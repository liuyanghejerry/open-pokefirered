from pathlib import Path
import re,json,hashlib,subprocess,argparse
PACKAGE=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description='Optional source re-extraction from pinned original checkout')
parser.add_argument('--upstream',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
a=parser.parse_args();REF=a.upstream.resolve();HERE=a.output.resolve()
if HERE==PACKAGE or PACKAGE in HERE.parents:raise ValueError('use fresh external output')
HERE.mkdir(parents=True,exist_ok=False);(HERE/'source').mkdir()
BASE=PACKAGE/'upstream-command-prefix-seed.c'
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14';assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=REF,text=True).strip()==PIN
sha=lambda x:hashlib.sha256(x.encode() if isinstance(x,str) else x).hexdigest()
records=[]
def function(path,name):
 raw=(REF/path).read_text();m=re.search(r'(?m)^(?:static\s+)?(?:[A-Za-z_]\w*\s+)+(?:\*\s*)?'+re.escape(name)+r'\s*\([^;]*?\)\s*\{',raw);assert m,(path,name)
 a=m.start();i=raw.index('{',a)+1;d=1
 while d:d+=(raw[i]=='{')-(raw[i]=='}');i+=1
 body=raw[a:i]+'\n';(HERE/'source'/(name+'.c')).write_text(body);records.append(dict(path=path,symbol=name,start_line=raw.count('\n',0,a)+1,end_line=raw.count('\n',0,i)+1,sha256=sha(body)));return body
switch=function('src/battle_main.c','SwitchInClearSetData');sanitize=function('src/item.c','SanitizeItemId');held=function('src/item.c','ItemId_GetHoldEffect')
base=BASE.read_text();base=base[:base.index('int main(void)')]
base=base.replace('absentBattlerFlags,atkCancellerTracker,','wrappedBy[4],absentBattlerFlags,atkCancellerTracker,')
base=base.replace('static struct {typeof(stack_storage)*battleScriptsStack;}resources_storage={&stack_storage}', 'static struct {u8 flags[4];}native_flags;\nstatic struct {typeof(stack_storage)*battleScriptsStack;typeof(native_flags)*flags;}resources_storage={&stack_storage,&native_flags}')
base=base.replace('static u8 ItemId_GetHoldEffect(u16 item){if(item!=ITEM_NONE)unexpected("held item lookup outside ITEM_NONE");return HOLD_EFFECT_NONE;}', 'u8 ItemId_GetHoldEffect(u16 itemId);')
raw=(REF/'src/data/battle_moves.h').read_text();metas=[]
for name in ['BATON_PASS','ROAR']:
 m=re.search(r'    \[MOVE_'+name+r'\]\s*=\s*\{.*?\n    \},',raw,re.S);assert m,name;metas.append(m[0]);(HERE/'source'/('metadata_'+name+'.c')).write_text(m[0]+'\n')
a=base.index('static const struct {u8 effect');b=base.index('\n};',a);base=base[:b]+'\n'+'\n'.join(metas)+base[b:]
items=json.loads((REF/'src/data/items.json').read_text())
# Native JSON is a list inside the items root, not a guessed item model.
if isinstance(items,dict):items=items['items']
choice=next(r for r in items if r.get('itemId')=='ITEM_CHOICE_BAND');(HERE/'source/ITEM_CHOICE_BAND.json').write_text(json.dumps(choice,indent=2)+'\n')
itemmeta='static const struct {u8 holdEffect;}gItems[ITEMS_COUNT]={[ITEM_CHOICE_BAND]={.holdEffect='+choice['holdEffect']+'}};\n'
defs={}
for p in list(sorted((REF/'include').rglob('*.h')))+[REF/'src/battle_script_commands.c',REF/'src/battle_util.c']:
 for m in re.finditer(r'(?m)^#define[ \t]+([A-Za-z_]\w*)(?:[^\n]*\\\n)*[^\n]*',p.read_text()):defs[m[1]]=m[0]
seen=set();need=[]
def require(n):
 if n in seen or n not in defs:return
 seen.add(n)
 for d in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',defs[n].split(None,2)[2]):require(d)
 need.append(defs[n])
for n in re.findall(r'\b[A-Z_][A-Z_0-9]*\b','\n'.join(metas+[switch,sanitize,held,itemmeta])):require(n)
base='\n'.join(need)+'\n'+base+'\nstatic u8 gActionSelectionCursor[4];\n'+itemmeta+sanitize+'\n'+held+'\n'+switch+'\n'
main=r'''
static void emit_history(const char *name,const char *stage){
 printf("{\"case\":\"%s\",\"stage\":\"%s\",\"attacker\":%u,\"active\":%u,\"target\":%u,\"current\":%u,\"chosen\":%u,\"result_flags\":%u,\"hit_marker\":%u,\"printed\":[%u,%u],\"last\":[%u,%u],\"resulting\":[%u,%u],\"choice\":[%u,%u],\"item\":[%u,%u],\"book0\":[%u,%u,%u,%u],\"book1\":[%u,%u,%u,%u],\"random_values\":[",name,stage,gBattlerAttacker,gActiveBattler,gBattlerTarget,gCurrentMove,gChosenMove,gMoveResultFlags,gHitMarker,gLastPrintedMoves[0],gLastPrintedMoves[1],gLastMoves[0],gLastMoves[1],gLastResultingMoves[0],gLastResultingMoves[1],gBattleStruct->choicedMove[0],gBattleStruct->choicedMove[1],gBattleMons[0].item,gBattleMons[1].item,gBattleMons[0].moves[0],gBattleMons[0].moves[1],gBattleMons[0].moves[2],gBattleMons[0].moves[3],gBattleMons[1].moves[0],gBattleMons[1].moves[1],gBattleMons[1].moves[2],gBattleMons[1].moves[3]);
 for(unsigned i=0;i<random_count;i++)printf("%s%u",i?",":"",random_values[i]);printf("],\"rng_after\":%u,\"printed_all\":[%u,%u,%u,%u],\"last_all\":[%u,%u,%u,%u],\"resulting_all\":[%u,%u,%u,%u]}\n",gRngValue,gLastPrintedMoves[0],gLastPrintedMoves[1],gLastPrintedMoves[2],gLastPrintedMoves[3],gLastMoves[0],gLastMoves[1],gLastMoves[2],gLastMoves[3],gLastResultingMoves[0],gLastResultingMoves[1],gLastResultingMoves[2],gLastResultingMoves[3]);
}
static void one_moveend(u8 state){gBattleScripting.moveendState=state;selection_script[1]=1;selection_script[2]=0;gBattlescriptCurrInstr=selection_script;Cmd_moveend();}
int main(void){
 const char *names[]={"ordinary-baton-success","ordinary-baton-failure","meta-baton-success-incoming-no-band-no-meta","meta-baton-failure","meta-baton-success-incoming-band-and-meta","meta-baton-success-incoming-band-no-meta","meta-roar-success","ordinary-roar-success"};
 // ROAR seed is discovered by the real original C chooser, not a restated LCG.
 u32 roarSeed=0;
 for(u32 seed=1;seed<10000;seed++){setup(MOVE_METRONOME,0);gRngValue=seed;random_count=0;Cmd_metronome();if(gCurrentMove==MOVE_ROAR){roarSeed=seed;break;}}
 if(!roarSeed)abort();
 for(unsigned mode=0;mode<8;mode++){
  bool8 meta=mode>=2&&mode<=6;bool8 roar=mode>=6;bool8 success=mode!=1&&mode!=3;
  u16 selected=meta?MOVE_METRONOME:roar?MOVE_ROAR:MOVE_BATON_PASS;
  setup(selected,0);gCurrentMove=gChosenMove=selected;gCurrMovePos=gChosenMovePos=0;gBattlerTarget=roar?1:0;
  gBattleMons[0].moves[0]=selected;gBattleMons[0].moves[2]=MOVE_SPLASH;gBattleMons[0].item=ITEM_CHOICE_BAND;
  gLastPrintedMoves[0]=gLastMoves[0]=gLastResultingMoves[0]=MOVE_GROWL;
  for(u8 b=1;b<4;b++)gLastPrintedMoves[b]=gLastMoves[b]=gLastResultingMoves[b]=MOVE_RECOVER;
  gHitMarker=HITMARKER_OBEYS;gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();Cmd_attackstring();gBattleControllerExecFlags=0;
  if(meta){gRngValue=roar?roarSeed:233;random_count=0;Cmd_metronome();gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();Cmd_attackstring();gBattleControllerExecFlags=0;}
  original_pp();
  emit_history(names[mode],"admitted-called-switch-stage-before-native-clear");
  if(success){
   // Party/controller transfer is outside this witness. At the actual entry
   // of SwitchInClearSetData gBattleMons already holds incoming semantic data.
   u8 switched=roar?gBattlerTarget:0;gActiveBattler=switched;
   for(u8 i=0;i<4;i++)gBattleMons[switched].moves[i]=MOVE_GROWL;
   gBattleMons[switched].item=(mode==4||mode==5)?ITEM_CHOICE_BAND:ITEM_NONE;
   if(mode==4)gBattleMons[switched].moves[0]=MOVE_METRONOME;
   SwitchInClearSetData();
  }else gMoveResultFlags=MOVE_RESULT_FAILED;
  emit_history(names[mode],success?"after-complete-native-switch-clear":"failed-no-switch-clear");
  one_moveend(MOVEEND_CHOICE_MOVE);emit_history(names[mode],"native-moveend-choice-single-phase");
  one_moveend(MOVEEND_UPDATE_LAST_MOVES);emit_history(names[mode],"native-moveend-last-single-phase");
 }
 return 0;
}
'''
base+=main;(HERE/'baton_history.c').write_text(base)
(HERE/'provenance.json').write_text(json.dumps(dict(source_commit=PIN,base_sha256=sha(BASE.read_bytes()),complete_added_functions=records,source_sha256=sha(base)),indent=2)+'\n')
