"""Saved healing-only definitions exercised through actual single/double turns."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from studio_multihit_runtime_fixture import SINGLE as BASE_SINGLE, DOUBLE as BASE_DOUBLE
TEST_FILTER='studio_trigger_healing_runtime'
SCOPE='Saved proposal: single/double actual body and multi hits, substitute, KO, contact KO, protection, zero loss, threshold, independent entry/end checks. Does not prove all delayed/UI interactions.'
SINGLE=BASE_SINGLE[:BASE_SINGLE.index(' #[test]')]+r'''
 #[test]fn healing_only_hits_and_multihits_restore_the_correct_bearer(){
  let d=Pokedex::load();let c=TypeChart::load();for mv in ["SONIC_BOOM","DOUBLE_KICK"]{for seed in 1..20{
   let mut b=setup(&d,seed,mv,false);b.player.hp=100;b.enemy.hp=500;
   b.player.ability=Some("AI_HEAL_DEALT".into());b.enemy.ability=Some("AI_HEAL_TAKEN".into());
   let pp=b.player.moves[0].1;let steps=b.plan_turn(&d,&c,mv);let damages=hits(&steps,mv);let n=damages.len()as u16;
   assert_eq!(b.player.hp,100+100*n);assert_eq!(b.enemy.hp,500-damages.iter().sum::<u16>()+250*n);
   assert_eq!(b.player.moves[0].1,pp-1);assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t)if t.contains("restored HP"))).count(),2*n as usize);
  }}
 }
 #[test]fn no_revival_and_doll_protect_zero_loss_excluded(){
  let d=Pokedex::load();let c=TypeChart::load();for mode in 0..5{let mv=if mode==3{"FALSE_SWIPE"}else{"TACKLE"};let mut b=setup(&d,7,mv,false);b.player.hp=100;b.enemy.hp=500;b.player.ability=Some("AI_HEAL_DEALT".into());b.enemy.ability=Some("AI_HEAL_TAKEN".into());
   match mode{0=>b.enemy_sub=1000,1=>{b.enemy.moves=vec![("PROTECT".into(),10)];b.enemy.speed=2000;},2=>b.enemy.hp=1,3=>b.enemy.hp=1,_=>{b.player.hp=1;b.enemy.ability=Some("ROUGH_SKIN".into());}}
   let steps=b.plan_turn(&d,&c,mv);if mode==2{assert_eq!(b.enemy.hp,0);assert_eq!(b.player.hp,200);}else if mode==4{assert_eq!(b.player.hp,0);}else{assert_eq!(b.player.hp,100);}
   assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t)if t.contains("restored HP"))).count(),usize::from(mode==2));
  }
 }
 #[test]fn threshold_rechecks_after_first_heal_and_entry_end_are_independent(){
  let d=Pokedex::load();let c=TypeChart::load();let mut b=setup(&d,7,"DOUBLE_KICK",false);b.enemy.hp=450;b.enemy.ability=Some("AI_HEAL_ALL".into());let steps=b.plan_turn(&d,&c,"DOUBLE_KICK");let damage=hits(&steps,"DOUBLE_KICK");assert_eq!(damage.len(),2);
  assert_eq!(b.enemy.hp,450-damage.iter().sum::<u16>()+250+50);
  let mut b=setup(&d,7,"SPLASH",false);b.player.hp=100;b.player.ability=Some("AI_HEAL_ENTRY".into());b.switchin_lines(true);assert_eq!(b.player.hp,250);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,250);
  b.player.hp=0;b.switchin_lines(true);assert_eq!(b.player.hp,0);
 }
}
'''
DOUBLE=BASE_DOUBLE[:BASE_DOUBLE.index(' #[test]')]+r'''
 #[test]fn doubles_healing_only_body_and_multi_hits_use_actual_slots(){
  let d=Pokedex::load();let c=TypeChart::load();for mv in ["SONIC_BOOM","DOUBLE_KICK"]{for seed in 1..20{
   let mut b=setup(&d,&c,seed,mv,false);b.player[0].mon.hp=100;b.enemy[0].mon.hp=500;b.player[0].mon.ability=Some("AI_HEAL_DEALT".into());b.enemy[0].mon.ability=Some("AI_HEAL_TAKEN".into());let pp=b.player[0].mon.moves[0].1;
   b.choose_action(&d,&c,0,mv,0);b.choose_action(&d,&c,1,"SPLASH",0);
   let n=b.animation_cues.iter().filter(|q|q.move_name==mv&&q.hit_result==Some(true)).count()as u16;ready(&mut b);
   assert_eq!(b.player[0].mon.hp,100+100*n);assert_eq!(b.player[0].mon.moves[0].1,pp-1);assert_eq!(b.player[1].mon.hp,1000);assert_eq!(b.enemy[1].mon.hp,1000);
   if mv=="SONIC_BOOM"{assert_eq!(b.enemy[0].mon.hp,500+230*n);}else if n>0{assert!(b.enemy[0].mon.hp>900);}
  }}
 }
 #[test]fn doubles_substitute_and_ko_guards(){
  let d=Pokedex::load();let c=TypeChart::load();for mode in 0..4{let mv=if mode==2{"FALSE_SWIPE"}else{"TACKLE"};let mut b=setup(&d,&c,7,mv,false);b.player[0].mon.hp=100;b.enemy[0].mon.hp=500;b.player[0].mon.ability=Some("AI_HEAL_DEALT".into());b.enemy[0].mon.ability=Some("AI_HEAL_TAKEN".into());
   match mode{0=>b.enemy[0].sub_hp=1000,1=>b.enemy[0].mon.hp=1,2=>b.enemy[0].mon.hp=1,_=>{b.player[0].mon.hp=1;b.enemy[0].mon.ability=Some("ROUGH_SKIN".into());}}
   b.choose_action(&d,&c,0,mv,0);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);
   assert_eq!(b.player[0].mon.hp,if mode==1{200}else if mode==3{0}else{100});if mode==1{assert_eq!(b.enemy[0].mon.hp,0);}
  }
 }
}
'''
SINGLE=SINGLE.replace('mod studio_multihit_runtime','mod '+TEST_FILTER)
DOUBLE=DOUBLE.replace('mod studio_multihit_runtime','mod '+TEST_FILTER)
