//! Menu regression tests.

use super::*;

#[test]
fn wonder_guard_double_spread_keeps_other_target_and_rollout_cancels() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "SURF", 50));
    b.enemy[0] = DoubleBattler::new(mon(&d, "SHEDINJA", "SPLASH", 60));
    let hp = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
    let mut a = assist_action(Side::Player); a.move_name = "SURF".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].mon.hp, hp[0]);
    assert!(b.enemy[1].mon.hp < hp[1]);
    assert_eq!(b.player[0].persistent_moves()[0].1, 39);
    b.enemy[0] = DoubleBattler::new(mon(&d, "RATTATA", "SPLASH", 60));
    b.enemy[0].mon.ability = Some("WONDER_GUARD".into());
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "ROLLOUT", 50));
    b.player[0].rollout_count = 2;
    a.move_name = "ROLLOUT".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.player[0].rollout_count, 0);
    assert_eq!(b.player[0].persistent_moves()[0].1, 40);
    assert_eq!(b.enemy[0].mon.hp, 500);
}

#[test]
fn double_selection_all_unusable_fight_keeps_slot_until_struggle_confirmation() {
    let d=Pokedex::load();let c=TypeChart::load();
    for slot in 0..2 {for gate in 0..7 {
        let mut b=fixture();b.admit_test_enemy_bench(Vec::new());b.messages.clear();
        for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {mon.mon.hp=4000;mon.mon.max_hp=4000;mon.mon.moves=vec![("SPLASH".into(),30)];}
        b.player[slot].mon.moves=vec![("FOCUS_PUNCH".into(),5)];
        match gate {
            0=>b.player[slot].mon.moves[0].1=0,
            1=>b.player[slot].disabled=Some(("FOCUS_PUNCH".into(),4)),
            2=>{b.player[slot].tormented=true;b.player[slot].last_move=Some("FOCUS_PUNCH".into());},
            3=>{b.player[slot].mon.moves=vec![("SPLASH".into(),30)];b.player[slot].taunted=4;},
            4=>{b.enemy[1].imprison=true;b.enemy[1].mon.moves.push(("FOCUS_PUNCH".into(),5));b.enemy[1].disabled=Some(("FOCUS_PUNCH".into(),4));},
            5=>{b.player[slot].mon.moves.push(("SPLASH".into(),30));b.player[slot].encored=Some(("FOCUS_PUNCH".into(),4));b.player[slot].disabled=Some(("FOCUS_PUNCH".into(),4));},
            _=>{b.player[slot].mon.moves[0].1=0;b.player[slot].mon.moves.push(("SPLASH".into(),30));b.player[slot].mon.held_item=Some("CHOICE_BAND".into());b.player[slot].choiced=Some("FOCUS_PUNCH".into());},
        }
        if slot==1 {let mut action=assist_action(Side::Player);action.move_name="SPLASH".into();b.pending[0]=Some(action);}
        b.phase=DPhase::Choose {slot};b.action_list=true;b.cursor=0;
        let pp=b.player[slot].mon.moves.clone();let hp=[b.player[0].mon.hp,b.player[1].mon.hp];let turn=b.turn;
        let mut expected_rng=b.rng.clone();let provisional=(expected_rng.next(4) as usize&2)>>1;
        let press=|b:&mut DoubleBattle,button| {let mut i=InputState::new();i.begin_frame();i.press(button);b.update_ui(&d,&c,&i);};
        press(&mut b,GbButton::A);
        assert_eq!(b.phase,DPhase::Choose {slot});assert!(b.pending[slot].is_none());assert!(!b.picking_target);
        let page=b.move_selection_page.as_ref().unwrap();assert_eq!(page.struggle.as_ref().unwrap().target,provisional);
        assert_eq!(b.box_text().unwrap(),format!("{} has no\nmoves left!",b.player[slot].mon.display_name()));
        assert_eq!(b.rng.state(),expected_rng.state());assert_eq!(b.rng.calls(),expected_rng.calls());
        press(&mut b,GbButton::Right);assert!(b.move_selection_page.is_some());assert_eq!(b.turn,turn);
        assert_eq!(b.player[slot].mon.moves,pp);assert_eq!([b.player[0].mon.hp,b.player[1].mon.hp],hp);
        for _ in 0..600 {b.update_ui(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.as_ref().unwrap().printer.waiting());
        press(&mut b,GbButton::B);assert!(b.move_selection_page.is_some());
        for _ in 0..8 {b.update_ui(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.is_none());
        if slot==0 {assert_eq!(b.phase,DPhase::Choose {slot:1});assert_eq!(b.pending[0].as_ref().unwrap().move_name,"STRUGGLE");b.choose_action(&d,&c,1,"SPLASH",0);}
        assert_eq!(b.phase,DPhase::Resolve);assert!(b.messages.iter().any(|t|t.contains("used STRUGGLE")));
        assert_eq!(b.player[slot].mon.moves,pp);
        assert!(!b.messages.iter().any(|t|t.contains("tightening")));
        if gate==6 {assert_eq!(b.player[slot].choiced.as_deref(),Some("FOCUS_PUNCH"));}
    }}
}

#[test]
fn double_selection_refusals_preserve_each_slot_and_native_precedence() {
    let d=Pokedex::load();let c=TypeChart::load();
    for slot in 0..2 {for gate in 0..6 {
        let mut b=fixture();b.phase=DPhase::Choose {slot};b.action_list=true;b.cursor=0;b.messages.clear();
        b.player[slot].mon.moves=vec![("SPLASH".into(),30),("TACKLE".into(),30)];
        b.player[slot].disabled=Some(("SPLASH".into(),4));
        if gate>=1 {b.player[slot].tormented=true;b.player[slot].last_move=Some("SPLASH".into());}
        if gate>=2 {b.player[slot].taunted=4;}
        if gate>=3 {b.enemy[1].imprison=true;b.enemy[1].mon.moves=vec![("SPLASH".into(),30)];}
        if gate>=4 {b.player[slot].mon.held_item=Some("CHOICE_BAND".into());b.player[slot].choiced=Some("TACKLE".into());}
        if gate>=5 {b.player[slot].mon.moves[0].1=0;}
        let name=b.player[slot].mon.display_name().to_string();let rng=b.rng.clone();let pp=b.player[slot].mon.moves.clone();let turn=b.turn;
        let hp=[b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp];
        let press=|b:&mut DoubleBattle,button| {let mut i=InputState::new();i.begin_frame();i.press(button);b.update_ui(&d,&c,&i);};
        press(&mut b,GbButton::A);assert!(!b.action_list);press(&mut b,GbButton::A);
        assert!(b.move_selection_page.as_ref().unwrap().struggle.is_none());assert!(!b.picking_target);
        let expected=match gate {
            0=>format!("{name}'s SPLASH\nis disabled!"),
            1=>format!("{name} can't use the same\nmove in a row due to the TORMENT!"),
            2=>format!("{name} can't use\nSPLASH after the TAUNT!"),
            3=>format!("{name} can't use the\nsealed SPLASH!"),
            4=>"CHOICE BAND's effect allows only\nTACKLE to be used!".into(),
            _=>"There's no PP left for\nthis move!".into(),
        };assert_eq!(b.box_text().unwrap(),expected);
        let frame=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        let mut shown=frame();b.draw(&mut shown);b.phase=DPhase::Resolve;let mut control=frame();b.draw(&mut control);b.phase=DPhase::Choose {slot};
        assert_eq!(&shown.data[112*240*4..],&control.data[112*240*4..]);
        for _ in 0..600 {b.update_ui(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.as_ref().unwrap().printer.waiting());
        press(&mut b,GbButton::B);assert!(b.move_selection_page.is_some());
        for _ in 0..8 {b.update_ui(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.is_none());assert!(!b.action_list);assert_eq!(b.cursor,0);
        assert_eq!(b.phase,DPhase::Choose {slot});assert!(b.pending[slot].is_none());assert_eq!(b.turn,turn);
        assert_eq!(b.player[slot].mon.moves,pp);assert_eq!(hp,[b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp]);
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());assert_eq!(b.player[slot].disabled.as_ref().unwrap().1,4);
        press(&mut b,GbButton::Right);press(&mut b,GbButton::A);assert!(b.picking_target);assert!(b.pending[slot].is_none());
    }}
}

#[test]
fn double_selection_enemy_all_invalid_draws_only_native_provisional_target() {
    let d=Pokedex::load();let c=TypeChart::load();
    for slot in 0..2 {for gate in 0..7 {
        let mut b=fixture();b.enemy[slot].mon.moves=vec![("FOCUS_PUNCH".into(),5)];
        match gate {
            0=>b.enemy[slot].mon.moves[0].1=0,
            1=>b.enemy[slot].disabled=Some(("FOCUS_PUNCH".into(),4)),
            2=>{b.enemy[slot].tormented=true;b.enemy[slot].last_move=Some("FOCUS_PUNCH".into());},
            3=>{b.enemy[slot].mon.moves=vec![("SPLASH".into(),30)];b.enemy[slot].taunted=4;},
            4=>{b.player[1].imprison=true;b.player[1].mon.moves.push(("FOCUS_PUNCH".into(),5));},
            5=>{b.enemy[slot].mon.moves.push(("SPLASH".into(),30));b.enemy[slot].encored=Some(("FOCUS_PUNCH".into(),4));b.enemy[slot].disabled=Some(("FOCUS_PUNCH".into(),4));},
            _=>{b.enemy[slot].mon.moves[0].1=0;b.enemy[slot].mon.moves.push(("SPLASH".into(),30));b.enemy[slot].mon.held_item=Some("CHOICE_BAND".into());b.enemy[slot].choiced=Some("FOCUS_PUNCH".into());},
        }
        let mut expected=b.rng.clone();let target=(expected.next(4) as usize&2)>>1;
        let action=b.enemy_action(&d,&c,slot);assert_eq!(action.move_name,"STRUGGLE");assert_eq!(action.target_side,Side::Player);assert_eq!(action.target,target);
        assert_eq!(b.rng.state(),expected.state());assert_eq!(b.rng.calls(),expected.calls());
        b.enemy[slot].mon.hp=0;let rng=b.rng.clone();b.enemy_action(&d,&c,slot);assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
    }}
}

#[test]
fn double_selection_terminal_does_not_commit_before_controller_script_return() {
    let d=Pokedex::load();let c=TypeChart::load();
    for slot in 0..2 {for speed in 0..3 {for no_moves in [false,true] {
        let mut b=fixture();b.messages.clear();b.admit_test_enemy_bench(Vec::new());b.text_speed=speed;
        for actor in b.player.iter_mut().chain(b.enemy.iter_mut()) {actor.mon.hp=4000;actor.mon.max_hp=4000;actor.mon.moves=vec![("SPLASH".into(),30)];}
        if no_moves {b.player[slot].mon.moves[0].1=0;}
        else {b.player[slot].mon.moves.push(("TACKLE".into(),30));b.player[slot].disabled=Some(("SPLASH".into(),4));}
        if slot==1 {let mut action=assist_action(Side::Player);action.move_name="SPLASH".into();b.pending[0]=Some(action);}
        b.phase=DPhase::Choose {slot};b.action_list=true;b.cursor=0;
        let press=|b:&mut DoubleBattle,button| {let mut i=InputState::new();i.begin_frame();i.press(button);b.update_ui(&d,&c,&i);};
        press(&mut b,GbButton::A);if !no_moves {press(&mut b,GbButton::A);}
        for _ in 0..600 {b.update_ui(&d,&c,&InputState::new());}
        assert!(b.move_selection_page.as_ref().unwrap().printer.waiting());b.take_sfx_requests();
        let rng=b.rng.clone();let pp=b.player[slot].mon.moves.clone();let turn=b.turn;
        let hp=[b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp];
        press(&mut b,GbButton::B);
        assert_eq!(b.phase,DPhase::Choose {slot});assert!(b.pending[slot].is_none());
        let audio=b.take_sfx_requests();assert_eq!(audio.iter().filter(|r|r.id==firered_data::sfx::SE_SELECT).count(),1);
        let per=match speed {0=>8,1=>4,_=>1};
        for frame in 1..=per+3 {
            b.update_ui(&d,&c,&InputState::new());
            if frame<per+3 {
                assert!(b.move_selection_page.is_some());assert_eq!(b.phase,DPhase::Choose {slot});assert!(b.pending[slot].is_none());
                assert_eq!(b.player[slot].mon.moves,pp);assert_eq!(b.turn,turn);assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
                assert_eq!([b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp],hp);
            } else {assert!(b.move_selection_page.is_none());}
        }
        if no_moves {
            if slot==0 {assert_eq!(b.phase,DPhase::Choose {slot:1});assert_eq!(b.pending[0].as_ref().unwrap().move_name,"STRUGGLE");}
            else {assert_eq!(b.phase,DPhase::Resolve);assert!(b.messages.iter().any(|t|t.contains("used STRUGGLE")));}
        } else {assert_eq!(b.phase,DPhase::Choose {slot});assert!(!b.action_list);assert_eq!(b.cursor,0);assert!(b.pending[slot].is_none());}
    }}}
}

#[test]
fn double_selection_encore_commits_before_menu_and_ai_uses_available_alternative() {
    let d=Pokedex::load();let c=TypeChart::load();
    for slot in 0..2 {
        let mut b=fixture();b.messages.clear();b.admit_test_enemy_bench(Vec::new());
        for actor in b.player.iter_mut().chain(b.enemy.iter_mut()) {actor.mon.moves=vec![("SPLASH".into(),30)];}
        b.player[slot].mon.moves.push(("FOCUS_PUNCH".into(),5));b.player[slot].encored=Some(("SPLASH".into(),4));
        b.phase=DPhase::Choose {slot};b.action_list=true;b.cursor=0;
        if slot==1 {let mut action=assist_action(Side::Player);action.move_name="SPLASH".into();b.pending[0]=Some(action);}
        let rng=b.rng.clone();let mut i=InputState::new();i.begin_frame();i.press(GbButton::A);b.update_ui(&d,&c,&i);
        assert!(b.move_selection_page.is_none());assert!(!b.picking_target);
        if slot==0 {
            assert_eq!(b.phase,DPhase::Choose {slot:1});let action=b.pending[0].as_ref().unwrap();
            assert_eq!(action.move_name,"SPLASH");assert_eq!((action.target_side,action.target),(Side::Player,0));
            assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
            b.choose_action(&d,&c,1,"SPLASH",0);
        }
        assert_eq!(b.phase,DPhase::Resolve);assert_eq!(b.player[slot].mon.moves[0].1,29);
        assert!(!b.messages.iter().any(|t|t.contains("tightening") || t.contains("FOCUS PUNCH")));
    }
    for slot in 0..2 {for gate in 0..5 {
        let mut b=fixture();b.enemy[slot].mon.moves=vec![("FOCUS_PUNCH".into(),5),("TACKLE".into(),30)];
        match gate {
            0=>b.enemy[slot].mon.moves[0].1=0,
            1=>b.enemy[slot].disabled=Some(("FOCUS_PUNCH".into(),4)),
            2=>{b.enemy[slot].tormented=true;b.enemy[slot].last_move=Some("FOCUS_PUNCH".into());},
            3=>{b.enemy[slot].mon.moves[0]=("SPLASH".into(),30);b.enemy[slot].taunted=4;},
            _=>{b.player[1].imprison=true;b.player[1].mon.moves=vec![("FOCUS_PUNCH".into(),5)];},
        }
        assert_eq!(b.enemy_action(&d,&c,slot).move_name,"TACKLE","legal alternative at slot {slot}, gate {gate}");
    }}
}

#[test]
fn double_selection_struggle_execution_retargets_native_ids_and_follow_me() {
    for side in [Side::Player,Side::Enemy] {for absent in [None,Some(0),Some(1)] {for seed in 0..32 {
        let mut b=fixture();b.rng=EncounterRng::new(seed);
        if let Some(slot)=absent {b.battler_mut(side.other(),slot).mon.hp=0;}
        let mut expected=b.rng.clone();let target=loop {let (candidate,slot)=battler_at(expected.next(4) as usize);
            if candidate==side.other() && absent!=Some(slot) {break slot;}};
        assert_eq!(b.struggle_execution_target(side),Some(target));assert_eq!(b.rng.state(),expected.state());assert_eq!(b.rng.calls(),expected.calls());
        let lure=absent.map(|s|1-s).unwrap_or(1);b.followme[side_index(side.other())]=Some(lure);
        let rng=b.rng.clone();assert_eq!(b.struggle_execution_target(side),Some(lure));assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
        b.battler_mut(side.other(),lure).mon.hp=0;
        if absent.is_some() {assert_eq!(b.struggle_execution_target(side),None);assert_eq!(b.rng.state(),rng.state());}
    }}}
}

#[test]
fn counter_source_last_hit_and_attacker_override_cursor_for_both_classes() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (counter, attack, special) in [("COUNTER", "TACKLE", false),
        ("MIRROR_COAT", "EMBER", true)] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", counter, 50));
        b.player[0].mon.hp = 20000; b.player[0].mon.max_hp = 20000;
        for slot in 0..2 {
            b.enemy[slot] = DoubleBattler::new(mon(&d, "MEOWTH", attack, 60));
            b.enemy[slot].mon.ability = None; b.enemy[slot].stages.accuracy = 6;
            let mut a = assist_action(Side::Enemy); a.slot = slot;
            a.move_name = attack.into();
            let before = b.player[0].mon.hp;
            b.execute_action(&d, &c, &a);
            let dealt = before - b.player[0].mon.hp;
            assert!(dealt > 0);
            assert_eq!(if special { b.player[0].took_spec } else { b.player[0].took_phys }, dealt);
        }
        let last = if special { b.player[0].took_spec } else { b.player[0].took_phys };
        let hp = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
        let mut a = assist_action(Side::Player); a.move_name = counter.into(); a.target = 0;
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp, hp[0]);
        assert_eq!(b.enemy[1].mon.hp, hp[1] - last * 2);
    }
}

