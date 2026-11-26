//! Natural BG entry and complete original PhotoPrinter branches.
//! Isolated in-memory checkpoints only; no disk SAVE, App, or debug mutation.
use super::*;
const PHOTO:&str="CeladonCity_GameCorner_EventScript_PhotoPrinter";
const OLD:[u16;6]=[410,30027,412,29,6,277];
fn icons(g:&FireRedGame)->[u16;6] {std::array::from_fn(|i|g.vars.get(&format!("VAR_TRAINER_CARD_MON_ICON_{}",i+1)))}
fn tint(g:&FireRedGame)->u16 {g.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX")}
fn idle(g:&mut FireRedGame,n:usize) {for _ in 0..n {g.update_processed(&InputState::new());}}
fn press(g:&mut FireRedGame,b:GbButton) {let mut i=InputState::new();i.press(b);g.update_processed(&i);}
fn tap(g:&mut FireRedGame,b:GbButton) {press(g,b);idle(g,1);}
fn setup(money:u32)->FireRedGame {
 let mut g=FireRedGame::new("CeladonCity_GameCorner").unwrap();
 g.player_name="RED".into();g.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);g.set_flag("FLAG_SYS_POKEMON_GET");
 g.party=["CHARIZARD","ODDISH","RATICATE","PIDGEY","HORSEA"].iter().map(|s|firered_data::Mon::new(&g.pokedex,s,5,&["TACKLE"])).collect();
 g.money=money;g.text_speed=2;g.teleport(16,13);g.actor.set_facing(Direction::Right);g.script_run=None;g.cutscene=None;g.dialogue=None;g.reset_map_name_popup();g.script_lock=false;g.script_lock_all=false;
 for(i,v)in OLD.iter().enumerate(){g.vars.set(&format!("VAR_TRAINER_CARD_MON_ICON_{}",i+1),*v);}g.vars.set("VAR_TRAINER_CARD_MON_ICON_TINT_IDX",3);idle(&mut g,8);g
}
fn until(g:&mut FireRedGame,label:&str,ready:impl Fn(&FireRedGame)->bool) {
 for _ in 0..4000 {if ready(g){return;}idle(g,1);}panic!("PhotoPrinter boundary {label}: {}",g.debug_server_state());
}

// Original bare message->waitmessage does not ask the player for a final
// EOS acknowledgement. A fresh A on the later multichoice creation callback
// legitimately selects NORMAL in its same RunTasks pass, so do not invent it.
fn photo_text_acknowledgement_due(g: &FireRedGame) -> bool {
    if g.multichoice.is_some() { return false; }
    crate::game::tests::field029_text_ack_due(g)
}

