"""Exercise authored yes/no dialogue through actual player inputs."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
    return dict(operations=[
        op('text.create','Choice_Question',value='Will you help?$'),
        op('text.create','Choice_Yes',value='Thank you!$'),
        op('text.create','Choice_No',value='Maybe next time.$'),
        op('script.choice','Custom_Runtime_Choice',question='Choice_Question',yes='Choice_Yes',no='Choice_No',yes_actions=[dict(kind='setvar',name='VAR_STUDIO_CHOICE',value=7),dict(kind='setflag',name='FLAG_STUDIO_CHOICE')],no_actions=[dict(kind='setvar',name='VAR_STUDIO_CHOICE',value=2),dict(kind='clearflag',name='FLAG_STUDIO_CHOICE')]),
        op('script.condition','Custom_Runtime_Condition',condition=dict(kind='variable',name='VAR_STUDIO_CHOICE',value=7),matched='Choice_Yes',otherwise='Choice_No'),
        op('script.condition','Custom_Runtime_Flag',condition=dict(kind='flag',name='FLAG_STUDIO_CHOICE'),matched='Choice_Yes',otherwise='Choice_No'),
        op('event.create','PalletTown',kind='sign',x=7,y=10,script='Custom_Runtime_Condition'),
        op('event.create','PalletTown',kind='sign',x=7,y=12,script='Custom_Runtime_Flag'),
        op('npc.update','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',changes=dict(movement_type='MOVEMENT_TYPE_FACE_RIGHT',x=3,y=10)),
        op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script='Custom_Runtime_Choice')])

def revision_plan(op):
    args=dict(question='Choice_Question',yes='Choice_Yes',no='Choice_No',replace=True,
        yes_actions=[dict(kind='setvar',name='VAR_STUDIO_CHOICE',value=7),dict(kind='setflag',name='FLAG_STUDIO_CHOICE'),dict(kind='setvar',name='VAR_STUDIO_REVISED',value=1)],
        no_actions=[dict(kind='setvar',name='VAR_STUDIO_CHOICE',value=2),dict(kind='clearflag',name='FLAG_STUDIO_CHOICE'),dict(kind='setvar',name='VAR_STUDIO_REVISED',value=2)])
    return dict(operations=[op('script.choice','Custom_Runtime_Choice',**args),
        op('script.condition','Custom_Runtime_Condition',replace=True,condition=dict(kind='flag',name='FLAG_STUDIO_CHOICE'),matched='Choice_Yes',otherwise='Choice_No'),
        op('script.condition','Custom_Runtime_Flag',replace=True,condition=dict(kind='variable',name='VAR_STUDIO_CHOICE',value=7),matched='Choice_Yes',otherwise='Choice_No')])

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn choices_execute_both_branches_and_cancel() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for (name,input,expected) in [("yes","tap A","Thank you!"),("no","tap DOWN\ntap A","Maybe next time."),("cancel","tap B","Maybe next time.")] {
   let mut game=FireRedGame::new("PalletTown").unwrap();
   game.set_flag("FLAG_STUDIO_CHOICE");
   crate::debug_proto::run_script(&mut game,"teleport 4,10\ntap LEFT\ntap A\nstep 160\n").unwrap();
   assert!(game.script_lock);
   crate::debug_proto::run_script(&mut game,&format!("{input}\nstep 160\n")).unwrap();
   let text=game.dialogue.as_ref().expect("response").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
   assert_eq!(text,expected,"{name}: {}",serde_json::to_string(&game.debug_state()).unwrap());
   crate::debug_proto::run_script(&mut game,&format!("shot {}\ntap A\nstep 40\n",output.join(format!("{name}.png")).display())).unwrap();
   assert_eq!(game.vars.get("VAR_STUDIO_REVISED"),if name=="yes" {1} else {2});
   assert_eq!(game.vars.get("VAR_STUDIO_CHOICE"),if name=="yes" {7} else {2});
   assert_eq!(game.has_flag("FLAG_STUDIO_CHOICE"),name=="yes");
   let save=output.join(format!("{name}-save.json"));game.save_to_file(&save).unwrap();
   let mut restored=FireRedGame::load_from_file(&save).unwrap();
   assert_eq!(restored.vars.get("VAR_STUDIO_CHOICE"),if name=="yes" {7} else {2});
   assert_eq!(restored.has_flag("FLAG_STUDIO_CHOICE"),name=="yes");
   for y in [10,12] {
    crate::debug_proto::run_script(&mut restored,&format!("tap LEFT\nteleport 6,{y}\ntap RIGHT\ntap A\nstep 160\n")).unwrap();
    let text=restored.dialogue.as_ref().expect("conditional dialogue").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
    assert_eq!(text,if name=="yes" {"Thank you!"} else {"Maybe next time."},"condition after {name}, sign {y}");
    crate::debug_proto::run_script(&mut restored,&format!("shot {}\ntap A\nstep 40\n",output.join(format!("{name}-condition-{y}.png")).display())).unwrap();
    assert!(!restored.script_lock);
   }
   assert!(game.dialogue.is_none());assert!(game.script_run.is_none());assert!(!game.script_lock);
   let before=game.actor.tile();crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(game.actor.tile(),before);
  }
 }
}
'''
