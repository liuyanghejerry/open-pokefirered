//! Real frozen four-action entry -> CB1 UI/controllers -> actual printer CB2.
//! Incoming-history/type/native-seed values are declared before the action; no
//! HP/RNG/history/controller/owner completion is installed after it starts.
use super::*;

fn at(b: &DoubleBattle, id: usize) -> &DoubleBattler {
    let (side, slot) = battler_at(id);
    b.battler(side, slot)
}
fn at_mut(b: &mut DoubleBattle, id: usize) -> &mut DoubleBattler {
    let (side, slot) = battler_at(id);
    b.battler_mut(side, slot)
}
fn actor_action(id: usize, name: &str) -> Action {
    let (side, slot) = battler_at(id);
    Action {
        side,
        slot,
        move_name: name.into(),
        target: slot,
        target_side: side,
        is_switch: false,
        is_item: false,
        item: None,
    }
}
fn owner(b: &DoubleBattle) -> Option<&Present> {
    b.live_strike
        .as_ref()?
        .native_present
        .as_ref()
        .filter(|p| p.conversion2.is_some())
}
fn state(b: &DoubleBattle) -> (ConversionPc, u16) {
    let c = owner(b)
        .expect("actual selected/called C2 carrier")
        .conversion2
        .as_ref()
        .unwrap();
    (c.pc, c.counter)
}
fn complete_count(b: &DoubleBattle) -> u64 {
    b.action_finished_projection()["completed"]
        .as_u64()
        .unwrap()
}
fn pp(b: &DoubleBattle, actor: usize, cell: usize) -> u8 {
    at(b, actor).mon.moves[cell].1
}
fn permanent_pp(b: &DoubleBattle, actor: usize, cell: usize) -> u8 {
    let (side, slot) = battler_at(actor);
    if side == Side::Player {
        b.player_party[b.slot_party_index[slot]].moves[cell].1
    } else {
        at(b, actor).party_moves[cell].1
    }
}
fn rng(b: &DoubleBattle) -> (u32, u64) {
    (b.rng.state(), b.rng.calls())
}
fn hp(b: &DoubleBattle) -> [u16; 4] {
    std::array::from_fn(|id| at(b, id).mon.hp)
}
fn run_ui(
    b: &mut DoubleBattle,
    d: &Pokedex,
    c: &TypeChart,
    printer_tail: bool,
    button: Option<GbButton>,
) {
    let mut input = InputState::new();
    input.begin_frame();
    if let Some(button) = button {
        input.press(button);
    }
    assert!(b.update_ui(d, c, &input));
    if printer_tail {
        let se_playing = b.native_se_playing;
        b.native_present_text_printer(&input, se_playing);
    }
}
fn tick(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart) {
    run_ui(b, d, c, true, None);
}
fn until(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, test: impl Fn(&DoubleBattle) -> bool) {
    for frame in 0..10000 {
        if test(b) {
            return;
        }
        let native = b
            .live_strike
            .as_ref()
            .is_some_and(|p| p.position == 0 && p.phase == DoubleStrikePhase::NativePresent);
        run_ui(
            b,
            d,
            c,
            true,
            (!native && frame % 2 == 0).then_some(GbButton::A),
        );
    }
    panic!(
        "natural C2 boundary stalled: {:?} {:?}",
        b.double_present_projection(),
        b.action_finished_projection()
    );
}
#[derive(Clone, Copy)]
enum Incoming {
    None,
    Unavailable,
    Normal,
    LockedTwoTurn,
}
fn board(
    d: &Pokedex,
    c: &TypeChart,
    actor: usize,
    incoming: Incoming,
    types: &[u8],
    incoming_type: u8,
    substitute: bool,
    animations: bool,
) -> DoubleBattle {
    let make = |speed| {
        let mut mon = Mon::new(d, "PORYGON", 37, &["SPLASH"]);
        mon.speed = speed;
        mon.ability = None;
        mon.held_item = None;
        mon.traded = false;
        mon.hp = 83;
        mon.max_hp = 155;
        mon
    };
    let mut b = DoubleBattle::new_trainer(
        d,
        &[make(400), make(300)],
        "TEST",
        "TEST",
        0,
        vec![make(200), make(100)],
        41,
    );
    for id in 0..4 {
        let mon = at_mut(&mut b, id);
        mon.mon.moves = vec![("SPLASH".into(), 20)];
        mon.party_moves = mon.mon.moves.clone();
    }
    let source = battler_at(actor ^ 1);
    {
        let mon = at_mut(&mut b, actor);
        mon.mon.type_ids = types.to_vec();
        mon.mon.moves = vec![
            ("CONVERSION_2".into(), 13),
            ("SPLASH".into(), 20),
            ("SPLASH".into(), 20),
            ("CONVERSION_2".into(), 7),
        ];
        mon.party_moves = mon.mon.moves.clone();
        mon.last_hit_move = match incoming {
            Incoming::None => None,
            Incoming::Unavailable => Some("UNAVAILABLE".into()),
            Incoming::Normal => Some("POUND".into()),
            Incoming::LockedTwoTurn => Some("FLY".into()),
        };
        mon.last_hit_type = Some(incoming_type);
        mon.last_hit_by = Some(source);
        mon.sub_hp = if substitute { 20 } else { 0 };
    }
    if matches!(incoming, Incoming::LockedTwoTurn) {
        at_mut(&mut b, actor ^ 1).multiple_turns = true;
    }
    for slot in 0..2 {
        b.player_party[b.slot_party_index[slot]] = b.player[slot].outgoing_party_mon();
    }
    // Fixture history and moves precede opening callbacks; no late injection.
    settle_intro(&mut b, d, c);
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.anim_on = animations;
    b
}
fn queue(
    b: &mut DoubleBattle,
    d: &Pokedex,
    c: &TypeChart,
    actor: usize,
    name: &str,
    physical: usize,
    seed: u32,
) {
    let mut actions = std::array::from_fn(|id| actor_action(id, "SPLASH"));
    actions[actor] = actor_action(actor, name);
    b.selected_move_slots = [Some(0); 4];
    b.selected_move_slots[actor] = Some(physical);
    let mut ids = vec![actor];
    ids.extend((0..4).filter(|id| *id != actor));
    let order: [usize; 4] = ids.try_into().unwrap();
    b.last_order = order;
    b.turn_priority = std::array::from_fn(|id| {
        d.move_(&actions[id].move_name)
            .map_or(0, |m| i32::from(m.priority))
    });
    b.messages.clear();
    b.pending_turn = None;
    b.phase = DPhase::Resolve;
    // One admitted native seed at the real frozen queue boundary, before action.
    b.rng = EncounterRng::from_native_state(seed);
    b.continue_turn(d, c, actions, order, 0);
}
fn text_id(b: &DoubleBattle) -> Option<u16> {
    owner(b)?.text.as_ref()?.projection()["string_id"]
        .as_u64()
        .map(|v| v as u16)
}
fn raw_type_message(actor: usize, label: &str) -> Vec<u8> {
    // Native STRINGID_PKMNCHANGEDTYPE (73): independently fixed two-line text.
    let first = if actor & 1 == 0 {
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
fn wait_result_ack(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, id: u16) {
    until(b, d, c, |b| {
        owner(b).is_some_and(|p| text_id(b) == Some(id) && p.exec == 0)
    });
    assert_eq!(state(b), (ConversionPc::WaitMessage, 0));
    let t = owner(b).unwrap().text.as_ref().unwrap().projection();
    assert_eq!(t["active"], false);
    assert_eq!(t["queued"], false);
    assert_eq!(t["controller_pending"], false);
    assert!(t["error"].is_null());
}
fn exact_wait64_then_one_af(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, actor: usize) {
    let before = complete_count(b);
    assert_eq!(state(b), (ConversionPc::WaitMessage, 0));
    for count in 1..64 {
        tick(b, d, c);
        assert_eq!(state(b), (ConversionPc::WaitMessage, count));
        assert_eq!(complete_count(b), before);
    }
    tick(b, d, c);
    assert_eq!(state(b), (ConversionPc::GotoMoveEnd, 0));
    assert_eq!(complete_count(b), before);
    tick(b, d, c);
    assert_eq!(state(b).0, ConversionPc::MoveEnd);
    assert_eq!(complete_count(b), before);
    until(b, d, c, |b| complete_count(b) > before);
    let af = b.action_finished_projection();
    assert_eq!(af["completed"], before + 1);
    assert_eq!(af["last"]["scheduled_actor"], actor);
    assert_eq!(af["last"]["native_attacker"], actor);
    assert!(at(b, actor).last_hit_move.is_none());
}

#[test]
fn selected_all_four_roles_wait_for_real_used_printer_then_pay_duplicate_physical_pp_once() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for actor in 0..4 {
        let mut b = board(&d, &c, actor, Incoming::Normal, &[0], 0, false, true);
        let old_hp = hp(&b);
        queue(&mut b, &d, &c, actor, "CONVERSION_2", 3, 0);
        until(&mut b, &d, &c, |b| {
            text_id(b) == Some(4)
                && owner(b).unwrap().text.as_ref().unwrap().projection()["active"] == true
        });
        for _ in 0..12 {
            // Stop only the actual printer CB2 input service. CB1 keeps running.
            run_ui(&mut b, &d, &c, false, None);
            assert_eq!(state(&b).0, ConversionPc::Pp);
            assert_ne!(owner(&b).unwrap().exec & (1 << actor), 0);
            assert_eq!((pp(&b, actor, 0), pp(&b, actor, 3)), (13, 7));
            assert_eq!(permanent_pp(&b, actor, 3), 7);
            assert_eq!(at(&b, actor).mon.type_ids, [0]);
            assert_eq!(rng(&b), (0, 0));
            assert_eq!(hp(&b), old_hp);
        }
        until(&mut b, &d, &c, |b| {
            state(b).0 == ConversionPc::Pp && owner(b).unwrap().exec == 0
        });
        assert_eq!(pp(&b, actor, 3), 7);
        tick(&mut b, &d, &c);
        assert_eq!(state(&b).0, ConversionPc::Resolve);
        assert_eq!((pp(&b, actor, 0), pp(&b, actor, 3)), (13, 6));
        assert_eq!(permanent_pp(&b, actor, 3), 6);
        assert_eq!(rng(&b), (0, 0));
        tick(&mut b, &d, &c);
        // Literal C full-table-native-LCG: incomingNormal0/ownedNormal/seed0.
        assert_eq!(state(&b).0, ConversionPc::AttackAnimation);
        assert_eq!(at(&b, actor).mon.type_ids, [5]);
        assert_eq!(
            owner(&b).unwrap().conversion2.as_ref().unwrap().type_buffer,
            Some([0xfd, 3, 5, 0xff])
        );
        assert_eq!(rng(&b), (24691, 1));
        until(&mut b, &d, &c, |b| {
            owner(b).is_some_and(|p| p.movie == Some(Movie::Main))
        });
        let (id, vm) = b
            .native_present_animation()
            .expect("actual Main animation VM");
        assert_eq!(id, actor);
        assert_eq!(vm.script_label(), "Move_CONVERSION_2");
        assert_eq!(vm.move_damage, 0);
        while owner(&b).is_some_and(|p| p.movie.is_some() || p.exec != 0) && text_id(&b) != Some(73)
        {
            assert_eq!(hp(&b), old_hp);
            assert_eq!(rng(&b), (24691, 1));
            assert!(owner(&b).unwrap().bar.is_none());
            tick(&mut b, &d, &c);
        }
        until(&mut b, &d, &c, |b| text_id(b) == Some(73));
        assert_eq!(
            b.test_present_raw_message(),
            Some((73, raw_type_message(actor, "ROCK")))
        );
        wait_result_ack(&mut b, &d, &c, 73);
        exact_wait64_then_one_af(&mut b, &d, &c, actor);
        assert_eq!((pp(&b, actor, 0), pp(&b, actor, 3)), (13, 6));
        assert_eq!(permanent_pp(&b, actor, 3), 6);
        assert_eq!(hp(&b), old_hp);
    }
}

#[test]
fn native_se_and_substitute_out_main_back_are_real_controllers_without_hp_or_extra_rng() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let actor = 2;
    let mut b = board(&d, &c, actor, Incoming::Normal, &[0], 0, true, true);
    b.set_native_se_playing(true);
    let old_hp = hp(&b);
    queue(&mut b, &d, &c, actor, "CONVERSION_2", 3, 0);
    until(&mut b, &d, &c, |b| {
        owner(b).is_some_and(|p| matches!(p.controllers[actor], Controller::HandleMove))
    });
    for _ in 0..5 {
        tick(&mut b, &d, &c);
        let p = owner(&b).unwrap();
        assert!(matches!(p.controllers[actor], Controller::HandleMove));
        assert!(p.movie.is_none());
        assert_eq!(rng(&b), (24691, 1));
        assert_eq!(hp(&b), old_hp);
    }
    b.set_native_se_playing(false); // Controlled real sound-bus input, no owner completion.
    let mut movies = Vec::new();
    let mut states = Vec::new();
    for _ in 0..4000 {
        let p = owner(&b).unwrap();
        if let Some(movie) = p.movie {
            if movies.last() != Some(&movie) {
                movies.push(movie);
            }
        }
        if let Controller::DoMove(n) = p.controllers[actor] {
            if !states.contains(&n) {
                states.push(n);
            }
        }
        assert_eq!(hp(&b), old_hp);
        assert_eq!(at(&b, actor).sub_hp, 20);
        assert_eq!(rng(&b), (24691, 1));
        assert!(p.bar.is_none());
        assert_eq!(
            p.conversion2.as_ref().unwrap().type_buffer,
            Some([0xfd, 3, 5, 0xff])
        );
        if text_id(&b) == Some(73) {
            break;
        }
        tick(&mut b, &d, &c);
    }
    assert!(
        movies == [Movie::Special, Movie::Main, Movie::Special],
        "actual substitute out/main/back movie order"
    );
    assert_eq!(states, [0, 1, 2, 3]);
    wait_result_ack(&mut b, &d, &c, 73);
    exact_wait64_then_one_af(&mut b, &d, &c, actor);
}

