import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
SINGLE=r'''
#[cfg(test)] mod studio_imported_audio_runtime {
 use super::*;
 fn setup(d:&Pokedex,seed:u32,mv:&str,custom:bool)->Battle{
  let mut b=Battle::new(d,vec![Mon::new(d,"RATTATA",30,&[mv])],"MAGIKARP",30,seed);
  b.player.ability=if custom{Some("AI_DAMAGE_GUARD".into())}else{None};b.player.hp=1000;b.player.max_hp=1000;b.player.speed=1000;
  b.enemy.ability=None;b.enemy.hp=1000;b.enemy.max_hp=1000;b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.speed=1;b
 }
 #[test]fn ordinary_damage_filters_and_pp_work_in_actual_single_turns(){
  let d=Pokedex::load();let c=TypeChart::load();assert_eq!(Mon::new(&d,"RATTATA",30,&[]).ability.as_deref(),Some("AI_DAMAGE_GUARD"));
  for mv in ["TACKLE","EMBER","SONIC_BOOM"]{let mut landed=0;for seed in 1..25{
   let mut plain=setup(&d,seed,mv,false);let mut custom=setup(&d,seed,mv,true);let pp=custom.player.moves[0].1;
   plain.plan_turn(&d,&c,mv);custom.plan_turn(&d,&c,mv);assert_eq!(custom.player.moves[0].1,pp-1);
   let a=1000-plain.enemy.hp;let b=1000-custom.enemy.hp;if a>0{landed+=1;if mv=="TACKLE"{assert!(b>a,"normal damage boosted: {a} -> {b}");}else{assert_eq!(a,b,"other type/category and fixed damage unchanged");}}
  }assert!(landed>=15);}
 }
 #[test]fn bearer_hp_condition_reduces_incoming_damage_only_below_threshold(){
  let d=Pokedex::load();let c=TypeChart::load();for hp in [400,1000]{let mut landed=0;for seed in 1..20{
   let mut plain=setup(&d,seed,"SPLASH",false);let mut custom=setup(&d,seed,"SPLASH",true);plain.player.hp=hp;custom.player.hp=hp;plain.enemy.moves=vec![("TACKLE".into(),35)];custom.enemy.moves=plain.enemy.moves.clone();plain.plan_turn(&d,&c,"SPLASH");custom.plan_turn(&d,&c,"SPLASH");let a=hp-plain.player.hp;let b=hp-custom.player.hp;if a>1{landed+=1;if hp==400{assert!(b<a&&b>0);}else{assert_eq!(a,b);}}
  }assert!(landed>10);}
 }
 #[test]fn protection_immunity_and_substitute_keep_their_ordinary_gates(){
  let d=Pokedex::load();let c=TypeChart::load();
  for custom in [false,true]{let mut b=setup(&d,5,"TACKLE",custom);b.enemy.moves=vec![("PROTECT".into(),10)];b.plan_turn(&d,&c,"TACKLE");assert_eq!(b.enemy.hp,1000);assert_eq!(b.player.moves[0].1,34);
   let mut b=setup(&d,7,"TACKLE",custom);b.enemy=Mon::new(&d,"GASTLY",30,&["SPLASH"]);b.enemy.hp=1000;b.enemy.max_hp=1000;b.plan_turn(&d,&c,"TACKLE");assert_eq!(b.enemy.hp,1000);
  }
  let mut plain=setup(&d,8,"TACKLE",false);let mut custom=setup(&d,8,"TACKLE",true);plain.enemy_sub=500;custom.enemy_sub=500;plain.plan_turn(&d,&c,"TACKLE");custom.plan_turn(&d,&c,"TACKLE");assert_eq!(custom.enemy.hp,1000);assert!(custom.enemy_sub<plain.enemy_sub);
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_imported_audio_runtime {
 use super::*;
 fn ready(b:&mut DoubleBattle){for _ in 0..100{if !matches!(b.phase,DPhase::Resolve){return;}b.page();}panic!("resolution stalled");}
 fn setup(d:&Pokedex,c:&TypeChart,seed:u32,mv:&str,custom:bool)->DoubleBattle{
  let party=vec![Mon::new(d,"RATTATA",30,&[mv]),Mon::new(d,"MAGIKARP",30,&["SPLASH","TACKLE"])];let mut b=DoubleBattle::new_trainer(d,&party,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(d,"MAGIKARP",30,&["SPLASH"]),Mon::new(d,"MAGIKARP",30,&["SPLASH"])],seed);settle_intro(&mut b,d,c);
  for mon in b.player.iter_mut().chain(b.enemy.iter_mut()){mon.mon.hp=1000;mon.mon.max_hp=1000;mon.mon.ability=None;mon.mon.speed=1;}
  b.player[0].mon.ability=if custom{Some("AI_DAMAGE_GUARD".into())}else{None};b.player[0].mon.speed=1000;b
 }
 #[test]fn targeted_and_spread_damage_apply_only_attacking_bearer_rules(){
  let d=Pokedex::load();let c=TypeChart::load();for mv in ["TACKLE","SWIFT","EMBER","SONIC_BOOM"]{let mut landed=0;for seed in 1..15{
   let mut plain=setup(&d,&c,seed,mv,false);let mut custom=setup(&d,&c,seed,mv,true);let pp=custom.player[0].mon.moves[0].1;
   for b in [&mut plain,&mut custom]{b.choose_action(&d,&c,0,mv,0);b.choose_action(&d,&c,1,"SPLASH",0);ready(b);}
   assert_eq!(custom.player[0].mon.moves[0].1,pp-1);let a=1000-plain.enemy[0].mon.hp;let b=1000-custom.enemy[0].mon.hp;
   if a>0{landed+=1;if matches!(mv,"TACKLE"|"SWIFT"){assert!(b>a);}else{assert_eq!(a,b);}}
   if mv=="SWIFT"{assert!(custom.enemy[1].mon.hp<plain.enemy[1].mon.hp);}
  }assert!(landed>=8);}
 }
 #[test]fn fixed_level_half_hp_and_psywave_bypass_normal_modifiers(){
  let d=Pokedex::load();let c=TypeChart::load();for (mv,expected) in [("SONIC_BOOM",20),("DRAGON_RAGE",40),("SEISMIC_TOSS",30),("SUPER_FANG",500),("PSYWAVE",0)]{let mut landed=0;for seed in 1..15{let mut b=setup(&d,&c,seed,mv,true);b.reflect=[5,5];b.light_screen=[5,5];b.choose_action(&d,&c,0,mv,0);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);let damage=1000-b.enemy[0].mon.hp;if damage>0{landed+=1;if expected>0{assert_eq!(damage,expected,"{mv}");}else{assert!((15..=45).contains(&damage));}}}assert!(landed>5);}
 }
 #[test]fn allies_do_not_inherit_damage_rules(){
  let d=Pokedex::load();let c=TypeChart::load();for seed in 1..12{let mut plain=setup(&d,&c,seed,"SPLASH",false);let mut custom=setup(&d,&c,seed,"SPLASH",true);for b in [&mut plain,&mut custom]{b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"TACKLE",0);ready(b);}assert_eq!(custom.enemy[0].mon.hp,plain.enemy[0].mon.hp);}
 }
 #[test]fn incoming_damage_uses_defending_bearers_hp_in_actual_doubles(){
  let d=Pokedex::load();let c=TypeChart::load();for hp in [400,1000]{let mut landed=0;for seed in 1..40{
   let mut plain=setup(&d,&c,seed,"SPLASH",false);let mut custom=setup(&d,&c,seed,"SPLASH",true);for b in [&mut plain,&mut custom]{b.player[0].mon.hp=hp;b.enemy[0].mon.moves=vec![("TACKLE".into(),35)];b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);ready(b);}
   let a=hp-plain.player[0].mon.hp;let b=hp-custom.player[0].mon.hp;if a>1&&b>0{landed+=1;if hp==400{assert!(b<a);}else{assert_eq!(a,b);}}assert_eq!(plain.player[1].mon.hp,custom.player[1].mon.hp);
  }assert!(landed>5);}
 }
}
'''
