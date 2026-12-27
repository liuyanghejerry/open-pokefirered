import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    script='Custom_Studio_Runtime_Shop'
    return dict(operations=[op('shop.stock','PalletTown',label='Studio_Runtime_Items',items=['POTION','ANTIDOTE']),op('script.program',script,stmts={script:[['lock',[]],['faceplayer',[]],['pokemart',['Studio_Runtime_Items']],['release',[]],['end',[]]]}),op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script=script)])
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn saved_shop_sells_and_releases_control() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("PalletTown").unwrap();game.money=5000;
  crate::debug_proto::run_script(&mut game,"teleport 4,10\ntap LEFT\ntap A\nstep 40\n").unwrap();
  assert_eq!(game.shop.as_ref().expect("shop opened").debug_stock(),&["POTION".to_string(),"ANTIDOTE".to_string()]);
  assert!(game.script_lock);
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("shop.png").display())).unwrap();
  let before=game.bag.count("POTION");
  crate::debug_proto::run_script(&mut game,"tap A\nstep 8\ntap A\nstep 8\ntap A\nstep 8\n").unwrap();
  assert_eq!(game.bag.count("POTION"),before+1);assert_eq!(game.money,4700);
  crate::debug_proto::run_script(&mut game,"tap B\nstep 8\ntap B\nstep 40\n").unwrap();
  assert!(game.shop.is_none());assert!(!game.script_lock);assert!(game.script_run.is_none());
  let before=game.actor.tile();crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(game.actor.tile(),before);
  std::fs::write(output.join("released.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
 }
}
'''
