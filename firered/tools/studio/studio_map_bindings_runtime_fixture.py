"""Authored lifecycle bindings execute when entering, loading and resuming maps."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    a,b='Custom_HooksA','Custom_HooksB'
    operations=[op('map.create',m,template='PalletTown',width=8,height=8,fill=0x3001) for m in (a,b)]
    for tag,cmd,var,value in [('on_load','setvar','VAR_STUDIO_HOOK_LOAD','11'),('on_resume','addvar','VAR_STUDIO_HOOK_RESUME','1'),('on_transition','addvar','VAR_STUDIO_HOOK_ENTER','1'),('on_return_to_field','addvar','VAR_STUDIO_HOOK_RETURN','1')]:
        name='Studio_Hook_'+tag
        operations.extend([op('script.program',name,stmts={name:[[cmd,[var,value]],['end',[]]]}),op('map.bind-script',a,tag=tag,script=name)])
    operations.extend([op('record.patch','maps:'+a,path=['blocks',54],value=0x30a9),op('record.patch','maps:'+b,path=['blocks',18],value=0x30a9),op('warp.connect',a,destination=b,x=6,y=6,dest_x=2,dest_y=2)])
    return dict(operations=operations)

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn authored_map_hooks_follow_travel_and_reload(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_HooksA").unwrap();
  assert_eq!(game.vars.get("VAR_STUDIO_HOOK_LOAD"),11);
  let resume=game.vars.get("VAR_STUDIO_HOOK_RESUME");assert!(resume>=1);
  let entered=game.vars.get("VAR_STUDIO_HOOK_ENTER");
  crate::debug_proto::run_script(&mut game,"teleport 5,6\nhold RIGHT 16\nstep 120\n").unwrap();assert_eq!(game.map.name(),"Custom_HooksB");
  crate::debug_proto::run_script(&mut game,"teleport 3,2\nhold LEFT 16\nstep 120\n").unwrap();assert_eq!(game.map.name(),"Custom_HooksA");
  assert_eq!(game.vars.get("VAR_STUDIO_HOOK_ENTER"),entered+1);assert_eq!(game.vars.get("VAR_STUDIO_HOOK_RESUME"),resume+1);assert_eq!(game.vars.get("VAR_STUDIO_HOOK_LOAD"),11);
  assert!(game.run_map_script_now("Custom_HooksA","on_return_to_field"));assert_eq!(game.vars.get("VAR_STUDIO_HOOK_RETURN"),1);
  let path=output.join("hooks-save.json");game.save_to_file(&path).unwrap();let mut restored=FireRedGame::load_from_file(&path).unwrap();
  assert_eq!(restored.vars.get("VAR_STUDIO_HOOK_LOAD"),11);assert_eq!(restored.vars.get("VAR_STUDIO_HOOK_RETURN"),1);assert!(!restored.script_lock);
  crate::debug_proto::run_script(&mut restored,&format!("shot {}\n",output.join("hooks.png").display())).unwrap();
 }
}
'''
