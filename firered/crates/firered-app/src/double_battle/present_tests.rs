//! Real selected/called four-battler Present scripts, not installed outcomes.
//! Original 037335f4: EffectPresent, GetMoveTarget, native PP/bar/data commands.
//! Stats/HP/status and a native RNG state are declared action fixtures. The
//! production queue, accuracy/chooser, controllers and MoveEnd execute below.
use super::*;
use serde_json::Value;

fn at(b: &DoubleBattle, id: usize) -> &DoubleBattler {
    let (side, slot) = battler_at(id);
    b.battler(side, slot)
}
fn at_mut(b: &mut DoubleBattle, id: usize) -> &mut DoubleBattler {
    let (side, slot) = battler_at(id);
    b.battler_mut(side, slot)
}
fn action(id: usize, name: &str, target: usize) -> Action {
    let (side, slot) = battler_at(id);
    let (target_side, target) = battler_at(target);
    Action {
        side,
        slot,
        move_name: name.into(),
        target,
        target_side,
        is_switch: false,
        is_item: false,
        item: None,
    }
}
fn sync_player(b: &mut DoubleBattle) {
    for slot in 0..2 {
        b.player_party[b.slot_party_index[slot]] = b.player[slot].outgoing_party_mon();
    }
}
fn book(b: &mut DoubleBattle, id: usize, names: &[&str], pp: u8) {
    let host = at_mut(b, id);
    host.mon.moves = names.iter().map(|name| ((*name).into(), pp)).collect();
    host.party_moves = host.mon.moves.clone();
    sync_player(b);
}
fn board(d: &Pokedex, c: &TypeChart) -> DoubleBattle {
    let make = |species, speed| {
        let mut m = Mon::new(d, species, 37, &["SPLASH"]);
        m.hp = 83;
        m.max_hp = 155;
        m.speed = speed;
        m.attack = 103;
        m.defense = 73;
        m.ability = None;
        m.held_item = None;
        m.traded = false;
        m
    };
    let mut b = DoubleBattle::new_trainer(
        d,
        &[make("DELIBIRD", 400), make("CLEFABLE", 300)],
        "TEST",
        "TEST",
        0,
        vec![make("RATTATA", 200), make("MEOWTH", 100)],
        41,
    );
    settle_intro(&mut b, d, c);
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    for id in 0..4 {
        book(&mut b, id, &["SPLASH"], 20);
    }
    b
}
fn target(b: &mut DoubleBattle, id: usize, hp: u16, max: u16) {
    at_mut(b, id).mon.hp = hp;
    at_mut(b, id).mon.max_hp = max;
    sync_player(b);
}
fn hp(b: &DoubleBattle) -> [u16; 4] {
    std::array::from_fn(|id| at(b, id).mon.hp)
}
fn pp(b: &DoubleBattle, id: usize, slot: usize) -> u8 {
    at(b, id).mon.moves[slot].1
}
fn selected_seed(bucket: u32, locked: bool) -> u32 {
    (0..1_000_000)
        .find(|seed| {
            let mut r = EncounterRng::from_native_state(*seed);
            (locked || r.next(100) + 1 <= 90) && r.next(256) == bucket
        })
        .expect("declared native accuracy/Present byte fixture")
}
fn draws(seed: u32, count: usize) -> EncounterRng {
    let mut r = EncounterRng::from_native_state(seed);
    for _ in 0..count {
        r.next(65536);
    }
    r
}
fn rng_eq(b: &DoubleBattle, expected: &EncounterRng) {
    assert_eq!(
        (b.rng.state(), b.rng.calls()),
        (expected.state(), expected.calls())
    );
}

/// The real frozen four-action boundary used by existing controller tests.
/// No called move, result flag, Present owner or completion is installed.
fn queue(
    b: &mut DoubleBattle,
    d: &Pokedex,
    c: &TypeChart,
    actor: usize,
    name: &str,
    victim: usize,
    slot: usize,
    seed: u32,
) {
    let mut actions = std::array::from_fn(|id| action(id, "SPLASH", id));
    actions[actor] = action(actor, name, victim);
    b.selected_move_slots = [Some(0); 4];
    b.selected_move_slots[actor] = Some(slot);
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
    b.rng = EncounterRng::from_native_state(seed);
    b.continue_turn(d, c, actions, order, 0);
}
fn tick(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart) {
    let input = InputState::new();
    assert!(b.update_ui(d, c, &input));
    b.native_present_text_printer(&input, false);
}
fn key(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, key: GbButton) {
    let mut input = InputState::new();
    input.begin_frame();
    input.press(key);
    assert!(b.update_ui(d, c, &input));
    b.native_present_text_printer(&input, false);
}
fn pick(
    b: &mut DoubleBattle,
    d: &Pokedex,
    c: &TypeChart,
    slot: usize,
    cell: usize,
    victim: Option<usize>,
) {
    assert_eq!(b.phase, DPhase::Choose { slot });
    assert!(b.action_list);
    key(b, d, c, GbButton::A);
    if cell & 1 != 0 {
        key(b, d, c, GbButton::Right);
    }
    if cell & 2 != 0 {
        key(b, d, c, GbButton::Down);
    }
    assert_eq!(b.cursor, cell);
    key(b, d, c, GbButton::A);
    if let Some(victim) = victim {
        assert!(b.picking_target);
        for _ in 0..4 {
            if b.target_pick() == battler_at(victim) {
                break;
            }
            key(b, d, c, GbButton::Right);
        }
        assert_eq!(b.target_pick(), battler_at(victim));
        key(b, d, c, GbButton::A);
    } else {
        assert!(!b.picking_target);
    }
}

