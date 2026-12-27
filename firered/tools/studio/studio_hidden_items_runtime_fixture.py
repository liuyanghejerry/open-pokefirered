"""Authored hidden pickups: capacity, underfoot rules and persistent flags."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import hashlib

def plan(op):
    return dict(operations=[op('map.create','Custom_HiddenLoot',template='PalletTown',width=12,height=10,fill=0x3001),
        op('hidden-item.create','Custom_HiddenLoot',id='POTION_CACHE',item='POTION',x=3,y=4,quantity=2),
        op('hidden-item.create','Custom_HiddenLoot',id='UNDERFOOT_CACHE',item='ANTIDOTE',x=7,y=4,quantity=3,underfoot=True)])

def test():
    flag=lambda name:'FLAG_STUDIO_HIDDEN_'+hashlib.sha256(('Custom_HiddenLoot:'+name).encode()).hexdigest()[:24].upper()
    return TEST.replace('@POTION@',flag('POTION_CACHE')).replace('@UNDERFOOT@',flag('UNDERFOOT_CACHE'))

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn interact(game:&mut FireRedGame){game.notice=None;crate::debug_proto::run_script(game,"tap A\nstep 10\n").unwrap();}
 #[test] fn hidden_pickups_retry_underfoot_and_persist(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_HiddenLoot").unwrap();
  assert!(game.bag.add("POTION",998-game.bag.count("POTION")));
  game.teleport(2,4);game.actor.set_facing(Direction::Right);interact(&mut game);
  assert_eq!(game.bag.count("POTION"),998);assert!(!game.has_flag("@POTION@"));
  assert!(game.notice.as_deref().unwrap_or("").contains("no room"));
  assert!(game.bag.take("POTION"));interact(&mut game);
  assert_eq!(game.bag.count("POTION"),999);assert!(game.has_flag("@POTION@"));
  assert!(game.bag.take("POTION"));interact(&mut game);assert_eq!(game.bag.count("POTION"),998,"collected loot is not duplicated");
  let before=game.bag.count("ANTIDOTE");game.teleport(6,4);game.actor.set_facing(Direction::Right);interact(&mut game);
  assert_eq!(game.bag.count("ANTIDOTE"),before);assert!(!game.has_flag("@UNDERFOOT@"),"cannot collect underfoot item from adjacent tile");
  game.teleport(7,4);interact(&mut game);assert_eq!(game.bag.count("ANTIDOTE"),before+3);assert!(game.has_flag("@UNDERFOOT@"));
  let save=output.join("hidden-save.json");game.save_to_file(&save).unwrap();let mut loaded=FireRedGame::load_from_file(&save).unwrap();
  assert!(loaded.has_flag("@POTION@"));assert!(loaded.has_flag("@UNDERFOOT@"));
  loaded.teleport(2,4);loaded.actor.set_facing(Direction::Right);interact(&mut loaded);assert_eq!(loaded.bag.count("POTION"),998);
  assert!(!loaded.script_lock);
  crate::debug_proto::run_script(&mut loaded,&format!("shot {}\n",output.join("collected.png").display())).unwrap();
  let mut native=FireRedGame::new("Route10").unwrap();native.teleport(10,18);native.actor.set_facing(Direction::Down);interact(&mut native);
  assert_eq!(native.bag.count("SUPER_POTION"),1);assert!(native.has_flag("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION"));
 }
}
'''
