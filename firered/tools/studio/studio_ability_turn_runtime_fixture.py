import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
SINGLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_turn_ability {
 use super::*;
 #[test] fn turn_effect_once_cap_and_fainted_skip(){
  let d=Pokedex::load();let c=TypeChart::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"MAGIKARP",20,17);
  b.enemy.moves=vec![("SPLASH".into(),40)];b.apply_switchin_abilities();assert_eq!(b.player_stages.speed,0);
  for expected in [2,4,6,6]{b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player_stages.speed,expected);assert_eq!(b.player_stages.sp_def,3);assert_eq!(b.enemy_stages.speed,0);}
  let turn=b.battle_turn;
  b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player_stages.speed,0);
  assert_eq!(b.battle_turn,turn+1,"switch consumes one complete turn");
  b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.species,"RATTATA");
  assert_eq!(b.player_stages.speed,2,"entering bearer gets exactly one end-turn effect");assert_eq!(b.player_stages.sp_def,3);
  b.player.hp=0;b.player_stages.speed=0;let mut steps=Vec::new();b.endturn_tables(&d,&mut steps);assert_eq!(b.player_stages.speed,0);
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_turn_ability {
 use super::*;
 #[test] fn double_turn_once_cap_and_fainted_skip(){
  let d=Pokedex::load();let c=TypeChart::load();let p=vec![Mon::new(&d,"RATTATA",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"])];
  let mut b=DoubleBattle::new_trainer(&d,&p,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(&d,"MAGIKARP",20,&["SPLASH"]),Mon::new(&d,"MAGIKARP",20,&["SPLASH"])],13);
  settle_intro(&mut b,&d,&c);assert_eq!(b.player[0].stages.speed,0);
  for expected in [2,4,6,6]{b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);for _ in 0..100{if !matches!(b.phase,DPhase::Resolve){break}b.page();}assert_eq!(b.player[0].stages.speed,expected);assert_eq!(b.player[1].stages.speed,0);assert_eq!(b.player[0].stages.sp_def,3);}
  b.choose_switch(&d,&c,0,2);b.choose_action(&d,&c,1,"SPLASH",0);
  for _ in 0..100{if !matches!(b.phase,DPhase::Resolve){break}b.page();}
  assert_eq!(b.player[0].mon.species,"MAGIKARP");assert_eq!(b.player[0].stages.speed,0);
  b.choose_switch(&d,&c,0,0);b.choose_action(&d,&c,1,"SPLASH",0);
  for _ in 0..100{if !matches!(b.phase,DPhase::Resolve){break}b.page();}
  assert_eq!(b.player[0].mon.species,"RATTATA");assert_eq!(b.player[0].stages.speed,2);assert_eq!(b.player[0].stages.sp_def,3);
  b.player[0].mon.hp=0;b.player[0].stages.speed=0;b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].stages.speed,0);
 }
}
'''