#[derive(Default)]
struct Trace {
    owner: Vec<Value>,
    complete: Vec<u16>,
    movies: Vec<(String, i32, u8)>,
    end_rng: Option<EncounterRng>,
}
fn observe(b: &DoubleBattle, t: &mut Trace) {
    let Some(p) = b.double_present_projection() else {
        return;
    };
    if p["movie"] == "Main" {
        let (actor, vm) = b.native_present_animation().expect("actual native Main VM");
        assert_eq!(actor, p["actor"].as_u64().unwrap() as usize);
        let v = (vm.script_label().to_string(), vm.move_damage, vm.move_power);
        if !t.movies.contains(&v) {
            t.movies.push(v);
        }
    }
    if let Some(text) = p["native_text"].as_object() {
        let id = text["string_id"].as_u64().unwrap() as u16;
        let complete = !text["active"].as_bool().unwrap() && !text["queued"].as_bool().unwrap();
        if complete && !t.complete.contains(&id) {
            t.complete.push(id);
        }
    }
    if p["pc"] == "Finish" {
        t.end_rng = Some(b.rng.clone());
    }
    t.owner.push(p);
}
fn finish(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart) -> Trace {
    let mut t = Trace::default();
    for n in 0..16000 {
        observe(b, &mut t);
        if matches!(b.phase, DPhase::Choose { .. }) || b.outcome.is_some() {
            return t;
        }
        // Only legacy message pages may need A. A native Present controller
        // receives no synthetic completion and its real printer runs normally.
        let native = b
            .double_present_projection()
            .is_some_and(|p| p["pc"] != "DamageTail");
        if native || n % 2 != 0 {
            tick(b, d, c);
        } else {
            key(b, d, c, GbButton::A);
        }
    }
    panic!(
        "real Present turn did not return: {:?} {:?}",
        b.phase, b.messages
    );
}
fn until(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, predicate: impl Fn(&Value) -> bool) {
    for _ in 0..8000 {
        if b.double_present_projection()
            .as_ref()
            .is_some_and(&predicate)
        {
            return;
        }
        if b.double_present_projection().is_some() {
            tick(b, d, c);
        } else {
            key(b, d, c, GbButton::A);
        }
    }
    panic!(
        "real Present did not reach requested boundary: {:?}",
        b.double_present_projection()
    );
}
fn assert_heal_trace(t: &Trace, actor: usize, victim: usize, old: u16, final_hp: u16, raw: i32) {
    assert!(t.movies.iter().any(|m| m.0 == "PresentHeal"));
    assert!(
        t.complete.contains(&75),
        "native target regained-health printer completed"
    );
    let mut bar = false;
    let mut data = false;
    for p in &t.owner {
        assert_eq!(p["actor"], actor);
        assert_eq!(p["target"], victim);
        if p["choice_draw"].is_null() {
            continue;
        }
        assert_eq!(p["raw_damage"], raw);
        if p["pc"] == "WaitAnimation" || !p["movie"].is_null() || !p["bar"].is_null() {
            assert_eq!(
                p["battle_hp"], old,
                "body waits for actual movie/bar acknowledgement"
            );
            assert_eq!(
                p["party_hp"], old,
                "permanent target row stays old, including closing bar"
            );
        }
        if !p["bar"].is_null() {
            bar = true;
            assert_eq!(p["bar"]["target"], final_hp);
        }
        data |= p["battle_hp"] == final_hp && p["party_hp"] == final_hp;
    }
    assert!(
        bar && data,
        "actual target bar and data controller both ran"
    );
}

#[test]
fn selected_heal_uses_all_four_native_actors_and_foe_or_partner_target_owners() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for actor in 0..4 {
        for victim in [actor ^ 1, actor ^ 2] {
            let mut b = board(&d, &c);
            book(&mut b, actor, &["PRESENT"], 10);
            target(&mut b, victim, 34, 148);
            at_mut(&mut b, actor).sub_hp = 20;
            at_mut(&mut b, victim).sub_hp = 17;
            let old = hp(&b);
            let before_turn = b.turn;
            let seed = selected_seed(204, false);
            queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
            until(&mut b, &d, &c, |p| p["movie"] == "Main");
            assert_eq!(hp(&b), old);
            for id in 0..4 {
                if id != actor {
                    assert_eq!(pp(&b, id, 0), 20, "next action waits for Present");
                }
            }
            let t = finish(&mut b, &d, &c);
            assert_heal_trace(&t, actor, victim, 34, 71, -37);
            let mut expected = old;
            expected[victim] = 71;
            assert_eq!(hp(&b), expected);
            assert_eq!(at(&b, actor).sub_hp, 20);
            assert_eq!(at(&b, victim).sub_hp, 17);
            assert_eq!(pp(&b, actor, 0), 9);
            for id in 0..4 {
                if id != actor {
                    assert_eq!(pp(&b, id, 0), 19);
                }
            }
            for slot in 0..2 {
                assert_eq!(
                    b.player_party[b.slot_party_index[slot]].hp,
                    b.player[slot].mon.hp
                );
            }
            assert_eq!(at(&b, actor).last_move.as_deref(), Some("PRESENT"));
            assert_eq!(
                at(&b, actor).last_resulting_move.as_deref(),
                Some("PRESENT")
            );
            // Every victim subsequently executes its own SPLASH. Original
            // UPDATE_LAST_MOVES writes that self target's source, and AF
            // clears its landed move/type while preserving the new source.
            assert_eq!(at(&b, victim).last_hit_by, Some(battler_at(victim)));
            assert!(at(&b, victim).last_hit_move.is_none());
            assert!(at(&b, victim).last_hit_type.is_none());
            assert_eq!(
                b.turn,
                before_turn + 1,
                "one MoveEnd and one continuation of the stored turn"
            );
            rng_eq(&b, &draws(seed, 2));
        }
    }
}