#[test]
fn double_reflections_keep_fixed_damage_without_effectiveness_messages() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for mirror in [false, true] {
            for resisted in [false, true] {
                let mut b = fixture();
                let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
                let incoming = if mirror { "DRAGON_RAGE" } else { "SEISMIC_TOSS" };
                *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", reflect, 50));
                *b.battler_mut(side.other(), 0) = DoubleBattler::new(mon(&d, "RATTATA", incoming, 60));
                b.battler_mut(side, 0).mon.ability = None;
                b.battler_mut(side.other(), 0).mon.ability = None;
                let mut hit = assist_action(side.other()); hit.move_name = incoming.into();
                b.execute_action(&d, &c, &hit);
                assert_eq!(b.battler(side, 0).mon.hp, 460);
                let target_type = match (mirror, resisted) {
                    (false, false) => "TYPE_NORMAL", (false, true) => "TYPE_POISON",
                    (true, false) => "TYPE_FIGHTING", (true, true) => "TYPE_STEEL",
                };
                b.battler_mut(side.other(), 0).mon.type_ids = vec![d.type_id(target_type).unwrap()];
                b.battler_mut(side, 0).stages.accuracy = 6;
                b.battler_mut(side, 0).focus_energy = true;
                b.battler_mut(side, 0).helping_hand = true;
                b.reflect[side_index(side.other())] = 5;
                b.light_screen[side_index(side.other())] = 5;
                b.messages.clear();
                let mut action = assist_action(side); action.move_name = reflect.into();
                let mut rng = b.rng.clone(); rng.next(100);
                b.execute_action(&d, &c, &action);
                assert_eq!(b.battler(side.other(), 0).mon.hp, 420);
                assert!(!b.messages.iter().any(|m| m.contains("effective") || m.contains("critical")));
                assert_eq!(b.rng.next(65536), rng.next(65536));
            }
        }
    }
}

