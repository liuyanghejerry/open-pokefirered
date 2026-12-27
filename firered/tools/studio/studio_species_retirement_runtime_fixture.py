"""Legacy party/art/growth compatibility after authored species retirement."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_species_retirement {
 #[test] fn retired_species_keeps_party_art_growth_and_battle(){
  let dex=firered_data::Pokedex::load();let chart=firered_data::battle::TypeChart::load();let name="CUSTOM_LEGACY_MON";
  let doc:serde_json::Value=serde_json::from_str(include_str!("../../../assets/pokedex.json")).unwrap();let index=doc["species"].as_array().unwrap().iter().position(|s|s["name"]==name).unwrap();assert_eq!(doc["species"][index]["studio_retired"],true);assert_eq!(dex.national_no(name),Some(index as u16));
  let icons=firered_data::IconDb::load(&dex);assert_eq!(icons.front(name).unwrap(),icons.front("PIKACHU").unwrap());assert_eq!(icons.back(name).unwrap(),icons.back("PIKACHU").unwrap());assert_eq!(icons.icon(name).unwrap(),icons.icon("PIKACHU").unwrap());
  let growth=firered_data::Growth::load();assert_eq!(growth.initial_moveset_at_level(name,30),growth.initial_moveset_at_level("PIKACHU",30));
  let mon=firered_data::Mon::new(&dex,name,30,&["TACKLE"]);let json=serde_json::to_string(&mon).unwrap();let restored:firered_data::Mon=serde_json::from_str(&json).unwrap();assert_eq!(restored.species,name);assert_eq!(restored.moves,mon.moves);
  let mut custom=crate::battle::Battle::new(&dex,vec![restored],"RATTATA",10,123);let mut native=crate::battle::Battle::new(&dex,vec![firered_data::Mon::new(&dex,"PIKACHU",30,&["TACKLE"])],"RATTATA",10,123);
  let hp=custom.enemy.hp;let pp=custom.player.moves[0].1;custom.plan_turn(&dex,&chart,"TACKLE");native.plan_turn(&dex,&chart,"TACKLE");assert!(custom.enemy.hp<hp);assert_eq!(custom.enemy.hp,native.enemy.hp);assert_eq!(custom.player.moves[0].1,pp-1);assert_eq!(custom.player.species,name);
 }
}
'''
