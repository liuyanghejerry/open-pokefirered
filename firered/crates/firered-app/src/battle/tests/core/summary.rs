//! Summary regression tests.

use super::*;

/// ⑩ `BattleScript_EffectFakeOut` (:2044-2051):
/// Unusable moves are checked before opening the move-selection window.
#[test]
fn single_move_selection_all_unusable_fight_commits_struggle_after_page() {
    let d=dex();let c=chart();
    for gate in 0..7 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["FOCUS_PUNCH"])],"MAGIKARP",30,5);
        settle_intro(&mut b,&d,&c);b.enemy.moves=vec![("SPLASH".into(),30)];b.ai_flags=0;
        b.player.hp=2000;b.player.max_hp=2000;b.enemy.hp=2000;b.enemy.max_hp=2000;
        match gate {
            0=>b.player.moves[0].1=0,
            1=>b.player_disabled=Some(("FOCUS_PUNCH".into(),4)),
            2=>{b.player_tormented=true;b.player_last_move=Some("FOCUS_PUNCH".into());},
            3=>{b.player.moves=vec![("SPLASH".into(),30)];b.player_taunted=4;},
            4=>{b.enemy_imprison=true;b.enemy.moves.push(("FOCUS_PUNCH".into(),5));},
            5=>{b.player.moves.push(("SPLASH".into(),30));b.player_encore=Some(("FOCUS_PUNCH".into(),4));b.player_disabled=Some(("FOCUS_PUNCH".into(),4));},
            6=>{b.player.moves[0].1=0;b.player.moves.push(("SPLASH".into(),30));b.player.held_item=Some("CHOICE_BAND".into());b.player_choiced=Some("FOCUS_PUNCH".into());},
            _=>unreachable!(),
        }
        let pp=b.player.moves.clone();let rng=b.rng.clone();let hp=[b.player.hp,b.enemy.hp];
        let press=|b:&mut Battle,button|{let mut i=InputState::new();i.begin_frame();i.press(button);b.update(&d,&c,&i);};
        press(&mut b,GbButton::A);
        assert!(matches!(b.phase,BattlePhase::Menu));assert!(b.move_selection_page.as_ref().unwrap().struggle);
        assert_eq!(b.message,["SNORLAX has no","moves left!"]);assert_eq!(b.player.moves,pp);
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());assert_eq!([b.player.hp,b.enemy.hp],hp);
        // An early press cannot acknowledge the page or select the action.
        press(&mut b,GbButton::A);assert!(b.move_selection_page.as_ref().unwrap().struggle);
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.player.moves,pp);
        for _ in 0..400 {b.update(&d,&c,&InputState::new());}
        assert!(b.message_waits_for_a());
        press(&mut b,GbButton::B);
        assert!(b.move_selection_page.is_some());
        let callbacks=crate::game::text_speed_per_char(b.text_speed)+3;
        for frame in 1..=callbacks {
            b.update(&d,&c,&InputState::new());
            assert_eq!(b.move_selection_page.is_none(),frame==callbacks);
        }
        assert!(matches!(b.phase,BattlePhase::Resolving {..}));assert!(b.move_selection_page.is_none());
        assert!(b.script.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:true,move_name,..} if move_name=="STRUGGLE")));
        assert!(!b.script.iter().any(|s|matches!(s,Step::PlayLabelAnim {label:"General_FocusPunchSetUp",attacker_is_player:true,..})));
        assert_eq!(b.player.moves,pp,"gate {gate}: STRUGGLE spends no moveset PP");
        if gate==6 {assert_eq!(b.player_choiced.as_deref(),Some("FOCUS_PUNCH"));}
    }
}