#[test]
fn double_draw_both_whole_parties_exhausted_has_result_three_and_loss_pages() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    for row in b.player_party.iter_mut().skip(2) { row.hp = 0; }
    b.admit_test_enemy_bench(Vec::new());
    for (side,slot) in [(Side::Player,0),(Side::Enemy,0),(Side::Player,1),(Side::Enemy,1)] {
        let t = b.battler_mut(side,slot); t.mon.hp = 1;
        t.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; t.mon.ability = Some("BATTLE_ARMOR".into());
    }
    b.player[0].mon.ability = None; b.player[0].stages.accuracy = 6;
    b.player[0].mon.moves = vec![("EXPLOSION".into(),40)]; b.player[0].party_moves = b.player[0].mon.moves.clone();
    let mut action = assist_action(Side::Player); action.move_name = "EXPLOSION".into();
    b.execute_action(&d,&c,&action); b.faint_pass(&d);
    assert_eq!(b.outcome, Some(BattleOutcome::Drew)); assert_eq!(b.outcome.unwrap().code(), 3);
    assert!(!b.any_player_alive()); assert!(!b.any_enemy_alive());
    assert!(!b.messages.iter().any(|m| m.contains(" defeated ")));
    let pages = b.loss_pages(); assert!(b.messages.ends_with(&pages));
}

