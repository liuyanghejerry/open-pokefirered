//! Declared incoming registers/party at the frozen input boundary; then only
//! real selected/called execution, CB1 and printer CB2 advance the action.
//! C expectations are from action-finished-native's full table/LCG fixture.
use super::*;
use super::super::move_animation::Movie;

#[derive(Clone, Copy)]
enum Incoming {
    None,
    Unavailable,
    Normal,
    LockedFly,
}
fn mon(b: &Battle, player: bool) -> &Mon {
    if player {
        &b.player
    } else {
        &b.enemy
    }
}
fn cell(player: bool) -> usize {
    if player {
        3
    } else {
        0
    }
}
fn owner(b: &Battle) -> Option<&Present> {
    b.single_present
        .as_deref()
        .filter(|p| p.conversion2.is_some())
}
fn state(b: &Battle) -> (Pc, u16) {
    let c = owner(b)
        .expect("actual C2 carrier")
        .conversion2
        .as_ref()
        .unwrap();
    (c.pc, c.counter)
}
fn rng(b: &Battle) -> (u32, u64) {
    (b.rng.state(), b.rng.calls())
}
fn hp(b: &Battle) -> [u16; 3] {
    [b.player.hp, b.enemy.hp, b.party[0].hp]
}
fn text_id(b: &Battle) -> Option<u16> {
    b.native_text_debug()?
        .get("string_id")?
        .as_u64()
        .map(|id| id as u16)
}
fn board(
    d: &Pokedex,
    player: bool,
    incoming: Incoming,
    types: &[u8],
    incoming_type: u8,
    animations: bool,
    substitute: bool,
) -> Battle {
    let mut b = Battle::new(
        d,
        vec![Mon::new(d, "PORYGON", 37, &["SPLASH"])],
        "PORYGON",
        37,
        41,
    );
    b.is_trainer = true;
    for m in [&mut b.player, &mut b.enemy] {
        m.hp = 83;
        m.max_hp = 155;
        m.ability = None;
        m.held_item = None;
        m.traded = false;
        m.moves = vec![("SPLASH".into(), 20)];
    }
    let actor = if player { &mut b.player } else { &mut b.enemy };
    actor.type_ids = types.to_vec();
    actor.moves = if player {
        vec![
            ("CONVERSION_2".into(), 13),
            ("SPLASH".into(), 20),
            ("SPLASH".into(), 20),
            ("CONVERSION_2".into(), 7),
        ]
    } else {
        vec![("CONVERSION_2".into(), 7)]
    };
    let id = usize::from(!player);
    b.single_history.landed[id] = match incoming {
        Incoming::None => None,
        Incoming::Unavailable => Some("UNAVAILABLE".into()),
        Incoming::Normal => Some("POUND".into()),
        Incoming::LockedFly => Some("FLY".into()),
    };
    b.single_history.source[id] = Some(id ^ 1);
    if player {
        b.player_last_hit_type = Some(incoming_type);
        b.player_sub = if substitute { 20 } else { 0 };
    } else {
        b.enemy_last_hit_type = Some(incoming_type);
        b.enemy_sub = if substitute { 20 } else { 0 };
    }
    if matches!(incoming, Incoming::LockedFly) {
        if player {
            b.enemy_chargeup = Some("FLY".into());
        } else {
            b.player_chargeup = Some("FLY".into());
        }
    }
    b.player.speed = if player { 999 } else { 1 };
    b.enemy.speed = if player { 1 } else { 999 };
    b.move_cursor = if player { 3 } else { 0 };
    b.party[0] = b.player.clone();
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.anim_on = animations;
    b
}
fn begin(b: &mut Battle, d: &Pokedex, c: &TypeChart, player: bool, name: &str, seed: u32) {
    b.script = b.begin_live_turn(d, c, if player { name } else { "SPLASH" }, true);
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    assert!(
        matches!(b.script.first(),Some(Step::ExecuteSingleAction {player:p,move_name,..}) if *p==player && move_name==name),
        "the declared actor must execute first"
    );
    // One initial native RNG state at the frozen selected-action queue. No
    // reseeding or history/HP mutation occurs after the first action callback.
    b.rng = EncounterRng::from_native_state(seed);
}
fn run(b: &mut Battle, d: &Pokedex, c: &TypeChart, printer: bool, button: bool) {
    let mut input = InputState::new();
    input.begin_frame();
    if button {
        input.press(GbButton::A);
    }
    // MoveEnd can now suspend this caller for the shared item/status host.
    // Keep the split printer control only while the Present carrier owns CB1.
    if b.single_replacement_standalone(d, &input) { return; }
    b.update_main_callback(d, c, &input);
    if printer {
        b.native_text_printer(&input, b.native_se_playing);
    }
    // Game's actual post-CB2 VBlank consumes pending CopyWindowToVram.
    // Pausing only RunTextPrinters does not pause that transfer callback.
    b.dex_registration_vblank();
}
fn tick(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    run(b, d, c, true, false);
}
fn until(b: &mut Battle, d: &Pokedex, c: &TypeChart, test: impl Fn(&Battle) -> bool) {
    for frame in 0..12000 {
        if test(b) {
            return;
        }
        // Parent Metronome's real legacy page still needs its actual A input;
        // a live native carrier advances solely through its native printer.
        let button = owner(b).is_none() && frame % 2 == 0;
        run(b, d, c, true, button);
    }
    panic!(
        "actual C2 boundary stalled: {:?} / {:?} / {:?}",
        b.present_projection(),
        b.single_action_owner.projection(),
        b.message
    );
}
fn wait_ack(b: &mut Battle, d: &Pokedex, c: &TypeChart, id: u16) {
    until(b, d, c, |b| {
        owner(b).is_some_and(|p| text_id(b) == Some(id) && b.present_exec(p) == 0)
    });
    assert_eq!(state(b), (Pc::WaitMessage, 0));
    let text = b.native_text_debug().unwrap();
    assert_eq!(text["active"], false);
    assert_eq!(text["queued"], false);
    assert_eq!(text["controller_pending"], false);
    assert!(text["error"].is_null());
}
fn wait64_and_af(b: &mut Battle, d: &Pokedex, c: &TypeChart, player: bool) {
    let before = b.single_action_owner.completed();
    for count in 1..64 {
        tick(b, d, c);
        assert_eq!(state(b), (Pc::WaitMessage, count));
        assert_eq!(b.single_action_owner.completed(), before);
    }
    tick(b, d, c);
    assert_eq!(state(b), (Pc::GotoMoveEnd, 0));
    assert_eq!(b.single_action_owner.completed(), before);
    tick(b, d, c);
    assert_eq!(state(b).0, Pc::MoveEnd);
    assert_eq!(b.single_action_owner.completed(), before);
    until(b, d, c, |b| b.single_action_owner.completed() > before);
    assert_eq!(b.single_action_owner.completed(), before + 1);
    let af = b.single_action_owner.projection();
    assert_eq!(af["last"]["scheduled_actor"], usize::from(!player));
    assert_eq!(af["last"]["native_attacker"], usize::from(!player));
    assert!(
        b.single_history.landed[usize::from(!player)].is_none(),
        "only real AF clears the acted bank's incoming move"
    );
}
fn raw_type(player: bool, label: &str) -> Vec<u8> {
    let first = if player {
        "PORYGON transformed"
    } else {
        "Foe PORYGON transformed"
    };
    let mut raw = firered_data::quest_log::text::encode_name(first);
    assert_eq!(raw.pop(), Some(0xff));
    raw.push(0xfe);
    raw.extend(firered_data::quest_log::text::encode_name(&format!(
        "into the {label} type!"
    )));
    raw
}

