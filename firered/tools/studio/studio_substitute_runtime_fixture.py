import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
SINGLE=r'''
#[cfg(test)] mod studio_substitute_runtime {
 use super::*;
 fn setup(d:&Pokedex,seed:u32,mv:&str,custom:bool)->Battle{
  let mut b=Battle::new(d,vec![Mon::new(d,"RATTATA",30,&[mv])],"MAGIKARP",30,seed);
  b.player.ability=if custom{Some("AI_DAMAGE_GUARD".into())}else{None};b.player.hp=1000;b.player.max_hp=1000;b.player.speed=1000;
  b.enemy.ability=None;b.enemy.hp=1000;b.enemy.max_hp=1000;b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.speed=1;b
 }
 #[test]fn oversized_hits_never_bypass_a_one_hp_doll_in_either_direction(){
  let d=Pokedex::load();let c=TypeChart::load();for mv in ["TACKLE","SWIFT","SONIC_BOOM","FALSE_SWIPE"]{for player in [true,false]{for custom in [false,true]{let mut landed=0;for seed in 1..13{
   let mut b=setup(&d,seed,if player{mv}else{"SPLASH"},false);b.player.ability=None;b.enemy.ability=None;
   if player{b.enemy_sub=1;if custom{b.player.ability=Some("AI_DAMAGE_GUARD".into());}}else{b.player_sub=1;b.enemy.moves=vec![(mv.into(),40)];if custom{b.enemy.ability=Some("AI_DAMAGE_GUARD".into());}}
   let pp=if player{b.player.moves[0].1}else{b.enemy.moves[0].1};let steps=b.plan_turn(&d,&c,if player{mv}else{"SPLASH"});
   let damage=steps.iter().find_map(|s|if let Step::Attack{attacker_is_player,damage,missed:false,..}=s{(*attacker_is_player==player&&*damage>0).then_some(*damage)}else{None}).unwrap_or(0);
   if damage>0{landed+=1;assert_eq!(if player{b.enemy.hp}else{b.player.hp},1000,"{mv} side={player} custom={custom} hit={damage}");assert_eq!(if player{b.enemy_sub}else{b.player_sub},0);assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t)if t.contains("substitute vanished"))));}
   assert_eq!(if player{b.player.moves[0].1}else{b.enemy.moves[0].1},pp-1);
  }assert!(landed>=8,"{mv} side={player} custom={custom} landed={landed}");}}}
 }
 #[test]fn surviving_and_broken_dolls_never_feed_real_hp_damage_counters_or_rage(){
  let d=Pokedex::load();let c=TypeChart::load();for sub in [1,1000]{for player in [true,false]{let mut b=setup(&d,7,if player{"SWIFT"}else{"SPLASH"},false);if player{b.enemy_sub=sub;b.enemy_rage=true;}else{b.player_sub=sub;b.player_rage=true;b.enemy.moves=vec![("SWIFT".into(),20)];}let steps=b.plan_turn(&d,&c,if player{"SWIFT"}else{"SPLASH"});assert!(steps.iter().any(|s|matches!(s,Step::Attack{damage,..}if *damage>0)));assert_eq!(if player{b.enemy_took_phys}else{b.player_took_phys},0);assert_eq!(if player{b.enemy_took_special}else{b.player_took_special},0);assert!(!if player{b.enemy_hurt_this_turn}else{b.player_hurt_this_turn});assert_eq!(if player{b.enemy_stages.attack}else{b.player_stages.attack},0);assert_eq!(if player{b.enemy.hp}else{b.player.hp},1000);}}
 }
 #[test]fn doll_blocks_contact_color_change_status_and_item_riders_even_when_it_breaks(){
  let d=Pokedex::load();let c=TypeChart::load();for ability in ["ROUGH_SKIN","COLOR_CHANGE","NONE"]{for mv in ["TACKLE","BODY_SLAM","EMBER","THIEF","KNOCK_OFF"]{for seed in 1..20{
   let mut b=setup(&d,seed,mv,false);b.enemy_sub=1;b.player.held_item=None;b.enemy.held_item=Some("POTION".into());b.enemy.ability=(ability!="NONE").then(||ability.into());let types=b.enemy.type_ids.clone();b.plan_turn(&d,&c,mv);assert_eq!(b.player.hp,1000,"{ability} {mv}");assert!(matches!(b.enemy_status,StatusCondition::None),"status through doll: {mv}");assert_eq!(b.enemy.type_ids,types);assert_eq!(b.enemy.held_item.as_deref(),Some("POTION"));assert_eq!(b.player.held_item,None);
  }}}
 }
 #[test]fn next_attack_after_doll_break_hits_real_hp_and_true_contact_still_reacts(){
  let d=Pokedex::load();let c=TypeChart::load();for custom in [false,true]{let mut b=setup(&d,7,"SWIFT",custom);b.enemy_sub=1;b.plan_turn(&d,&c,"SWIFT");assert_eq!(b.enemy.hp,1000);b.plan_turn(&d,&c,"SWIFT");assert!(b.enemy.hp<1000);}
  let mut landed=0;for seed in 1..15{let mut b=setup(&d,seed,"TACKLE",false);b.enemy.ability=Some("ROUGH_SKIN".into());let steps=b.plan_turn(&d,&c,"TACKLE");if steps.iter().any(|s|matches!(s,Step::Attack{attacker_is_player:true,damage,..}if *damage>0)){landed+=1;assert!(b.enemy.hp<1000);assert!(b.player.hp<1000);}}assert!(landed>8);
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_substitute_runtime {
 use super::*;
 fn ready(b:&mut DoubleBattle){for _ in 0..100{if !matches!(b.phase,DPhase::Resolve){return;}b.page();}panic!("resolution stalled");}
 fn setup(d:&Pokedex,c:&TypeChart,seed:u32,mv:&str,custom:bool)->DoubleBattle{
  let party=vec![Mon::new(d,"RATTATA",30,&[mv]),Mon::new(d,"MAGIKARP",30,&["SPLASH","TACKLE"])];let mut b=DoubleBattle::new_trainer(d,&party,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(d,"MAGIKARP",30,&["SPLASH"]),Mon::new(d,"MAGIKARP",30,&["SPLASH"])],seed);settle_intro(&mut b,d,c);
  for mon in b.player.iter_mut().chain(b.enemy.iter_mut()){mon.mon.hp=1000;mon.mon.max_hp=1000;mon.mon.ability=None;mon.mon.speed=1;}
  b.player[0].mon.ability=if custom{Some("AI_DAMAGE_GUARD".into())}else{None};b.player[0].mon.speed=1000;b
 }
 #[test]fn doubles_dolls_absorb_whole_hits_with_native_and_authored_damage_rules(){
  let d=Pokedex::load();let c=TypeChart::load();for custom in [false,true]{for slot in [0,1]{let mut landed=0;for seed in 1..13{let mut b=setup(&d,&c,seed,"SWIFT",custom);b.enemy[slot].sub_hp=1;b.choose_action(&d,&c,0,"SWIFT",0);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);assert_eq!(b.enemy[slot].mon.hp,1000);if b.enemy[slot].sub_hp==0{landed+=1;}assert_eq!(b.enemy[slot].took_phys,0);assert!(b.enemy[1-slot].mon.hp<1000);}assert!(landed>=8);}}
 }
 #[test]fn doubles_substitute_riders_and_contact_do_not_leak_to_the_bearer(){
  let d=Pokedex::load();let c=TypeChart::load();for mv in ["TACKLE","BODY_SLAM","THIEF","KNOCK_OFF"]{for seed in 1..13{let mut b=setup(&d,&c,seed,mv,true);b.enemy[0].sub_hp=1;b.enemy[0].mon.ability=Some("ROUGH_SKIN".into());b.enemy[0].mon.held_item=Some("POTION".into());b.choose_action(&d,&c,0,mv,0);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);assert_eq!(b.player[0].mon.hp,1000);assert_eq!(b.enemy[0].mon.hp,1000);assert!(matches!(b.enemy[0].status,StatusCondition::None));assert_eq!(b.enemy[0].mon.held_item.as_deref(),Some("POTION"));assert_eq!(b.player[0].mon.held_item,None);}}
 }
}
'''
