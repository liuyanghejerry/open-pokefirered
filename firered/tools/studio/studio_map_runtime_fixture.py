"""Walk through a saved Studio connection and talk to its authored villager."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    return dict(summary='Create a connected village and dialogue in one proposal',notes=[],operations=[
        op('map.create','Custom_Runtime_Village',template='PalletTown',width=12,height=10,fill=0x3001),
        op('map.create','Custom_Runtime_Room',template='PalletTown',width=12,height=10,fill=0x3001),
        op('record.patch','maps:Custom_Runtime_Village',path=['blocks',32],value=0x3000|169),
        op('record.patch','maps:Custom_Runtime_Room',path=['blocks',26],value=0x3000|169),
        op('warp.connect','Custom_Runtime_Village',destination='Custom_Runtime_Room',x=8,y=2,dest_x=2,dest_y=2),
        op('map.paint','PalletTown',brush='grass',rect=[21,2,23,5]),
        op('text.create','Custom_Studio_Runtime_Text',value='Welcome to our new village.$'),
        op('script.dialogue','Custom_Studio_Runtime_Script',text='Custom_Studio_Runtime_Text'),
        op('npc.create','Custom_Runtime_Village',local_id='LOCALID_VILLAGER',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=4,script='Custom_Studio_Runtime_Script'),
        op('event.create','Custom_Runtime_Village',kind='sign',x=7,y=4,script='Custom_Studio_Runtime_Script'),
        op('event.create','Custom_Runtime_Village',kind='trigger',x=8,y=7,script='Custom_Studio_Runtime_Script',var='VAR_STUDIO_TRIGGER',var_value='1'),
        op('text.create','Custom_Runtime_Event_Text',value='The event binding was updated.$'),
        op('script.dialogue','Custom_Runtime_Event_Script',text='Custom_Runtime_Event_Text'),
        op('event.update','Custom_Runtime_Village',group='bg_events',index=0,changes=dict(script='Custom_Runtime_Event_Script')),
        op('event.update','Custom_Runtime_Village',group='coord_events',index=0,changes=dict(script='Custom_Runtime_Event_Script',var_value='2')),
        op('region.connect','PalletTown',target='Custom_Runtime_Village',direction='right',offset=0)])

TEST=r'''
#[cfg(test)]
mod studio_authored_dialogue_runtime {
 use super::*;
 #[test]
 fn saved_map_connection_and_dialogue_run_in_game() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("PalletTown").unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 23,3\nhold RIGHT 16\nstep 30\n").unwrap();
  assert_eq!(game.map.name(),"Custom_Runtime_Village","walk through the new east boundary");
  assert_eq!(game.npcs.iter().filter(|n|n.script=="Custom_Studio_Runtime_Script").count(),1);
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("entered.png").display())).unwrap();
  std::fs::write(output.join("entered.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 2,4\ntap RIGHT\ntap A\nstep 160\n").unwrap();
  let text=game.dialogue.as_ref().expect("authored NPC dialogue opens").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
  assert_eq!(text,"Welcome to our new village.");assert!(game.script_lock);
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("dialogue.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"tap A\nstep 40\n").unwrap();
  assert!(game.dialogue.is_none());assert!(game.script_run.is_none());assert!(!game.script_lock);
  let before=game.actor.tile();
  crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();
  assert_ne!(game.actor.tile(),before,"dialogue returns player control");
  crate::debug_proto::run_script(&mut game,"teleport 6,4\ntap RIGHT\ntap A\nstep 160\n").unwrap();
  assert_eq!(game.dialogue.as_ref().expect("updated background script runs").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" "),"The event binding was updated.");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("sign.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"tap A\nstep 40\nteleport 7,7\nhold RIGHT 16\nstep 30\n").unwrap();
  assert!(game.dialogue.is_none(),"coordinate condition starts disarmed");
  game.vars.set("VAR_STUDIO_TRIGGER",2);
  crate::debug_proto::run_script(&mut game,"teleport 7,7\nhold RIGHT 16\nstep 160\n").unwrap();
  assert_eq!(game.dialogue.as_ref().expect("updated trigger runs").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" "),"The event binding was updated.");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("trigger.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"tap A\nstep 40\n").unwrap();
  assert!(!game.script_lock);
  crate::debug_proto::run_script(&mut game,"teleport 7,2\nhold RIGHT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_Runtime_Room","step through the newly authored warp");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("warped.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 3,2\nhold LEFT 16\nstep 120\n").unwrap();
  assert_eq!(game.map.name(),"Custom_Runtime_Village","reciprocal warp returns to the village");
  crate::debug_proto::run_script(&mut game,"teleport 0,3\nhold LEFT 16\nstep 30\n").unwrap();
  assert_eq!(game.map.name(),"PalletTown","walk back through the reciprocal connection");
  assert!(game.dialogue.is_none());assert!(!game.script_lock);
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("returned.png").display())).unwrap();
  std::fs::write(output.join("returned.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
 }
}
'''
