"""Saved UI workspace compiles into the same NPC, warps and boundary topology."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)]mod studio_workspace_runtime {
 use super::*;
 fn run(g:&mut FireRedGame,s:&str){crate::debug_proto::run_script(g,s).unwrap();}
 fn out()->std::path::PathBuf{std::env::var("STUDIO_RUNTIME_OUT").unwrap().into()}
 #[test]fn saved_workspace_uses_refined_npc_and_saved_reward_state(){
  let mut g=FireRedGame::new("Custom_AI_Money").unwrap();g.money=5000;run(&mut g,"teleport 6,5\ntap UP\ntap A\nstep 160\n");assert!(g.dialogue.as_ref().unwrap().text().contains("Entry approved"));assert_eq!(g.money,35000);run(&mut g,"tap A\nstep 60\n");assert!(g.has_flag("FLAG_STUDIO_MONEY_DONE"));assert!(!g.script_lock);
  let path=out().join("workspace-save.json");g.save_to_file(&path).unwrap();let mut restored=FireRedGame::load_from_file(&path).unwrap();run(&mut restored,"teleport 6,5\ntap UP\ntap A\nstep 160\n");assert_eq!(restored.money,35000);run(&mut restored,"tap A\nstep 60\n");assert!(!restored.script_lock);
 }
 #[test]fn saved_workspace_refined_warp_and_reciprocal_destination_are_live(){
  let mut g=FireRedGame::new("Custom_AI_Money").unwrap();run(&mut g,"teleport 7,4\nhold UP 16\nstep 160\n");assert_eq!(g.map.name(),"Custom_Workspace_B");
  run(&mut g,&format!("shot {}\n",out().join("workspace-warped.png").display()));
  run(&mut g,"teleport 4,5\nhold UP 16\nstep 160\n");assert_eq!(g.map.name(),"Custom_AI_Money");assert!(!g.script_lock);
 }
 #[test]fn saved_workspace_boundary_links_work_in_both_directions(){
  let mut g=FireRedGame::new("Custom_AI_Money").unwrap();run(&mut g,"teleport 11,7\nhold RIGHT 16\nstep 30\n");assert_eq!(g.map.name(),"Custom_Workspace_B");run(&mut g,"teleport 0,7\nhold LEFT 16\nstep 30\n");assert_eq!(g.map.name(),"Custom_AI_Money");assert!(!g.script_lock);
  run(&mut g,&format!("shot {}\n",out().join("workspace-returned.png").display()));
 }
}
'''
