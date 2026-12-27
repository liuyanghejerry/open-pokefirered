"""Saved encounter groups exercised through Surf steps, all rods and Rock Smash."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy

def plan(op,studio):
    water=copy.deepcopy(studio.read_record('encounters','VermilionCity')['value'])
    rows=lambda species,level,count:[dict(species=species,min_level=level,max_level=level) for _ in range(count)]
    water['water']=dict(rate=100,mons=rows('HORSEA',17,5))
    water['fishing']=dict(rate=100,mons=rows('MAGIKARP',11,2)+rows('GOLDEEN',22,3)+rows('SEAKING',33,5))
    rock=copy.deepcopy(studio.read_record('encounters','CeruleanCave_B1F')['value'])
    rock['rock_smash']=dict(rate=100,mons=rows('GEODUDE',19,5))
    return dict(summary='Authored water, rod and rock encounters',operations=[op('encounters.replace','VermilionCity',value=water),op('encounters.replace','CeruleanCave_B1F',value=rock)],notes=[])

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn drive(g:&mut FireRedGame,s:&str){crate::debug_proto::run_script(g,s).unwrap();}
 fn setup(map:&str,x:i32,y:i32)->FireRedGame {
  let mut g=FireRedGame::new(map).unwrap();
  g.party.push(firered_data::Mon::new(&g.pokedex,"BLASTOISE",100,&["TACKLE","SURF","ROCK_SMASH"]));
  drive(&mut g,&format!("teleport {x},{y}\n"));g
 }
 fn verify(mut g:FireRedGame,species:&str,level:u8,tag:&str){
  for _ in 0..1500 {
   if g.battle.as_ref().is_some_and(|b|b.debug_phase_is_menu()){break;}
   drive(&mut g,"tap A\nstep 2\n");
  }
  let battle=g.battle.as_ref().expect("authored field action starts battle");
  assert!(battle.trainer_id.is_none());assert_eq!(battle.enemy.species,species);assert_eq!(battle.enemy.level,level);
  assert!(battle.debug_phase_is_menu());
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  drive(&mut g,&format!("shot {}\n",output.join(format!("{tag}-battle.png")).display()));
  for _ in 0..4000 {if g.battle.is_none(){break;}drive(&mut g,"tap A\nstep 2\n");}
  drive(&mut g,"step 80\n");
  assert!(g.battle.is_none());assert!(!g.script_lock);assert!(g.fishing.is_none());assert!(g.script_run.is_none());
  std::fs::write(output.join(format!("{tag}-after.json")),serde_json::to_string_pretty(&g.debug_state()).unwrap()).unwrap();
  drive(&mut g,&format!("shot {}\n",output.join(format!("{tag}-after.png")).display()));
 }
 #[test] fn saved_water_group_triggers_from_surf_steps(){
  let mut g=setup("VermilionCity",1,2);g.surfing=true;
  assert_eq!(g.map.encounter_type_at(1,2),2);assert_eq!(g.map.encounter_type_at(2,2),2);
  for i in 0..20 {if g.battle.is_some(){break;}drive(&mut g,if i%2==0{"hold RIGHT 16\nstep 80\n"}else{"hold LEFT 16\nstep 80\n"});}
  verify(g,"HORSEA",17,"surf");
 }
 #[test] fn saved_rod_groups_trigger_from_bag_use(){
  for (rod,species,level,tag,max) in [("OLD_ROD","MAGIKARP",11,"old-rod",1),("GOOD_ROD","GOLDEEN",22,"good-rod",3),("SUPER_ROD","SEAKING",33,"super-rod",6)] {
   let mut g=setup("VermilionCity",1,1);g.actor.set_facing(Direction::Down);assert!(g.can_fish());
   let seed=(1..10000).find(|seed|{let mut r=firered_data::EncounterRng::new(*seed);r.next(max);r.next(10);r.next(2)==0}).unwrap();
   g.rng=firered_data::EncounterRng::new(seed);g.bag.add(rod,1);
   let index=g.bag.slots.iter().position(|(n,_)|n==rod).unwrap();assert!(g.use_bag_item_on(index,0).is_empty());assert!(g.fishing.is_some());
   for _ in 0..1000 {if g.fishing.as_ref().is_some_and(|f|f.step==10){break;}drive(&mut g,"step 1\n");}
   assert_eq!(g.fishing.as_ref().unwrap().step,10);drive(&mut g,"step 160\ntap A\nstep 100\n");
   verify(g,species,level,tag);
  }
 }
 #[test] fn saved_rock_group_triggers_after_break(){
  let mut g=setup("CeruleanCave_B1F",36,1);g.set_flag("FLAG_BADGE06_GET");
  drive(&mut g,"tap RIGHT\ntap A\n");
  for _ in 0..500 {if g.battle.is_some(){break;}drive(&mut g,"tap A\nstep 3\n");}
  verify(g,"GEODUDE",19,"rock-smash");
 }
}
'''