#[test]
fn both_single_roles_wait_for_native4_then_pay_the_physical_cell_and_permanent_ack_once() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for player in [true, false] {
        let mut b = board(&d, player, Incoming::Normal, &[0], 0, true, false);
        let old_hp = hp(&b);
        begin(&mut b, &d, &c, player, "CONVERSION_2", 0);
        until(&mut b, &d, &c, |b| {
            text_id(b) == Some(4) && b.native_text_debug().unwrap()["active"] == true
        });
        for _ in 0..12 {
            run(&mut b, &d, &c, false, false);
            assert_eq!(state(&b).0, Pc::Pp);
            assert_ne!(
                b.present_exec(owner(&b).unwrap()) & (1 << usize::from(!player)),
                0
            );
            assert_eq!(mon(&b, player).moves[cell(player)].1, 7);
            assert_eq!(mon(&b, player).type_ids, [0]);
            if player {
                assert_eq!(b.party[0].moves[3].1, 7);
                assert_eq!(b.player.moves[0].1, 13);
            }
            assert_eq!(rng(&b), (0, 0));
            assert_eq!(hp(&b), old_hp);
        }
        until(&mut b, &d, &c, |b| {
            state(b).0 == Pc::Pp && b.present_exec(owner(b).unwrap()) == 0
        });
        assert_eq!(mon(&b, player).moves[cell(player)].1, 7);
        tick(&mut b, &d, &c);
        assert_eq!(state(&b).0, Pc::Resolve);
        assert_eq!(mon(&b, player).moves[cell(player)].1, 6);
        assert_eq!(b.present_projection().unwrap()["party_pp"], 6);
        if player {
            assert_eq!(b.party[0].moves[3].1, 6);
            assert_eq!(b.player.moves[0].1, 13);
        }
        assert_eq!(rng(&b), (0, 0));
        tick(&mut b, &d, &c);
        assert_eq!(state(&b).0, Pc::AttackAnimation);
        assert_eq!(mon(&b, player).type_ids, [5]);
        assert_eq!(
            owner(&b).unwrap().conversion2.as_ref().unwrap().type_buffer,
            Some([0xfd, 3, 5, 0xff])
        );
        assert_eq!(rng(&b), (24691, 1));
        until(&mut b, &d, &c, |b| {
            owner(b).is_some_and(|p| p.animation.movie == Some(Movie::Main))
        });
        assert_eq!(
            b.move_anim.as_ref().unwrap().script_label(),
            "Move_CONVERSION_2"
        );
        assert_eq!(b.move_anim.as_ref().unwrap().move_damage, 0);
        let mut states = [false; 4];
        while text_id(&b) != Some(73) {
            if let Controller::DoMove(n) = owner(&b).unwrap().controllers[usize::from(!player)] {
                states[n as usize] = true;
            }
            assert_eq!(hp(&b), old_hp);
            assert!(b.hp_anim.is_none());
            assert_eq!(rng(&b), (24691, 1));
            tick(&mut b, &d, &c);
        }
        assert!(
            states[2] && states[3],
            "actual VM script and return controller both observed"
        );
        assert_eq!(
            b.debug_native_message_raw_for_name_test(),
            Some(raw_type(player, "ROCK"))
        );
        wait_ack(&mut b, &d, &c, 73);
        wait64_and_af(&mut b, &d, &c, player);
        assert_eq!(mon(&b, player).moves[cell(player)].1, 6);
        assert_eq!(hp(&b), old_hp);
    }
}

