"""Runtime assertions for authored initial story state, against an isolated compiled game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
STORY=r'''
#[cfg(test)]mod studio_new_game_runtime_story {
 use super::*;
 #[test]fn authored_story_is_available_to_entry_scripts_and_saved_progress_wins(){
  let mut g=FireRedGame::new_for_intro().unwrap();g.start_intro();
  assert_eq!(g.map.name(),"Custom_AI_Start");
  for name in ["FLAG_SYS_POKEDEX_GET","FLAG_SYS_POKEMON_GET","FLAG_SYS_B_DASH","FLAG_STUDIO_READY"]{assert!(g.has_flag(name),"{name}");}
  assert!(g.story_flags.iter().any(|f|f=="got_pokedex"));assert!(g.story_flags.iter().any(|f|f=="starter_chosen"));assert!(g.running_shoes);
  assert_eq!(g.vars.get("VAR_STUDIO_OBSERVED"),23);assert_eq!(g.vars.get("VAR_STARTER_MON"),1);
  // A new-game initializer must never overwrite later player progress on file load.
  g.set_var("VAR_STUDIO_CHAPTER",45);g.set_flag_value("FLAG_STUDIO_READY",false);g.set_flag_value("FLAG_SYS_POKEDEX_GET",false);g.set_flag_value("FLAG_SYS_POKEMON_GET",false);
  assert!(!g.story_flags.iter().any(|f|f=="got_pokedex"||f=="starter_chosen"));
  let path=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap()).join("story-progress-save.json");g.save_to_file(&path).unwrap();let loaded=FireRedGame::load_from_file(&path).unwrap();
  assert_eq!(loaded.vars.get("VAR_STUDIO_CHAPTER"),45);assert!(!loaded.has_flag("FLAG_STUDIO_READY"));assert!(!loaded.has_flag("FLAG_SYS_POKEDEX_GET"));assert!(!loaded.story_flags.iter().any(|f|f=="got_pokedex"||f=="starter_chosen"));
 }
}
'''
