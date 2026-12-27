"""Author progression through Studio, then exercise the compiled game consumers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
VALUE=dict(rate='GROWTH_FAST',learnset=[dict(level=1,move='TACKLE'),dict(level=10,move='THUNDERBOLT')],
           evolutions=[dict(kind='EVO_LEVEL',param='25',to='RAICHU')],machines=[1,32,33,58])

def test(base):
    start=base.index('  assert_eq!(growth.initial_moveset_at_level(')
    end=base.index('\n',base.index('  for n in 1..=58 ',start))
    return base[:start]+r'''
  let species="CUSTOM_RUNTIME_MOUSE";
  assert_eq!(growth.initial_moveset_at_level(species,9),vec!["TACKLE"]);
  assert_eq!(growth.initial_moveset_at_level(species,10),vec!["TACKLE","THUNDERBOLT"]);
  assert_eq!(growth.exp_for_level(species,20),6400);
  for n in 1..=58 {assert_eq!(growth.can_learn_machine(species,n),[1,32,33,58].contains(&n));}
  assert_eq!(game.pokedex.species(species).unwrap().tmhm,Some([2147483649,33554433]));
  let mut learner=firered_data::Mon::new(&game.pokedex,species,9,&["TACKLE"]);
  let (learned,pending)=growth.apply_level_up_asking(&mut learner,&game.pokedex,10);
  assert_eq!(learned,vec!["THUNDERBOLT"]);assert!(pending.is_empty());
  assert!(learner.moves.iter().any(|(m,pp)|m=="THUNDERBOLT"&&*pp>0));
  growth.apply_level_up(&mut learner,&game.pokedex,24);
  assert_eq!(growth.evolve_normal_target(&learner),None);
  growth.apply_level_up(&mut learner,&game.pokedex,25);
  assert_eq!(growth.evolve_normal_target(&learner),Some("RAICHU".to_string()));
  growth.evolve_to(&mut learner,&game.pokedex,"RAICHU");
  assert_eq!(learner.species,"RAICHU");assert_eq!(learner.level,25);
  assert!(learner.moves.iter().any(|(m,_)|m=="THUNDERBOLT"));
''' + base[end:]