#[test]
fn real_substitute_special_main_special_callbacks_keep_hp_and_selector_rng_frozen() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for player in [true, false] {
        let mut b = board(&d, player, Incoming::Normal, &[0], 0, true, true);
        let old_hp = hp(&b);
        begin(&mut b, &d, &c, player, "CONVERSION_2", 0);
        until(&mut b, &d, &c, |b| {
            owner(b).is_some_and(|p| {
                matches!(p.controllers[usize::from(!player)], Controller::DoMove(0))
            })
        });
        let mut movies = Vec::new();
        let mut states = Vec::new();
        for _ in 0..4000 {
            let p = owner(&b).unwrap();
            if let Some(m) = p.animation.movie {
                if movies.last() != Some(&m) {
                    movies.push(m);
                }
            }
            if let Controller::DoMove(n) = p.controllers[usize::from(!player)] {
                if !states.contains(&n) {
                    states.push(n);
                }
            }
            assert_eq!(hp(&b), old_hp);
            assert_eq!(rng(&b), (24691, 1));
            assert!(b.hp_anim.is_none());
            if text_id(&b) == Some(73) {
                break;
            }
            tick(&mut b, &d, &c);
        }
        assert_eq!(movies, [Movie::Special, Movie::Main, Movie::Special]);
        assert_eq!(states, [0, 1, 2, 3]);
        assert!(b.shown_substitute(player));
        assert_eq!(if player { b.player_sub } else { b.enemy_sub }, 20);
        wait_ack(&mut b, &d, &c, 73);
        wait64_and_af(&mut b, &d, &c, player);
    }
}

