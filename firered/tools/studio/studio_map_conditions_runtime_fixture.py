"""Ordered per-frame and warp-entry conditions run in the actual engine."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    a,b='Custom_ConditionsA','Custom_ConditionsB'
    scripts={'Studio_FrameFirst':[['addvar',['VAR_STUDIO_FRAME_COUNT','1']],['setvar',['VAR_STUDIO_FRAME','1']],['end',[]]],'Studio_FrameWrong':[['setvar',['VAR_STUDIO_FRAME_COUNT','99']],['end',[]]],'Studio_WarpFirst':[['addvar',['VAR_STUDIO_WARP_COUNT','1']],['end',[]]],'Studio_WarpWrong':[['setvar',['VAR_STUDIO_WARP_COUNT','99']],['end',[]]]}
    operations=[op('map.create',m,template='PalletTown',width=8,height=8,fill=0x3001) for m in (a,b)]
    operations.extend(op('script.program',name,stmts={name:rows}) for name,rows in scripts.items())
    operations.extend([op('map.set-conditions',a,tag='on_frame',rows=[dict(var='VAR_STUDIO_FRAME',value='0',script=s) for s in ('Studio_FrameFirst','Studio_FrameWrong')]),op('map.set-conditions',a,tag='on_warp_into_map',rows=[dict(var='1',value='1',script=s) for s in ('Studio_WarpFirst','Studio_WarpWrong')]),op('record.patch','maps:'+a,path=['blocks',54],value=0x30a9),op('record.patch','maps:'+b,path=['blocks',18],value=0x30a9),op('warp.connect',a,destination=b,x=6,y=6,dest_x=2,dest_y=2)])
    return dict(operations=operations)
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn ordered_conditions_trigger_once_and_survive_reload(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_ConditionsA").unwrap();assert_eq!(game.vars.get("VAR_STUDIO_WARP_COUNT"),1);
  crate::debug_proto::run_script(&mut game,"step 160\n").unwrap();assert_eq!(game.vars.get("VAR_STUDIO_FRAME_COUNT"),1);assert_eq!(game.vars.get("VAR_STUDIO_FRAME"),1);assert_eq!(game.vars.get("VAR_STUDIO_WARP_COUNT"),1);
  crate::debug_proto::run_script(&mut game,"teleport 5,6\nhold RIGHT 16\nstep 120\n").unwrap();assert_eq!(game.map.name(),"Custom_ConditionsB");
  crate::debug_proto::run_script(&mut game,"teleport 3,2\nhold LEFT 16\nstep 120\n").unwrap();assert_eq!(game.map.name(),"Custom_ConditionsA");assert_eq!(game.vars.get("VAR_STUDIO_WARP_COUNT"),2);assert_eq!(game.vars.get("VAR_STUDIO_FRAME_COUNT"),1);
  let path=output.join("conditions-save.json");game.save_to_file(&path).unwrap();let mut restored=FireRedGame::load_from_file(&path).unwrap();
  assert_eq!(restored.vars.get("VAR_STUDIO_FRAME"),1);crate::debug_proto::run_script(&mut restored,"step 160\n").unwrap();assert_eq!(restored.vars.get("VAR_STUDIO_FRAME_COUNT"),1);assert!(!restored.script_lock);
  crate::debug_proto::run_script(&mut restored,&format!("shot {}\n",output.join("conditions.png").display())).unwrap();
 }
}
'''