#[test]
fn real_directional_controller_selects_duplicate_present_cell_and_pressure_ally_party_row() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c);
    b.player[0].mon.speed = 200;
    b.player[1].mon.speed = 400;
    let mut sentinel = b.player_party[0].clone();
    sentinel.hp = 19;
    b.player_party.push(sentinel);
    b.player_party.swap(0, 2);
    b.slot_party_index[0] = 2;
    book(&mut b, 0, &["PRESENT", "SPLASH", "SPLASH", "PRESENT"], 7);
    b.player[0].mon.moves[0].1 = 9;
    b.player[0].party_moves[0].1 = 9;
    target(&mut b, 2, 34, 148);
    at_mut(&mut b, 2).mon.ability = Some("PRESSURE".into());
    sync_player(&mut b);
    pick(&mut b, &d, &c, 0, 3, Some(2));
    pick(&mut b, &d, &c, 1, 0, None);
    assert_eq!(b.last_order[0], 2);
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
    let seed = selected_seed(204, false);
    b.rng = EncounterRng::from_native_state(seed);
    let t = finish(&mut b, &d, &c);
    assert_heal_trace(&t, 0, 2, 34, 71, -37);
    assert!(t.owner.iter().all(|p| p["slot"] == 3));
    assert_eq!(pp(&b, 0, 0), 9);
    assert_eq!(pp(&b, 0, 3), 5);
    assert_eq!(b.player_party[2].moves[3].1, 5);
    assert_eq!(b.player_party[0].hp, 19);
    assert_eq!(b.player_party[1].hp, 71);
    let expected = draws(seed, 2);
    let end = t
        .end_rng
        .expect("actual Present Finish boundary was observed");
    assert_eq!((end.state(),end.calls()),(expected.state(),expected.calls()),
        "only accuracy and chooser belong to this Present; later actions and end-turn speed ties have their own draws");
}

#[test]
fn full_hp_retains_ghost_and_wonder_guard_flags_and_never_emits_hp_or_movie_commands() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for actor in 0..4 {
        for (ghost, wonder) in [(false, false), (true, false), (false, true), (true, true)] {
            let victim = actor ^ 2;
            let mut b = board(&d, &c);
            book(&mut b, actor, &["PRESENT"], 10);
            if ghost {
                let m = Mon::new(&d, "GENGAR", 37, &["SPLASH"]);
                at_mut(&mut b, victim).mon.type_ids = m.type_ids;
            }
            if wonder {
                at_mut(&mut b, victim).mon.ability = Some("WONDER_GUARD".into());
            }
            target(&mut b, victim, 148, 148);
            let old = hp(&b);
            let seed = selected_seed(255, false);
            queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
            let t = finish(&mut b, &d, &c);
            assert!(t.complete.contains(&76));
            assert!(t.movies.is_empty());
            assert_eq!(hp(&b), old);
            let flags = u8::from(ghost) * 8 + u8::from(wonder);
            for p in &t.owner {
                if p["choice_draw"].is_null() {
                    continue;
                }
                assert_eq!(p["flags"], flags);
                assert_eq!(p["party_hp"], 148);
                assert!(p["bar"].is_null());
                assert!(p["movie"].is_null());
                assert!(p["pc"] != "HealthBar" && p["pc"] != "DataHp");
                for controller in p["controllers"].as_array().unwrap() {
                    let text = controller.as_str().unwrap();
                    assert!(
                        !text.starts_with("HandleBar")
                            && !text.starts_with("BarDone")
                            && !text.starts_with("SetHp")
                    );
                }
            }
            assert_eq!(pp(&b, actor, 0), 9);
            rng_eq(&b, &draws(seed, 2));
        }
    }
}

#[test]
fn wounded_heal_clears_only_ghost_eight_and_keeps_wonder_guard_missed_one() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for actor in [0, 3] {
        for (ghost, wonder) in [(false, false), (true, false), (false, true), (true, true)] {
            let victim = actor ^ 1;
            let mut b = board(&d, &c);
            book(&mut b, actor, &["PRESENT"], 10);
            if ghost {
                at_mut(&mut b, victim).mon.type_ids =
                    Mon::new(&d, "GENGAR", 37, &["SPLASH"]).type_ids;
            }
            if wonder {
                at_mut(&mut b, victim).mon.ability = Some("WONDER_GUARD".into());
            }
            target(&mut b, victim, 34, 148);
            let seed = selected_seed(204, false);
            queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
            let t = finish(&mut b, &d, &c);
            assert!(t.complete.contains(&75));
            assert_eq!(at(&b, victim).mon.hp, if wonder { 34 } else { 71 });
            let chosen: Vec<_> = t
                .owner
                .iter()
                .filter(|p| !p["choice_draw"].is_null())
                .collect();
            assert!(!chosen.is_empty());
            for p in chosen {
                assert_eq!(p["flags"], u8::from(wonder));
                assert_eq!(p["target_not_affected"], ghost);
            }
            if wonder {
                assert!(t.movies.is_empty());
                assert!(t.owner.iter().all(|p| p["bar"].is_null()));
            } else {
                assert_heal_trace(&t, actor, victim, 34, 71, -37);
            }
            assert_eq!(pp(&b, actor, 0), 9);
            rng_eq(&b, &draws(seed, 2));
        }
    }
}

