// Controlled fixtures exercise real Game.update input/callback paths. They
// are not genuine-save progression or a PSA animation/pixel equivalence claim.
fn tm_field_fixture(item: &str, species: &str, moves: &[&str]) -> FireRedGame {
    let mut g=game_on("PalletTown_PlayersHouse_2F",7,5);
    g.text_speed=2;
    g.party.clear();
    let mut mon=Mon::new(&g.pokedex,species,15,moves);
    mon.friendship=80;mon.met_place="VIRIDIAN CITY".into();mon.met_location=Some(1);
    g.party.push(mon);
    g.bag=firered_data::Bag::default();
    assert!(g.bag.add(item,2));
    g.vars.set("VAR_RESULT",73);
    g
}
fn tm_field_state(g:&FireRedGame)->serde_json::Value {
    g.debug_server_state()["native_party_bag_parent"].clone()
}
fn tm_field_wait(g:&mut FireRedGame,label:&str,predicate:impl Fn(&FireRedGame)->bool) {
    for _ in 0..2048 {
        if predicate(g) {return;}
        g.update(&InputState::new());
    }
    panic!("{label}: parent={} tutor={}",tm_field_state(g),g.debug_server_state()["field_tutor_native"]);
}
fn tm_field_ready(g:&mut FireRedGame) {
    tm_field_wait(g,"Field TM list",|g| {
        let d=tm_field_state(g);d["ready"]==true&&d["tm"]["leaf"]["task"]=="ListInput"
    });
    assert_eq!(tm_field_state(g)["tm"]["leaf"]["mode"],"Field");
}
fn tm_field_open(g:&mut FireRedGame) {
    // A fixture starts at a real Bag list; selecting OPEN uses the ordinary
    // StartMenu request and the key item's FieldUseFunc route.
    g.menu=Some(g.new_start_menu());
    let m=g.menu.as_mut().unwrap();m.state=crate::battle::MenuState::Bag;m.bag_pocket=4;
    m.cursor=g.bag.slots.iter().filter(|(n,_)|g.items.get(n).and_then(|i|i.pocket.as_deref())==Some("KEY_ITEMS"))
        .position(|(n,_)|n=="TM_CASE").unwrap();
    press(g,GbButton::A);press(g,GbButton::A);tm_field_ready(g);
}
fn tm_field_action(g:&mut FireRedGame,row:usize) {
    press(g,GbButton::A);
    tm_field_wait(g,"TM context",|g|tm_field_state(g)["tm"]["leaf"]["task"]=="FieldContext");
    for _ in 0..row {press(g,GbButton::Down);}
    press(g,GbButton::A);
}
fn tm_field_picker(g:&mut FireRedGame) {
    tm_field_wait(g,"TM USE Party picker",|g| {
        let d=g.debug_server_state()["field_tutor_native"].clone();
        d["ready"]==true&&d["task"]=="Task_HandleChooseMonInput"
    });
}
fn tm_field_ack_to_list(g:&mut FireRedGame) {
    for _ in 0..4096 {
        let d=tm_field_state(g);
        if d["ready"]==true&&d["tm"]["leaf"]["task"]=="ListInput" {return;}
        press(g,GbButton::A);
        for _ in 0..5 {g.update(&InputState::new());}
    }
    panic!("TM result did not return: {}",g.debug_server_state());
}
fn tm_field_drive(g:&mut FireRedGame,label:&str,predicate:impl Fn(&FireRedGame)->bool) {
    for _ in 0..4096 {
        if predicate(g) {return;}
        let d=g.debug_server_state()["field_tutor_native"].clone();
        if d["printer"]["active"]==true
            && matches!(d["printer"]["state"].as_str(),Some("Wait"|"Clear"|"ScrollStart")) {
            press(g,GbButton::A);
        } else {g.update(&InputState::new());}
    }
    panic!("{label}: {}",g.debug_server_state());
}
fn tm_field_question(g:&mut FireRedGame,task:&str) {
    tm_field_drive(g,task,|g| {
        let d=g.debug_server_state()["field_tutor_native"].clone();d["task"]==task&&d["ready"]==true
    });
}
fn tm_field_summary_ready(g:&FireRedGame)->bool {
    g.debug_server_state()["field_tutor_native"]["scene"]=="Summary"
        && g.menu.as_ref().is_some_and(|m|m.summary_selection_setup.is_none()
            &&m.summary_selection_return.is_none()
            &&m.summary_selection_task.as_ref().is_some_and(|task|task.input_ready())
            &&!m.summary_palette_fade.as_ref().is_some_and(|fade|fade.active()))
}

