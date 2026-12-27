"""Exercise bag-full, successful gift, repeat interaction and save restoration."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_gifts

NAME='Custom_Runtime_Gift'
ITEM='CUSTOM_RUNTIME_GIFT_POTION'

def plan(op):
    return dict(summary='One-time authored gift runtime proof',notes=[],operations=[
        op('record.patch','map-scripts:PalletTown_OnTransition',path=['stmts','PalletTown_EventScript_SetSignLadyPos',1,1,1],value='7'),
        op('item.create',ITEM,template='POTION'),
        op('text.create','Gift_Received',value='Here are two potions.$'),
        op('text.create','Gift_After',value='You already received your gift.$'),
        op('text.create','Gift_Full',value='Please make room in your bag.$'),
        op('script.gift',NAME,item=ITEM,quantity=2,received='Gift_Received',after='Gift_After',full='Gift_Full'),
        op('npc.update','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',changes=dict(movement_type='MOVEMENT_TYPE_FACE_RIGHT',x=3,y=10)),
        op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script=NAME)])

def test():
    flag=studio_gifts.script(NAME,ITEM,2,'Gift_Received','Gift_After','Gift_Full')['stmts'][NAME][5][1][0]
    return TEST.replace('@FLAG@',flag)

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn talk(game:&mut FireRedGame)->String {
  let (x,y)=game.npcs.iter().find(|n|n.script=="Custom_Runtime_Gift").expect("gift NPC exists").tile();
  crate::debug_proto::run_script(game,&format!("teleport {},{}\ntap LEFT\ntap A\nstep 160\n",x+1,y)).unwrap();
  assert!(game.script_lock,"gift state: {}",serde_json::to_string(&game.debug_state()).unwrap());
  game.dialogue.as_ref().expect("gift dialogue opens").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ")
 }
 fn close(game:&mut FireRedGame){
  crate::debug_proto::run_script(game,"tap A\nstep 40\n").unwrap();
  assert!(game.dialogue.is_none());assert!(game.script_run.is_none());assert!(!game.script_lock);
 }
 #[test] fn saved_gift_is_retryable_and_persistent() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("PalletTown").unwrap();
  let item="CUSTOM_RUNTIME_GIFT_POTION";
  assert!(game.bag.add(item,998));
  assert_eq!(talk(&mut game),"Please make room in your bag.");
  assert_eq!(game.bag.count(item),998);assert!(!game.has_flag("@FLAG@"));
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("full.png").display())).unwrap();
  close(&mut game);assert!(game.bag.take(item));
  assert_eq!(talk(&mut game),"Here are two potions.");
  assert_eq!(game.bag.count(item),999);assert!(game.has_flag("@FLAG@"));
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("received.png").display())).unwrap();
  close(&mut game);
  assert_eq!(talk(&mut game),"You already received your gift.");
  assert_eq!(game.bag.count(item),999);close(&mut game);
  let save=output.join("gift-save.json");game.save_to_file(&save).unwrap();
  let mut restored=FireRedGame::load_from_file(&save).unwrap();
  assert_eq!(restored.npcs.iter().find(|n|n.script=="Custom_Runtime_Gift").unwrap().tile(),(7,15),"saved map entry script repositions NPC on load");
  assert!(restored.has_flag("@FLAG@"));assert_eq!(restored.bag.count(item),999);
  assert!(restored.bag.take(item));assert!(restored.bag.take(item));
  assert_eq!(talk(&mut restored),"You already received your gift.");
  assert_eq!(restored.bag.count(item),997,"making room after reloading does not grant a second gift");
  crate::debug_proto::run_script(&mut restored,&format!("shot {}\n",output.join("restored.png").display())).unwrap();
  close(&mut restored);
  let before=restored.actor.tile();crate::debug_proto::run_script(&mut restored,"hold DOWN 16\nstep 20\n").unwrap();
  assert_ne!(restored.actor.tile(),before);
  std::fs::write(output.join("restored.json"),serde_json::to_string_pretty(&restored.debug_state()).unwrap()).unwrap();
 }
}
'''