#[test]
fn original_accuracy_protect_lockon_and_semi_gates_own_their_rng_and_miss_channel() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for actor in 0..4 {
        for gate in 0..7 {
            let victim = actor ^ 1;
            let mut b = board(&d, &c);
            book(&mut b, actor, &["PRESENT"], 10);
            target(&mut b, victim, 34, 148);
            let seed = match gate {
                0 | 4 | 5 | 6 => (0..65536)
                    .find(|s| EncounterRng::from_native_state(*s).next(100) + 1 > 90)
                    .unwrap(),
                2 => selected_seed(204, true),
                _ => selected_seed(204, false),
            };
            if gate == 1 {
                at_mut(&mut b, victim).protected = true;
            }
            if gate == 2 {
                at_mut(&mut b, victim).always_hit = 2;
                at_mut(&mut b, victim).sure_hit_by = Some(battler_at(actor));
                at_mut(&mut b, actor).stages.accuracy = -6;
                at_mut(&mut b, victim).stages.evasion = 6;
            }
            if gate == 3 {
                at_mut(&mut b, victim).charging = true;
                at_mut(&mut b, victim).locked_action = Some(action(victim, "FLY", actor));
            }
            if matches!(gate, 3 | 4 | 6) {
                at_mut(&mut b, victim).mon.ability = Some("WONDER_GUARD".into());
            }
            if matches!(gate, 1 | 3 | 5 | 6) {
                at_mut(&mut b, victim).mon.type_ids =
                    Mon::new(&d, "GENGAR", 37, &["SPLASH"]).type_ids;
            }
            let old_type = d.type_id("TYPE_WATER").unwrap();
            at_mut(&mut b, victim).last_hit_type = Some(old_type);
            queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
            // Stop at the first real MoveEnd boundary: a later Fly action is a
            // different script with its own RNG, not part of this accuracy test.
            let mut t = Trace::default();
            for _ in 0..8000 {
                observe(&b, &mut t);
                if t.end_rng.is_some() {
                    break;
                }
                tick(&mut b, &d, &c);
            }
            assert!(t.end_rng.is_some());
            assert_eq!(pp(&b, actor, 0), 9);
            if gate == 2 {
                assert_heal_trace(&t, actor, victim, 34, 71, -37);
            } else {
                assert!(t.movies.is_empty());
                assert!(t
                    .owner
                    .iter()
                    .all(|p| p["choice_draw"].is_null() && p["bar"].is_null()));
            }
            let expected = draws(seed, if gate == 1 || gate == 3 { 0 } else { 1 });
            rng_eq(&b, &expected);
            if gate != 2 {
                let p = t.owner.iter().find(|p| p["miss_type"].is_number()).unwrap();
                assert_eq!(
                    p["miss_type"],
                    if gate == 1 {
                        1
                    } else if gate == 4 || gate == 6 {
                        3
                    } else {
                        0
                    }
                );
                assert_eq!(p["flags"], if gate == 5 || gate == 6 { 9 } else { 1 });
                if matches!(gate, 0 | 4 | 5 | 6) {
                    assert_eq!(
                        at(&b, victim).last_hit_type,
                        None,
                        "complete JumpIfMoveFailed clears the previous type before MoveEnd; the older isolated accuracy fixture admitted that helper as a leaf"
                    );
                }
                assert!(t.complete.contains(&if gate == 1 {
                    24
                } else if gate == 4 || gate == 6 {
                    26
                } else if gate == 5 {
                    27
                } else {
                    23
                }));
            }
        }
    }
}

fn called_seed(d: &Pokedex, actor: usize, victim: usize) -> (u32, EncounterRng) {
    for seed in 0..1_000_000 {
        let mut r = EncounterRng::from_native_state(seed);
        let called = loop {
            let id = r.next(512) + 1;
            if id >= d.moves_count() {
                continue;
            }
            let Some(m) = d.move_by_id(id) else {
                continue;
            };
            if !firered_data::battle::metronome_forbidden(&m.name) {
                break m.name.as_str();
            }
        };
        if called != "PRESENT" {
            continue;
        }
        let selected = loop {
            let id = r.next(4) as usize;
            if id & 1 != actor & 1 {
                break id;
            }
        };
        if selected == victim && r.next(100) + 1 <= 90 && r.next(256) == 204 {
            return (seed, r);
        }
    }
    panic!("real Metronome call/target/Present seed");
}

#[test]
fn actual_metronome_call_keeps_duplicate_physical_caller_and_four_id_target() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for actor in 0..4 {
        let victim = actor ^ 3;
        let mut b = board(&d, &c);
        book(
            &mut b,
            actor,
            &["METRONOME", "SPLASH", "SPLASH", "METRONOME"],
            7,
        );
        at_mut(&mut b, actor).mon.moves[0].1 = 9;
        at_mut(&mut b, actor).party_moves[0].1 = 9;
        target(&mut b, victim, 34, 148);
        at_mut(&mut b, victim).mon.ability = Some("PRESSURE".into());
        sync_player(&mut b);
        let (seed, expected) = called_seed(&d, actor, victim);
        queue(&mut b, &d, &c, actor, "METRONOME", actor ^ 1, 3, seed);
        let t = finish(&mut b, &d, &c);
        assert_heal_trace(&t, actor, victim, 34, 71, -37);
        assert!(t
            .owner
            .iter()
            .all(|p| p["chosen"] == "METRONOME" && p["current"] == "PRESENT" && p["slot"] == 3));
        assert_eq!(pp(&b, actor, 0), 9);
        assert_eq!(pp(&b, actor, 3), 5);
        assert_eq!(at(&b, actor).last_move.as_deref(), Some("METRONOME"));
        assert_eq!(
            at(&b, actor).last_printed_move.as_deref(),
            Some("METRONOME")
        );
        assert_eq!(
            at(&b, actor).last_resulting_move.as_deref(),
            Some("PRESENT")
        );
        rng_eq(&b, &expected);
    }
}