#[test]
fn single_move_selection_refusals_preserve_turn_and_follow_native_precedence() {
    let d=dex();let c=chart();
    for gate in 0..6 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SPLASH","TACKLE"])],"MAGIKARP",30,5);
        settle_intro(&mut b,&d,&c);b.player_disabled=Some(("SPLASH".into(),4));
        if gate>=1 {b.player_tormented=true;b.player_last_move=Some("SPLASH".into());}
        if gate>=2 {b.player_taunted=4;}
        if gate>=3 {b.enemy_imprison=true;b.enemy.moves=vec![("SPLASH".into(),30)];}
        if gate>=4 {b.player.held_item=Some("CHOICE_BAND".into());b.player_choiced=Some("TACKLE".into());}
        if gate>=5 {b.player.moves[0].1=0;}
        let pp=b.player.moves.clone();let rng=b.rng.clone();let hp=[b.player.hp,b.enemy.hp];
        let press=|b:&mut Battle,button|{let mut i=InputState::new();i.begin_frame();i.press(button);b.update(&d,&c,&i);};
        press(&mut b,GbButton::A);assert!(matches!(b.phase,BattlePhase::MoveSelect));
        press(&mut b,GbButton::A);assert!(!b.move_selection_page.as_ref().unwrap().struggle);
        let expected=match gate {
            0=>vec!["SNORLAX's SPLASH","is disabled!"],
            1=>vec!["SNORLAX can't use the same","move in a row due to the TORMENT!"],
            2=>vec!["SNORLAX can't use","SPLASH after the TAUNT!"],
            3=>vec!["SNORLAX can't use the","sealed SPLASH!"],
            4=>vec!["CHOICE BAND's effect allows only","TACKLE to be used!"],
            _=>vec!["There's no PP left for","this move!"],
        };
        assert_eq!(b.message,expected);
        for _ in 0..400 {b.update(&d,&c,&InputState::new());}
        assert!(b.message_waits_for_a());
        // Selection pages hide both command and move windows over the text.
        let frame=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        let mut shown=frame();b.draw(&mut shown);b.phase=BattlePhase::Resolving {t:0};
        let mut expected_frame=frame();b.draw(&mut expected_frame);b.phase=BattlePhase::MoveSelect;
        assert_eq!(&shown.data[112*240*4..],&expected_frame.data[112*240*4..]);
        press(&mut b,GbButton::B);assert!(b.move_selection_page.is_some());
        for _ in 0..crate::game::text_speed_per_char(b.text_speed)+3 {b.update(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.is_none());assert!(matches!(b.phase,BattlePhase::MoveSelect));
        assert_eq!(b.move_cursor,0);assert_eq!(b.player.moves,pp);assert_eq!([b.player.hp,b.enemy.hp],hp);
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
        assert_eq!(b.player_disabled.as_ref().unwrap().1,4);assert_eq!(b.player_taunted,if gate>=2 {4} else {0});
        press(&mut b,GbButton::Right);press(&mut b,GbButton::A);
        assert!(matches!(b.phase,BattlePhase::Resolving {..}));assert_eq!(b.player.moves[1].1,pp[1].1);
        single_test_tick_until(&mut b,&d,&c,|b|b.script.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:true,move_name,..} if move_name=="TACKLE")));
        assert_eq!(b.player.moves[1].1,pp[1].1-1);
        assert!(b.script.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:true,move_name,..} if move_name=="TACKLE")));
    }
}

#[test]
fn single_move_selection_printer_preserves_native_terminal_and_display_at_all_speeds() {
    let d = dex(); let c = chart();
    for speed in 0..3 { for struggle in [false, true] { for arrow_callbacks in [0, 1, 9] {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH", "TACKLE"])], "MAGIKARP", 30, 5);
        settle_intro(&mut b, &d, &c);
        b.set_text_speed(speed);
        if struggle { for m in &mut b.player.moves { m.1 = 0; } }
        else { b.player_disabled = Some(("SPLASH".into(), 4)); }
        let mut press = InputState::new(); press.press(GbButton::A);
        b.update(&d, &c, &press);
        if !struggle { b.update(&d, &c, &press); }
        b.take_sfx_requests();
        let pp = b.player.moves.clone(); let hp = [b.player.hp, b.enemy.hp];
        let rng = (b.rng.state(), b.rng.calls());
        let per = crate::game::text_speed_per_char(speed) as usize;
        assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(), 1);
        for _ in 1..per {
            b.update(&d, &c, &InputState::new());
            assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(), 1);
        }
        b.update(&d, &c, &InputState::new());
        assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(), 2);
        for _ in 0..1000 {
            if b.message_waits_for_a() { break; }
            b.update(&d, &c, &InputState::new());
        }
        assert!(b.message_waits_for_a());
        for _ in 0..arrow_callbacks { b.update(&d, &c, &InputState::new()); }
        b.update(&d, &c, &press);
        assert!(!b.message_waits_for_a());
        let sounds = b.take_sfx_requests();
        assert_eq!(sounds.len(), 1); assert_eq!(sounds[0].id, firered_data::sfx::SE_SELECT);
        let frame = || FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        let mut shown = frame(); b.draw(&mut shown);
        let mut printer_frame = frame(); b.move_selection_page.as_ref().unwrap().printer.draw_message(&mut printer_frame);
        assert_eq!(&shown.data[112*240*4..], &printer_frame.data[112*240*4..]);
        let mut blank = frame(); blit_rgba(&mut blank, firered_data::battle_bg::textbox_frame(), 240, 160, 0, 0);
        assert_eq!(shown.data[112*240*4..] == blank.data[112*240*4..], arrow_callbacks % 9 == 0);
        for callback in 1..=per+3 {
            assert_eq!(b.player.moves, pp); assert_eq!([b.player.hp, b.enemy.hp], hp);
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
            b.update(&d, &c, &InputState::new());
            assert_eq!(b.move_selection_page.is_none(), callback == per+3);
            if callback < per+3 {
                let mut next = frame(); b.draw(&mut next);
                assert_eq!(&next.data[112*240*4..], &shown.data[112*240*4..]);
                assert!(b.take_sfx_requests().is_empty());
            }
        }
        if struggle { assert!(matches!(b.phase, BattlePhase::Resolving {..})); }
        else {
            assert!(matches!(b.phase, BattlePhase::MoveSelect)); assert_eq!(b.move_cursor, 0);
            assert_eq!(b.player_disabled.as_ref().unwrap().1, 4);
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
        }
    } } }
}

