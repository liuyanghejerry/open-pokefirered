//! Experience regression tests.

use super::*;

#[test]
fn free_level_move_updates_the_correct_active_row_in_doubles() {
    let d = dex();
    let learner = Mon::new(&d, "CHARMANDER", 7, &["SCRATCH", "GROWL", "TACKLE", "CUT"]);
    let foe = Mon::new(&d, "RATTATA", 5, &["TACKLE"]);
    for (active, transformed) in [(Some(0), false), (Some(1), false), (Some(1), true), (None, false)] {
        let party = vec![foe.clone(), foe.clone(), learner.clone()];
        let mut b = DoubleBattle::new_trainer(&d, &party, "TEST", "TEST", 1, vec![foe.clone(), foe.clone()], 42);
        b.player_party[2].moves[1] = ("NONE".into(), 0);
        if let Some(slot) = active {
            b.slot_party_index[slot] = 2;
            b.player[slot] = DoubleBattler::new(learner.clone());
            b.player[slot].mon.moves[2] = ("NONE".into(), 0);
            b.player[slot].transformed = transformed;
        }
        b.phase = DPhase::Resolve;
        b.messages = vec!["".into()];
        b.learn_events = vec![(0, LearnEvent::Ask { party_index: 2, name: "EMBER".into() })];
        b.start_front_learn_event();
        assert_eq!(b.player_party[2].moves[1], ("EMBER".into(), 25));
        assert!(b.move_learn.is_none() && b.learn_page.is_some());
        for (slot, battler) in b.player.iter().enumerate() {
            assert_eq!(battler.mon.moves.iter().position(|(mv, _)| mv == "EMBER"),
                       (active == Some(slot) && !transformed).then_some(2));
        }
    }
}

