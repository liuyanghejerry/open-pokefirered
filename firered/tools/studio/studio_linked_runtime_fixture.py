"""Execute the saved Codex-linked scene and cross-record script calls in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)]mod studio_linked_runtime {
 use super::*;
 const ITEM:&str="STUDIO_LINK_TOKEN";
 fn run(g:&mut FireRedGame,s:&str){crate::debug_proto::run_script(g,s).unwrap();}
 fn out()->std::path::PathBuf{std::env::var("STUDIO_RUNTIME_OUT").unwrap().into()}
 fn entry()->FireRedGame {
  let mut g=FireRedGame::new("Custom_Linked_Scene").unwrap();
  for _ in 0..600 {
   if g.has_flag("FLAG_STUDIO_LINK_ENTRY") && g.script_run.is_none(){break;}
   run(&mut g,"tap A\nstep 10\n");
  }
  assert!(g.has_flag("FLAG_STUDIO_LINK_ENTRY"),"native giveitem must return to entry program");
  assert_eq!(g.var_value("VAR_STUDIO_LINK_STAGE"),23);
  assert_eq!(g.bag.count(ITEM),1);g
 }
 #[test]fn entry_gift_and_restored_once_only_state(){
  let mut g=entry();
  run(&mut g,"teleport 5,5\ntap UP\ntap A\nstep 160\n");
  assert!(g.dialogue.as_ref().unwrap().text().contains("Take your new token"));
  assert_eq!(g.bag.count(ITEM),2);
  run(&mut g,&format!("shot {}\n",out().join("gift.png").display()));
  run(&mut g,"tap A\nstep 60\n");assert!(!g.script_lock);
  let path=out().join("linked-save.json");g.save_to_file(&path).unwrap();
  let mut g=FireRedGame::load_from_file(&path).unwrap();
  run(&mut g,"step 100\n");assert_eq!(g.bag.count(ITEM),2);
  run(&mut g,"teleport 5,5\ntap UP\ntap A\nstep 160\n");
  let text=g.dialogue.as_ref().unwrap().text().split_whitespace().collect::<Vec<_>>().join(" ");
  assert!(text.contains("already yours"),"repeat dialogue: {text:?}");
  assert_eq!(g.bag.count(ITEM),2);assert_eq!(g.var_value("VAR_STUDIO_LINK_STAGE"),23);
 }
 #[test]fn loaded_entry_hook_reads_restored_bag_and_keeps_its_dialogue(){
  let mut g=entry();g.clear_flag("FLAG_STUDIO_LINK_ENTRY");
  let path=out().join("entry-pending-save.json");g.save_to_file(&path).unwrap();
  let mut g=FireRedGame::load_from_file(&path).unwrap();
  assert!(g.dialogue.is_some(),"entry acquisition box survives map loading");
  for _ in 0..600 {if g.has_flag("FLAG_STUDIO_LINK_ENTRY")&&g.script_run.is_none(){break;}run(&mut g,"tap A\nstep 10\n");}
  assert!(g.has_flag("FLAG_STUDIO_LINK_ENTRY"));assert_eq!(g.bag.count(ITEM),2);
 }
 #[test]fn trainer_npc_loads_linked_species_move_and_held_item(){
  let mut g=entry();g.party=vec![firered_data::Mon::new(&g.pokedex,"PIKACHU",30,&["THUNDER_SHOCK"])];
  run(&mut g,"teleport 9,5\ntap UP\ntap A\nstep 160\n");
  assert!(g.dialogue.as_ref().unwrap().text().contains("Try our new move"));
  for _ in 0..1500 {
   if g.battle.as_ref().is_some_and(|b|b.debug_phase_is_menu()){break;}
   run(&mut g,"tap A\nstep 2\n");
  }
  let b=g.battle.as_ref().expect("NPC starts a trainer battle");
  assert!(b.debug_phase_is_menu());assert_eq!(b.enemy.species,"STUDIO_LINK_MON");
  assert_eq!(b.enemy.level,6);assert_eq!(b.enemy.moves[0].0,"STUDIO_LINK_MOVE");
  assert_eq!(b.enemy.held_item.as_deref(),Some(ITEM));
  run(&mut g,&format!("shot {}\n",out().join("trainer.png").display()));
 }
 #[test]fn cross_record_call_conditional_call_and_goto_return_to_caller(){
  let mut g=FireRedGame::new("PalletTown").unwrap();
  assert!(g.start_script("Studio_Link_Caller",None));
  run(&mut g,"step 40\n");
  assert_eq!(g.var_value("VAR_STUDIO_EXTERNAL"),4);
  assert_eq!(g.var_value("VAR_STUDIO_RETURNED"),1);
  assert!(g.script_run.is_none());
 }
 #[test]fn authored_finditem_resolves_native_standard_helper(){
  let mut g=FireRedGame::new("PalletTown").unwrap();let before=g.bag.count("POTION");
  assert!(g.start_script("Studio_Link_Find",None));
  for _ in 0..600 {if g.script_run.is_none(){break;}run(&mut g,"tap A\nstep 10\n");}
  assert_eq!(g.bag.count("POTION"),before+1);assert_eq!(g.var_value("VAR_STUDIO_FOUND"),1);
 }
}
'''
