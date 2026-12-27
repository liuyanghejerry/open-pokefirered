"""Execute the known acceptance scenario produced by the real Codex batch check."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn text(game:&FireRedGame)->String {
  game.dialogue.as_ref().unwrap_or_else(|| panic!("authored dialogue missing: {}",serde_json::to_string(&game.debug_state()).unwrap())).pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ")
 }
 fn close(game:&mut FireRedGame) {
  crate::debug_proto::run_script(game,"tap A\nstep 40\n").unwrap();
  assert!(game.dialogue.is_none());assert!(game.script_run.is_none());assert!(!game.script_lock);
 }
 #[test] fn actual_ai_proposal_executes_in_game() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_AI_Courtyard").unwrap();
  assert_eq!(game.npcs.iter().filter(|n|n.script=="Custom_AI_Welcome").count(),1);
  crate::debug_proto::run_script(&mut game,"teleport 2,4\ntap RIGHT\ntap A\nstep 160\n").unwrap();
  assert_eq!(text(&game),"Welcome to our village.");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("npc.png").display())).unwrap();
  close(&mut game);
  crate::debug_proto::run_script(&mut game,"tap LEFT\nteleport 6,4\ntap RIGHT\ntap A\nstep 160\n").unwrap();
  assert_eq!(text(&game),"Welcome to our village.");close(&mut game);
  crate::debug_proto::run_script(&mut game,"teleport 7,7\nhold RIGHT 16\nstep 30\n").unwrap();
  assert!(game.dialogue.is_none());
  game.vars.set("VAR_STUDIO_AI_EVENT",1);
  crate::debug_proto::run_script(&mut game,"teleport 7,7\nhold RIGHT 16\nstep 160\n").unwrap();
  assert_eq!(text(&game),"Welcome to our village.");close(&mut game);
  crate::debug_proto::run_script(&mut game,"teleport 7,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_AI_House");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("house.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 3,2\nhold LEFT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_AI_Courtyard");assert!(!game.script_lock);
  std::fs::write(output.join("returned.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
 }
}
'''