#[test]
fn live_learning_choice_cleanup_uses_the_party_recipient_and_live_moves() {
    let d = dex();
    for active in [Some(0), Some(1), None] {
        for transformed in [false, true] {
            let learner = Mon::new(&d, "CHARMANDER", 19, &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"]);
            let party = vec![Mon::new(&d, "SQUIRTLE", 40, &["TACKLE"]),
                Mon::new(&d, "PIDGEY", 40, &["TACKLE"]), learner.clone()];
            let mut b = DoubleBattle::new_trainer(&d, &party, "TEST", "TEST", 1,
                vec![Mon::new(&d, "RATTATA", 5, &["TACKLE"]), Mon::new(&d, "PIDGEY", 5, &["TACKLE"])], 42);
            if let Some(slot) = active {
                b.player[slot] = DoubleBattler::new(learner);
                b.player[slot].transformed = transformed;
                b.slot_party_index[slot] = 2;
            }
            for battler in &mut b.player { battler.choiced = Some("GROWL".into()); }
            b.move_learn = Some((2, "SMOKESCREEN".into()));
            let calls = b.rng.calls();
            assert_eq!(b.commit_live_move_learning(Some(1), &d), Some(Some("GROWL".into())));
            assert!(b.player.iter().all(|b| b.choiced.as_deref() == Some("GROWL")), "Summary must not clear a choice lock");
            b.update_learning_choice_lock();
            for slot in 0..2 {
                let expected = if active == Some(slot) && !transformed { None } else { Some("GROWL") };
                assert_eq!(b.player[slot].choiced.as_deref(), expected);
            }
            assert!(b.move_learn.is_some());
            assert_eq!(b.rng.calls(), calls);
        }
    }
}

#[test]
fn doubles_exp_commits_each_level_after_its_box_and_live_lesson() {
    let d=dex();let c=chart();let growth=firered_data::Growth::load();
    for active in [Some(0),Some(1),None] {
        let mut recipient=Mon::new(&d,"CHARMANDER",18,&["DIVE","SCARY_FACE","EMBER","METAL_CLAW"]);
        recipient.exp=growth.exp_for_level("CHARMANDER",19)-1;
        if active.is_none() {recipient.held_item=Some("EXP_SHARE".into());}
        let party=vec![Mon::new(&d,"SQUIRTLE",40,&["TACKLE"]),
            Mon::new(&d,"PIDGEY",40,&["TACKLE"]),recipient.clone()];
        let mut b=DoubleBattle::new_trainer(&d,&party,"TEST","TEST",1,
            vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"PIDGEY",5,&["TACKLE"])],42);
        b.messages.clear();b.phase=DPhase::Resolve;b.sent_in.fill(false);b.box_entry_t=BOX_ENTRY_FRAMES;
        if let Some(slot)=active {b.player[slot]=DoubleBattler::new(recipient.clone());b.slot_party_index[slot]=2;b.sent_in[2]=true;}
        let participants:Vec<_>=b.sent_in.iter().enumerate().filter_map(|(i,s)|s.then_some(i)).collect();
        let base=growth.exp_gain(d.species("BLISSEY").unwrap().exp_yield,100);
        let gained=firered_data::battle::exp_awards(&b.player_party,base,&participants,true)
            .into_iter().find(|a|a.slot==2).unwrap().gained;
        let mut expected=recipient.clone();
        for _ in 0..3 {
            firered_data::growth::gain_evs(&mut expected.evs,&d.species("BLISSEY").unwrap().ev_yield,false);
            growth.grant_exp(&mut expected,gained,&d);
            b.grant_faint_exp(&d,"BLISSEY",100);
        }
        assert_eq!(b.player_party[2].exp,recipient.exp);assert_eq!(b.player_party[2].level,18);
        assert_eq!(b.player_party[2].evs,recipient.evs);assert!(b.level_box.is_none());
        let mut input=InputState::new();let mut seen_boxes=Vec::new();let mut asks=Vec::new();
        for _ in 0..20000 {
            if b.phase!=DPhase::Resolve {break;}
            if let Some(up_box)=b.level_box {
                let level=b.player_party[2].level;
                assert_eq!(b.player_party[2].exp,growth.exp_for_level("CHARMANDER",level));
                if !seen_boxes.contains(&(level,up_box.page)) {
                    seen_boxes.push((level,up_box.page));
                    if active==Some(1) && level==19 {
                        if let Ok(dir)=std::env::var("FRLG_DOUBLE_LEVEL_SCREENSHOT_DIR") {
                            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);b.draw(&mut fb);
                            fb.save_png(&std::path::Path::new(&dir).join(format!("double-level-page-{}.png",up_box.page))).unwrap();
                        }
                    }
                }
                let exp=b.player_party[2].exp;let evs=b.player_party[2].evs;let rng=b.rng.calls();
                b.update_ui(&d,&c,&InputState::new());
                assert_eq!(b.player_party[2].exp,exp);assert_eq!(b.player_party[2].evs,evs);assert_eq!(b.rng.calls(),rng);
            }
            if let Some((idx,name))=b.move_learn.clone() {
                assert_eq!(idx,2);asks.push((b.player_party[idx].level,name.clone()));
                assert_eq!(b.player_party[idx].exp,growth.exp_for_level("CHARMANDER",b.player_party[idx].level));
                if name=="SMOKESCREEN" {assert!(b.finish_move_learning(Some(1),&d));}
                else {assert!(b.finish_move_learning(None,&d));}
            }
            input.begin_frame();input.press(GbButton::A);b.update_ui(&d,&c,&input);input.release(GbButton::A);
        }
        assert_eq!(b.phase,DPhase::Choose {slot:0});assert!(b.player_party[2].level>=25);
        assert!(asks.contains(&(19,"SMOKESCREEN".into())));
        assert!(asks.contains(&(25,"SCARY_FACE".into())),"forgetting the future move must allow its later live offer");
        for level in 19..=b.player_party[2].level {
            assert!(seen_boxes.contains(&(level,1)));assert!(seen_boxes.contains(&(level,2)));
        }
        assert_eq!(seen_boxes.len(),2*(b.player_party[2].level as usize-18));
        assert_eq!(b.player_party[2].moves[1].0,"SMOKESCREEN");
        assert_eq!(b.player_party[2].exp,expected.exp);assert_eq!(b.player_party[2].level,expected.level);
        assert_eq!(b.player_party[2].evs,expected.evs,"each faint awards EVs once, not once per EXP pass");
        assert_eq!(crate::battle::level_box_stats(&b.player_party[2]),crate::battle::level_box_stats(&expected));
    }
}

