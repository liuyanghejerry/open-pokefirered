"""Retired move records remain usable by existing party data."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_move_retirement {
 use super::*;
 #[test] fn retired_move_survives_party_roundtrip_and_battle(){
  let dex=firered_data::Pokedex::load();let chart=firered_data::battle::TypeChart::load();
  let doc:serde_json::Value=serde_json::from_str(include_str!("../../../assets/pokedex.json")).unwrap();let index=doc["moves"].as_array().unwrap().iter().position(|m|m["name"]=="CUSTOM_LEGACY_STRIKE").unwrap();assert_eq!(doc["moves"][index]["studio_retired"],true);assert_eq!(dex.move_by_id(index as u32).unwrap().name,"CUSTOM_LEGACY_STRIKE");
  let mon=firered_data::Mon::new(&dex,"CHARIZARD",50,&["CUSTOM_LEGACY_STRIKE"]);let saved=serde_json::to_string(&mon).unwrap();let restored:firered_data::Mon=serde_json::from_str(&saved).unwrap();assert_eq!(restored.moves,mon.moves);
  let mut custom=crate::battle::Battle::new(&dex,vec![restored],"RATTATA",20,123);let mut native=crate::battle::Battle::new(&dex,vec![firered_data::Mon::new(&dex,"CHARIZARD",50,&["TACKLE"])],"RATTATA",20,123);
  let hp=custom.enemy.hp;let pp=custom.player.moves[0].1;let steps=custom.plan_turn(&dex,&chart,"CUSTOM_LEGACY_STRIKE");native.plan_turn(&dex,&chart,"TACKLE");assert!(!steps.is_empty());assert!(custom.enemy.hp<hp);assert_eq!(custom.enemy.hp,native.enemy.hp);assert_eq!(custom.player.moves[0].1,pp-1);assert_eq!(custom.player.moves[0].0,"CUSTOM_LEGACY_STRIKE");
 }
}
'''