#[test]
fn single_move_selection_encore_skips_moves_and_ai_all_invalid_skips_scoring() {
    let d=dex();let c=chart();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SPLASH","FOCUS_PUNCH"])],"MAGIKARP",30,5);
    settle_intro(&mut b,&d,&c);b.player_encore=Some(("SPLASH".into(),4));b.move_cursor=1;
    let mut i=InputState::new();i.begin_frame();i.press(GbButton::A);b.update(&d,&c,&i);
    assert!(matches!(b.phase,BattlePhase::Resolving {..}));assert!(b.move_selection_page.is_none());
    assert!(b.script.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:true,move_name,..} if move_name=="SPLASH")));
    assert!(!b.script.iter().any(|s|matches!(s,Step::PlayLabelAnim {attacker_is_player:true,..})));
    for gate in 0..7 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["FOCUS_PUNCH"])],"SNORLAX",30,5);
        b.enemy.moves=vec![("FOCUS_PUNCH".into(),5)];
        match gate {
            0=>b.enemy.moves[0].1=0,
            1=>b.enemy_disabled=Some(("FOCUS_PUNCH".into(),4)),
            2=>{b.enemy_tormented=true;b.enemy_last_move=Some("FOCUS_PUNCH".into());},
            3=>{b.enemy.moves=vec![("SPLASH".into(),30)];b.enemy_taunted=4;},
            4=>b.player_imprison=true,
            5=>{b.enemy.moves.push(("SPLASH".into(),30));b.enemy_encore=Some(("FOCUS_PUNCH".into(),4));b.enemy_disabled=Some(("FOCUS_PUNCH".into(),4));},
            _=>{b.enemy.moves[0].1=0;b.enemy.moves.push(("SPLASH".into(),30));b.enemy.held_item=Some("CHOICE_BAND".into());b.enemy_choiced=Some("FOCUS_PUNCH".into());},
        }
        let rng=b.rng.clone();assert_eq!(b.pick_enemy_move(&d,&c),"STRUGGLE");
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
        let mut steps=vec![];b.focus_punch_setup(&d,false,"FOCUS_PUNCH",true,&mut steps);assert!(steps.is_empty());
    }
}

#[test]
fn summary_indicators_ailment_prioritizes_fnt_and_major_status_over_pokerus() {
    use firered_data::StatusCondition as S;
    let d=dex();let mut mon=Mon::new(&d,"CHARMANDER",12,&["SCRATCH"]);
    for (status,expected) in [(None,0),(Some(S::None),0),(Some(S::Sleep(0)),0),
        (Some(S::Confusion(3)),0),(Some(S::Poison),1),(Some(S::Paralysis),2),
        (Some(S::Sleep(3)),3),(Some(S::Freeze),4),(Some(S::Burn),5)] {
        mon.status=status;
        for raw in [0,0x10,0x31] {
            mon.pokerus=raw;mon.hp=1;
            assert_eq!(summary_ailment(&mon),if expected==0 && raw==0x31 {6} else {expected});
            mon.hp=0;assert_eq!(summary_ailment(&mon),7);
        }
    }
}

#[test]
fn summary_indicators_single_exp_uses_active_and_cured_pokerus_and_preserves_origin() {
    let d=dex();
    for (raw,macho,speed_ev) in [(0,false,1),(0,true,2),(0x31,false,2),(0x10,false,2),(0x10,true,4)] {
        let mut recipient=Mon::new(&d,"CHARMANDER",50,&["SCRATCH"]);
        recipient.pokerus=raw;recipient.markings=0xa5;
        if macho {recipient.held_item=Some("MACHO_BRACE".into());}
        let mut bench=Mon::new(&d,"PIDGEY",30,&["TACKLE"]);bench.markings=0x72;bench.pokerus=0x42;
        let mut original=vec![recipient,bench];
        let mut b=Battle::new(&d,original.clone(),"RATTATA",2,7);
        b.sent_in.fill(false);b.sent_in[0]=true;
        b.fainted_enemies=vec![("RATTATA".into(),2,vec![0])];
        let steps=b.grant_faint_exp(&d);
        assert_eq!(b.party[0].evs,[0;6],"planning has not committed the award");
        for step in steps {if let Step::ExpBar {grant:Some(grant),..}=step {b.commit_exp_grant(grant);}}
        assert_eq!(b.party[0].evs,[0,0,0,speed_ev,0,0]);
        assert_eq!((b.party[0].markings,b.party[0].pokerus),(0xa5,raw));
        b.try_switch_with(1,false).unwrap();
        let mut bag=firered_data::Bag::default();b.finish(&mut original,&mut bag);
        assert_eq!(original[0].evs,[0,0,0,speed_ev,0,0]);
        assert_eq!((original[0].markings,original[0].pokerus),(0xa5,raw));
        assert_eq!((original[1].markings,original[1].pokerus),(0x72,0x42));
    }
}
