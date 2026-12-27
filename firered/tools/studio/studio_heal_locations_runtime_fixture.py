import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)] mod studio_heal_locations_runtime {
 use super::*;
 fn game()->FireRedGame{FireRedGame::new("Studio_AI_HealTown").unwrap()}
 #[test]fn saved_definition_and_entering_clinic_arm_the_authored_coordinates(){
  let mut g=game();assert!(firered_data::GameMap::available().contains(&"Studio_AI_Clinic"));
  assert_eq!(g.heal_location_spawn("HEAL_LOCATION_STUDIO_AI_CLINIC"),Some(("Studio_AI_Clinic".into(),4,6)));
  g.enter_map("Studio_AI_Clinic",2,4);assert_eq!(g.last_heal,Some(("Studio_AI_Clinic".into(),4,6)));
  assert!(g.npcs.iter().any(|n|n.local_id.as_deref()==Some("LOCALID_STUDIO_NURSE")));
 }
 #[test]fn whiteout_returns_to_new_clinic_and_heals_party_after_save_roundtrip(){
  let mut g=game();g.party=vec![Mon::new(&Pokedex::load(),"RATTATA",12,&["TACKLE"])];g.enter_map("Studio_AI_Clinic",2,4);g.enter_map("Studio_AI_HealTown",2,2);let saved=g.to_save();let json=serde_json::to_string(&saved).unwrap();let saved=serde_json::from_str(&json).unwrap();let mut g=game();g.load_save(&saved);
  for mon in &mut g.party{mon.hp=0;}let money=g.money;g.do_whiteout();
  assert_eq!(g.map.name(),"Studio_AI_Clinic");assert_eq!(g.actor.tile(),(4,6));assert_eq!(g.last_talked_object.as_deref(),Some("LOCALID_STUDIO_NURSE"));assert!(g.party.iter().all(|m|m.hp==m.max_hp));assert!(g.money<=money);assert!(g.whiteout_text.is_some());
  let mut idle=InputState::new();for _ in 0..2000{if g.whiteout_text.is_none()&&g.whiteout_recovery_fade.is_none(){break;}idle.begin_frame();if g.whiteout_text.as_ref().is_some_and(|text|text.debug()["printer"]["waiting_new_ab"]==true){idle.press(GbButton::A);}else{idle.release(GbButton::A);}g.update(&idle);}assert!(g.whiteout_text.is_none());assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_AfterWhiteOutHeal"));assert!(g.script_run.as_ref().unwrap().owner.is_some());
  let mut saw_heal=false;for _ in 0..8000{if g.script_run.is_none()&&g.dialogue.is_none()&&g.poke_heal.is_none(){break;}let mut input=InputState::new();input.begin_frame();if g.debug_dialogue_open(){input.press(GbButton::A);}g.update(&input);if g.poke_heal.is_some(){saw_heal=true;}}
  assert!(saw_heal);assert!(g.script_run.is_none()&&g.dialogue.is_none());assert!(!g.script_lock);assert_eq!(g.actor.tile(),(4,6));
 }
}
'''
