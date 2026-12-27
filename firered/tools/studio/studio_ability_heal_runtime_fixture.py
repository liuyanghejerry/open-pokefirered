import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
SINGLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_heal_ability {
 use super::*;
 #[test] fn player_pursuit_preserves_authored_enemy_entry_and_turn_end(){
  let d=Pokedex::load();let c=TypeChart::load();
  for knockout in [false,true]{
   let mut outgoing=Mon::new(&d,"MAGIKARP",30,&["TACKLE"]);outgoing.hp=if knockout{1}else{400};outgoing.max_hp=400;
   let mut incoming=Mon::new(&d,"RATTATA",25,&["TACKLE"]);incoming.hp=1;let amount=(incoming.max_hp/4).max(1);
   let mut b=Battle::new_trainer(&d,vec![Mon::new(&d,"SNORLAX",30,&["PURSUIT"])],vec![outgoing,incoming],"TESTER".into(),5);
   b.enemy_perish=1;let steps=b.plan_turn(&d,&c,"PURSUIT");
   assert_eq!(b.enemy.species,"RATTATA");assert_eq!(b.enemy_stages.sp_def,3);assert_eq!(b.enemy.hp,1+amount);
   assert_eq!(steps.iter().filter(|s|matches!(s,Step::Attack{attacker_is_player:true,move_name,..} if move_name=="PURSUIT")).count(),1);
   assert_eq!(b.fainted_enemies.len(),if knockout{1}else{0});
  }
 }
 #[test] fn bag_turn_heals_once_and_advances_the_turn(){
  let d=Pokedex::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",30,&["SPLASH"])],"MAGIKARP",20,17);
  b.enemy.moves=vec![("SPLASH".into(),40)];b.apply_switchin_abilities();b.player.hp=1;
  let amount=(b.player.max_hp/4).max(1);let turn=b.battle_turn;let count=b.bag.count("POTION");
  b.use_item("POTION");b.apply_medicine(&d,"POTION",0);
  while b.item_party_hp.is_some(){b.tick_item_party_hp();}
  let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);b.item_screen_input(&d,&input);
  assert_eq!(b.bag.count("POTION"),count-1);
  assert_eq!(b.player.hp,(21+amount).min(b.player.max_hp));assert_eq!(b.battle_turn,turn+1);
  let hp=b.player.hp;b.plan_enemy_free_hit();assert_eq!(b.player.hp,(hp+amount).min(b.player.max_hp));assert_eq!(b.battle_turn,turn+2);
  b.player.hp=1;b.start_ball_anim("POKE_BALL".into(),firered_data::CatchOutcome::BrokeOut(0),false,false);b.finish_ball_throw();
  assert_eq!(b.player.hp,1+amount);assert_eq!(b.battle_turn,turn+3);assert_eq!(b.enemy.moves[0].1,37);
 }
 #[test] fn full_turn_heals_once_and_switch_and_faint_are_respected(){
  let d=Pokedex::load();let c=TypeChart::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"MAGIKARP",20,17);
  b.enemy.moves=vec![("SPLASH".into(),40)];b.apply_switchin_abilities();
  b.player.hp=1;let amount=(b.player.max_hp/4).max(1);
  for _ in 0..5{let before=b.player.hp;b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,(before+amount).min(b.player.max_hp));}
  b.player.hp=1;b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.species,"MAGIKARP");
  b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.species,"RATTATA");assert_eq!(b.player.hp,1+amount,"entry itself must not heal; exactly one end-turn heal");
  b.player.hp=0;let mut steps=Vec::new();b.endturn_tables(&d,&mut steps);assert_eq!(b.player.hp,0);
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_heal_ability {
 use super::*;
 fn ready(b:&mut DoubleBattle){for _ in 0..100{if !matches!(b.phase,DPhase::Resolve){return}b.page();}panic!("resolution stalled");}
 #[test] fn doubles_heal_bearers_once_without_healing_allies_or_reviving(){
  let d=Pokedex::load();let c=TypeChart::load();let p=vec![Mon::new(&d,"RATTATA",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"])];
  let mut b=DoubleBattle::new_trainer(&d,&p,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(&d,"RATTATA",20,&["SPLASH"]),Mon::new(&d,"MAGIKARP",20,&["SPLASH"])],13);
  settle_intro(&mut b,&d,&c);b.player[0].mon.hp=1;b.player[1].mon.hp=1;b.enemy[0].mon.hp=1;
  let pa=(b.player[0].mon.max_hp/4).max(1);let ea=(b.enemy[0].mon.max_hp/4).max(1);
  for _ in 0..5{let ph=b.player[0].mon.hp;let eh=b.enemy[0].mon.hp;b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);
   assert_eq!(b.player[0].mon.hp,(ph+pa).min(b.player[0].mon.max_hp));assert_eq!(b.enemy[0].mon.hp,(eh+ea).min(b.enemy[0].mon.max_hp));assert_eq!(b.player[1].mon.hp,1);
  }
  b.player[0].mon.hp=0;b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,0);
 }
}
'''
