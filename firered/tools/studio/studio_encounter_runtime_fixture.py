"""Verify authored encounters through actual overworld steps and wild battle."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op,studio):
    definitions=studio.studio_terrain.definitions(studio.map_info('PalletTown'))[1]
    grass=next(tile for tile,attr in definitions.items() if attr&511==2)
    rows=lambda count:[dict(species='CUSTOM_WILD_SPARK',min_level=3,max_level=7) for _ in range(count)]
    return dict(summary='New species and wild map encounter proof',notes=[],operations=[
        op('species.create','CUSTOM_WILD_SPARK',template='PIKACHU',changes=dict(display='SPARK')),
        op('map.create','Custom_Runtime_Grassland',template='PalletTown',width=12,height=10,fill=grass|0x3000),
        op('encounters.replace','Custom_Runtime_Grassland',value=dict(rate=100,mons=rows(12),water=dict(rate=100,mons=rows(5)),fishing=dict(rate=100,mons=rows(10)),rock_smash=dict(rate=100,mons=rows(5))))])

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn saved_encounters_start_a_wild_battle() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_Runtime_Grassland").unwrap();
  game.party.push(firered_data::Mon::new(&game.pokedex,"CHARIZARD",100,&["SCRATCH"]));
  crate::debug_proto::run_script(&mut game,"teleport 3,3\n").unwrap();
  assert_eq!(game.map.encounter_type_at(3,3),1);
  for i in 0..40 {
   if game.battle.is_some(){break;}
   let direction=if i%2==0 {"RIGHT"} else {"LEFT"};
   crate::debug_proto::run_script(&mut game,&format!("hold {} 16\nstep 80\n",direction)).unwrap();
  }
  let battle=game.battle.as_ref().expect("walking in authored grass starts battle");
  assert!(battle.trainer_id.is_none());assert_eq!(battle.enemy.species,"CUSTOM_WILD_SPARK");
  assert!((3..=7).contains(&battle.enemy.level));assert_eq!(battle.enemy.display_name(),"SPARK");
  for _ in 0..1500 {
   if game.battle.as_ref().is_some_and(|b|b.debug_phase_is_menu()){break;}
   crate::debug_proto::run_script(&mut game,"tap A\nstep 2\n").unwrap();
  }
  assert!(game.battle.as_ref().is_some_and(|b|b.debug_phase_is_menu()));
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("wild-battle.png").display())).unwrap();
  std::fs::write(output.join("battle.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
  for _ in 0..4000 {
   if game.battle.is_none(){break;}
   crate::debug_proto::run_script(&mut game,"tap A\nstep 2\n").unwrap();
  }
  assert!(game.battle.is_none());assert!(!game.script_lock);
  assert_eq!(game.map.name(),"Custom_Runtime_Grassland");
  crate::debug_proto::run_script(&mut game,&format!("step 60\nshot {}\n",output.join("after.png").display())).unwrap();
  std::fs::write(output.join("after.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
 }
}
'''
