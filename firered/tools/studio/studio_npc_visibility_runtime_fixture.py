"""An authored NPC flag links choice state to map-entry visibility."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    return dict(operations=[op('map.create','Custom_Visibility',template='PalletTown',width=12,height=10,fill=0x3001),
        op('text.create','Visibility_Question',value='Hide our friend?$'),op('text.create','Visibility_Yes',value='See you later.$'),op('text.create','Visibility_No',value='Welcome back.$'),
        op('script.choice','Visibility_Control',question='Visibility_Question',yes='Visibility_Yes',no='Visibility_No',yes_actions=[dict(kind='setflag',name='FLAG_CUSTOM_FRIEND_HIDDEN')],no_actions=[dict(kind='clearflag',name='FLAG_CUSTOM_FRIEND_HIDDEN')]),
        op('script.dialogue','Visibility_Friend',text='Visibility_No'),
        op('npc.create','Custom_Visibility',local_id='LOCALID_CONTROL',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=4,script='Visibility_Control'),
        op('npc.create','Custom_Visibility',local_id='LOCALID_FRIEND',graphics_id='OBJ_EVENT_GFX_LITTLE_GIRL',x=7,y=4,script='Visibility_Friend',flag='FLAG_CUSTOM_FRIEND_HIDDEN')])
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn answer(game:&mut FireRedGame,no:bool){
  crate::debug_proto::run_script(game,"tap DOWN\nteleport 3,5\ntap UP\ntap A\nstep 160\n").unwrap();
  crate::debug_proto::run_script(game,if no {"tap DOWN\ntap A\nstep 160\ntap A\nstep 40\n"} else {"tap A\nstep 160\ntap A\nstep 40\n"}).unwrap();
  assert!(!game.script_lock);
 }
 #[test] fn authored_visibility_flag_hides_and_restores_on_reload(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_Visibility").unwrap();
  assert!(!game.npcs.iter().find(|n|n.script=="Visibility_Friend").unwrap().hidden);
  answer(&mut game,false);assert!(game.has_flag("FLAG_CUSTOM_FRIEND_HIDDEN"));
  let save=output.join("visibility-save.json");game.save_to_file(&save).unwrap();let mut hidden=FireRedGame::load_from_file(&save).unwrap();
  assert!(hidden.npcs.iter().find(|n|n.script=="Visibility_Friend").unwrap().hidden);
  crate::debug_proto::run_script(&mut hidden,&format!("shot {}\n",output.join("hidden.png").display())).unwrap();
  answer(&mut hidden,true);assert!(!hidden.has_flag("FLAG_CUSTOM_FRIEND_HIDDEN"));hidden.save_to_file(&save).unwrap();
  let mut restored=FireRedGame::load_from_file(&save).unwrap();assert!(!restored.npcs.iter().find(|n|n.script=="Visibility_Friend").unwrap().hidden);
  crate::debug_proto::run_script(&mut restored,&format!("shot {}\n",output.join("restored.png").display())).unwrap();
 }
}
'''
