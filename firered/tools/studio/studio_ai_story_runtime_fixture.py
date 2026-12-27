"""Execute the actual assistant proposal without rewriting its operations."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn talk(game:&mut FireRedGame,x:i32)->String {
  crate::debug_proto::run_script(game,&format!("tap DOWN\nteleport {x},5\ntap UP\ntap A\nstep 160\n")).unwrap();
  game.dialogue.as_ref().expect("NPC dialogue").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ")
 }
 fn close(game:&mut FireRedGame){
  crate::debug_proto::run_script(game,"tap A\nstep 40\n").unwrap();assert!(game.dialogue.is_none());assert!(!game.script_lock);
 }
 #[test] fn actual_ai_story_runs_across_npcs_and_reload(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for (name,answer,expected) in [("yes","tap A","Thank you!"),("no","tap DOWN\ntap A","Maybe next time."),("cancel","tap B","Maybe next time.")] {
   let mut game=FireRedGame::new("Custom_AI_Story").unwrap();
   assert_eq!(talk(&mut game,7),"Maybe next time.");close(&mut game);
   assert_eq!(talk(&mut game,3),"Will you help?");
   crate::debug_proto::run_script(&mut game,&format!("{answer}\nstep 160\n")).unwrap();
   let response=game.dialogue.as_ref().unwrap().pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");assert_eq!(response,expected);close(&mut game);
   assert_eq!(game.vars.get("VAR_AI_STORY"),if name=="yes" {7} else {2});assert_eq!(game.has_flag("FLAG_AI_STORY"),name=="yes");
   let save=output.join(format!("{name}-save.json"));game.save_to_file(&save).unwrap();let mut restored=FireRedGame::load_from_file(&save).unwrap();
   assert_eq!(talk(&mut restored,7),expected);
   crate::debug_proto::run_script(&mut restored,&format!("shot {}\n",output.join(format!("{name}-response.png")).display())).unwrap();close(&mut restored);
   let before=restored.actor.tile();crate::debug_proto::run_script(&mut restored,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(restored.actor.tile(),before);
  }
 }
}
'''
