"""Saved actual Codex move labels through compiled consumers and rendering."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)]mod studio_move_display_runtime {
 use super::*;
 fn frame()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::TRANSPARENT)}
 fn check(actual:&FrameBuffer,text:&str,x:i32,y:i32,relearn:bool){let mut expected=frame();if relearn{crate::battle::draw_text(&mut expected,x,y,text,Rgba::new(88,88,88,255));}else{crate::battle::draw_text_filled(&mut expected,x,y,text,Rgba::new(32,32,32,255),Rgba::new(222,222,222,255),0,None);}let mut n=0;for(a,b)in actual.data.chunks_exact(4).zip(expected.data.chunks_exact(4)){if b[3]!=0{assert_eq!(a,b);n+=1;}}assert!(n>50);}
 fn draw(g:&mut FireRedGame,name:&str)->FrameBuffer{let mut f=frame();g.draw(&mut f);f.save_png(&std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap()).join(name)).unwrap();f}
 #[test]fn saved_labels_and_original_fallback_preserve_ids(){let d=firered_data::Pokedex::shared();assert_eq!(d.move_("AI_NAMED_STRIKE").unwrap().name,"AI_NAMED_STRIKE");assert_eq!(d.move_("AI_NAMED_STRIKE").unwrap().power,45);assert_eq!(crate::battle::move_label("AI_NAMED_STRIKE"),"ZEN STRIKE");assert_eq!(crate::battle::move_label("POISON_STING"),"VENOM PIN");assert_eq!(crate::battle::move_label("TAILWHIP"),"TAIL WHIP");assert_eq!(crate::battle::move_label("NOT_A_MOVE"),"NOT_A_MOVE");}
 #[test]fn normal_summary_input_renders_custom_and_native_names(){let mut g=FireRedGame::new("PalletTown").unwrap();g.party=vec![firered_data::Mon::new(&g.pokedex,"RATTATA",20,&["AI_NAMED_STRIKE","POISON_STING"])];let drive=|g:&mut FireRedGame,s:&str|crate::debug_proto::run_script(g,s).unwrap();drive(&mut g,"tap START\nstep 30\n");for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len(){drive(&mut g,"tap UP\n");}let i=crate::battle::StartMenu::ROOT_ITEMS.iter().position(|s|*s=="POKéMON").unwrap();for _ in 0..i{drive(&mut g,"tap DOWN\n");}drive(&mut g,"tap A\nstep 100\ntap A\ntap A\nstep 100\ntap RIGHT\nstep 60\ntap RIGHT\nstep 60\ntap A\nstep 40\n");assert_eq!(g.menu.as_ref().unwrap().summary_page,crate::summary::Page::MovesInfo);let f=draw(&mut g,"summary-names.png");check(&f,"ZEN STRIKE",163,21,false);check(&f,"VENOM PIN",163,49,false);assert_eq!(g.party[0].moves[0].0,"AI_NAMED_STRIKE");}
 #[test]fn relearner_renders_saved_names(){let mut g=FireRedGame::new("PalletTown").unwrap();g.party=vec![firered_data::Mon::new(&g.pokedex,"RATTATA",20,&["TACKLE"])];let mut menu=crate::battle::StartMenu::new(g.text_speed,g.battle_anim);menu.state=crate::battle::MenuState::MoveChoice;menu.move_choice_list=vec!["AI_NAMED_STRIKE".into(),"POISON_STING".into()];menu.move_choice_mon=Some(0);menu.sub_cursor=0;g.menu=Some(menu);let f=draw(&mut g,"relearner-names.png");check(&f,"ZEN STRIKE",160,8,true);check(&f,"VENOM PIN",160,22,true);}
}
'''
SINGLE=r'''
#[cfg(test)]mod studio_move_display_runtime {
 use super::*;
 #[test]fn resolved_single_turn_announces_name_but_keeps_id_and_pp(){let d=Pokedex::load();let c=TypeChart::load();for(id,label)in[("AI_NAMED_STRIKE","ZEN STRIKE"),("POISON_STING","VENOM PIN")]{let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",30,&[id])],"MAGIKARP",20,17);b.player.ability=None;b.enemy.ability=None;b.enemy.moves=vec![("SPLASH".into(),40)];let pp=b.player.moves[0].1;let steps=b.plan_turn(&d,&c,id);let i=steps.iter().position(|s|matches!(s,Step::Attack{move_name,..}if move_name==id)).unwrap();b.script=steps;b.script_pos=i;b.apply_step_text();assert_eq!(b.message[1],format!("{label}!"));assert_eq!(b.player.moves[0].0,id);assert_eq!(b.player.moves[0].1,pp-1);}}
}
'''
DOUBLE=r'''
#[cfg(test)]mod studio_move_display_runtime {
 use super::*;
 #[test]fn resolved_double_turn_announces_name_but_keeps_id(){let d=Pokedex::load();let c=TypeChart::load();let p=vec![Mon::new(&d,"RATTATA",40,&["AI_NAMED_STRIKE"]),Mon::new(&d,"MAGIKARP",40,&["SPLASH"])];let mut b=DoubleBattle::new_trainer(&d,&p,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(&d,"MAGIKARP",20,&["SPLASH"]),Mon::new(&d,"MAGIKARP",20,&["SPLASH"])],13);settle_intro(&mut b,&d,&c);for mon in b.player.iter_mut().chain(b.enemy.iter_mut()){mon.mon.ability=None;}let pp=b.player[0].mon.moves[0].1;b.choose_action(&d,&c,0,"AI_NAMED_STRIKE",0);b.choose_action(&d,&c,1,"SPLASH",0);assert!(b.messages.iter().any(|s|s.contains("used ZEN STRIKE!")));assert_eq!(b.player[0].mon.moves[0].0,"AI_NAMED_STRIKE");assert_eq!(b.player[0].mon.moves[0].1,pp-1);}
}
'''