// These observations never advance a printer, task or VM. The early-input
// course below still stops on the first VBlank-visible YESNO, before timer5.
fn photo_text(g:&FireRedGame)->Option<String> {crate::game::tests::field082_text_now(g)}
fn question_ready(g:&FireRedGame)->bool {crate::game::tests::field082_choice_ready(g)}
fn question_visible(g:&FireRedGame)->bool {
 g.native_field_message.debug()["yes_no"]["visible_shown"]==true
}
fn question_created(g:&FireRedGame)->bool {
 g.native_field_message.debug()["yes_no"]["shown"]==true
  &&g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo)
}
fn question_cursor(g:&FireRedGame)->u64 {
 g.native_field_message.debug()["yes_no"]["cursor"].as_u64().expect("actual YESNO window")
}
fn advance_dialogue_until(g:&mut FireRedGame,label:&str,ready:impl Fn(&FireRedGame)->bool) {
 let mut release=false;
 for _ in 0..4000 {
  if ready(g){return;}
  if release {idle(g,1);release=false;}
  else if photo_text_acknowledgement_due(g){press(g,GbButton::A);release=true;}
  else {idle(g,1);}
 }
 panic!("PhotoPrinter dialogue boundary {label}: {}",g.debug_server_state());
}
fn question(g:&mut FireRedGame) {
 assert!(g.script_run.is_none());assert_eq!(g.actor.tile(),(16,13));assert_eq!(g.actor.facing(),Direction::Right);
 tap(g,GbButton::A);assert!(g.script_run.is_some(),"real A on BG17,13 starts the original root, without direct start_script");assert_eq!(g.script_run.as_ref().unwrap().label,PHOTO);
 advance_dialogue_until(g,"three-paragraph initial YESNO",question_ready);
 assert!(photo_text(g).unwrap().contains("50"));assert_eq!(question_cursor(g),0,"source defaultYES");assert!(g.money_box.is_some());
}
fn cleanup(g:&mut FireRedGame) {
 advance_dialogue_until(g,"ready/refusal acknowledged and releaseall",|g|g.script_run.is_none());
 assert!(g.money_box.is_none());assert!(!g.script_lock&&!g.script_lock_all);assert!(g.multichoice.is_none());
}
fn paid_menu(g:&mut FireRedGame) {
 question(g);let before=g.money;tap(g,GbButton::A);
 advance_dialogue_until(g,"4tint menu afterSE_SHOP",|g|g.multichoice.is_some());
 assert_eq!(g.money,before-50,"deduct exactlyonce before tint choice");assert_eq!(g.multichoice.as_ref().unwrap().row_labels(),vec!["NORMAL","BLACK","PINK","SEPIA"]);assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(),0);
}
fn flash_and_commit(g:&mut FireRedGame,selection:usize,expected:[u16;6]) {
 let old=icons(g);let old_tint=tint(g);let starts=g.photo_flash_starts;let money=g.money;
 for _ in 0..selection {tap(g,GbButton::Down);}assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(),selection);tap(g,GbButton::A);
 advance_dialogue_until(g,"BigSmile paragraph then autonomous Flash! start",|g|g.photo_flash_starts==starts+1);
 assert!(g.photo_flash.is_some());assert_eq!(g.money,money);assert_eq!(icons(g),old);assert_eq!(tint(g),old_tint);
 let run=g.script_run.as_ref().unwrap();assert_eq!(run.delay,60,"dofieldeffect anddelay60 share source bytecode callback; no invented waitfieldeffect");
 // scrcmd.c RunPauseTimer decrements60..0. script.c RunScriptCommand's
 // NATIVE case returns even when it changes back to BYTECODE, so the actual
 // capture executes on the following callback (not the last decrement).
 for elapsed in 1..=60 {idle(g,1);assert_eq!(icons(g),old,"no earlycapture atdelay{elapsed}");assert_eq!(tint(g),old_tint);assert_eq!(g.script_run.as_ref().unwrap().delay,60-elapsed);}
 idle(g,1);assert_eq!(icons(g),expected);assert_eq!(tint(g),selection as u16);assert_eq!(g.money,money);assert_eq!(g.photo_flash_starts,starts+1);assert!(g.photo_flash.is_none(),"native flash's ownpalette/task is complete before the separate60tick script resumes");
 until(g,"published ready message",|g|photo_text(g).is_some_and(|t|t.contains("print is ready")));cleanup(g);
}
#[test]
fn photo_script_original_trigger_menu_and_complete_closure_are_declared_runnable() {
 let script=firered_data::object_scripts::get_trigger(PHOTO).unwrap();assert!(script.runnable);
 let root=&script.stmts[PHOTO];assert!(root.iter().any(|s|s.cmd=="multichoice"&&s.args==["21","0","MULTICHOICE_TRAINER_CARD_ICON_TINT","TRUE"]));
 let print=&script.stmts["CeladonCity_GameCorner_EventScript_PrintPhoto"];let pos=print.iter().position(|s|s.cmd=="dofieldeffect").unwrap();assert_eq!(print[pos].args,["FLDEFF_PHOTO_FLASH"]);assert_eq!(print[pos+1].cmd,"delay");assert_eq!(print[pos+1].args,["60"]);assert_eq!(print[pos+2].cmd,"special");assert_eq!(print[pos+2].args,["UpdateTrainerCardPhotoIcons"]);assert!(!print.iter().any(|s|s.cmd=="waitfieldeffect"));
 let g=setup(200);let bg=g.events.bg_at(17,13).unwrap();assert_eq!(bg.script,PHOTO);
}
#[test]
fn photo_script_initial_no_and_B_cancel_without_payment_or_photo_change() {
 for cancel_b in [false,true] {
  let mut g=setup(200);let party=g.party.clone();question(&mut g);
  if cancel_b {tap(&mut g,GbButton::B);}else{tap(&mut g,GbButton::Down);tap(&mut g,GbButton::A);}
  cleanup(&mut g);assert_eq!(g.money,200);assert_eq!(icons(&g),OLD);assert_eq!(tint(&g),3);assert_eq!(g.photo_flash_starts,0);assert_eq!(g.party,party);
 }
}
#[test]
fn photo_script_zero_and_49yen_refuse_with_source_line_and_preserve_existing_photo() {
 for money in [0,49] {
  let mut g=setup(money);question(&mut g);tap(&mut g,GbButton::A);
  until(&mut g,"insufficient money message",|g|photo_text(g).is_some_and(|t|t.contains("enough money")));
  assert_eq!(g.money,money);assert_eq!(icons(&g),OLD);assert_eq!(tint(&g),3);assert_eq!(g.photo_flash_starts,0);cleanup(&mut g);
 }
}
#[test]
fn photo_script_all_four_tints_B_ignored_wrap_cost_delay_snapshot_and_cleanup() {
 let mut g=setup(200);let party=g.party.clone();
 for selected in 0..4 {
  paid_menu(&mut g);assert_eq!(g.money,150-selected as u32*50);let balance=g.money;
  tap(&mut g,GbButton::B);assert!(g.multichoice.is_some(),"paid tintmenu ignores B; no refund or invented EXIT");assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(),0);assert_eq!(g.money,balance);
  tap(&mut g,GbButton::Up);assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(),3);tap(&mut g,GbButton::Down);assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(),0);
  flash_and_commit(&mut g,selected,[6,43,20,16,116,0]);assert_eq!(g.photo_flash_starts,selected as u64+1);assert_eq!(g.party,party);
 }
 assert_eq!(g.money,0);assert_eq!(icons(&g)[5],0,"shortparty clears oldnative277slot6");
}
#[test]
fn photo_script_exact_50_prints_then_reprint_is_insufficient_without_second_capture() {
 let mut g=setup(50);paid_menu(&mut g);flash_and_commit(&mut g,0,[6,43,20,16,116,0]);assert_eq!(g.money,0);
 question(&mut g);tap(&mut g,GbButton::A);until(&mut g,"second print funds",|g|photo_text(g).is_some_and(|t|t.contains("enough money")));cleanup(&mut g);assert_eq!(g.photo_flash_starts,1);assert_eq!(icons(&g),[6,43,20,16,116,0]);assert_eq!(tint(&g),0);
}
#[test]
fn photo_script_real_six_slot_capture_handles_unown_egg_bad_egg_and_reprint_ownership() {
 let mut g=setup(100);g.party=["CHARIZARD","UNOWN","RATTATA","DEOXYS","NIDORAN_F","TREECKO"].iter().map(|s|firered_data::Mon::new(&g.pokedex,s,5,&["TACKLE"])).collect();g.party[1].personality=0x0001_0203;g.party[2].is_egg=true;g.party[3].is_bad_egg=true;
 paid_menu(&mut g);flash_and_commit(&mut g,2,[6,30027,412,412,29,277]);let snapshot=icons(&g);g.party.swap(0,5);g.party.truncate(5);idle(&mut g,8);assert_eq!(icons(&g),snapshot,"party changes alone never recapture the photograph");assert_eq!(tint(&g),2);
 paid_menu(&mut g);flash_and_commit(&mut g,1,[277,30027,412,412,29,0]);let save=g.to_save();let mut loaded=setup(999);loaded.load_save(&save);assert_eq!(icons(&loaded),[277,30027,412,412,29,0]);assert_eq!(tint(&loaded),1);assert_eq!(loaded.money,0,"save/load memoryprojection retains real50+50debits");
}

