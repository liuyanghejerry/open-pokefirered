"""Extend the real NPC battle fixture with new species data/resource assertions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def test(base):
    check=r'''
  assert_eq!(firered_data::pokedex::species_display_name("CUSTOM_RUNTIME_MOUSE"),"SPARK");
  let named=firered_data::Mon::new(&game.pokedex,"CUSTOM_RUNTIME_MOUSE",20,&["TACKLE"]);
  assert_eq!(named.species,"CUSTOM_RUNTIME_MOUSE");assert_eq!(named.display_name(),"SPARK");
  let cry=firered_data::cries::cry("CUSTOM_RUNTIME_MOUSE").unwrap();
  let expected=firered_data::cries::cry("RAICHU").unwrap();
  assert_eq!(cry.wav,expected.wav);assert_eq!(cry.cry_id,expected.cry_id);
  assert_eq!(cry.rate,expected.rate);assert!(cry.frames>0);
  let icons=firered_data::IconDb::load(&game.pokedex);
  assert_eq!(game.pokedex.species("CUSTOM_RUNTIME_MOUSE").unwrap().base_hp,70);
  assert_eq!(icons.front("CUSTOM_RUNTIME_MOUSE").unwrap(),icons.front("PIKACHU").unwrap());
  assert_eq!(icons.back("CUSTOM_RUNTIME_MOUSE").unwrap(),icons.back("PIKACHU").unwrap());
  assert_eq!(icons.icon("CUSTOM_RUNTIME_MOUSE").unwrap(),icons.icon("PIKACHU").unwrap());
  let growth=firered_data::Growth::load();
  assert_eq!(growth.initial_moveset_at_level("CUSTOM_RUNTIME_MOUSE",20),growth.initial_moveset_at_level("PIKACHU",20));
  assert_eq!(growth.exp_for_level("CUSTOM_RUNTIME_MOUSE",20),growth.exp_for_level("PIKACHU",20));
  for n in 1..=58 {assert_eq!(growth.can_learn_machine("CUSTOM_RUNTIME_MOUSE",n),growth.can_learn_machine("PIKACHU",n));}
'''
    base=base.replace('  game.party.push(',check+'  game.party.push(',1)
    needle=r'  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("battle.png").display())).unwrap();'
    assert needle in base
    ready=r'''  for _ in 0..1500 {
   if game.battle.as_ref().is_some_and(|b|b.debug_phase_is_menu()){break;}
   crate::debug_proto::run_script(&mut game,"tap A\nstep 2\n").unwrap();
  }
  assert!(game.battle.as_ref().is_some_and(|b|b.debug_phase_is_menu()));
  assert_eq!(game.battle.as_ref().unwrap().enemy.species,"CUSTOM_RUNTIME_MOUSE");
'''
    return base.replace(needle,ready+needle,1)
