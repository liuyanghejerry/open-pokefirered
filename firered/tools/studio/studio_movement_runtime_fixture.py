"""Created movement sequences execute through an authored NPC interaction."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    name='Custom_MovementRoom';label='Studio_Movement_Welcome';script='Studio_Movement_Script'
    return dict(operations=[op('map.create',name,template='PalletTown',width=12,height=10,fill=0x3001),
        op('movement.replace','common/'+label,steps=['walk_left','step_end']),
        op('movement.replace',name+'/'+label,steps=['walk_right','walk_right','walk_up','face_down','step_end']),
        op('text.create','Studio_Movement_Text',value='My new route works.$'),
        op('script.program',script,stmts={script:[['lock',[]],['applymovement',['LOCALID_WALKER',label]],['waitmovement',['LOCALID_WALKER']],['msgbox',['Studio_Movement_Text','MSGBOX_DEFAULT']],['release',[]],['end',[]]]}),
        op('npc.create',name,local_id='LOCALID_WALKER',graphics_id='OBJ_EVENT_GFX_BOY',x=4,y=4,script=script)])
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn authored_movement_executes_and_waits(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_MovementRoom").unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 4,5\ntap UP\ntap A\nstep 140\n").unwrap();
  let npc=game.npcs.iter().find(|n|n.script=="Studio_Movement_Script").unwrap();
  assert_eq!(npc.tile(),(6,3),"map-specific movement overrides global sequence");
  let text=game.dialogue.as_ref().expect("movement completed before message").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
  assert_eq!(text,"My new route works.");assert!(game.script_lock);
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("movement-dialogue.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"tap A\nstep 40\n").unwrap();
  assert!(game.script_run.is_none());assert!(!game.script_lock);
  let before=game.actor.tile();crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(game.actor.tile(),before);
  std::fs::write(output.join("after.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
 }
}
'''