/// Story reward fixtures have one machine. Use START, the real key pocket,
/// TM CASE and the tutor callbacks, including the full-moveset confirmation.
fn teach_story_hm(g: &mut FireRedGame, item: &str, name: &str) {
    let machines: Vec<_> = g.bag.slots.iter()
        .filter(|(n, q)| *q > 0 && (n.starts_with("HM") || (n.starts_with("TM") && n != "TM_CASE")))
        .map(|(n, _)| n.as_str()).collect();
    assert_eq!(machines, [item], "the story fixture selects its only machine");
    let count = g.bag.count(item);
    press(g, GbButton::Start);
    tm_field_wait(g, "story START ready", |g| g.menu.as_ref().is_some_and(|m|
        m.state == crate::battle::MenuState::Root) && g.debug_server_state()["menu"]["locked"] == false);
    for _ in 0..10 {
        let menu = g.menu.as_ref().unwrap();
        if menu.root_items()[menu.cursor] == "BAG" { break; }
        press(g, GbButton::Down);
    }
    assert_eq!(g.menu.as_ref().unwrap().root_items()[g.menu.as_ref().unwrap().cursor], "BAG");
    press(g, GbButton::A);
    field_bag_ready(g); field_bag_select(g, "TM_CASE"); field_bag_choice(g, "OPEN");
    tm_field_ready(g); tm_field_action(g, 0); tm_field_picker(g);
    let full = g.party[0].moves.len() == 4;
    press(g, GbButton::A);
    if full {
        tm_field_question(g, "Task_HandleReplaceMoveYesNoInput");
        press(g, GbButton::A);
        tm_field_drive(g, "story HM replacement Summary", tm_field_summary_ready);
        let menu = g.menu.as_ref().unwrap();
        assert_eq!(menu.summary_page, crate::summary::Page::MovesInfo);
        assert_eq!(menu.move_select.as_ref().map(|s|s.name.as_str()), Some(name));
        press(g, GbButton::A);
    }
    tm_animation_drive(g, "story HM learned confirmation", |g| {
        let printer = tm_animation_state(g)["printer"].clone();
        let raw: Vec<u8> = serde_json::from_value(printer["raw"].clone()).unwrap_or_default();
        let text = field082_decode(&raw);
        text.contains("learned") && text.contains(name)
    });
    tm_field_ack_to_list(g);
    assert!(g.party[0].moves.iter().any(|(m, _)| m == name), "learned {name}");
    assert_eq!(g.bag.count(item), count, "the HM is reusable");
    press(g, GbButton::B); field_bag_ready(g); press(g, GbButton::B);
    tm_field_wait(g, "story Bag returns to START", |g| g.native_party_bag_parent.is_none()
        && g.menu.as_ref().is_some_and(|m|m.state == crate::battle::MenuState::Root)
        && g.debug_server_state()["menu"]["locked"] == false);
    press(g, GbButton::B);
    tm_field_wait(g, "story START releases the field", |g|g.menu.is_none()
        && g.screen_fade.is_none() && !g.field_controls_locked());
}

#[test]
fn tm_field_replacement_cancel_retries_and_selected_slot_only_is_written() {
    let mut g=tm_field_fixture("TM03","SQUIRTLE",&["TACKLE","GROWL","BUBBLE","WITHDRAW"]);
    g.party[0].pp_ups=[2,3,1,2];
    let before=g.party[0].moves.clone();
    tm_field_open(&mut g);tm_field_action(&mut g,0);tm_field_picker(&mut g);
    press(&mut g,GbButton::A);tm_field_question(&mut g,"Task_HandleReplaceMoveYesNoInput");
    // Decline replacement, then decline stopping: no TM consumed in either question.
    press(&mut g,GbButton::B);tm_field_question(&mut g,"Task_HandleStopLearningMoveYesNoInput");
    assert_eq!(g.party[0].moves,before);assert_eq!(g.bag.count("TM03"),2);
    press(&mut g,GbButton::B);tm_field_question(&mut g,"Task_HandleReplaceMoveYesNoInput");
    press(&mut g,GbButton::A);tm_field_drive(&mut g,"Summary entry",tm_field_summary_ready);
    // B from Summary returns through the stop prompt; the same TM can be retried.
    press(&mut g,GbButton::B);tm_field_question(&mut g,"Task_HandleStopLearningMoveYesNoInput");
    press(&mut g,GbButton::B);tm_field_question(&mut g,"Task_HandleReplaceMoveYesNoInput");
    press(&mut g,GbButton::A);tm_field_drive(&mut g,"Summary retry",tm_field_summary_ready);
    press(&mut g,GbButton::Down);tm_field_wait(&mut g,"Summary slot 1",tm_field_summary_ready);
    assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row,1);
    press(&mut g,GbButton::A);tm_field_ack_to_list(&mut g);
    assert_eq!(g.party[0].moves[1].0,"WATER_PULSE");
    for i in [0,2,3] {assert_eq!(g.party[0].moves[i],before[i]);}
    assert_eq!(g.party[0].pp_ups,[2,0,1,2]);assert_eq!(g.party[0].friendship,81);
    assert_eq!(g.bag.count("TM03"),1);assert_eq!(g.vars.get("VAR_RESULT"),73);
}

