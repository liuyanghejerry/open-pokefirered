//! Roar/Whirlwind script gates and original-C forced-party selection.
use super::*;
use crate::double_battle::opponent_switch_tests::{board, finish_first_round, mon};

fn action(name: &str, side: Side, slot: usize, target_side: Side, target: usize) -> Action {
    Action { side, slot, move_name: name.into(), target_side, target,
        is_switch: false, is_item: false, item: None }
}

fn fixture(d: &Pokedex, seed: u32) -> DoubleBattle {
    let mut b = board(d,
        &[mon(d, "CHARIZARD", &["ROAR", "WHIRLWIND"], 200), mon(d, "CHARIZARD", &["SPLASH"], 180)],
        vec![mon(d, "MEW", &["SPLASH"], 100), mon(d, "MAGIKARP", &["SPLASH"], 80),
             mon(d, "SQUIRTLE", &["SPLASH"], 60)], seed);
    b.live_action_callbacks = false;
    b
}

fn hide_target(b: &mut DoubleBattle) {
    b.enemy[0].charging = true;
    b.enemy[0].locked_action = Some(action("FLY", Side::Enemy, 0, Side::Player, 0));
}

#[test]
fn ability_and_roots_precede_semi_invulnerability_protect_and_accuracy() {
    let d = Pokedex::load();
    for name in ["ROAR", "WHIRLWIND"] {
        for suction in [true, false] {
            let mut b = fixture(&d, 1);
            hide_target(&mut b);
            b.enemy[0].protected = true;
            b.enemy[0].rooted = true;
            b.enemy[0].mon.ability = suction.then(|| "SUCTION_CUPS".into());
            b.enemy[0].last_hit_move = Some("TACKLE".into());
            b.enemy[0].last_hit_type = Some(0);
            b.messages.clear();
            b.execute_roar(&action(name, Side::Player, 0, Side::Enemy, 0), d.move_(name).unwrap(), &d);
            let message = if suction { "Foe MEW anchors\nitself with SUCTION CUPS!" }
                else { "Foe MEW anchored\nitself with its roots!" };
            assert_eq!(b.messages, [message], "{name}, suction={suction}");
            assert_eq!((b.rng.state(), b.rng.calls()), (1, 0));
            assert_eq!(b.enemy_party_slots, [0, 1]);
            assert_eq!(b.enemy[0].last_hit_move.as_deref(), Some("TACKLE"));
        }
    }
}

#[test]
fn semi_invulnerable_target_fails_without_accuracy_or_history_clear() {
    let d = Pokedex::load();
    let mut b = fixture(&d, 1);
    hide_target(&mut b);
    b.enemy[0].last_hit_move = Some("TACKLE".into());
    b.enemy[0].last_hit_type = Some(0);
    b.messages.clear();
    b.execute_roar(&action("ROAR", Side::Player, 0, Side::Enemy, 0), d.move_("ROAR").unwrap(), &d);
    assert_eq!(b.messages, ["But it failed!"]);
    assert_eq!(b.rng.calls(), 0);
    assert_eq!(b.enemy[0].last_hit_move.as_deref(), Some("TACKLE"));
    assert_eq!(b.enemy[0].last_hit_type, Some(0));
}

#[test]
fn protect_blocks_even_lock_on_without_consuming_accuracy() {
    let d = Pokedex::load();
    for locked in [false, true] {
        let mut b = fixture(&d, 1);
        b.enemy[0].protected = true;
        b.enemy[0].always_hit = u8::from(locked);
        b.enemy[0].sure_hit_by = Some((Side::Player, 0));
        b.enemy[0].last_hit_move = Some("TACKLE".into());
        b.enemy[0].last_hit_type = Some(0);
        b.messages.clear();
        b.execute_roar(&action("ROAR", Side::Player, 0, Side::Enemy, 0), d.move_("ROAR").unwrap(), &d);
        assert_eq!(b.messages, ["Foe MEW\nprotected itself!"]);
        assert_eq!(b.rng.calls(), 0);
        assert_eq!(b.enemy[0].last_hit_move, None);
        assert_eq!(b.enemy[0].last_hit_type, None);
    }
}

#[test]
fn no_reserve_rejects_before_lower_level_randomness() {
    let d = Pokedex::load();
    for locked in [false, true] {
        let mut b = fixture(&d, 0);
        b.player[0].mon.level = 5;
        b.enemy[0].mon.level = 100;
        b.enemy_bench[0].is_egg = true;
        b.enemy[0].always_hit = u8::from(locked);
        b.enemy[0].sure_hit_by = Some((Side::Player, 0));
        b.messages.clear();
        b.execute_roar(&action("ROAR", Side::Player, 0, Side::Enemy, 0), d.move_("ROAR").unwrap(), &d);
        assert_eq!(b.messages, ["But it failed!"]);
        assert_eq!(b.rng.calls(), u64::from(!locked), "only the non-Lock-On accuracy draw");
        assert_eq!(b.enemy_party_slots, [0, 1]);
    }
}