#[test]
fn missing_unavailable_and_locked_two_turn_history_fail_after_native_pause_and_message_without_rng()
{
    let d = Pokedex::load();
    let c = TypeChart::load();
    for incoming in [
        Incoming::None,
        Incoming::Unavailable,
        Incoming::LockedTwoTurn,
    ] {
        let actor = 1;
        let mut b = board(&d, &c, actor, incoming, &[0], 0, true, true);
        let old_hp = hp(&b);
        queue(&mut b, &d, &c, actor, "CONVERSION_2", 3, 0);
        until(&mut b, &d, &c, |b| state(b).0 == ConversionPc::FailedPause);
        assert_eq!(state(&b).1, 0);
        assert_eq!(rng(&b), (0, 0));
        for count in 1..32 {
            tick(&mut b, &d, &c);
            assert_eq!(state(&b), (ConversionPc::FailedPause, count));
            let p = owner(&b).unwrap();
            assert_eq!(p.flags, 0);
            assert!(p.movie.is_none() && p.animation.is_none() && p.bar.is_none());
            assert_eq!(rng(&b), (0, 0));
        }
        tick(&mut b, &d, &c);
        assert_eq!(state(&b), (ConversionPc::SetFailed, 0));
        assert_eq!(owner(&b).unwrap().flags, 0);
        tick(&mut b, &d, &c);
        assert_eq!(state(&b).0, ConversionPc::ResultMessage);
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
        wait_result_ack(&mut b, &d, &c, 229);
        exact_wait64_then_one_af(&mut b, &d, &c, actor);
        assert_eq!(rng(&b), (0, 0));
        assert_eq!(hp(&b), old_hp);
        assert_eq!(at(&b, actor).mon.type_ids, [0]);
        assert_eq!(pp(&b, actor, 3), 6);
    }
}

