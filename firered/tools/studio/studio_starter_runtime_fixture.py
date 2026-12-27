import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op,studio):
 return dict(operations=[
  op('starter.configure','0',species='PIKACHU',level=9,prompt='Would you like PIKACHU?$'),
  op('script.program','Studio_ReadStarter',stmts={'Studio_ReadStarter':[['specialvar',['VAR_RESULT','GetStarterSpecies']],['end',[]]]})])
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn choice(g:&mut FireRedGame) {
  for _ in 0..600 {
   if g.dialogue.as_ref().is_some_and(|d|d.awaiting_choice()) {return;}
   crate::debug_proto::run_script(g,"tap A
step 3
").unwrap();
  }
  panic!("no choice");
 }
 #[test] fn edited_starter_survives_choice_save_evolution_and_query() {
  let mut g=FireRedGame::new("PalletTown_ProfessorOaksLab").unwrap();g.player_name="RED".into();g.teleport(8,5);
  g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB",2);g.add_object("LOCALID_OAKS_LAB_PROF_OAK");
  crate::debug_proto::run_script(&mut g,"tap UP
tap A
step 40
").unwrap();
  assert_eq!(g.field_mon_pic.as_ref().map(|(s,_,_)|s.as_str()),Some("PIKACHU"));
  choice(&mut g);crate::debug_proto::run_script(&mut g,"tap A
step 4
").unwrap();choice(&mut g);
  assert_eq!(g.party[0].species,"PIKACHU");assert_eq!(g.party[0].level,9);assert!(g.party[0].moves.iter().any(|(m,_)|m=="THUNDER_SHOCK"));
  assert_eq!(g.initial_partner_species(),"PIKACHU");assert_eq!(g.vars.get("VAR_STARTER_MON"),0);
  assert!(g.story_flags.iter().any(|f|f=="rival_starter_CHARMANDER"));
  crate::debug_proto::run_script(&mut g,"tap B
step 4
").unwrap();
  for _ in 0..1000 {if g.script_run.is_none()&&g.dialogue.is_none(){break;}crate::debug_proto::run_script(&mut g,"tap A
step 4
").unwrap();}
  assert!(!g.script_lock);assert!(g.script_run.is_none());
  let dir=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  g.save_to_file(&dir.join("starter-save.json")).unwrap();
  let mut loaded=FireRedGame::load_from_file(&dir.join("starter-save.json")).unwrap();
  assert_eq!(loaded.initial_partner_species(),"PIKACHU");
  firered_data::Growth::load().evolve_to(&mut loaded.party[0],&loaded.pokedex,"RAICHU");
  let mut run=ScriptRun{label:"Studio_ReadStarter".into(),owner:None,frames:vec![("Studio_ReadStarter".into(),0)],last_trainer:None,wait:ScriptWait::None,delay:0};
  loaded.step_script(&mut run);assert_eq!(loaded.vars.get("VAR_RESULT"),25);
  loaded.story_flags.retain(|f|!f.starts_with("initial_partner_"));
  assert_eq!(loaded.initial_partner_species(),"BULBASAUR","legacy saves retain native slot fallback");
 }
}
'''