#[test]
fn used_move_native_printer_ack_precedes_physical_pp_and_party_controller_commit() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c);
    book(&mut b, 0, &["PRESENT"], 10);
    target(&mut b, 3, 34, 148);
    queue(
        &mut b,
        &d,
        &c,
        0,
        "PRESENT",
        3,
        0,
        selected_seed(204, false),
    );
    until(&mut b, &d, &c, |p| {
        p["native_text"]["string_id"] == 4 && p["native_text"]["active"] == true
    });
    let mut printing = false;
    let mut acknowledged = false;
    for _ in 0..2000 {
        let p = b.double_present_projection().unwrap();
        if p["pc"] != "Pp" {
            break;
        }
        assert_eq!(pp(&b, 0, 0), 10);
        assert_eq!(b.player_party[0].moves[0].1, 10);
        printing |= p["native_text"]["active"] == true;
        acknowledged |= p["exec"] == 0;
        tick(&mut b, &d, &c);
    }
    assert!(
        printing && acknowledged,
        "native printer and its separate command ACK observed"
    );
    assert_eq!(pp(&b, 0, 0), 9);
    assert_eq!(b.player_party[0].moves[0].1, 9);
    let p = b.double_present_projection().unwrap();
    assert_eq!(p["pc"], "TypeCalc");
    assert!(p["choice_draw"].is_null());
    rng_eq(&b, &draws(selected_seed(204, false), 1));
}

#[test]
fn every_global_lane_blocks_native_pp_choice_ignore_bar_and_data_dispatch() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for busy in 0..4 {
        let mut b = board(&d, &c);
        book(&mut b, 0, &["PRESENT"], 10);
        target(&mut b, 3, 34, 148);
        queue(
            &mut b,
            &d,
            &c,
            0,
            "PRESENT",
            3,
            0,
            selected_seed(204, false),
        );
        for pc in [
            "Pp",
            "TypeCalc",
            "Choice",
            "IgnoreSubstitute",
            "HealthBar",
            "DataHp",
        ] {
            until(&mut b, &d, &c, |p| p["pc"] == pc && p["exec"] == 0);
            let before = b.double_present_projection().unwrap();
            let old_hp = hp(&b);
            let old_pp = pp(&b, 0, 0);
            let r = (b.rng.state(), b.rng.calls());
            // Explicit admission at an already reached command boundary.
            // This is not a claim that a fabricated opening ran naturally.
            b.test_set_double_present_external_exec(1 << busy);
            for _ in 0..4 {
                tick(&mut b, &d, &c);
                let p = b.double_present_projection().unwrap();
                assert_eq!(p["pc"], before["pc"]);
                assert_eq!(p["choice_draw"], before["choice_draw"]);
                assert_eq!(hp(&b), old_hp);
                assert_eq!(pp(&b, 0, 0), old_pp);
                assert_eq!((b.rng.state(), b.rng.calls()), r);
            }
            b.test_set_double_present_external_exec(0);
            tick(&mut b, &d, &c);
            assert_ne!(b.double_present_projection().unwrap()["pc"], before["pc"]);
        }
        finish(&mut b, &d, &c);
        assert_eq!(at(&b, 3).mon.hp, 71);
        assert_eq!(pp(&b, 0, 0), 9);
    }
}

#[test]
fn native_thresholds_and_raw_quarter_clamp_tiny_match_independent_original_chooser_rows() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let original: Vec<Value> = include_str!(
        "../../../../assets/recreation-battle-pp/present-branch-native-004/trace.jsonl"
    )
    .lines()
    .map(|l| serde_json::from_str(l).unwrap())
    .collect();
    assert_eq!(original.len(), 16608);
    for actor in [1, 2] {
        for bucket in [101u32, 102, 177, 178, 203, 204, 255] {
            for profile in 0..if bucket < 204 { 1 } else { 5 } {
                let native = original
                    .iter()
                    .find(|r| {
                        r["suite"] == "all-low-byte-buckets"
                            && r["actor"] == 0
                            && r["profile"] == profile
                            && r["bucket"] == bucket
                            && r["flags_before"] == 0
                    })
                    .unwrap();
                let victim = actor ^ 2;
                let mut b = board(&d, &c);
                book(&mut b, actor, &["PRESENT"], 10);
                target(
                    &mut b,
                    victim,
                    native["hp"].as_u64().unwrap() as u16,
                    native["max_hp"].as_u64().unwrap() as u16,
                );
                at_mut(&mut b, actor).mon.attack = 1;
                at_mut(&mut b, victim).mon.defense = 999;
                let seed = selected_seed(bucket, false);
                queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
                let t = finish(&mut b, &d, &c);
                let chosen = t
                    .owner
                    .iter()
                    .find(|p| p["choice_draw"] == bucket)
                    .expect("actual chooser callback");
                if bucket < 204 {
                    let power = native["dynamic_power"].as_u64().unwrap();
                    assert_eq!(chosen["power"], power);
                    assert!(t.movies.iter().any(|m| u64::from(m.2) == power && m.1 > 0));
                } else {
                    assert_eq!(chosen["raw_damage"], native["damage_after"]);
                    let expected = (native["hp"].as_i64().unwrap()
                        - native["damage_after"].as_i64().unwrap())
                    .min(native["max_hp"].as_i64().unwrap());
                    assert_eq!(i64::from(at(&b, victim).mon.hp), expected);
                }
                assert_eq!(pp(&b, actor, 0), 9);
                rng_eq(&b, &draws(seed, if bucket < 204 { 4 } else { 2 }));
            }
        }
    }
}