#[test]
fn tm_field_context_exit_and_use_cancel_preserve_bag_callback_and_data() {
    let mut g=tm_field_fixture("TM03","SQUIRTLE",&["TACKLE"]);
    let party=g.party.clone();let bag=g.bag.slots.clone();
    tm_field_open(&mut g);
    tm_field_action(&mut g,2);tm_field_ready(&mut g);
    tm_field_action(&mut g,0);tm_field_picker(&mut g);
    press(&mut g,GbButton::B);tm_field_ready(&mut g);
    assert_eq!(g.vars.get("VAR_RESULT"),73);
    assert_eq!(g.bag.slots,bag);assert_eq!(serde_json::to_value(&g.party).unwrap(),serde_json::to_value(party).unwrap());
    press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"saved Bag callback",|g|g.native_party_bag_parent.is_none());
    let m=g.menu.as_ref().unwrap();assert_eq!(m.state,crate::battle::MenuState::Bag);assert_eq!(m.bag_pocket,4);
}

#[test]
fn tm_field_no_party_and_hm_give_errors_return_to_same_list() {
    for (item,action,expected) in [("TM03",0,"There is no"),("TM03",1,"There is no"),("HM03",1,"can't be held")] {
        let mut g=tm_field_fixture(item,"SQUIRTLE",&["TACKLE"]);g.party.clear();
        tm_field_open(&mut g);tm_field_action(&mut g,action);
        tm_field_wait(&mut g,"TM error printer",|g|tm_field_state(g)["tm"]["leaf"]["task"]=="ErrorPrinter");
        let d=tm_field_state(&g);
        let raw:Vec<u8>=serde_json::from_value(d["tm"]["leaf"]["printer"]["raw"].clone()).unwrap();
        let needle:Vec<u8>=expected.chars().map(|c|LatinFont::code_char(c).unwrap() as u8).collect();
        assert!(raw.windows(needle.len()).any(|w|w==needle),"{expected}: {d}");
        for _ in 0..120 {g.update(&InputState::new());}
        press(&mut g,GbButton::B);
        assert_eq!(tm_field_state(&g)["tm"]["leaf"]["task"],"ErrorPrinter");
        tm_field_ack_to_list(&mut g);assert_eq!(g.bag.count(item),2);assert!(g.native_field_tutor.is_none());
    }
}

#[test]
fn tm_field_give_cancel_and_receipt_reopen_field_mode() {
    let mut g=tm_field_fixture("TM03","SQUIRTLE",&["TACKLE"]);
    tm_field_open(&mut g);tm_field_action(&mut g,1);
    tm_field_wait(&mut g,"GIVE picker",|g|tm_field_state(g)["callback"]=="RunParty"&&tm_field_state(g)["ready"]==true);
    press(&mut g,GbButton::B);tm_field_ready(&mut g);assert_eq!(g.bag.count("TM03"),2);
    tm_field_action(&mut g,1);
    tm_field_wait(&mut g,"GIVE picker again",|g|tm_field_state(g)["callback"]=="RunParty"&&tm_field_state(g)["ready"]==true);
    press(&mut g,GbButton::A);tm_field_ack_to_list(&mut g);
    assert_eq!(g.party[0].held_item.as_deref(),Some("TM03"));assert_eq!(g.bag.count("TM03"),1);
    assert_eq!(g.party[0].moves[0].0,"TACKLE");assert_eq!(g.vars.get("VAR_RESULT"),73);
}