#[test]
fn animation_option_off_runs_original_pause32_and_return_before_printing_type() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let actor = 3;
    let mut b = board(&d, &c, actor, Incoming::Normal, &[0], 0, true, false);
    queue(&mut b, &d, &c, actor, "CONVERSION_2", 3, 0);
    until(&mut b, &d, &c, |b| {
        state(b).0 == ConversionPc::AnimationPause
    });
    assert_eq!(state(&b).1, 0);
    for count in 1..32 {
        tick(&mut b, &d, &c);
        assert_eq!(state(&b), (ConversionPc::AnimationPause, count));
        assert!(owner(&b).unwrap().movie.is_none());
        assert!(b.native_present_animation().is_none());
        assert_eq!(rng(&b), (24691, 1));
    }
    tick(&mut b, &d, &c);
    assert_eq!(state(&b), (ConversionPc::AnimationReturn, 0));
    tick(&mut b, &d, &c);
    assert_eq!(state(&b).0, ConversionPc::WaitAnimation);
    tick(&mut b, &d, &c);
    assert_eq!(state(&b).0, ConversionPc::PrintType);
    assert_ne!(text_id(&b), Some(73));
    tick(&mut b, &d, &c);
    assert_eq!(text_id(&b), Some(73));
    wait_result_ack(&mut b, &d, &c, 73);
    exact_wait64_then_one_af(&mut b, &d, &c, actor);
}