#[test]
fn level_up_refreshes_live_stats_with_retail_right_sp_def_omission() {
    let d=dex();let growth=firered_data::Growth::load();
    for slot in 0..2 {for transformed in [false,true] {for level_up in [false,true] {
        let mut recipient=Mon::new(&d,"SNORLAX",30,&["TACKLE"]);
        if level_up {recipient.exp=growth.exp_for_level("SNORLAX",31)-1;}
        recipient.hp=recipient.max_hp-10;
        let party=vec![Mon::new(&d,"SQUIRTLE",40,&["TACKLE"]),
            Mon::new(&d,"PIDGEY",40,&["TACKLE"]),recipient.clone()];
        let mut b=DoubleBattle::new_trainer(&d,&party,"TEST","TEST",1,
            vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"PIDGEY",5,&["TACKLE"])],42);
        b.player[slot]=DoubleBattler::new(recipient.clone());b.slot_party_index[slot]=2;
        b.sent_in.fill(false);b.sent_in[2]=true;
        b.player[slot].stages.attack=2;b.player[slot].stages.speed=-1;
        b.player[slot].status=StatusCondition::Poison;
        // Distinct copied stats expose a missing refresh even when a
        // normal one-level stat increment would round to zero.
        let live=&mut b.player[slot].mon;
        live.attack=501;live.defense=502;live.speed=503;live.sp_atk=504;live.sp_def=505;
        if transformed {
            b.player[slot].transformed=true;b.player[slot].pre_transform=Some(recipient.clone());
            b.player[slot].mon.moves=vec![("SURF".into(),5)];
            b.player[slot].mon.type_ids=vec![11];
        }
        let moves=b.player[slot].mon.moves.clone();let types=b.player[slot].mon.type_ids.clone();
        let partner=b.player[1-slot].mon.clone();
        b.take_sfx_requests();
        b.messages.clear();b.phase=DPhase::Resolve;
        b.grant_faint_exp(&d,"RATTATA",5);
        assert_eq!(b.player_party[2].exp,recipient.exp,"queueing is not granting EXP");
        while b.phase==DPhase::Resolve {b.page();}
        let sounds=b.take_sfx_requests();
        assert!(!sounds.iter().any(|s|s.id==firered_data::sfx::SE_EXP));
        assert_eq!(sounds.iter().any(|s|s.id==firered_data::sfx::MUS_LEVEL_UP),level_up);
        let row=&b.player_party[2];let live=&b.player[slot].mon;
        assert_eq!(row.level,if level_up {31} else {30});assert_eq!(live.level,row.level);
        assert_eq!(live.exp,row.exp);assert!(live.exp>recipient.exp);
        assert_eq!(live.hp,recipient.hp+row.max_hp-recipient.max_hp);assert_eq!(live.max_hp,row.max_hp);
        let expected=if level_up {[row.attack,row.defense,row.speed,row.sp_atk]} else {[501,502,503,504]};
        assert_eq!([live.attack,live.defense,live.speed,live.sp_atk],expected);
        assert_eq!(live.sp_def,if level_up && slot==0 {row.sp_def} else {505});
        assert_eq!(live.moves,moves);assert_eq!(live.type_ids,types);
        assert_eq!(b.player[slot].stages.attack,2);assert_eq!(b.player[slot].stages.speed,-1);
        assert_eq!(b.player[slot].status,StatusCondition::Poison);
        assert_eq!(b.player[1-slot].mon.hp,partner.hp);assert_eq!(b.player[1-slot].mon.exp,partner.exp);
        assert_eq!(b.player[1-slot].mon.sp_def,partner.sp_def);
    }}}
}