#[test]
fn double_explosion_announces_all_target_faints_before_user_and_sleep_cancels_before_pp() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        let mut b = fixture();
        for (s, sl) in [(Side::Player, 0), (Side::Enemy, 0), (Side::Player, 1), (Side::Enemy, 1)] {
            let t = b.battler_mut(s, sl); t.mon.ability = Some("BATTLE_ARMOR".into()); t.mon.hp = 1;
        }
        let a = b.battler_mut(side, slot);
        a.mon.moves = vec![("EXPLOSION".into(), 40)]; a.party_moves = a.mon.moves.clone();
        a.mon.ability = None; a.stages.accuracy = 6;
        let targets = b.sweep_targets(side, slot);
        // STRINGID_TARGETFAINTED uses B_DEF_NAME_WITH_PREFIX, just as the
        // attacker's later STRINGID_ATTACKERFAINTED uses its own prefix.
        let mut expected: Vec<_> = targets.iter().map(|(s,sl)| format!("{}{} fainted!", if *s == Side::Enemy { "Foe " } else { "" }, b.battler(*s,*sl).mon.display_name())).collect();
        expected.push(format!("{}{} fainted!", if side == Side::Enemy { "Foe " } else { "" }, b.battler(side,slot).mon.display_name()));
        let mut action = assist_action(side); action.slot = slot; action.move_name = "EXPLOSION".into();
        b.messages.clear(); b.execute_action(&d, &c, &action);
        assert_eq!(b.messages.iter().filter(|m| m.ends_with("fainted!")).cloned().collect::<Vec<_>>(), expected);
        for (s,sl) in targets { assert_eq!(b.battler(s,sl).mon.hp, 0); }
        assert_eq!(b.battler(side,slot).mon.hp, 0);
        b.faint_pass(&d);
        assert_eq!(b.messages.iter().filter(|m| m.ends_with("fainted!")).count(), 4);
        assert_eq!(b.fainted_foes.len(), 2);
        let mut sleeping = fixture();
        let a = sleeping.battler_mut(side,slot);
        a.mon.moves = vec![("EXPLOSION".into(), 40)]; a.party_moves = a.mon.moves.clone();
        a.status = StatusCondition::Sleep(4); a.mon.ability = None;
        let hp = a.mon.hp;
        sleeping.execute_action(&d, &c, &action);
        assert_eq!(sleeping.battler(side,slot).mon.hp, hp);
        assert_eq!(sleeping.battler(side,slot).persistent_moves()[0].1, 40);
    } }
}
