"""Isolated authored trainer battle runtime fixture, used by the verification CLI."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op,sight=0,double=False):
    ops=[op('trainer.create','Custom_Studio_Runtime_Trainer',template='YOUNGSTER_BEN',name='ALEX',party=[dict(species='RATTATA',level=2,iv=0,moves=['TAIL_WHIP'])])]
    ops += [op('text.create','Custom_Studio_Battle_'+key,value=text) for key,text in [('intro','Let us battle!$'),('defeat','You win!$'),('after','Good battle.$')]]
    ops += [op('script.trainer','Custom_Studio_Runtime_Script',trainer='Custom_Studio_Runtime_Trainer',intro='Custom_Studio_Battle_intro',defeat='Custom_Studio_Battle_defeat',after='Custom_Studio_Battle_after'),op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script='Custom_Studio_Runtime_Script',sight=sight)]
    if sight:ops.append(op('npc.update','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',changes=dict(x=4,y=11,movement_type='MOVEMENT_TYPE_FACE_DOWN')))
    if double:
        import json
        data=json.loads(ops[0]['args_json']);data['template']='RS_YOUNG_COUPLE';data['party']*=2;ops[0]=op('trainer.create','Custom_Studio_Runtime_Trainer',**data)
        ops.insert(1,op('text.create','Custom_Studio_Battle_not_enough',value='Need two healthy Pokemon.$'))
        for operation in ops:
            if operation['tool']=='script.trainer':
                args=json.loads(operation['args_json']);args['not_enough']='Custom_Studio_Battle_not_enough';operation['args_json']=json.dumps(args)
    return dict(summary='Isolated new trainer battle proof',operations=ops,notes=[])

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn saved_trainer_challenges_once_then_talks() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("PalletTown").unwrap();
  game.party.push(firered_data::Mon::new(&game.pokedex,"CHARIZARD",100,&["SCRATCH"]));
  crate::debug_proto::run_script(&mut game,"teleport 4,10\ntap LEFT\ntap A\nstep 160\n").unwrap();
  assert_eq!(game.battle.as_ref().expect("talk starts battle").trainer_id.as_deref(),Some("Custom_Studio_Runtime_Trainer"));
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("battle.png").display())).unwrap();
  for _ in 0..4000 {
   crate::debug_proto::run_script(&mut game,"tap A\nstep 2\n").unwrap();
   if game.defeated_trainers.iter().any(|t|t=="Custom_Studio_Runtime_Trainer")&&game.battle.is_none()&&game.script_run.is_none()&&game.dialogue.is_none(){break;}
  }
  std::fs::write(output.join("settled.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
  assert!(game.defeated_trainers.iter().any(|t|t=="Custom_Studio_Runtime_Trainer"));
  assert!(game.battle.is_none());assert!(game.script_run.is_none());assert!(!game.script_lock);
  crate::debug_proto::run_script(&mut game,"tap A\nstep 100\n").unwrap();
  assert!(game.battle.is_none(),"defeated trainer does not challenge again");
  let text=game.dialogue.as_ref().expect("postbattle dialogue").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
  assert_eq!(text,"Good battle.");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("after.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"tap A\nstep 40\n").unwrap();
  assert!(!game.script_lock);
  let before=game.actor.tile();crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(game.actor.tile(),before);
 }
}
'''


def sight_test():
    before=r'crate::debug_proto::run_script(&mut game,"teleport 4,10\ntap LEFT\ntap A\nstep 160\n").unwrap();'
    after=r'''crate::debug_proto::run_script(&mut game,"teleport 5,14\nstep 1\n").unwrap();
  assert!(game.sight_anim.is_none(),"off the facing ray");
  let trace=crate::debug_proto::run_script(&mut game,"teleport 4,14\nstep 200\n").unwrap();
  assert!(trace.iter().any(|r|r["st"].get("sight").is_some()),"sight ritual starts without interaction");
  let npc=game.npcs.iter().find(|n|n.script=="Custom_Studio_Runtime_Script").unwrap();
  assert_eq!(npc.tile(),(4,13),"trainer walks to adjacent tile");
  assert_eq!(game.battle.as_ref().unwrap().trainer_defeat_text.as_deref(),Some("You win!"));
  assert!(game.dialogue.is_some(),"authored intro is loaded on sight encounter");
  std::fs::write(output.join("sight-trace.json"),serde_json::to_string_pretty(&trace).unwrap()).unwrap();'''
    assert before in TEST
    return TEST.replace(before,after).replace('talk starts battle','sight starts battle').replace(r'"tap A\nstep 100\n"',r'"tap UP\ntap A\nstep 100\n"').replace('  assert!(game.battle.is_none(),"defeated trainer does not challenge again");','  assert!(game.battle.is_none(),"defeated trainer does not challenge again");\n  assert!(game.check_sight_trainer().is_none(),"defeated trainers cannot spot player again");')


def double_test():
    source=TEST.replace('game.battle','game.double_battle')
    initial='  game.party.push(firered_data::Mon::new(&game.pokedex,"CHARIZARD",100,&["SCRATCH"]));'
    guard=r'''  let mut egg=firered_data::Mon::new(&game.pokedex,"TOGEPI",5,&["GROWL"]);egg.is_egg=true;game.party.push(egg);
  crate::debug_proto::run_script(&mut game,"teleport 4,10\ntap LEFT\ntap A\nstep 100\n").unwrap();
  assert!(game.battle.is_none() && game.double_battle.is_none(),"one healthy mon and an egg cannot start either battle mode");
  std::fs::write(output.join("not-enough-state.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
  let text=game.dialogue.as_ref().expect("not-enough dialogue").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
  assert_eq!(text,"Need two healthy Pokemon.");assert!(game.script_run.is_none());assert!(!game.script_lock);
  crate::debug_proto::run_script(&mut game,"tap A\nstep 40\n").unwrap();
  let mut fainted=firered_data::Mon::new(&game.pokedex,"RATTATA",5,&["TACKLE"]);fainted.hp=0;game.party.push(fainted);
  game.party.push(firered_data::Mon::new(&game.pokedex,"CHARIZARD",100,&["SCRATCH"]));'''
    source=source.replace(initial,initial+'\n'+guard)
    needle='  crate::debug_proto::run_script(&mut game,&format!("shot {}\\n",output.join("battle.png").display())).unwrap();'
    assert needle in source
    source=source.replace(needle,'  assert_eq!(game.double_battle.as_ref().unwrap().slot_party_index,[0,3]);\n'+needle)
    return source


def double_sight_test():
    source=double_test()
    source=source.replace(r'"teleport 4,10\ntap LEFT\ntap A\nstep 100\n"',r'"teleport 4,12\ntap UP\nstep 20\ntap A\nstep 100\n"')
    source=source.replace(r'crate::debug_proto::run_script(&mut game,"teleport 4,10\ntap LEFT\ntap A\nstep 160\n").unwrap();',r'''let trace=crate::debug_proto::run_script(&mut game,"teleport 4,14\nstep 200\n").unwrap();
  assert!(trace.iter().any(|r|r["st"].get("sight").is_some()));
  assert_eq!(game.npcs.iter().find(|n|n.script=="Custom_Studio_Runtime_Script").unwrap().tile(),(4,13));''')
    return source.replace(r'"tap A\nstep 100\n"',r'"tap UP\nstep 20\ntap A\nstep 100\n"').replace('  assert!(game.double_battle.is_none(),"defeated trainer does not challenge again");','  assert!(game.double_battle.is_none(),"defeated trainer does not challenge again");\n  assert!(game.check_sight_trainer().is_none());')


def custom_move_test():
    source=TEST.replace('&["SCRATCH"]','&["CUSTOM_RUNTIME_STRIKE"]')
    source=source.replace('  let mut game=FireRedGame::new("PalletTown").unwrap();','''  let mut game=FireRedGame::new("PalletTown").unwrap();
  assert_eq!(game.pokedex.move_("CUSTOM_RUNTIME_STRIKE").unwrap().power,80);
  assert_eq!(game.pokedex.move_by_id(game.pokedex.moves_count()-1).unwrap().name,"CUSTOM_RUNTIME_STRIKE");
  assert!(firered_data::move_anims::MoveAnimsDb::shared().script_for("CUSTOM_RUNTIME_STRIKE").is_some());''')
    source=source.replace('  assert!(!game.script_lock);','''  assert!(!game.script_lock);
  assert_eq!(game.party[0].moves[0].0,"CUSTOM_RUNTIME_STRIKE");
  assert!(game.party[0].moves[0].1<35,"custom move spent PP during a real winning battle");''')
    return source
