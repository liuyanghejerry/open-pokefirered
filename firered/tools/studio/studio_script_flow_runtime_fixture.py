"""Execute authored multi-label scripts with subroutine and conditional flow."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    name='Studio_Flow_Runtime'
    stmts={name:[['lock',[]],['faceplayer',[]],['setvar',['VAR_STUDIO_FLOW','2']],['call',[name+'_Add']],['goto_if_eq',['VAR_STUDIO_FLOW','5',name+'_Done']],['msgbox',['Studio_Flow_Wrong','MSGBOX_DEFAULT']],['release',[]],['end',[]]],
        name+'_Add':[['addvar',['VAR_STUDIO_FLOW','3']],['return',[]]],
        name+'_Done':[['msgbox',['Studio_Flow_Text','MSGBOX_DEFAULT']],['setflag',['FLAG_STUDIO_FLOW']],['release',[]],['end',[]]]}
    return dict(operations=[op('map.create','Custom_ScriptFlow',template='PalletTown',width=8,height=8,fill=0x3001),op('text.create','Studio_Flow_Text',value='The new flow works.$'),op('text.create','Studio_Flow_Wrong',value='Wrong branch.$'),op('script.program',name,stmts=stmts),op('script.rename-label',name,old=name+'_Add',new=name+'_Increment'),op('script.rename-label',name,old=name+'_Done',new=name+'_Finished'),op('script.program','map-scripts:Studio_Flow_Load',stmts={'Studio_Flow_Load':[['setvar',['VAR_STUDIO_LOAD','11']],['end',[]]]}),op('map.bind-script','Custom_ScriptFlow',tag='on_load',script='Studio_Flow_Load'),op('script.program','trigger-scripts:Studio_Flow_Step',stmts={'Studio_Flow_Step':[['setvar',['VAR_STUDIO_STEP','55']],['end',[]]]}),op('event.create','Custom_ScriptFlow',kind='trigger',x=3,y=5,script='Studio_Flow_Step'),op('script.program','trigger-scripts:Studio_Flow_Sign',stmts={'Studio_Flow_Sign':[['setvar',['VAR_STUDIO_SIGN','77']],['end',[]]]}),op('event.create','Custom_ScriptFlow',kind='sign',x=6,y=5,script='Studio_Flow_Sign'),op('npc.create','Custom_ScriptFlow',local_id='LOCALID_FLOW',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=3,script=name)])

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn structural_script_calls_branches_and_persists_state(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_ScriptFlow").unwrap();
  crate::debug_proto::run_script(&mut game,"teleport 3,4\ntap UP\ntap A\nstep 160\n").unwrap();
  assert_eq!(game.vars.get("VAR_STUDIO_LOAD"),11);
  let text=game.dialogue.as_ref().expect("authored dialogue").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
  assert_eq!(text,"The new flow works.");assert_eq!(game.vars.get("VAR_STUDIO_FLOW"),5);
  crate::debug_proto::run_script(&mut game,&format!("shot {}\ntap A\nstep 40\n",output.join("flow.png").display())).unwrap();
  assert!(!game.script_lock);assert!(game.has_flag("FLAG_STUDIO_FLOW"));
  let path=output.join("flow-save.json");game.save_to_file(&path).unwrap();let mut restored=FireRedGame::load_from_file(&path).unwrap();
  assert_eq!(restored.vars.get("VAR_STUDIO_FLOW"),5);assert!(restored.has_flag("FLAG_STUDIO_FLOW"));
  let before=restored.actor.tile();crate::debug_proto::run_script(&mut restored,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(before,restored.actor.tile());assert_eq!(restored.vars.get("VAR_STUDIO_STEP"),55);
  crate::debug_proto::run_script(&mut restored,"teleport 6,6\ntap UP\ntap A\nstep 40\n").unwrap();assert_eq!(restored.vars.get("VAR_STUDIO_SIGN"),77);
 }
}
'''
