"""Delete an authored warp, redirect inbound links, then walk through them."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    operations=[op('map.create',name,template='PalletTown',width=12,height=10,fill=0x3001) for name in ('Custom_DeleteGateA','Custom_DeleteGateB')]
    for x in (2,5,8):
        for name in ('Custom_DeleteGateA','Custom_DeleteGateB'):operations.append(op('record.patch','maps:'+name,path=['blocks',24+x],value=0x30a9))
        operations.append(op('warp.connect','Custom_DeleteGateA',destination='Custom_DeleteGateB',x=x,y=2,dest_x=x,dest_y=2))
    return dict(operations=operations)

def revision_plan(op):
    return dict(operations=[op('warp.remove','Custom_DeleteGateA',index=1,replacement=2)])

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn removed_warp_redirects_and_reindexes_real_travel(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_DeleteGateB").unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 4,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_DeleteGateA");assert_eq!(game.actor.tile().0,8,"replacement is former warp 2, now warp 1");
  crate::debug_proto::run_script(&mut game,"teleport 4,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_DeleteGateA","removed warp tile no longer transfers");
  crate::debug_proto::run_script(&mut game,"teleport 7,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_DeleteGateB");assert_eq!(game.actor.tile().0,8);
  crate::debug_proto::run_script(&mut game,"teleport 7,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_DeleteGateA");assert_eq!(game.actor.tile().0,8,"later incoming warp was reindexed too");
  assert!(!game.script_lock);
  let save=output.join("warp-save.json");game.save_to_file(&save).unwrap();let mut loaded=FireRedGame::load_from_file(&save).unwrap();
  crate::debug_proto::run_script(&mut loaded,"teleport 1,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(loaded.map.name(),"Custom_DeleteGateB");assert_eq!(loaded.actor.tile().0,2,"earlier warp remains unchanged after reload");
  crate::debug_proto::run_script(&mut loaded,&format!("shot {}\n",output.join("returned.png").display())).unwrap();
 }
}
'''