#[test]
fn native_abbreviated_type_names_and_frozen_fd03_buffer_match_original_c_goldens() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    // Full literal-C table trace, owned[Normal,Flying]. The only use of last
    // move by the command is its original non-two-turn eligibility predicate.
    for (incoming, seed, kind, label, calls, final_state) in [
        (6, 202, 1, "FIGHT", 2, 2110542404),
        (8, 0x12345678, 13, "ELECTR", 12, 283703652),
        (1, 0x12345678, 14, "PSYCHC", 7, 2443977505),
    ] {
        let actor = 0;
        let mut b = board(
            &d,
            &c,
            actor,
            Incoming::Normal,
            &[0, 2],
            incoming,
            false,
            false,
        );
        queue(&mut b, &d, &c, actor, "CONVERSION_2", 3, seed);
        until(&mut b, &d, &c, |b| text_id(b) == Some(73));
        assert_eq!(
            owner(&b).unwrap().conversion2.as_ref().unwrap().type_buffer,
            Some([0xfd, 3, kind, 0xff])
        );
        assert_eq!(at(&b, actor).mon.type_ids, [kind]);
        assert_eq!(rng(&b), (final_state, calls));
        assert_eq!(
            b.test_present_raw_message(),
            Some((73, raw_type_message(actor, label)))
        );
        // Hold the actual printer tail. Frozen type buffer, type and RNG remain
        // unchanged while its controller owns exec; waitmessage has not begun.
        for _ in 0..7 {
            run_ui(&mut b, &d, &c, false, None);
            assert_eq!(state(&b), (ConversionPc::WaitMessage, 0));
            assert_eq!(rng(&b), (final_state, calls));
        }
        wait_result_ack(&mut b, &d, &c, 73);
        exact_wait64_then_one_af(&mut b, &d, &c, actor);
    }
}

