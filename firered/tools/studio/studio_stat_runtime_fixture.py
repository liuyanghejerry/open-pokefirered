"""Saved, authored move data exercised through real single and double turns."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def operations(op):
    return [op('move.create','STUDIO_UNRELIABLE',template='GROWL',changes=dict(effect='EFFECT_STUDIO_STAT',accuracy=1,stat_change=dict(stat='sp_def',stages=-3)))] + [op('move.create',name,template=template,changes=dict(effect='EFFECT_STUDIO_STAT',accuracy=0,stat_change=dict(stat='sp_def',stages=stages))) for name,template,stages in [('STUDIO_RAISE','SWORDS_DANCE',3),('STUDIO_SELF_DROP','SWORDS_DANCE',-2),('STUDIO_LOWER','GROWL',-3)]]

SINGLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_stat {
 use super::*;
 fn board(d:&Pokedex,mv:&str)->Battle {
  let mut b=Battle::new(d,vec![Mon::new(d,"RATTATA",25,&[mv])],"MAGIKARP",20,17);
  b.enemy.moves=vec![("SPLASH".into(),40)];b
 }
 #[test] fn saved_enemy_stat_move_survives_switch_and_free_action_paths(){
  let d=Pokedex::load();let c=TypeChart::load();
  for mist in [false,true] {
   let mut outgoing=Mon::new(&d,"RATTATA",30,&["SPLASH"]);outgoing.hp=1;
   let incoming=Mon::new(&d,"MAGIKARP",30,&["SPLASH"]);let hp=incoming.hp;
   let mut b=Battle::new(&d,vec![outgoing,incoming],"MAGIKARP",20,17);
   b.enemy.moves=vec![("STUDIO_LOWER".into(),10)];if mist {b.player_mist=5;}
   b.pending_switch=Some(1);b.plan_turn(&d,&c,"SPLASH");
   assert_eq!(b.player.species,"MAGIKARP");assert_eq!(b.player.hp,hp);assert_eq!(b.party[1].hp,1);
   assert_eq!(b.player_stages.sp_def,if mist{0}else{-3});assert_eq!(b.enemy.moves[0].1,9);
  }
  let mut b=board(&d,"SPLASH");b.enemy.moves=vec![("STUDIO_RAISE".into(),10)];b.plan_enemy_free_hit();
  assert_eq!(b.enemy_stages.sp_def,3);assert_eq!(b.player_stages.sp_def,0);assert_eq!(b.enemy.moves[0].1,9);
 }
 #[test] fn saved_stat_self_caps_and_pp(){
  let d=Pokedex::load();let c=TypeChart::load();let mut b=board(&d,"STUDIO_RAISE");
  b.player_stages.sp_def=5;b.enemy_sub=10;b.enemy_mist=5;
  let pp=b.player.moves[0].1;b.plan_turn(&d,&c,"STUDIO_RAISE");
  assert_eq!(b.player_stages.sp_def,6);assert_eq!(b.enemy_stages.sp_def,0);assert_eq!(b.player.moves[0].1,pp-1);
  let mut b=board(&d,"STUDIO_SELF_DROP");b.plan_turn(&d,&c,"STUDIO_SELF_DROP");assert_eq!(b.player_stages.sp_def,-2);assert_eq!(b.enemy_stages.sp_def,0);
 }
 #[test] fn saved_stat_opponent_defenses(){
  let d=Pokedex::load();let c=TypeChart::load();
  for guard in 0..3 {let mut b=board(&d,"STUDIO_LOWER");if guard==1{b.enemy_sub=10;}if guard==2{b.enemy_mist=5;}
   b.plan_turn(&d,&c,"STUDIO_LOWER");assert_eq!(b.enemy_stages.sp_def,if guard==0{-3}else{0});assert_eq!(b.player_stages.sp_def,0);
  }
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_stat {
 use super::*;
 fn board(d:&Pokedex,c:&TypeChart,mv:&str)->DoubleBattle {
  let p=vec![Mon::new(d,"RATTATA",40,&[mv]),Mon::new(d,"MAGIKARP",40,&["SPLASH"])];
  let mut b=DoubleBattle::new_trainer(d,&p,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(d,"MAGIKARP",20,&["SPLASH"]),Mon::new(d,"MAGIKARP",20,&["SPLASH"])],13);
  settle_intro(&mut b,d,c);b
 }
 fn turn(b:&mut DoubleBattle,d:&Pokedex,c:&TypeChart,mv:&str){b.choose_action(d,c,0,mv,0);b.choose_action(d,c,1,"SPLASH",0);}
 #[test] fn saved_double_self_targets_and_caps(){
  let d=Pokedex::load();let c=TypeChart::load();
  for (mv,start,expected) in [("STUDIO_RAISE",5,6),("STUDIO_SELF_DROP",0,-2)]{
   let mut b=board(&d,&c,mv);b.player[0].stages.sp_def=start;b.enemy[0].sub_hp=10;b.mist[1]=5;
   let pp=b.player[0].mon.moves[0].1;turn(&mut b,&d,&c,mv);
   assert_eq!(b.player[0].stages.sp_def,expected);if mv=="STUDIO_RAISE"{assert!(b.messages.iter().any(|m|m.contains("SP. DEF")&&m.contains("rose")));}assert_eq!(b.player[1].stages.sp_def,0);assert_eq!(b.enemy[0].stages.sp_def,0);assert_eq!(b.player[0].mon.moves[0].1,pp-1);
  }
 }
 #[test] fn saved_double_protect_and_accuracy(){
  let d=Pokedex::load();let c=TypeChart::load();
  let mut b=board(&d,&c,"STUDIO_LOWER");b.enemy[0].mon.moves=vec![("PROTECT".into(),10)];
  turn(&mut b,&d,&c,"STUDIO_LOWER");
  assert_eq!(b.enemy[0].stages.sp_def,0,"PROTECT blocks only its bearer");assert_eq!(b.enemy[1].stages.sp_def,-3);
  let mut b=board(&d,&c,"STUDIO_UNRELIABLE");turn(&mut b,&d,&c,"STUDIO_UNRELIABLE");
  assert_eq!(b.enemy[0].stages.sp_def,0,"one-percent move misses with fixture seed");assert_eq!(b.enemy[1].stages.sp_def,0);
  assert!(b.messages.iter().any(|m|m.contains("missed")));
 }
 #[test] fn saved_double_spread_and_per_target_guards(){
  let d=Pokedex::load();let c=TypeChart::load();
  for guard in 0..3 {let mut b=board(&d,&c,"STUDIO_LOWER");if guard==1{b.enemy[0].sub_hp=10;}if guard==2{b.mist[1]=5;}
   turn(&mut b,&d,&c,"STUDIO_LOWER");assert_eq!(b.enemy[0].stages.sp_def,if guard==0{-3}else{0});assert_eq!(b.enemy[1].stages.sp_def,if guard==2{0}else{-3});assert_eq!(b.player[0].stages.sp_def,0);
  }
 }
}
'''
