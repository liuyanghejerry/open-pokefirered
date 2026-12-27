"""Compatibility of inventory identities retired by Studio."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_retirement {
 use super::*;
 #[test] fn retired_item_from_legacy_inventory_is_still_usable(){
  let rows:serde_json::Value=serde_json::from_str(include_str!("../../../assets/items.json")).unwrap();assert!(rows.as_array().unwrap().iter().any(|i|i["name"]=="CUSTOM_RUNTIME_POTION"&&i["studio_retired"]==true));
  let mut g=FireRedGame::new("PalletTown").unwrap();g.party=vec![firered_data::Mon::new(&g.pokedex,"BULBASAUR",20,&["TACKLE"])];g.party[0].hp=1;
  g.bag=serde_json::from_str(r#"{"slots":[["CUSTOM_RUNTIME_POTION",2],["POTION",3]]}"#).unwrap();
  assert_eq!(g.bag.count("CUSTOM_RUNTIME_POTION"),2);g.use_bag_item_on_mon("CUSTOM_RUNTIME_POTION",0);assert_eq!(g.bag.count("CUSTOM_RUNTIME_POTION"),1);assert_eq!(g.bag.count("POTION"),3);assert_eq!(g.party[0].hp,36);
  let saved=serde_json::to_string(&g.bag).unwrap();let restored:firered_data::items::Bag=serde_json::from_str(&saved).unwrap();assert_eq!(restored,g.bag);
 }
}
'''