#[test]
fn actual_metronome_conversion2_preserves_duplicate_physical_caller_slot_and_original_draws() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let actor = 0;
    let mut b = board(&d, &c, actor, Incoming::Normal, &[0], 0, false, false);
    {
        let host = at_mut(&mut b, actor);
        host.mon.moves = vec![
            ("METRONOME".into(), 13),
            ("SPLASH".into(), 20),
            ("SPLASH".into(), 20),
            ("METRONOME".into(), 7),
        ];
        host.party_moves = host.mon.moves.clone();
    }
    b.player_party[b.slot_party_index[0]] = b.player[0].outgoing_party_mon();
    queue(&mut b, &d, &c, actor, "METRONOME", 3, 29);
    until(&mut b, &d, &c, |b| owner(b).is_some());
    // Frozen original LCG caller-prefix receipt: raw29559/62953/57519;
    // Metronome rejects ids376/490, then chooses176 = CONVERSION_2.
    assert_eq!(owner(&b).unwrap().chosen, "METRONOME");
    assert_eq!(owner(&b).unwrap().action.move_name, "CONVERSION_2");
    assert_eq!(rng(&b), (3769604374, 3));
    until(&mut b, &d, &c, |b| text_id(b) == Some(73));
    assert_eq!(rng(&b), (678249169, 4));
    assert_eq!(at(&b, actor).mon.type_ids, [7]);
    assert_eq!(
        owner(&b).unwrap().conversion2.as_ref().unwrap().type_buffer,
        Some([0xfd, 3, 7, 0xff])
    );
    assert_eq!((pp(&b, actor, 0), pp(&b, actor, 3)), (13, 6));
    assert_eq!(permanent_pp(&b, actor, 3), 6);
    wait_result_ack(&mut b, &d, &c, 73);
    exact_wait64_then_one_af(&mut b, &d, &c, actor);
    assert_eq!((pp(&b, actor, 0), pp(&b, actor, 3)), (13, 6));
}