#[test]
fn pressure_saturates_one_pp_and_temporary_transform_or_mimic_preserves_permanent_caller_pp() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for mode in 0..3 {
        let temporary = mode != 0;
        for actor in [0, 3] {
            let victim = actor ^ 2;
            let mut b = board(&d, &c);
            book(&mut b, actor, &["PRESENT"], if temporary { 7 } else { 1 });
            at_mut(&mut b, actor).transformed = mode == 1;
            if mode == 2 {
                at_mut(&mut b, actor).party_moves[0] = ("MIMIC".into(), 17);
            }
            target(&mut b, victim, 34, 148);
            at_mut(&mut b, victim).mon.ability = Some("PRESSURE".into());
            sync_player(&mut b);
            let permanent = at(&b, actor).party_moves[0].1;
            let seed = selected_seed(204, false);
            queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
            let t = finish(&mut b, &d, &c);
            assert_heal_trace(&t, actor, victim, 34, 71, -37);
            assert_eq!(pp(&b, actor, 0), if temporary { 5 } else { 0 });
            assert_eq!(
                at(&b, actor).party_moves[0].1,
                if temporary { permanent } else { 0 }
            );
            if actor & 1 == 0 {
                assert_eq!(
                    b.player_party[b.slot_party_index[actor / 2]].moves[0].1,
                    if temporary { permanent } else { 0 }
                );
            }
            rng_eq(&b, &draws(seed, 2));
        }
    }
}

#[test]
fn an_actual_earlier_follow_me_overrides_even_the_frozen_ally_target_and_pressure_owner() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c);
    book(&mut b, 0, &["PRESENT"], 10);
    book(&mut b, 3, &["FOLLOW_ME"], 10);
    target(&mut b, 2, 34, 148);
    target(&mut b, 3, 34, 148);
    at_mut(&mut b, 3).mon.ability = Some("PRESSURE".into());
    let actions = [
        action(0, "PRESENT", 2),
        action(1, "SPLASH", 1),
        action(2, "SPLASH", 2),
        action(3, "FOLLOW_ME", 3),
    ];
    let order = [3, 0, 1, 2];
    b.selected_move_slots = [Some(0); 4];
    b.last_order = order;
    b.turn_priority = [0, 0, 0, 3];
    b.phase = DPhase::Resolve;
    b.messages.clear();
    b.continue_turn(&d, &c, actions, order, 0);
    assert_eq!(b.followme[1], Some(1), "the real Follow Me action landed");
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
    assert_eq!(
        b.pending_turn.as_ref().unwrap().actions[0].target_battler(),
        battler_at(2)
    );
    let seed = selected_seed(204, false);
    // Declared RNG input at the real suspended next-action boundary.
    b.rng = EncounterRng::from_native_state(seed);
    let t = finish(&mut b, &d, &c);
    assert_heal_trace(&t, 0, 3, 34, 71, -37);
    assert_eq!(
        at(&b, 2).mon.hp,
        34,
        "frozen ally was redirected, not healed"
    );
    assert_eq!(at(&b, 3).mon.hp, 71);
    assert_eq!(
        pp(&b, 0, 0),
        8,
        "actual Follow Me target's Pressure bills the caller"
    );
    assert_eq!(pp(&b, 3, 0), 9);
    assert_eq!(
        b.last_order, order,
        "redirection never re-sorts the frozen turn"
    );
    rng_eq(&b, &draws(seed, 2));
}

#[test]
fn actual_damagecalc_uses_original_double_reflect_helping_hand_and_absence_integer_order() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let original: Vec<Value> = include_str!(
        "../../../../assets/recreation-battle-pp/present-double-damage-native/trace.jsonl"
    )
    .lines()
    .map(|line| serde_json::from_str(line).unwrap())
    .collect();
    assert_eq!(original.len(), 18120);
    for actor in 0..4 {
        for victim in [actor ^ 1, actor ^ 2] {
            for (reflect, absent, zero_hp, helping) in [
                (false, false, false, false),
                (false, false, false, true),
                (true, false, false, false),
                (true, false, false, true),
                (true, true, false, false),
                (true, true, false, true),
                (true, false, true, false),
                (true, false, true, true),
            ] {
                let partner = victim ^ 2;
                if partner == actor && (absent || zero_hp) {
                    // An ally target's partner is this very attacker.
                    // Native command-domain C can calculate with an absent
                    // attacker; a real selected action must not do so.
                    continue;
                }
                let count = if absent { 1 } else { 2 };
                let native = original
                    .iter()
                    .find(|r| {
                        r["suite"]
                            == if zero_hp {
                                "zero-hp-not-absent"
                            } else {
                                "four-native-positions"
                            }
                            && r["actor"] == actor
                            && r["target"] == victim
                            && r["attack"] == 103
                            && r["defense"] == 73
                            && r["level"] == 37
                            && r["attack_stage"] == 0
                            && r["defense_stage"] == 0
                            && r["power"] == 80
                            && r["critical"] == 0
                            && r["reflect"] == u8::from(reflect)
                            && r["helping_hand"] == u8::from(helping)
                            && r["defender_count"] == count
                            && r["partner_hp_zero"] == u8::from(zero_hp)
                            && r["profile"] == "plain"
                    })
                    .expect("independently executed complete original C command row");
                let expected = native["command_damage"].as_u64().unwrap();
                let mut b = board(&d, &c);
                book(&mut b, actor, &["PRESENT"], 10);
                for id in [actor, victim] {
                    let types = Mon::new(&d, "DELIBIRD", 37, &["SPLASH"]).type_ids;
                    let m = &mut at_mut(&mut b, id).mon;
                    m.species = "DELIBIRD".into();
                    m.type_ids = types;
                    m.level = 37;
                    m.attack = 103;
                    m.defense = 73;
                }
                target(&mut b, victim, 3000, 4000);
                at_mut(&mut b, actor).helping_hand = helping;
                let (side, _) = battler_at(victim);
                b.reflect[side_index(side)] = if reflect { 5 } else { 0 };
                if absent || zero_hp {
                    at_mut(&mut b, partner).mon.hp = 0;
                }
                at_mut(&mut b, partner).fainted = absent;
                sync_player(&mut b);
                // Pick a genuine noncritical power80 outcome. This search only
                // supplies initial native Random state, never a calculated result.
                let seed = (0..1_000_000)
                    .find(|seed| {
                        let mut r = EncounterRng::from_native_state(*seed);
                        r.next(100) + 1 <= 90 && r.next(256) == 102 && r.next(65536) % 16 != 0
                    })
                    .unwrap();
                queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
                until(&mut b, &d, &c, |p| p["pc"] == "DamageType");
                let p = b.double_present_projection().unwrap();
                assert_eq!(
                    p["damage"], expected,
                    "actual Cmd_damagecalc before TypeCalc/Random; actor {actor} target {victim}"
                );
                assert_eq!(p["power"], 80);
                assert_eq!(p["battle_hp"], 3000);
                assert_eq!(p["party_hp"], 3000);
                assert!(b.native_present_animation().is_none());
                rng_eq(&b, &draws(seed, 3));
            }
        }
    }
}