#[test]
fn tm_field_native_use_allows_fainted_mon_consumes_tm_and_preserves_hm() {
    for (item,mv,remaining) in [("TM03","WATER_PULSE",1),("HM03","SURF",2)] {
        let mut g=tm_field_fixture(item,"SQUIRTLE",&["TACKLE"]);
        g.party[0].hp=0;g.party[0].pp_ups[1]=2;
        tm_field_open(&mut g);tm_field_action(&mut g,0);tm_field_picker(&mut g);
        press(&mut g,GbButton::A);tm_field_ack_to_list(&mut g);
        assert_eq!(g.party[0].moves[1].0,mv);assert_eq!(g.party[0].moves[1].1,g.pokedex.move_(mv).unwrap().pp);
        assert_eq!(g.party[0].pp_ups[1],2);assert_eq!(g.party[0].hp,0);
        assert_eq!(g.party[0].friendship,81);assert_eq!(g.vars.get("VAR_RESULT"),73);
        assert_eq!(g.bag.count(item),remaining);
    }
}

#[test]
fn tm_field_incompatible_and_known_moves_do_not_consume_or_change_party() {
    for (species,moves) in [("CHARMANDER",vec!["SCRATCH"]),("SQUIRTLE",vec!["WATER_PULSE"])] {
        let mut g=tm_field_fixture("TM03",species,&moves);
        let before=serde_json::to_value(&g.party).unwrap();
        tm_field_open(&mut g);tm_field_action(&mut g,0);tm_field_picker(&mut g);
        press(&mut g,GbButton::A);tm_field_ack_to_list(&mut g);
        assert_eq!(g.bag.count("TM03"),2);assert_eq!(serde_json::to_value(&g.party).unwrap(),before);
        assert_eq!(g.vars.get("VAR_RESULT"),73);
    }
}

#[test]
fn tm_field_registered_select_closes_to_field_without_opening_start_menu() {
    let mut g=tm_field_fixture("TM03","SQUIRTLE",&["TACKLE"]);
    g.registered_item=Some("TM_CASE".into());
    press(&mut g,GbButton::Select);tm_field_ready(&mut g);
    assert_eq!(tm_field_state(&g)["field_tm"]["registered"],true);
    press(&mut g,GbButton::Select);
    tm_field_wait(&mut g,"registered field callback",|g|g.native_party_bag_parent.is_none());
    assert!(g.menu.is_none());assert_eq!(g.bag.count("TM03"),2);
    let tile=g.actor.tile();
    for direction in [GbButton::Down,GbButton::Left,GbButton::Up,GbButton::Right] {
        // A stationary direction change can be a turn-only action. Release
        // and press again to request a step before trying another direction.
        for _ in 0..2 {press(&mut g,direction);for _ in 0..20 {g.update(&InputState::new());}}
        if g.actor.tile()!=tile {break;}
    }
    assert_ne!(g.actor.tile(),tile);
}

fn tm_animation_state(g:&FireRedGame)->serde_json::Value {
    g.debug_server_state()["field_tutor_native"]["machine"].clone()
}
fn tm_animation_drive(g:&mut FireRedGame,label:&str,predicate:impl Fn(&FireRedGame)->bool) {
    for _ in 0..4096 {
        if predicate(g){return;}
        let d=tm_animation_state(g);
        assert!(d["error"].is_null(),"{label}: {d}");
        if d["printer"]["active"]==true && matches!(d["printer"]["state"].as_str(),Some("Wait"|"Clear"|"ScrollStart")) {
            press(g,GbButton::A);
        }else{g.update(&InputState::new());}
    }
    panic!("{label}: {}",g.debug_server_state()["field_tutor_native"]);
}
fn tm_animation_replace(g:&mut FireRedGame){
    tm_field_open(g);tm_field_action(g,0);tm_field_picker(g);press(g,GbButton::A);
    tm_field_question(g,"Task_HandleReplaceMoveYesNoInput");press(g,GbButton::A);
    tm_field_drive(g,"Summary",tm_field_summary_ready);press(g,GbButton::Down);
    tm_field_wait(g,"Summary chosen slot",tm_field_summary_ready);press(g,GbButton::A);
    tm_field_wait(g,"PSA entry",|g|g.debug_server_state()["field_tutor_native"]["scene"]=="Machine");
}

