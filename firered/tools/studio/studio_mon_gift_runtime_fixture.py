"""Once-only gift party/PC/full outcomes plus variable-level execution."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)]mod studio_mon_gift_runtime {
 use super::*;
 fn run(g:&mut FireRedGame,s:&str){crate::debug_proto::run_script(g,s).unwrap();}
 fn game()->FireRedGame{let mut g=FireRedGame::new("Custom_Mon_Gift").unwrap();g.party.clear();g}
 fn talk(g:&mut FireRedGame){run(g,"teleport 5,5\ntap UP\ntap A\nstep 160\n");}
 fn close(g:&mut FireRedGame){for _ in 0..200{if g.script_run.is_none(){break;}run(g,"tap A\nstep 10\n");}}
 fn claimed(g:&FireRedGame)->bool{let s=firered_data::object_scripts::get("Studio_Mon_Gift").unwrap();g.has_flag(s.stmts["Studio_Mon_Gift"][5].args[0])}
 fn fill_party(g:&mut FireRedGame){g.party=(0..6).map(|_|firered_data::Mon::new(&g.pokedex,"PIKACHU",5,&["TACKLE"])).collect();}
 fn check_mon(m:&firered_data::Mon){assert_eq!(m.species,"EEVEE");assert_eq!(m.level,25);assert_eq!(m.held_item.as_deref(),Some("POTION"));}
 #[test]fn party_gift_holds_item_and_repeat_save_restore_does_not_duplicate(){
  let mut g=game();talk(&mut g);assert!(g.dialogue.as_ref().unwrap().text().contains("new friend"));assert!(claimed(&g));assert_eq!(g.var_value("VAR_RESULT"),0);assert_eq!(g.party.len(),1);check_mon(&g.party[0]);close(&mut g);
  let out=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap());let path=out.join("mon-gift-save.json");g.save_to_file(&path).unwrap();let mut g=FireRedGame::load_from_file(&path).unwrap();talk(&mut g);assert!(g.dialogue.as_ref().unwrap().text().contains("already"));assert_eq!(g.party.len(),1);check_mon(&g.party[0]);close(&mut g);assert!(!g.script_lock);
 }
 #[test]fn full_party_sends_held_item_mon_to_pc(){let mut g=game();fill_party(&mut g);talk(&mut g);assert!(g.dialogue.as_ref().unwrap().text().contains("PC"));assert_eq!(g.var_value("VAR_RESULT"),1);assert!(claimed(&g));assert_eq!(g.party.len(),6);let m=g.pc_boxes.iter().flat_map(|b|&b.mons).find(|m|m.species=="EEVEE").unwrap();check_mon(m);close(&mut g);assert!(!g.script_lock);}
 #[test]fn all_full_does_not_claim_and_freeing_one_slot_allows_retry(){let mut g=game();fill_party(&mut g);for b in &mut g.pc_boxes{b.mons=(0..firered_data::save::PC_BOX_CAPACITY).map(|_|g.party[0].clone()).collect();}talk(&mut g);assert!(g.dialogue.as_ref().unwrap().text().contains("Make room"));assert_eq!(g.var_value("VAR_RESULT"),2);assert!(!claimed(&g));close(&mut g);g.pc_boxes[0].mons.pop();talk(&mut g);assert_eq!(g.var_value("VAR_RESULT"),1);assert!(claimed(&g));check_mon(g.pc_boxes.iter().flat_map(|b|&b.mons).find(|m|m.species=="EEVEE").unwrap());close(&mut g);assert!(!g.script_lock);}
 #[test]fn variable_and_hex_levels_resolve_and_runtime_values_are_bounded(){let mut g=game();for(token,value,expected)in[("VAR_STUDIO_GIFT_LEVEL",17,17),("0x19",0,25),("VAR_STUDIO_GIFT_LEVEL",0,1),("VAR_STUDIO_GIFT_LEVEL",500,100)]{g.party.clear();g.vars.set("VAR_STUDIO_GIFT_LEVEL",value);g.run_givemon(&["SPECIES_EEVEE",token,"ITEM_POTION"]);assert_eq!(g.party[0].level,expected);assert_eq!(g.party[0].held_item.as_deref(),Some("POTION"));}}
 #[test]fn legacy_two_argument_form_has_no_held_item(){let mut g=game();g.run_givemon(&["SPECIES_EEVEE","25"]);assert_eq!(g.party[0].level,25);assert_eq!(g.party[0].held_item,None);}
}
'''