#[test]
fn real_damage_movie_retains_adjusted_endure_zero_and_unclamped_substitute_packet() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    // Full original C plain Lv37 Atk103/Def73 power40 base20. Native seed1527
    // selects101, noncrit,100% spread; no Rust damage helper supplies expected.
    for (body, sub, endured, raw, final_hp) in
        [(1, 0, true, 0, 1), (5, 0, true, 4, 1), (5, 7, true, 20, 5)]
    {
        let mut b = board(&d, &c);
        book(&mut b, 2, &["PRESENT"], 10);
        for id in [2, 3] {
            let m = &mut at_mut(&mut b, id).mon;
            m.species = "DELIBIRD".into();
            m.type_ids = Mon::new(&d, "DELIBIRD", 37, &["SPLASH"]).type_ids;
        }
        target(&mut b, 3, body, 148);
        at_mut(&mut b, 3).sub_hp = sub;
        at_mut(&mut b, 3).endured = endured;
        queue(&mut b, &d, &c, 2, "PRESENT", 3, 0, 1527);
        until(&mut b, &d, &c, |p| p["movie"] == "Main");
        let (_, movie) = b.native_present_animation().unwrap();
        assert_eq!(
            movie.move_damage, raw,
            "native signed32 packet is neither body loss nor Substitute loss"
        );
        assert_eq!(movie.move_power, 40);
        assert_eq!(at(&b, 3).mon.hp, body);
        finish(&mut b, &d, &c);
        assert_eq!(at(&b, 3).mon.hp, final_hp);
        assert_eq!(at(&b, 3).sub_hp, 0);
        assert_eq!(pp(&b, 2, 0), 9);
        rng_eq(&b, &draws(1527, 4));
    }
}

#[test]
fn original_positive_signed32_movie_and_capped_s16_bar_packet_are_distinct() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c);
    book(&mut b, 1, &["PRESENT"], 10);
    // Explicit wide command-domain stats, not a naturally obtainable mon.
    for id in [0, 1] {
        let m = &mut at_mut(&mut b, id).mon;
        m.species = "DELIBIRD".into();
        m.type_ids = Mon::new(&d, "DELIBIRD", 37, &["SPLASH"]).type_ids;
    }
    at_mut(&mut b, 1).mon.attack = u16::MAX;
    at_mut(&mut b, 0).mon.defense = 1;
    target(&mut b, 0, 50000, u16::MAX);
    queue(&mut b, &d, &c, 1, "PRESENT", 0, 0, 1527);
    until(&mut b, &d, &c, |p| p["movie"] == "Main");
    let raw = b.native_present_animation().unwrap().1.move_damage;
    assert!(
        raw > i32::from(u16::MAX),
        "real movie must retain the full positive32 packet"
    );
    assert_eq!(at(&b, 0).mon.hp, 50000);
    assert_eq!(b.player_party[0].hp, 50000);
    until(&mut b, &d, &c, |p| !p["bar"].is_null());
    let p = b.double_present_projection().unwrap();
    assert_eq!(p["raw_damage"], raw);
    assert_eq!(
        p["bar"]["target"], 40000,
        "original Cmd_healthbarupdate caps a positive packet at10000 before s16"
    );
    // Native CalcNewBarValue uses one HP per callback in this wide-HP
    // diagnostic: the capped10000 packet needs10000 callbacks, then ack/data.
    for _ in 0..12000 {
        if at(&b, 0).mon.hp == 0 {
            break;
        }
        tick(&mut b, &d, &c);
    }
    assert_eq!(
        at(&b, 0).mon.hp,
        0,
        "datahpupdate consumes original damage, independently of bar cap: {}",
        b.studio_snapshot()
    );
    assert_eq!(
        b.player_party[0].hp, 0,
        "actual target party row commits with damage data"
    );
    rng_eq(&b, &draws(1527, 4));
}

