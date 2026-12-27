"""Whole-map shift keeps terrain, event identities and actual interactions aligned."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import hashlib

def plan(op):
    a,b='Custom_ShiftA','Custom_ShiftB'
    return dict(operations=[*[op('map.create',name,template='PalletTown',width=8,height=8,fill=0x3001) for name in (a,b)],
        op('text.create','Shift_Runtime_Text',value='Shifted.$'),op('script.dialogue','Shift_Runtime_Script',text='Shift_Runtime_Text'),
        op('npc.create',a,local_id='LOCALID_SHIFT_RUNTIME',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=3,script='Shift_Runtime_Script'),
        op('event.create',a,kind='sign',x=2,y=2,script='Shift_Runtime_Script'),op('event.create',a,kind='trigger',x=1,y=2,script='Shift_Runtime_Script'),
        op('hidden-item.create',a,id='SHIFT_LOOT',item='POTION',x=6,y=6,quantity=2),
        op('record.patch','maps:'+a,path=['blocks',7],value=0x6c01),
        op('record.patch','maps:'+a,path=['blocks',38],value=0x30a9),op('record.patch','maps:'+b,path=['blocks',18],value=0x30a9),
        op('warp.connect',a,destination=b,x=6,y=4,dest_x=2,dest_y=2)])

def revision_plan(op):return dict(operations=[op('map.shift','Custom_ShiftA',dx=2,dy=1)])
def test():return TEST.replace('@FLAG@','FLAG_STUDIO_HIDDEN_'+hashlib.sha256(b'Custom_ShiftA:SHIFT_LOOT').hexdigest()[:24].upper())
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn close(game:&mut FireRedGame){assert!(game.dialogue.is_some());crate::debug_proto::run_script(game,"tap A\nstep 40\n").unwrap();assert!(!game.script_lock);}
 #[test] fn shifted_map_events_work_at_new_positions(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_ShiftB").unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 1,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_ShiftA");assert_eq!(game.actor.tile().0,0,"inbound warp lands at wrapped exit");
  assert_eq!(game.npcs[0].tile(),(5,4));assert_eq!(game.npcs[0].local_id_num,1);
  assert!(game.map.is_blocked(1,1));assert!(!game.map.is_blocked(7,0));
  game.teleport(4,4);game.actor.set_facing(Direction::Right);crate::debug_proto::run_script(&mut game,"tap A\nstep 160\n").unwrap();close(&mut game);
  game.teleport(4,4);game.actor.set_facing(Direction::Up);crate::debug_proto::run_script(&mut game,"tap A\nstep 160\n").unwrap();close(&mut game);
  crate::debug_proto::run_script(&mut game,"teleport 2,3\nhold RIGHT 16\nstep 160\n").unwrap();close(&mut game);
  let count=game.bag.count("POTION");game.teleport(1,7);game.actor.set_facing(Direction::Left);crate::debug_proto::run_script(&mut game,"tap A\nstep 20\n").unwrap();assert_eq!(game.bag.count("POTION"),count+2);assert!(game.has_flag("@FLAG@"));
  let save=output.join("shift-save.json");game.save_to_file(&save).unwrap();let mut loaded=FireRedGame::load_from_file(&save).unwrap();assert_eq!(loaded.npcs[0].tile(),(5,4));assert!(loaded.has_flag("@FLAG@"));
  crate::debug_proto::run_script(&mut loaded,&format!("shot {}\n",output.join("shifted.png").display())).unwrap();
  loaded.notice=None;crate::debug_proto::run_script(&mut loaded,"teleport 1,5\nhold LEFT 16\nstep 120\n").unwrap();assert_eq!(loaded.map.name(),"Custom_ShiftB");
 }
}
'''
