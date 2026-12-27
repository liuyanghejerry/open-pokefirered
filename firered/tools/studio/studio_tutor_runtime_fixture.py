import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn saved_tutor_compatibility_teaches_and_rejects_moves() {
  let mut game=FireRedGame::new("PalletTown").unwrap();
  game.party=vec![firered_data::Mon::new(&game.pokedex,"BULBASAUR",20,&["TACKLE"])];
  game.script_tutor_pick(0,0);
  assert!(game.party[0].moves.iter().any(|(m,pp)|m=="MEGA_PUNCH"&&*pp>0));assert_eq!(game.vars.get("VAR_RESULT"),1);
  game.script_tutor_pick(0,15);
  assert!(game.party[0].moves.iter().any(|(m,pp)|m=="FRENZY_PLANT"&&*pp>0));assert_eq!(game.vars.get("VAR_RESULT"),1);
  let before=game.party[0].moves.clone();game.script_tutor_pick(0,1);
  assert_eq!(game.party[0].moves,before);assert!(game.dialogue.is_some());
 }
}
'''
