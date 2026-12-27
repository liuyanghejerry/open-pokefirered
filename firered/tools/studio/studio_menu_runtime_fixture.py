import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
 name='Studio_Runtime_Menu';operations=[op('menu.create','65',name='MULTICHOICE_STUDIO_RUNTIME',items=['Talk','Shop','Leave'])]
 for key,text in [('Talk','Talk selected.'),('Shop','Shop selected.'),('Leave','Leave selected.'),('Cancel','Menu cancelled.')]:operations.append(op('text.create',name+'_Text_'+key,value=text))
 operations.extend([op('script.menu',name,menu='65',responses=[name+'_Text_'+key for key in ['Talk','Shop','Leave']],cancel=name+'_Text_Cancel'),op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script=name)])
 return dict(operations=operations)
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn authored_multichoice_selects_each_branch_and_cancels(){
  assert_eq!(firered_data::multichoice::items_of_name("MULTICHOICE_STUDIO_RUNTIME"),["Talk","Shop","Leave"]);
  for (count,text) in [(0,"Talk selected."),(1,"Shop selected."),(2,"Leave selected."),(3,"Menu cancelled.")] {
   let mut g=FireRedGame::new("PalletTown").unwrap();
   crate::debug_proto::run_script(&mut g,"teleport 4,10\ntap LEFT\ntap A\nstep 40\n").unwrap();
   assert!(g.multichoice.is_some(),"script multichoice window opened");
   if count==3 {crate::debug_proto::run_script(&mut g,"tap B\nstep 40\n").unwrap();} else {
    for _ in 0..count{crate::debug_proto::run_script(&mut g,"tap DOWN\nstep 2\n").unwrap();}
    crate::debug_proto::run_script(&mut g,"tap A\nstep 40\n").unwrap();
   }
   assert!(g.dialogue.as_ref().unwrap().text().contains(text));assert_eq!(g.vars.get("VAR_RESULT"),if count==3{127}else{count});
   for _ in 0..20{if g.script_run.is_none(){break;}crate::debug_proto::run_script(&mut g,"tap A\nstep 8\n").unwrap();}
   assert!(g.script_run.is_none());assert!(!g.script_lock);
  }
 }
}
'''


def long_plan(op):
 name='Studio_Runtime_Long_Menu';labels=[name+'_Text_'+str(i) for i in range(12)]
 operations=[op('menu.create','65',name='MULTICHOICE_STUDIO_LONG',items=['Option '+str(i+1) for i in range(12)])]
 operations += [op('text.create',label,value='Selected option '+str(i+1)+'.') for i,label in enumerate(labels)]
 operations += [op('text.create',name+'_Cancel',value='Cancelled.'),op('script.menu',name,menu='65',responses=labels,cancel=name+'_Cancel'),op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script=name)]
 return dict(operations=operations)

LONG_TEST=r''' 
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn twelve_options_scroll_select_and_cancel(){
  for selected in 0..=12 {
   let mut g=FireRedGame::new("PalletTown").unwrap();
   crate::debug_proto::run_script(&mut g,"teleport 4,10\ntap LEFT\ntap A\nstep 40\n").unwrap();
   assert_eq!(g.multichoice.as_ref().unwrap().row_count(),12);
   let (_,y,_,height)=g.multichoice.as_ref().unwrap().window();assert_eq!(height,120);assert!(y+height<=160);
   if selected==0 {let path=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap()).join("first.png");crate::debug_proto::run_script(&mut g,&format!("shot {}\n",path.display())).unwrap();}
   if selected<12 {
    for _ in 0..selected{crate::debug_proto::run_script(&mut g,"tap DOWN\nstep 2\n").unwrap();}
    assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(),selected);
    if selected==11 {let path=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap()).join("last.png");crate::debug_proto::run_script(&mut g,&format!("shot {}\n",path.display())).unwrap();}
    crate::debug_proto::run_script(&mut g,"tap A\nstep 40\n").unwrap();assert_eq!(g.vars.get("VAR_RESULT"),selected as u16);assert!(g.dialogue.as_ref().unwrap().text().contains(&format!("Selected option {}.",selected+1)));
   } else {crate::debug_proto::run_script(&mut g,"tap B\nstep 40\n").unwrap();assert_eq!(g.vars.get("VAR_RESULT"),127);assert!(g.dialogue.as_ref().unwrap().text().contains("Cancelled."));}
   for _ in 0..30 {if g.script_run.is_none(){break;}crate::debug_proto::run_script(&mut g,"tap A\nstep 8\n").unwrap();}
   assert!(g.script_run.is_none());assert!(!g.script_lock);
  }
 }
}
'''