#[test]
fn none_unavailable_and_real_source_two_turn_lock_fail_without_selector_or_animation() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for incoming in [Incoming::None, Incoming::Unavailable, Incoming::LockedFly] {
        let mut b = board(&d, true, incoming, &[0], 0, true, true);
        let old_hp = hp(&b);
        begin(&mut b, &d, &c, true, "CONVERSION_2", 0);
        until(&mut b, &d, &c, |b| {
            owner(b).is_some_and(|_| state(b).0 == Pc::FailedPause)
        });
        assert_eq!(state(&b), (Pc::FailedPause, 0));
        for count in 1..32 {
            tick(&mut b, &d, &c);
            assert_eq!(state(&b), (Pc::FailedPause, count));
            assert_eq!(owner(&b).unwrap().flags, 0);
            assert!(b.move_anim.is_none());
            assert_eq!(rng(&b), (0, 0));
        }
        tick(&mut b, &d, &c);
        assert_eq!(state(&b), (Pc::SetFailed, 0));
        assert_eq!(owner(&b).unwrap().flags, 0);
        tick(&mut b, &d, &c);
        assert_eq!(state(&b).0, Pc::ResultMessage);
        assert_eq!(owner(&b).unwrap().flags, 0x20);
        tick(&mut b, &d, &c);
        assert_eq!(text_id(&b), Some(229));
        assert!(owner(&b)
            .unwrap()
            .conversion2
            .as_ref()
            .unwrap()
            .type_buffer
            .is_none());
        wait_ack(&mut b, &d, &c, 229);
        wait64_and_af(&mut b, &d, &c, true);
        assert_eq!(rng(&b), (0, 0));
        assert_eq!(hp(&b), old_hp);
        assert_eq!(b.player.type_ids, [0]);
        assert_eq!(b.player.moves[3].1, 6);
    }
}

#[test]
fn animations_off_still_executes_native_pause32_and_return_without_a_hit_or_movie() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, false, Incoming::Normal, &[0], 0, false, true);
    begin(&mut b, &d, &c, false, "CONVERSION_2", 0);
    until(&mut b, &d, &c, |b| {
        owner(b).is_some_and(|_| state(b).0 == Pc::AnimationPause)
    });
    assert_eq!(state(&b).1, 0);
    for count in 1..32 {
        tick(&mut b, &d, &c);
        assert_eq!(state(&b), (Pc::AnimationPause, count));
        assert!(b.move_anim.is_none());
        assert!(b.hp_anim.is_none());
        assert_eq!(rng(&b), (24691, 1));
    }
    tick(&mut b, &d, &c);
    assert_eq!(state(&b), (Pc::AnimationReturn, 0));
    tick(&mut b, &d, &c);
    assert_eq!(state(&b).0, Pc::WaitAnimation);
    tick(&mut b, &d, &c);
    assert_eq!(state(&b).0, Pc::PrintType);
    assert_ne!(text_id(&b), Some(73));
    tick(&mut b, &d, &c);
    assert_eq!(text_id(&b), Some(73));
    wait_ack(&mut b, &d, &c, 73);
    wait64_and_af(&mut b, &d, &c, false);
}

