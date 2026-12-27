"""Execute the unchanged AI-authored stone and exclusive evolution condition."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn ai_authored_stone_runs_the_evolution_scene(){
  let mut game=FireRedGame::new("PalletTown").unwrap();
  game.party=vec![firered_data::Mon::new(&game.pokedex,"PIKACHU",20,&["THUNDER_SHOCK"])];
  game.bag.slots.clear();assert!(game.bag.add("CUSTOM_AI_EVOSTONE",2));assert!(game.bag.add("THUNDER_STONE",3));
  game.use_bag_item_on_mon("THUNDER_STONE",0);assert!(game.evolution_scene.is_none());assert_eq!(game.bag.count("THUNDER_STONE"),3);
  game.use_bag_item_on_mon("CUSTOM_AI_EVOSTONE",0);assert!(game.evolution_scene.is_some());
  for _ in 0..160 {
   crate::debug_proto::run_script(&mut game,"step 30\ntap A\n").unwrap();
   if game.evolution_scene.is_none(){break;}
  }
  assert!(game.evolution_scene.is_none(),"evolution must finish");assert_eq!(game.party[0].species,"RAICHU");assert_eq!(game.party[0].level,20);
  assert_eq!(game.bag.count("CUSTOM_AI_EVOSTONE"),1);assert_eq!(game.bag.count("THUNDER_STONE"),3);
  assert!(!game.script_lock);
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  std::fs::write(output.join("evolution.json"),serde_json::to_string_pretty(&serde_json::json!({"species":game.party[0].species,"custom_remaining":game.bag.count("CUSTOM_AI_EVOSTONE"),"native_remaining":game.bag.count("THUNDER_STONE"),"scene_complete":true})).unwrap()).unwrap();
 }
}
'''
