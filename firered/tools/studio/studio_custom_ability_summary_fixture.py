"""Custom ability display name and description reach the summary skills page through normal menu input."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_custom_summary {
 use super::*;
 #[test] fn authored_ability_description_is_drawn(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  assert_eq!(firered_data::summary::ability_text("AI_FOCUS_GUARD"),Some("Raises special defense on entry."));
  let mut game=FireRedGame::new("PalletTown").unwrap();
  game.party=vec![firered_data::Mon::new(&game.pokedex,"RATTATA",5,&["TACKLE"])];
  assert_eq!(game.party[0].ability.as_deref(),Some("AI_FOCUS_GUARD"));
  let drive=|g:&mut FireRedGame,s:&str|{crate::debug_proto::run_script(g,s).unwrap();};
  drive(&mut game,"tap START\nstep 30\n");
  for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len(){drive(&mut game,"tap UP\n");}
  let index=crate::battle::StartMenu::ROOT_ITEMS.iter().position(|s|*s=="POKéMON").unwrap();
  for _ in 0..index{drive(&mut game,"tap DOWN\n");}
  drive(&mut game,"tap A\nstep 100\ntap A\ntap A\nstep 100\ntap RIGHT\nstep 60\n");
  assert_eq!(game.menu.as_ref().unwrap().summary_page,crate::summary::Page::Skills);
  use dotzuki_engine::render_config::RenderConfig;
  let mut actual=FrameBuffer::new(RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::TRANSPARENT);game.draw(&mut actual);
  let mut expected=FrameBuffer::new(RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::TRANSPARENT);
  crate::battle::draw_text_filled(&mut expected,10,143,"Raises special defense on entry.",Rgba::new(66,66,66,255),Rgba::new(222,222,198,255),0,None);
  crate::battle::draw_text_filled(&mut expected,74,129,"FOCUS",Rgba::new(66,66,66,255),Rgba::new(222,222,198,255),0,None);
  let mut matched=0;
  for (a,b) in actual.data.chunks_exact(4).zip(expected.data.chunks_exact(4)){if b[3]!=0{assert_eq!(a,b);matched+=1;}}
  assert!(matched>200);std::fs::write(output.join("text-pixels.json"),format!("{{\"matched\":{matched}}}")).unwrap();
  drive(&mut game,&format!("shot {}\n",output.join("skills.png").display()));
  drive(&mut game,"tap B\nstep 60\ntap B\nstep 60\ntap B\nstep 60\n");
  assert!(!game.script_lock);
 }
}
'''