#[test]
fn actual_native73_uses_original_abbreviated_names_and_frozen_fd03_buffer() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for (incoming, seed, kind, label, calls, final_state) in [
        (6, 202, 1, "FIGHT", 2, 2110542404),
        (8, 0x12345678, 13, "ELECTR", 12, 283703652),
        (1, 0x12345678, 14, "PSYCHC", 7, 2443977505),
    ] {
        let mut b = board(&d, true, Incoming::Normal, &[0, 2], incoming, false, false);
        begin(&mut b, &d, &c, true, "CONVERSION_2", seed);
        until(&mut b, &d, &c, |b| text_id(b) == Some(73));
        assert_eq!(b.player.type_ids, [kind]);
        assert_eq!(rng(&b), (final_state, calls));
        assert_eq!(
            owner(&b).unwrap().conversion2.as_ref().unwrap().type_buffer,
            Some([0xfd, 3, kind, 0xff])
        );
        assert_eq!(
            b.debug_native_message_raw_for_name_test(),
            Some(raw_type(true, label))
        );
        for _ in 0..7 {
            run(&mut b, &d, &c, false, false);
            assert_eq!(state(&b), (Pc::WaitMessage, 0));
            assert_eq!(rng(&b), (final_state, calls));
            assert_eq!(b.player.type_ids, [kind]);
        }
        wait_ack(&mut b, &d, &c, 73);
        wait64_and_af(&mut b, &d, &c, true);
    }
}

#[test]
fn actual_metronome_called_conversion2_keeps_one_action_and_the_duplicate_caller_cell() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, true, Incoming::Normal, &[0], 0, false, false);
    b.player.moves[0].0 = "METRONOME".into();
    b.player.moves[3].0 = "METRONOME".into();
    b.party[0] = b.player.clone();
    begin(&mut b, &d, &c, true, "METRONOME", 29);
    let before = b.single_action_owner.completed();
    until(&mut b, &d, &c, |b| owner(b).is_some());
    assert_eq!(owner(&b).unwrap().context.chosen, "METRONOME");
    assert_eq!(owner(&b).unwrap().context.current, "CONVERSION_2");
    // Literal native Metronome prefix rejects376/490, then id176, before
    // shared Conversion2's next raw10349 selects Ghost from the full table.
    assert_eq!(rng(&b), (3769604374, 3));
    assert_eq!(b.single_action_owner.completed(), before);
    until(&mut b, &d, &c, |b| text_id(b) == Some(73));
    assert_eq!(rng(&b), (678249169, 4));
    assert_eq!(b.player.type_ids, [7]);
    assert_eq!((b.player.moves[0].1, b.player.moves[3].1), (13, 6));
    assert_eq!(b.party[0].moves[3].1, 6);
    wait_ack(&mut b, &d, &c, 73);
    wait64_and_af(&mut b, &d, &c, true);
    assert_eq!((b.player.moves[0].1, b.player.moves[3].1), (13, 6));
    assert_eq!(b.single_action_owner.completed(), before + 1);
}

