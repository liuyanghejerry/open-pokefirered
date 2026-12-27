"""Map lifecycle scene: load dialogue, resume state, then warp-entry conditions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
MAP='Custom_Lifecycle'
def plan():
 def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 return dict(operations=[
  op('map.create',MAP,template='PalletTown',width=12,height=10,fill=12289),
  op('text.create','Studio_Lifecycle_Text',value='Welcome to the workshop.$'),
  op('script.program','map-scripts:Studio_Lifecycle_Load',stmts={'Studio_Lifecycle_Load':[['addvar',['VAR_STUDIO_LOAD_COUNT','1']],['msgbox',['Studio_Lifecycle_Text','MSGBOX_DEFAULT']],['end',[]]]}),
  op('script.program','map-scripts:Studio_Lifecycle_Resume',stmts={'Studio_Lifecycle_Resume':[['copyvar',['VAR_STUDIO_RESUME_ORDER','VAR_STUDIO_LOAD_COUNT']],['addvar',['VAR_STUDIO_RESUME_COUNT','1']],['setvar',['VAR_STUDIO_WARP_READY','1']],['end',[]]]}),
  op('script.program','Studio_Lifecycle_Warp',stmts={'Studio_Lifecycle_Warp':[['copyvar',['VAR_STUDIO_WARP_ORDER','VAR_STUDIO_RESUME_COUNT']],['addvar',['VAR_STUDIO_WARP_COUNT','1']],['end',[]]]}),
  op('map.bind-script',MAP,tag='on_load',script='Studio_Lifecycle_Load'),
  op('map.bind-script',MAP,tag='on_resume',script='Studio_Lifecycle_Resume'),
  op('map.set-conditions',MAP,tag='on_warp_into_map',rows=[dict(var='VAR_STUDIO_WARP_READY',value='1',script='Studio_Lifecycle_Warp')])])
TEST=r'''
#[cfg(test)]mod studio_lifecycle_runtime {
 use super::*;
 fn run(g:&mut FireRedGame,s:&str){crate::debug_proto::run_script(g,s).unwrap();}
 fn finish(g:&mut FireRedGame){for _ in 0..150 {run(g,"tap A\nstep 10\n");if g.var_value("VAR_STUDIO_WARP_COUNT")>0&&g.script_run.is_none(){break;}}}
 fn check(g:&FireRedGame,n:u16){
  assert_eq!(g.var_value("VAR_STUDIO_LOAD_COUNT"),n);
  assert_eq!(g.var_value("VAR_STUDIO_RESUME_COUNT"),n,"on_resume must wait for load dialogue instead of disappearing");
  assert_eq!(g.var_value("VAR_STUDIO_WARP_COUNT"),n,"warp-entry condition must run after resume sets its variable");
  assert_eq!(g.var_value("VAR_STUDIO_RESUME_ORDER"),n);assert_eq!(g.var_value("VAR_STUDIO_WARP_ORDER"),n);
 }
 #[test]fn fresh_entry_defers_later_hooks_until_load_dialogue_finishes(){
  let mut g=FireRedGame::new("Custom_Lifecycle").unwrap();assert!(g.dialogue.is_some());
  assert_eq!(g.var_value("VAR_STUDIO_RESUME_COUNT"),0);finish(&mut g);check(&g,1);
  run(&mut g,"step 60\n");check(&g,1);
 }
 #[test]fn entering_from_another_map_preserves_the_entire_sequence(){
  let mut g=FireRedGame::new("PalletTown").unwrap();g.enter_map("Custom_Lifecycle",5,6);assert!(g.dialogue.is_some());finish(&mut g);check(&g,1);
 }
 #[test]fn leaving_during_a_load_discards_stale_entry_hooks(){
  let mut g=FireRedGame::new("Custom_Lifecycle").unwrap();g.enter_map("PalletTown",5,6);finish(&mut g);
  assert_eq!(g.map.name(),"PalletTown");assert_eq!(g.var_value("VAR_STUDIO_RESUME_COUNT"),0);assert_eq!(g.var_value("VAR_STUDIO_WARP_COUNT"),0);
 }
}
'''