#[test]
fn actual_accuracy_modifier_floor_boundaries_match_independent_complete_native_c() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let original: Vec<Value> = include_str!(
        "../../../../assets/recreation-battle-pp/present-double-accuracy-native/trace.jsonl"
    )
    .lines()
    .map(|line| serde_json::from_str(line).unwrap())
    .collect();
    assert_eq!(original.len(), 2760);
    let cases: Vec<_> = original
        .iter()
        .filter(|r| {
            r["sand_veil"] == 1
                && ((r["attacker_ability"] == 14 && r["item"] == 179)
                    || (r["attacker_ability"] == 55 && r["item"] == 221))
                && [(-6, 0), (-5, 1), (-1, 1), (0, 1), (1, 1)]
                    .iter()
                    .any(|(a, e)| r["accuracy_stage"] == *a && r["evasion_stage"] == *e)
        })
        .collect();
    assert_eq!(cases.len(), 160, "eight real actor/foe-or-ally pairs, two modifier profiles, five stage boundaries, hit and miss edges");
    for native in cases {
        let actor = native["actor"].as_u64().unwrap() as usize;
        let victim = native["target"].as_u64().unwrap() as usize;
        let mut b = board(&d, &c);
        book(&mut b, actor, &["PRESENT"], 10);
        target(&mut b, victim, 34, 148);
        at_mut(&mut b, actor).mon.ability = Some(
            if native["attacker_ability"] == 14 {
                "COMPOUND_EYES"
            } else {
                "HUSTLE"
            }
            .into(),
        );
        at_mut(&mut b, victim).mon.ability = Some("SAND_VEIL".into());
        at_mut(&mut b, victim).mon.held_item = Some(
            if native["item"] == 179 {
                "BRIGHT_POWDER"
            } else {
                "LAX_INCENSE"
            }
            .into(),
        );
        at_mut(&mut b, actor).stages.accuracy = native["accuracy_stage"].as_i64().unwrap() as i8;
        at_mut(&mut b, victim).stages.evasion = native["evasion_stage"].as_i64().unwrap() as i8;
        b.weather = 3;
        b.weather_turns = 5;
        let seed = native["seed"].as_u64().unwrap() as u32;
        queue(&mut b, &d, &c, actor, "PRESENT", victim, 0, seed);
        assert_eq!(b.double_present_projection().unwrap()["pc"], "Accuracy");
        tick(&mut b, &d, &c);
        let p = b.double_present_projection().unwrap();
        assert_eq!(p["pc"], "AttackString");
        assert_eq!(
            p["flags"], native["flags"],
            "native cutoff{} actual roll{} actor{actor} target{victim}",
            native["native_hit_cutoff"], native["roll"]
        );
        assert_eq!(p["miss_type"].is_number(), native["miss"] == 1);
        assert!(p["choice_draw"].is_null());
        assert_eq!(pp(&b, actor, 0), 10);
        assert_eq!(b.rng.state(), native["rng_state"].as_u64().unwrap() as u32);
        assert_eq!(b.rng.calls(), native["rng_calls"].as_u64().unwrap());
    }
}

#[test]
fn real_critical_present_ignores_adverse_stages_and_reflect_before_one_damage_continuation() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let original: Vec<Value> = include_str!(
        "../../../../assets/recreation-battle-pp/present-double-damage-native/trace.jsonl"
    )
    .lines()
    .map(|line| serde_json::from_str(line).unwrap())
    .collect();
    for reflect in [false, true] {
        let native = original
            .iter()
            .find(|r| {
                r["suite"] == "all-native-stages"
                    && r["actor"] == 2
                    && r["target"] == 3
                    && r["attack"] == 103
                    && r["defense"] == 73
                    && r["level"] == 37
                    && r["profile"] == "plain"
                    && r["attack_stage"] == -3
                    && r["defense_stage"] == 4
                    && r["critical"] == 1
                    && r["reflect"] == u8::from(reflect)
                    && r["power"] == 80
                    && r["defender_count"] == 2
            })
            .unwrap();
        let damage = native["command_damage"].as_u64().unwrap() as u16;
        assert_eq!(
            damage, 76,
            "independent original C ignores both adverse/favorable stages at a crit"
        );
        let mut b = board(&d, &c);
        book(&mut b, 2, &["PRESENT"], 10);
        for id in [2, 3] {
            let m = &mut at_mut(&mut b, id).mon;
            m.species = "DELIBIRD".into();
            m.type_ids = Mon::new(&d, "DELIBIRD", 37, &["SPLASH"]).type_ids;
        }
        target(&mut b, 3, 3000, 4000);
        at_mut(&mut b, 2).stages.attack = -3;
        at_mut(&mut b, 3).stages.defense = 4;
        b.reflect[1] = if reflect { 5 } else { 0 };
        // The independently searched original LCG state selects102, crit,
        // then100% spread; the production path performs all four draws.
        queue(&mut b, &d, &c, 2, "PRESENT", 3, 0, 36365);
        until(&mut b, &d, &c, |p| p["pc"] == "DamageType");
        assert_eq!(b.double_present_projection().unwrap()["damage"], damage);
        let t = finish(&mut b, &d, &c);
        assert!(t
            .movies
            .iter()
            .any(|m| m.1 == i32::from(damage) && m.2 == 80));
        assert_eq!(at(&b, 3).mon.hp, 3000 - damage);
        assert_eq!(pp(&b, 2, 0), 9);
        rng_eq(&b, &draws(36365, 4));
    }
}