#[test]
fn photo_script_natural_yes_no_delay_bounds_ignored_axes_and_source_button_priority() {
 // script_menu.c Task_HandleYesNoInput: its first five RunTasks calls
 // increment tTimer without reading input. Creation already runs call one;
 // stop at CPU creation, before its queued window upload reaches VBlank.
 // The following physical callback publishes it before task timer1 runs.
 let early_inputs = [
  vec![GbButton::A], vec![GbButton::B], vec![GbButton::Down],
  vec![GbButton::A,GbButton::B,GbButton::Up,GbButton::Down],
 ];
 for buttons in early_inputs {
  let mut g=setup(200);tap(&mut g,GbButton::A);
  advance_dialogue_until(&mut g,"natural YESNO creation before task input delay",question_created);
  assert!(!question_visible(&g),"CPU-created window is not uploaded before the next VBlank");
  assert!(!question_ready(&g));
  assert_eq!(g.vars.get("VAR_RESULT"),255,"source ScriptMenu_YesNo sets SCR_MENU_UNSET when the window is created");
  let mut ignored=0;
  while question_created(&g)&&!question_ready(&g) {
   let mut input=InputState::new();for button in &buttons {input.press(*button);}g.update_processed(&input);ignored+=1;
   assert!(question_visible(&g),"early A/B cannot answer");assert_eq!(question_cursor(&g),0,"early Down cannot move default YES");
   assert_eq!(g.money,200);assert_eq!(icons(&g),OLD);assert_eq!(g.photo_flash_starts,0);assert!(ignored<=5);
   assert_eq!(g.vars.get("VAR_RESULT"),255,"warmup cannot publish an answer");
  }
  assert_eq!(ignored,4,"creation consumed timer0->1; four more callbacks finish the five-call guard without reading keys");
  idle(&mut g,1);
  tap(&mut g,GbButton::Up);assert_eq!(question_cursor(&g),0,"YES upper bound does not wrap");
  tap(&mut g,GbButton::Left);tap(&mut g,GbButton::Right);assert_eq!(question_cursor(&g),0);
  tap(&mut g,GbButton::Down);tap(&mut g,GbButton::Down);assert_eq!(question_cursor(&g),1,"NO lower bound does not wrap");
  let mut diagonal=InputState::new();diagonal.press(GbButton::Up);diagonal.press(GbButton::Down);g.update_processed(&diagonal);idle(&mut g,1);
  assert_eq!(question_cursor(&g),0,"source Up has priority over Down");
  tap(&mut g,GbButton::Down);tap(&mut g,GbButton::Left);tap(&mut g,GbButton::Right);assert_eq!(question_cursor(&g),1,"horizontal keys leave NO unchanged");
  tap(&mut g,GbButton::B);cleanup(&mut g);assert_eq!(g.money,200);assert_eq!(icons(&g),OLD);
 }
 // A is tested before B and both direction bits. At default YES, the full
 // combination must enter the paid branch, rather than cancel or move NO.
 let mut yes=setup(200);question(&mut yes);
 let mut all=InputState::new();for button in [GbButton::A,GbButton::B,GbButton::Up,GbButton::Down] {all.press(button);}yes.update_processed(&all);idle(&mut yes,1);
 advance_dialogue_until(&mut yes,"A beats B and direction keys",|g|g.multichoice.is_some());assert_eq!(yes.money,150);assert_eq!(yes.multichoice.as_ref().unwrap().row_cursor(),0);assert_eq!(icons(&yes),OLD);
 // Without A, B wins over Up/Down and answers NO immediately from YES.
 let mut no=setup(200);question(&mut no);
 let mut cancel=InputState::new();for button in [GbButton::B,GbButton::Up,GbButton::Down] {cancel.press(button);}no.update_processed(&cancel);idle(&mut no,1);
 cleanup(&mut no);assert_eq!(no.money,200);assert_eq!(icons(&no),OLD);assert_eq!(no.photo_flash_starts,0);
}
