"""Exercise authored entry abilities through battle entry and actual switch turns."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def operations(op):
    value=dict(display='FOCUS',description='Raises special defense on entry.',on_entry=[dict(stat='sp_def',stages=3)])
    return [op('ability.create','AI_FOCUS_GUARD',value=value),op('record.patch','species:RATTATA',path=['abilities'],value=['AI_FOCUS_GUARD','NONE'])]
SINGLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_abilities {
 use super::*;
 #[test] fn saved_ability_entry_turn_switch_and_serialization(){
  let d=Pokedex::load();let c=TypeChart::load();let mon=Mon::new(&d,"RATTATA",30,&["SPLASH"]);
  assert_eq!(mon.ability.as_deref(),Some("AI_FOCUS_GUARD"));
  let restored:Mon=serde_json::from_str(&serde_json::to_string(&mon).unwrap()).unwrap();
  assert_eq!(restored.ability,mon.ability);
  assert_eq!(firered_data::summary::ability_text("AI_FOCUS_GUARD"),Some("Raises special defense on entry."));
  let mut b=Battle::new(&d,vec![restored,Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"MAGIKARP",20,17);
  b.enemy.moves=vec![("SPLASH".into(),40)];b.apply_switchin_abilities();
  assert_eq!(b.player_stages.sp_def,3);assert_eq!(b.enemy_stages.sp_def,0);
  b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player_stages.sp_def,3,"no retrigger each turn");
  b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.species,"MAGIKARP");assert_eq!(b.player_stages.sp_def,0);
  b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.species,"RATTATA");assert_eq!(b.player_stages.sp_def,3,"exactly once when switched back in");
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_abilities {
 use super::*;
 fn ready(b:&mut DoubleBattle){for _ in 0..100{if !matches!(b.phase,DPhase::Resolve){return}b.page();}panic!("resolution did not finish");}
 #[test] fn saved_double_ability_entry_and_switch(){
  let d=Pokedex::load();let c=TypeChart::load();let p=vec![Mon::new(&d,"RATTATA",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"])];
  let mut b=DoubleBattle::new_trainer(&d,&p,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(&d,"MAGIKARP",20,&["SPLASH"]),Mon::new(&d,"MAGIKARP",20,&["SPLASH"])],13);
  settle_intro(&mut b,&d,&c);assert_eq!(b.player[0].stages.sp_def,3);assert_eq!(b.player[1].stages.sp_def,0);
  b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);assert_eq!(b.player[0].stages.sp_def,3);
  b.choose_switch(&d,&c,0,2);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);assert_eq!(b.player[0].mon.species,"MAGIKARP");assert_eq!(b.player[0].stages.sp_def,0);
  b.choose_switch(&d,&c,0,0);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);assert_eq!(b.player[0].mon.species,"RATTATA");assert_eq!(b.player[0].stages.sp_def,3);assert_eq!(b.enemy[0].stages.sp_def,0);
 }
}
'''

def retired_test(test):
    # Model a legacy party record: current species defaults have been migrated,
    # but its previously saved ability identity remains in serialized party data.
    helper=r''' 
 fn legacy_mon(d:&Pokedex)->Mon {
  let mon=Mon::new(d,"RATTATA",30,&["SPLASH"]);
  assert_ne!(mon.ability.as_deref(),Some("AI_FOCUS_GUARD"));
  assert!(firered_data::authored_abilities::get("AI_FOCUS_GUARD").unwrap().studio_retired);
  let mut saved=serde_json::to_value(mon).unwrap();saved["ability"]=serde_json::json!("AI_FOCUS_GUARD");
  serde_json::from_value(saved).unwrap()
 }
'''
    return test.replace('Mon::new(&d,"RATTATA",30,&["SPLASH"])','legacy_mon(&d)').replace(' use super::*;',' use super::*;'+helper,1)
