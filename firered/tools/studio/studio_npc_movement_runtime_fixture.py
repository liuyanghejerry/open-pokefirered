"""Authored patrol, wandering, and route NPCs obey native movement rules."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    return dict(operations=[op('map.create','Custom_NpcMovement',template='PalletTown',width=12,height=12,fill=0x3001),
        op('record.patch','maps:Custom_NpcMovement',path=['blocks',40],value=0x3401),
        op('text.create','Movement_Text',value='Hello.$'),op('script.dialogue','Movement_Script',text='Movement_Text'),
        op('npc.create','Custom_NpcMovement',local_id='LOCALID_PATROL',graphics_id='OBJ_EVENT_GFX_BOY',x=6,y=6,script='Movement_Script',movement_type='MOVEMENT_TYPE_WALK_LEFT_AND_RIGHT',movement_range_x=2,movement_range_y=0),
        op('npc.create','Custom_NpcMovement',local_id='LOCALID_WANDER',graphics_id='OBJ_EVENT_GFX_LITTLE_GIRL',x=9,y=9,script='Movement_Script',movement_type='MOVEMENT_TYPE_WANDER_AROUND',movement_range_x=1,movement_range_y=1),
        op('npc.create','Custom_NpcMovement',local_id='LOCALID_BLOCKED',graphics_id='OBJ_EVENT_GFX_BOY',x=6,y=3,script='Movement_Script',movement_type='MOVEMENT_TYPE_WALK_LEFT_AND_RIGHT',movement_range_x=2,movement_range_y=0),
        op('npc.create','Custom_NpcMovement',local_id='LOCALID_ROUTE',graphics_id='OBJ_EVENT_GFX_BOY',x=2,y=9,script='Movement_Script',movement_type='MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_DOWN_LEFT',movement_range_x=1,movement_range_y=1)])
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn authored_npc_movement_respects_ranges_and_collision(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_NpcMovement").unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 1,1\n").unwrap();
  let mut patrol=std::collections::BTreeSet::new();let mut wander=std::collections::BTreeSet::new();let mut route=std::collections::BTreeSet::new();let mut route_steps=vec![(2,9)];
  for _ in 0..600 {
   crate::debug_proto::run_script(&mut game,"step 8\n").unwrap();
   let p=game.npcs[0].tile();let w=game.npcs[1].tile();
   assert!((4..=6).contains(&p.0)&&p.1==6,"patrol must respect authored radius and wall: {p:?}");
   assert!((8..=10).contains(&w.0)&&(8..=10).contains(&w.1),"wander must stay in radius: {w:?}");
   let blocked=game.npcs[2].tile();assert!((5..=6).contains(&blocked.0)&&blocked.1==3,"blocked patrol must wait before wall: {blocked:?}");
   let r=game.npcs[3].tile();assert!((1..=3).contains(&r.0)&&(8..=10).contains(&r.1),"route stays in bounds: {r:?}");route.insert(r);if route_steps.last()!=Some(&r){route_steps.push(r);}
   patrol.insert(p);wander.insert(w);
  }
  assert!(patrol.contains(&(4,6))&&patrol.contains(&(6,6)),"patrol travels both directions: {patrol:?}");
  // The native home-axis shortcut returns at y=9 rather than continuing to y=10.
  let cycle=[(2,9),(2,8),(3,8),(3,9)];
  assert_eq!(route,cycle.into_iter().collect(),"route covers the authored loop");
  assert!(route_steps.len()>=9,"route completes at least two loops: {route_steps:?}");
  for (i,position) in route_steps.iter().enumerate(){assert_eq!(*position,cycle[i%4],"route follows authored direction order at step {i}");}
  assert!(wander.len()>2,"wander moved: {wander:?}");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("movement.png").display())).unwrap();
  std::fs::write(output.join("route-steps.json"),serde_json::to_string_pretty(&route_steps).unwrap()).unwrap();
  std::fs::write(output.join("visited.json"),serde_json::to_string_pretty(&(patrol,wander,route)).unwrap()).unwrap();
 }
}
'''