#[test]
fn actual_move_sound_gate_waits_twenty_nine_callbacks_then_requests_stop_on_thirtieth() {
    let d = Pokedex::load();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut b = board(&d, player, Incoming::Normal, &[0], 0, true, false);
        begin(&mut b, &d, &chart, player, "CONVERSION_2", 0);
        until(&mut b, &d, &chart, |b| {
            owner(b).is_some_and(|_| state(b).0 == Pc::AttackAnimation)
        });
        let id = usize::from(!player);
        let old_hp = hp(&b);
        b.set_native_text_audio_state(true); // Actual bus leaf, no controller acknowledgement.
        tick(&mut b, &d, &chart);
        assert_eq!(
            owner(&b).unwrap().animation.sound_timer[id],
            1
        );
        for count in 2..30 {
            tick(&mut b, &d, &chart);
            let p = owner(&b).unwrap();
            assert!(matches!(p.controllers[id], Controller::HandleMove));
            assert_eq!(p.animation.sound_timer[id], count);
            assert!(b.move_anim.is_none());
            assert_eq!(hp(&b), old_hp);
            assert_eq!(rng(&b), (24691, 1));
        }
        let stops = b
            .pending_sfx
            .iter()
            .filter(|request| request.source == crate::sfx::SfxSource::StopSePlayers)
            .count();
        tick(&mut b, &d, &chart);
        assert!(matches!(
            owner(&b).unwrap().controllers[id],
            Controller::DoMove(0)
        ));
        assert_eq!(
            b.pending_sfx
                .iter()
                .filter(|request| request.source == crate::sfx::SfxSource::StopSePlayers)
                .count(),
            stops + 1
        );
        assert_eq!(hp(&b), old_hp);
        assert_eq!(rng(&b), (24691, 1));
        b.set_native_text_audio_state(false);
        wait_ack(&mut b, &d, &chart, 73);
        wait64_and_af(&mut b, &d, &chart, player);
    }
}

fn present_pair_board(d: &Pokedex, present_player: bool) -> Battle {
    let mut b = Battle::new(
        d,
        vec![Mon::new(
            d,
            if present_player {
                "DELIBIRD"
            } else {
                "PORYGON"
            },
            37,
            &[if present_player {
                "PRESENT"
            } else {
                "CONVERSION_2"
            }],
        )],
        if present_player {
            "PORYGON"
        } else {
            "DELIBIRD"
        },
        37,
        41,
    );
    b.enemy.moves = vec![(
        if present_player {
            "CONVERSION_2"
        } else {
            "PRESENT"
        }
        .into(),
        10,
    )];
    for m in [&mut b.player, &mut b.enemy] {
        m.hp = 83;
        m.max_hp = 155;
        m.moves[0].1 = 10;
        m.ability = None;
        m.held_item = None;
        m.traded = false;
    }
    b.player.speed = if present_player { 999 } else { 1 };
    b.enemy.speed = if present_player { 1 } else { 999 };
    b.party[0] = b.player.clone();
    b.obedience.exempt = true;
    b.text_speed = 2;
    b
}
fn begin_present_pair(b: &mut Battle, d: &Pokedex, c: &TypeChart, present_player: bool, seed: u32) {
    b.script = b.begin_live_turn(
        d,
        c,
        if present_player {
            "PRESENT"
        } else {
            "CONVERSION_2"
        },
        true,
    );
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    assert!(
        matches!(b.script.first(),Some(Step::ExecuteSingleAction {player,move_name,..}) if *player==present_player && move_name=="PRESENT")
    );
    // Frozen input queue only; neither incoming register is supplied by this
    // fixture, and neither RNG nor history is changed after execution starts.
    assert_eq!(b.single_history.landed, [None, None]);
    b.rng = EncounterRng::from_native_state(seed);
}

#[test]
fn actual_present_accuracy_miss_produces_unavailable_then_later_conversion2_fails_without_a_draw() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for present_player in [true, false] {
        let mut b = present_pair_board(&d, present_player);
        // Literal original prefix profile0/gate2: seed6 accuracy misses;
        // one Random leaves state2326148865, flagsMISSED1, no chooser.
        begin_present_pair(&mut b, &d, &c, present_player, 6);
        until(&mut b, &d, &c, |b| owner(b).is_some());
        let c2_player = !present_player;
        let target = usize::from(!c2_player);
        assert_eq!(b.single_action_owner.completed(), 1);
        assert_eq!(
            b.single_history.landed[target].as_deref(),
            Some("UNAVAILABLE")
        );
        assert_eq!(b.single_history.source[target], Some(target ^ 1));
        assert_eq!(
            if c2_player {
                b.player_last_hit_type
            } else {
                b.enemy_last_hit_type
            },
            None
        );
        assert!(b.present_trace.is_none());
        assert_eq!(rng(&b), (2326148865, 1));
        until(&mut b, &d, &c, |b| {
            owner(b).is_some_and(|_| state(b).0 == Pc::FailedPause)
        });
        assert_eq!(rng(&b), (2326148865, 1));
        wait_ack(&mut b, &d, &c, 229);
        wait64_and_af(&mut b, &d, &c, c2_player);
        assert_eq!(b.single_action_owner.completed(), 2);
        assert_eq!(rng(&b), (2326148865, 1));
        assert_eq!((b.player.hp, b.enemy.hp), (83, 83));
        assert_eq!((b.player.moves[0].1, b.enemy.moves[0].1), (9, 9));
        assert_eq!(b.party[0].moves[0].1, 9);
    }
}