#[test]
fn tm_animation_free_slot_writes_move_before_scene_and_b_skip_finishes_in_party_once(){
    let mut g=tm_field_fixture("TM03","SQUIRTLE",&["TACKLE"]);
    g.party[0].pp_ups[1]=3;
    tm_field_open(&mut g);tm_field_action(&mut g,0);tm_field_picker(&mut g);press(&mut g,GbButton::A);
    tm_field_wait(&mut g,"free-slot PSA entry",|g|g.debug_server_state()["field_tutor_native"]["scene"]=="Machine");
    assert_eq!(g.party[0].moves[1].0,"WATER_PULSE");assert_eq!(g.party[0].pp_ups[1],3);
    assert_eq!(g.bag.count("TM03"),2);assert_eq!(g.party[0].friendship,80);
    assert_eq!(tm_animation_state(&g)["initialized"],false);
    press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"skip returns through party loader",|g|g.debug_server_state()["field_tutor_native"]["scene"]=="Party");
    assert_eq!(g.bag.count("TM03"),2);assert_eq!(g.party[0].friendship,80);
    tm_field_ack_to_list(&mut g);
    assert_eq!(g.bag.count("TM03"),1);assert_eq!(g.party[0].friendship,81);
    assert_eq!(g.vars.get("VAR_RESULT"),73);
}

#[test]
fn tm_animation_replacement_preserves_move_until_callback_and_ignores_b_during_forget(){
    let mut g=tm_field_fixture("TM03","SQUIRTLE",&["TACKLE","GROWL","BUBBLE","WITHDRAW"]);
    g.party[0].pp_ups=[1,3,2,1];let before=g.party[0].moves.clone();
    tm_animation_replace(&mut g);
    assert_eq!(tm_animation_state(&g)["task"],"Forget");
    press(&mut g,GbButton::B);assert_eq!(tm_animation_state(&g)["task"],"Forget");
    tm_animation_drive(&mut g,"machine after forgetting",|g|tm_animation_state(g)["task"]=="Machine");
    assert_eq!(g.party[0].moves,before);assert_eq!(g.party[0].pp_ups,[1,3,2,1]);
    assert_eq!(g.bag.count("TM03"),2);assert_eq!(g.party[0].friendship,80);
    press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"replacement skip party",|g|g.debug_server_state()["field_tutor_native"]["scene"]=="Party");
    assert_eq!(g.party[0].moves,before);assert_eq!(g.bag.count("TM03"),2);
    tm_field_ack_to_list(&mut g);
    assert_eq!(g.party[0].moves[1].0,"WATER_PULSE");assert_eq!(g.party[0].pp_ups,[1,0,2,1]);
    for i in [0,2,3]{assert_eq!(g.party[0].moves[i],before[i]);}
    assert_eq!(g.party[0].friendship,81);assert_eq!(g.bag.count("TM03"),1);
}

#[test]
fn tm_animation_completed_replacement_commits_after_black_callback_and_never_reopens_party(){
    let mut g=tm_field_fixture("TM03","SQUIRTLE",&["TACKLE","GROWL","BUBBLE","WITHDRAW"]);
    g.party[0].pp_ups=[1,3,2,1];let before=g.party[0].moves.clone();tm_animation_replace(&mut g);
    tm_animation_drive(&mut g,"learned machine fanfare",|g|tm_animation_state(g)["cancel_disabled"]==true);
    assert_eq!(g.party[0].moves,before);assert_eq!(g.bag.count("TM03"),2);assert_eq!(g.party[0].friendship,80);
    press(&mut g,GbButton::B); // Cancel is disabled once the fanfare starts.
    for _ in 0..2048{
        let d=g.debug_server_state()["field_tutor_native"].clone();
        if d.is_null(){break;}
        assert_ne!(d["scene"],"Party");assert_eq!(g.party[0].moves,before);
        assert_eq!(g.bag.count("TM03"),2);g.update(&InputState::new());
    }
    tm_field_ready(&mut g);assert_eq!(g.party[0].moves[1].0,"WATER_PULSE");
    assert_eq!(g.party[0].pp_ups,[1,0,2,1]);assert_eq!(g.party[0].friendship,81);
    assert_eq!(g.bag.count("TM03"),1);assert_eq!(g.vars.get("VAR_RESULT"),73);
}