#[test]
fn force_random_switch_matches_original_c_all_four_battlers() {
    let d = Pokedex::load();
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/forced_switch_native/trace.csv"));
    let mut cases = 0;
    for row in source.lines().skip(1) {
        let v: Vec<u32> = row.split(',').map(|x| x.parse().unwrap()).collect();
        let [seed, target, alive, eggs, empty, attacker_level, target_level, success, chosen, rng_state, draws] = v[..] else { panic!("{row}") };
        let party: Vec<_> = ["CHARIZARD", "MAGIKARP", "SQUIRTLE", "PIDGEY", "BULBASAUR", "MEW"]
            .iter().enumerate().map(|(i, species)| {
                let mut m = mon(&d, species, &["ROAR"], 200 - i as u16 * 10);
                // The port represents an absent party row as an unavailable
                // slot. C independently tests species before egg/HP reads.
                if alive & (1 << i) == 0 || empty & (1 << i) != 0 { m.hp = 0; }
                m.is_egg = eggs & (1 << i) != 0;
                m
            }).collect();
        let mut enemies = party.clone();
        for (i, enemy) in enemies.iter_mut().enumerate() { enemy.speed = 100 - i as u16 * 10; }
        let mut b = board(&d, &party, enemies, seed);
        b.live_action_callbacks = false;
        assert_eq!(b.rng.calls(), 0, "distinct entry speeds preserve the declared command seed");
        let (side, slot) = battler_at(target as usize);
        let actor_side = side.other();
        b.battler_mut(actor_side, slot).mon.level = attacker_level as u8;
        b.battler_mut(side, slot).mon.level = target_level as u8;
        // Skip only the separate accuracy commands, so the C command and
        // runtime consume the same starting Random stream.
        b.battler_mut(side, slot).always_hit = 2;
        b.battler_mut(side, slot).sure_hit_by = Some((actor_side, slot));
        b.messages.clear();
        b.execute_roar(&action("ROAR", actor_side, slot, side, slot), d.move_("ROAR").unwrap(), &d);
        let actual = match side { Side::Player => b.slot_party_index[slot] as u32, Side::Enemy => u32::from(b.enemy_party_slots[slot]) };
        assert_eq!(u32::from(actual != slot as u32), success, "{row}: {:?}", b.messages);
        assert_eq!(actual, if success != 0 { chosen } else { slot as u32 }, "{row}");
        assert_eq!((b.rng.state(), b.rng.calls()), (rng_state, u64::from(draws)), "{row}");
        cases += 1;
    }
    assert_eq!(cases, 1152);
}

#[test]
fn accuracy_modifiers_match_original_c_boundaries_for_normal_status_moves() {
    let d = Pokedex::load();
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/forced_switch_native/accuracy.csv"));
    let mut cases = 0;
    for row in source.lines().skip(1) {
        let v: Vec<i64> = row.split(',').map(|x| x.parse().unwrap()).collect();
        let [actor, target, ability, veil, item, acc, eva, seed, missed, rng_state, draws] = v[..] else { panic!("{row}") };
        let mut b = board(&d,
            &[mon(&d, "CHARIZARD", &["ROAR"], 200), mon(&d, "CHARIZARD", &["ROAR"], 180)],
            vec![mon(&d, "MEW", &["ROAR"], 100), mon(&d, "MAGIKARP", &["ROAR"], 80)], seed as u32);
        b.live_action_callbacks = false;
        let (actor_side, actor_slot) = battler_at(actor as usize);
        let (target_side, target_slot) = battler_at(target as usize);
        let actor = b.battler_mut(actor_side, actor_slot);
        actor.mon.ability = match ability { 14 => Some("COMPOUND_EYES".into()), 55 => Some("HUSTLE".into()), _ => None };
        actor.stages.accuracy = acc as i8;
        let defender = b.battler_mut(target_side, target_slot);
        defender.mon.ability = (veil != 0).then(|| "SAND_VEIL".into());
        defender.mon.held_item = match item { 179 => Some("BRIGHT_POWDER".into()), 221 => Some("LAX_INCENSE".into()), _ => None };
        defender.stages.evasion = eva as i8;
        defender.last_hit_move = Some("TACKLE".into());
        defender.last_hit_type = Some(0);
        b.weather = if veil != 0 { 3 } else { 0 };
        b.messages.clear();
        b.execute_roar(&action("ROAR", actor_side, actor_slot, target_side, target_slot), d.move_("ROAR").unwrap(), &d);
        assert_eq!(b.messages.iter().any(|m| m.ends_with("attack missed!")), missed != 0, "{row}: {:?}", b.messages);
        assert_eq!((b.rng.state(), b.rng.calls()), (rng_state as u32, draws as u64), "{row}");
        let defender = b.battler(target_side, target_slot);
        assert_eq!(defender.last_hit_move.as_deref(), if missed != 0 { None } else { Some("TACKLE") }, "{row}");
        cases += 1;
    }
    assert_eq!(cases, 1140);
}

#[test]
fn live_roar_announces_the_incoming_mon_and_retains_original_party_ids() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = fixture(&d, 202);
    b.live_action_callbacks = true;
    let messages = finish_first_round(&mut b, &d, &c);
    assert_eq!(b.enemy_party_slots, [2, 1]);
    assert_eq!(b.enemy_bench_slots, [0]);
    assert!(messages.contains("Foe SQUIRTLE was\ndragged out!"), "{messages:?}");
    assert!(!messages.iter().any(|m| m.contains("MEW was") || m.contains("sent out SQUIRTLE")));
    assert_eq!(b.player[0].party_moves[0].1, 19, "the real attack pays its physical ROAR PP cell once");
}
