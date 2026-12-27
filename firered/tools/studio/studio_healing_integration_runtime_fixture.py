"""Actual saved healing definitions through switch hazards and delayed turns."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from studio_multihit_runtime_fixture import SINGLE as BS,DOUBLE as BD
TEST_FILTER='studio_healing_integration_runtime'
SCOPE='Saved Codex healing definitions: real player/enemy switching with 0..3 Spikes layers, fatal hazards, delayed landing timing/substitute/KO, single and double battles.'
SINGLE=BS[:BS.index(' #[test]')].replace('&[mv])','&[mv,"SPLASH"])')+r'''
 #[test]fn voluntary_switch_heals_only_after_surviving_hazards(){
 let d=Pokedex::load();let c=TypeChart::load();for layers in 0..=3{let mut b=setup(&d,7,"SPLASH",false);let mut m=Mon::new(&d,"RATTATA",30,&["SPLASH"]);m.hp=500;m.max_hp=1000;m.ability=Some("AI_HEAL_ENTRY".into());b.party.push(m);b.origin.push(1);b.sent_in.push(false);b.enemy_spikes=layers;b.pending_switch=Some(1);let steps=b.plan_turn(&d,&c,"SPLASH");let bill=if layers==0{0}else{1000/((5-layers as u16)*2)};assert_eq!(b.player.hp,650-bill,"layers{layers}");assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t)if t.contains("restored HP"))).count(),1);}
 }
 #[test]fn enemy_switch_heals_survivor_but_not_hazard_ko(){
 let d=Pokedex::load();for hp in [100,500]{let mut b=setup(&d,7,"SPLASH",false);let mut m=Mon::new(&d,"RATTATA",30,&["SPLASH"]);m.hp=hp;m.max_hp=1000;m.ability=Some("AI_HEAL_ENTRY".into());b.enemy_queue.push(m);b.player_spikes=1;let steps=b.enemy_switch_steps(&d,0);if hp==500{assert_eq!(b.enemy.hp,525);}else{assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(t)if t.contains("restored HP"))));}}
 }
 #[test]fn delayed_healing_occurs_at_landing_only_and_respects_substitute_and_ko(){
 let d=Pokedex::load();let c=TypeChart::load();for mode in 0..3{let mut b=setup(&d,5,"FUTURE_SIGHT",false);let mut plain=setup(&d,5,"FUTURE_SIGHT",false);for x in [&mut b,&mut plain]{x.player.hp=100;x.enemy.hp=500;}b.player.ability=Some("AI_HEAL_DEALT".into());b.enemy.ability=Some("AI_HEAL_TAKEN".into());for mv in ["FUTURE_SIGHT","SPLASH"]{b.plan_turn(&d,&c,mv);plain.plan_turn(&d,&c,mv);assert_eq!(b.player.hp,100);assert_eq!(b.enemy.hp,500);}for x in [&mut b,&mut plain]{if mode==1{x.enemy_sub=1;}if mode==2{x.enemy.hp=1;}}let steps=b.plan_turn(&d,&c,"SPLASH");plain.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,if mode==1{100}else{200});assert_eq!(b.enemy.hp,plain.enemy.hp+if mode==0{250}else{0});assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t)if t.contains("restored HP"))).count(),if mode==0{2}else if mode==1{0}else{1});}
 }
}
'''
DOUBLE=BD[:BD.index(' #[test]')].replace('&[mv])','&[mv,"SPLASH"])')+r'''
 fn turn(b:&mut DoubleBattle,d:&Pokedex,c:&TypeChart,mv:&str){b.choose_action(d,c,0,mv,0);b.choose_action(d,c,1,"SPLASH",0);ready(b);}
 #[test]fn doubles_switch_hazard_then_heal_and_no_revival(){let d=Pokedex::load();let c=TypeChart::load();for hp in [100,500]{for layers in 0..=3{let mut b=setup(&d,&c,7,"SPLASH",false);let mut m=Mon::new(&d,"RATTATA",30,&["SPLASH"]);m.hp=hp;m.max_hp=1000;m.ability=Some("AI_HEAL_ENTRY".into());b.player_party.push(m);b.spikes[0]=layers;b.choose_switch(&d,&c,0,2);b.choose_action(&d,&c,1,"SPLASH",0);ready(&mut b);let bill=if layers==0{0}else{1000/((5-layers as u16)*2)};if hp<=bill{assert_eq!(b.player_party[2].hp,0,"hazard victim stays fainted even after replacement");assert_ne!(b.slot_party_index[0],2);assert!(!b.messages.iter().any(|t|t.contains("restored HP")));}else{assert_eq!(b.player[0].mon.hp,hp-bill+150,"hp{hp} layers{layers}");}assert_eq!(b.player[1].mon.hp,1000);}}}
 #[test]fn doubles_delayed_healing_uses_current_living_bearers(){let d=Pokedex::load();let c=TypeChart::load();for mode in 0..3{let mut b=setup(&d,&c,5,"FUTURE_SIGHT",false);let mut plain=setup(&d,&c,5,"FUTURE_SIGHT",false);for x in [&mut b,&mut plain]{x.player[0].mon.hp=100;x.enemy[0].mon.hp=500;}b.player[0].mon.ability=Some("AI_HEAL_DEALT".into());b.enemy[0].mon.ability=Some("AI_HEAL_TAKEN".into());for mv in ["FUTURE_SIGHT","SPLASH"]{turn(&mut b,&d,&c,mv);turn(&mut plain,&d,&c,mv);assert_eq!(b.player[0].mon.hp,100);assert_eq!(b.enemy[0].mon.hp,500);}for x in [&mut b,&mut plain]{if mode==1{x.enemy[0].sub_hp=1;}if mode==2{x.enemy[0].mon.hp=1;}}turn(&mut b,&d,&c,"SPLASH");turn(&mut plain,&d,&c,"SPLASH");assert_eq!(b.player[0].mon.hp,if mode==1{100}else{200});assert_eq!(b.enemy[0].mon.hp,plain.enemy[0].mon.hp+if mode==0{250}else{0});assert_eq!(b.player[1].mon.hp,1000);assert_eq!(b.enemy[1].mon.hp,1000);}}
}
'''
SINGLE=SINGLE.replace('mod studio_multihit_runtime','mod '+TEST_FILTER)
DOUBLE=DOUBLE.replace('mod studio_multihit_runtime','mod '+TEST_FILTER)
