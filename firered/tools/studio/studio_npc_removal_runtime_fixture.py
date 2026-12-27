"""Actual content-tool deletion and replacement, then real engine validation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from studio_npc_identity_runtime_fixture import plan

def revision_plan(op):
    return dict(operations=[op('npc.remove','Custom_Identity',local_id='LOCALID_IDENTITY_FIRST'),
        op('npc.remove','Custom_Identity',local_id='LOCALID_IDENTITY_THIRD'),
        op('npc.create','Custom_Identity',local_id='LOCALID_IDENTITY_REPLACEMENT',graphics_id='OBJ_EVENT_GFX_BOY',x=2,y=4,script='Identity_Script')])

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn check(game:&mut FireRedGame){
  assert_eq!(game.npcs.iter().map(|n|n.local_id_num).collect::<Vec<_>>(),vec![2,4]);
  assert_eq!(game.scene_object("LOCALID_IDENTITY_FIRST"),None);
  assert_eq!(game.scene_object("LOCALID_IDENTITY_THIRD"),None);
  assert_eq!(game.scene_object("1"),None);assert_eq!(game.scene_object("3"),None);
  assert_eq!(game.scene_object("LOCALID_IDENTITY_SECOND"),Some(0));
  assert_eq!(game.scene_object("LOCALID_IDENTITY_REPLACEMENT"),Some(1));
  assert_eq!(game.token_value("LOCALID_IDENTITY_SECOND"),2);
  game.vars.set("VAR_TEMP_4",2);
  assert!(matches!(game.script_object_arg("VAR_TEMP_4",None),ScriptObject::Npc(0)));
 }
 fn talk(game:&mut FireRedGame,x:i32){
  crate::debug_proto::run_script(game,&format!("tap DOWN\nteleport {x},5\ntap UP\ntap A\nstep 160\n")).unwrap();
  assert!(game.dialogue.is_some(),"remaining/replacement NPC talks");
  crate::debug_proto::run_script(game,"tap A\nstep 40\n").unwrap();assert!(!game.script_lock);
 }
 #[test] fn saved_deletion_keeps_survivor_and_retires_missing_ids(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_Identity").unwrap();check(&mut game);talk(&mut game,5);talk(&mut game,2);
  let save=output.join("removal-save.json");game.save_to_file(&save).unwrap();
  let mut restored=FireRedGame::load_from_file(&save).unwrap();check(&mut restored);talk(&mut restored,5);
  crate::debug_proto::run_script(&mut restored,&format!("shot {}\n",output.join("remaining.png").display())).unwrap();
 }
}
'''