#[test]
fn free_level_move_follows_the_recipients_field_slot_and_permanent_cache() {
    let d=dex();let growth=firered_data::Growth::load();
    for active in 0..2 {for transformed in [false,true] {
        let mut recipient=Mon::new(&d,"CHARMANDER",6,&["SCRATCH","GROWL"]);
        recipient.exp=growth.exp_for_level("CHARMANDER",7)-1;
        recipient.moves[0].1=0;recipient.moves[1].1=0;recipient.pp_ups=[3,1,0,0];
        let party=vec![Mon::new(&d,"SQUIRTLE",10,&["TACKLE"]),
            Mon::new(&d,"PIKACHU",10,&["THUNDERSHOCK"]),recipient];
        let mut b=DoubleBattle::new_trainer(&d,&party,"TEST","TEST",1,
            vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"PIDGEY",5,&["TACKLE"])],42);
        b.player[active]=DoubleBattler::new(party[2].clone());b.slot_party_index[active]=2;
        b.sent_in.fill(false);b.sent_in[2]=true;
        let partner=b.player[1-active].mon.moves.clone();
        b.player[active].mon.moves[1]=("TWISTER".into(),5);
        if transformed {b.player[active].pre_transform=Some(party[2].clone());}
        b.player[active].transformed=transformed;
        let temporary=b.player[active].mon.moves.clone();
        b.messages.clear();b.phase=DPhase::Resolve;
        b.grant_faint_exp(&d,"RATTATA",5);
        assert_eq!(b.player_party[2].level,6);
        while b.phase==DPhase::Resolve {b.page();}
        assert!(b.outcome.is_none());assert_eq!(b.player_party[2].level,7);
        assert_eq!(b.player[1-active].mon.moves,partner,"partner must not learn recipient's move");
        assert_eq!(&b.player[active].mon.moves[..2],temporary.as_slice());
        if transformed {
            assert_eq!(b.player[active].mon.moves,temporary);
            assert_eq!(b.player[active].pre_transform.as_ref().unwrap().level,7);
            assert_eq!(b.move_info[active].len(),2);
        } else {
            assert_eq!(b.player[active].mon.moves[2],("EMBER".into(),25));
            assert_eq!(b.player[active].mon.pp_ups,[3,1,0,0]);
            assert_eq!(b.move_info[active].len(),3,"move window is refreshed");
        }
        assert_eq!(b.player[active].party_moves[2],("EMBER".into(),25));
        b.store_battler(active);b.sync_party_row_from_live(2);
        assert_eq!(b.player_party[2].moves,vec![("SCRATCH".into(),0),("GROWL".into(),0),("EMBER".into(),25)]);
        assert_eq!(b.player[active].outgoing_party_mon().moves,b.player_party[2].moves);
        assert!(b.exp_learns.is_empty());
    }}
}

#[test]
fn exp_share_bench_free_move_does_not_change_either_active_moveset() {
    let d=dex();let growth=firered_data::Growth::load();
    let mut bench=Mon::new(&d,"CHARMANDER",6,&["SCRATCH","GROWL"]);
    bench.exp=growth.exp_for_level("CHARMANDER",7)-1;
    bench.held_item=Some("EXP_SHARE".into());
    let party=vec![Mon::new(&d,"SQUIRTLE",10,&["TACKLE"]),
        Mon::new(&d,"PIKACHU",10,&["THUNDERSHOCK"]),bench];
    let mut b=DoubleBattle::new_trainer(&d,&party,"TEST","TEST",1,
        vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"PIDGEY",5,&["TACKLE"])],42);
    let moves=[b.player[0].mon.moves.clone(),b.player[1].mon.moves.clone()];
    b.messages.clear();b.phase=DPhase::Resolve;
    b.grant_faint_exp(&d,"RATTATA",5);
    assert_eq!(b.player_party[2].level,6);
    while b.phase==DPhase::Resolve {b.page();}
    assert_eq!(b.player_party[2].level,7);
    assert_eq!(b.player_party[2].moves[2],("EMBER".into(),25));
    for slot in 0..2 {
        assert_eq!(b.player[slot].mon.moves,moves[slot]);
        assert_eq!(b.player[slot].party_moves,moves[slot]);
        assert_eq!(b.move_info[slot].len(),moves[slot].len());
    }
    let incoming=DoubleBattler::switch_in(b.player_party[2].clone());
    assert_eq!(incoming.mon.moves[2],("EMBER".into(),25));
    assert_eq!(incoming.party_moves,incoming.mon.moves);
}