#[test]
fn actual_healing_present_moveend_supplies_normal_zero_to_the_later_selected_conversion2() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for present_player in [true, false] {
        let mut b = present_pair_board(&d, present_player);
        // Literal original prefix profile0/gate0/bucket204: seed202 hits,
        // chooses healing with exactly2 Random calls/state2110542404.
        begin_present_pair(&mut b, &d, &c, present_player, 202);
        until(&mut b, &d, &c, |b| b.present_trace.is_some());
        // Observe this move's native chooser before the next C2 Arm replaces
        // its carrier and clears the preceding move's diagnostic trace.
        let present = b.present_trace.as_ref().unwrap();
        assert_eq!(present["draw"], 204);
        assert_eq!(present["branch"], "Heal");
        assert_eq!(present["flags"], 0);
        assert_eq!(rng(&b), (2110542404, 2));
        until(&mut b, &d, &c, |b| owner(b).is_some());
        let c2_player = !present_player;
        let target = usize::from(!c2_player);
        assert_eq!(b.single_action_owner.completed(), 1);
        assert_eq!(b.single_history.landed[target].as_deref(), Some("PRESENT"));
        assert_eq!(b.single_history.source[target], Some(target ^ 1));
        assert_eq!(
            if c2_player {
                b.player_last_hit_type
            } else {
                b.enemy_last_hit_type
            },
            Some(0),
            "raw Normal0 is a valid incoming type because Present actually landed"
        );
        assert_eq!(mon(&b, c2_player).hp, 121);
        assert_eq!(rng(&b), (2110542404, 2));
        until(&mut b, &d, &c, |b| {
            owner(b).is_some_and(|_| state(b).0 == Pc::AttackAnimation)
        });
        let frozen_rng = rng(&b);
        let frozen = owner(&b)
            .unwrap()
            .conversion2
            .as_ref()
            .unwrap()
            .type_buffer
            .expect("actual successful original selector");
        assert_eq!(frozen[0..2], [0xfd, 3]);
        assert_eq!(frozen[3], 0xff);
        assert_eq!(mon(&b, c2_player).type_ids, [frozen[2]]);
        assert_ne!(frozen[2], 0);
        assert!(
            frozen_rng.1 > 2,
            "the qualified command really executes original rejection draws"
        );
        until(&mut b, &d, &c, |b| {
            owner(b).is_some_and(|p| p.animation.movie == Some(Movie::Main))
        });
        assert_eq!(
            b.move_anim.as_ref().unwrap().script_label(),
            "Move_CONVERSION_2"
        );
        wait_ack(&mut b, &d, &c, 73);
        assert_eq!(rng(&b), frozen_rng);
        wait64_and_af(&mut b, &d, &c, c2_player);
        assert_eq!(b.single_action_owner.completed(), 2);
        assert_eq!(rng(&b), frozen_rng);
        assert_eq!(mon(&b, c2_player).hp, 121);
        assert_eq!(mon(&b, present_player).hp, 83);
        assert_eq!((b.player.moves[0].1, b.enemy.moves[0].1), (9, 9));
        assert_eq!(b.party[0].moves[0].1, 9);
    }
}
