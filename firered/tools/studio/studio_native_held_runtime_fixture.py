"""Original native source held items and unchanged actual Codex edit in combat."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
SINGLE=r'''
#[cfg(test)]mod studio_native_held_runtime {
 use super::*;
 fn party(d:&Pokedex)->Vec<Mon>{firered_data::TrainerDb::load().build_party(d,"BLACK_BELT_KOICHI")}
 fn battle(d:&Pokedex,enemy:Mon)->Battle{let mut b=Battle::new(d,vec![Mon::new(d,"RATTATA",30,&["SPLASH"])],"MAGIKARP",30,7);b.player.hp=1000;b.player.max_hp=1000;b.player.speed=1000;b.player.ability=None;b.enemy=enemy;b.enemy.ability=None;b.enemy.speed=1;b}
 #[test]fn restored_original_second_member_and_actual_codex_first_member_reach_factory(){let d=Pokedex::load();let p=party(&d);assert_eq!(p.len(),2);assert_eq!((p[0].species.as_str(),p[0].level,p[0].held_item.as_deref()),("HITMONLEE",37,Some("LEFTOVERS")));assert_eq!((p[1].species.as_str(),p[1].level,p[1].held_item.as_deref()),("HITMONCHAN",37,Some("BLACK_BELT")));}
 #[test]fn saved_codex_leftovers_edit_heals_in_actual_single_turn(){let d=Pokedex::load();let c=TypeChart::load();let mut b=battle(&d,party(&d).remove(0));b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.hp=b.enemy.max_hp/2;let hp=b.enemy.hp;let heal=(b.enemy.max_hp/16).max(1);b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.enemy.hp,hp+heal);assert_eq!(b.enemy.held_item.as_deref(),Some("LEFTOVERS"));}
 #[test]fn restored_black_belt_increases_fighting_damage_in_actual_turn(){let d=Pokedex::load();let c=TypeChart::load();let mut mon=party(&d).remove(1);assert_eq!(mon.held_item.as_deref(),Some("BLACK_BELT"));mon.moves=vec![("BRICK_BREAK".into(),15)];let mut bare=mon.clone();bare.held_item=None;let mut b=battle(&d,mon);let mut p=battle(&d,bare);b.plan_turn(&d,&c,"SPLASH");p.plan_turn(&d,&c,"SPLASH");assert!(b.player.hp<p.player.hp,"native held Black Belt must increase damage: {} vs {}",b.player.hp,p.player.hp);}
}
'''
DOUBLE=r'''
#[cfg(test)]mod studio_native_held_runtime {
 use super::*;
 #[test]fn native_party_and_saved_codex_held_edit_heal_only_the_correct_double_slot(){let d=Pokedex::load();let c=TypeChart::load();let party=vec![Mon::new(&d,"RATTATA",30,&["SPLASH"]),Mon::new(&d,"MAGIKARP",30,&["SPLASH"])];let enemies=firered_data::TrainerDb::load().build_party(&d,"BLACK_BELT_KOICHI");let mut b=DoubleBattle::new_trainer(&d,&party,"BLACK_BELT_KOICHI","KOICHI",10,enemies,7);settle_intro(&mut b,&d,&c);for mon in b.player.iter_mut().chain(b.enemy.iter_mut()){mon.mon.ability=None;mon.mon.moves=vec![("SPLASH".into(),40)];mon.mon.hp=mon.mon.max_hp/2;}let hp=[b.enemy[0].mon.hp,b.enemy[1].mon.hp];let heal=(b.enemy[0].mon.max_hp/16).max(1);b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);assert_eq!(b.enemy[0].mon.hp,hp[0]+heal);assert_eq!(b.enemy[1].mon.hp,hp[1]);assert_eq!(b.enemy[0].mon.held_item.as_deref(),Some("LEFTOVERS"));assert_eq!(b.enemy[1].mon.held_item.as_deref(),Some("BLACK_BELT"));}
}
'''
