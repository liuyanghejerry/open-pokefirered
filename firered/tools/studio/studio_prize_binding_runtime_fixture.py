"""Interact with the actual saved AI-created custom-map NPC counters."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)]mod studio_prize_binding_runtime {
 use super::*;
 const MAP:&str="Custom_AI_PrizeHall";
 fn tick(g:&mut FireRedGame,key:Option<GbButton>){let mut i=InputState::new();if let Some(k)=key{i.press(k);}g.update(&i);}
 fn press(g:&mut FireRedGame,key:GbButton){tick(g,None);tick(g,Some(key));tick(g,None);}
 fn game(x:i32,with_case:bool)->FireRedGame{let mut g=FireRedGame::new(MAP).unwrap();g.enter_map(MAP,x,4);g.actor.set_facing(Direction::Up);for _ in 0..180{tick(&mut g,None);}g.coins=500;if with_case{g.bag.add("COIN_CASE",1);}g}
 fn open(g:&mut FireRedGame){press(g,GbButton::A);for _ in 0..120{if g.prize_menu.as_ref().is_some_and(|p|p.stage==CounterStage::Choose){return}press(g,GbButton::A);}panic!("bound counter did not open");}
 fn buy(g:&mut FireRedGame){let before=g.coins;press(g,GbButton::A);for _ in 0..120{if g.coins!=before{return}press(g,GbButton::A);}panic!("prize not purchased");}
 #[test]fn actual_saved_npcs_open_all_three_kinds_and_pay_for_rewards(){for(x,kind,key,cost)in[(3,PrizeKind::Mons,"RATTATA",50),(5,PrizeKind::Items,"POTION",20),(7,PrizeKind::Tms,"TM13",70)]{let mut g=game(x,true);let size=g.party.len();let count=g.bag.count(key);open(&mut g);assert_eq!(g.prize_menu.as_ref().unwrap().kind,kind);assert_eq!(g.prize_menu.as_ref().unwrap().rows,vec![(key.into(),cost)]);buy(&mut g);assert_eq!(g.coins,500-cost);if kind==PrizeKind::Mons{assert_eq!(g.party.len(),size+1);assert_eq!((g.party.last().unwrap().species.as_str(),g.party.last().unwrap().level),("RATTATA",12));}else{assert_eq!(g.bag.count(key),count+1);}}}
 #[test]fn coin_case_gate_cancel_and_reentry_use_normal_controls(){let mut g=game(3,false);press(&mut g,GbButton::A);assert!(g.prize_menu.is_none());assert!(g.dialogue.as_ref().unwrap().text().contains("COIN CASE"));let mut g=game(3,true);open(&mut g);press(&mut g,GbButton::B);assert!(g.prize_menu.is_none());assert_eq!(g.coins,500);open(&mut g);assert_eq!(g.prize_menu.as_ref().unwrap().kind,PrizeKind::Mons);}
 #[test]fn saved_binding_keeps_script_identity_and_renders_new_scene(){let mut g=game(3,true);assert_eq!(g.npcs.len(),3);assert!(g.npcs.iter().all(|n|n.script=="AI_Prize_Fallback"));assert!(g.npcs.iter().all(|n|n.prize_counter.is_some()&&n.sight==0));open(&mut g);let output=std::env::var("STUDIO_RUNTIME_OUT").unwrap();crate::debug_proto::run_script(&mut g,&format!("shot {}/custom-prize-hall.png\n",output)).unwrap();}
}
'''
UNBOUND_GAME=r'''
#[cfg(test)]mod studio_prize_binding_runtime {
 use super::*;
 #[test]fn saved_unbinding_restores_original_dialogue_and_keeps_other_counters(){let mut g=FireRedGame::new("Custom_AI_PrizeHall").unwrap();g.enter_map("Custom_AI_PrizeHall",3,4);g.actor.set_facing(Direction::Up);g.coins=500;g.bag.add("COIN_CASE",1);for _ in 0..180{g.update(&InputState::new());}assert!(g.npcs[0].prize_counter.is_none());assert_eq!(g.npcs[1].prize_counter.as_deref(),Some("items"));assert_eq!(g.npcs[2].prize_counter.as_deref(),Some("tms"));for _ in 0..120{g.update(&InputState::new());let mut i=InputState::new();i.press(GbButton::A);g.update(&i);if g.dialogue.as_ref().is_some_and(|d|d.text().contains("The counter is closed.")){assert!(g.prize_menu.is_none());assert_eq!(g.coins,500);return;}}panic!("saved original fallback dialogue did not resume");}
}
'''
