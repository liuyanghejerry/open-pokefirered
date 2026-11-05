//! Replacement integration through ordinary battle input and callbacks.
use super::*;

pub(super) fn mon(d: &Pokedex, species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut mon = Mon::new(d, species, 50, moves);
    mon.ability = None;
    mon.held_item = None;
    mon.speed = speed;
    mon.hp = 200;
    mon.max_hp = 200;
    mon.traded = false;
    mon
}

fn input_frame(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, confirm: bool) {
    let mut input = InputState::new();
    input.begin_frame();
    if confirm { input.press(GbButton::A); }
    b.update_ui(d, c, &input);
    b.native_present_text_printer(&input, false);
}

pub(super) fn record(b: &DoubleBattle, name: &str) -> serde_json::Value {
    let value = serde_json::to_value(&b.opponent_choice_trace).unwrap();
    if let Ok(dir) = std::env::var("FIRERED_DOUBLE_REPLACEMENT_TRACE_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.json")),
            serde_json::to_vec_pretty(&value).unwrap()).unwrap();
    }
    value
}

pub(super) fn board(d: &Pokedex, players: &[Mon], enemies: Vec<Mon>, seed: u32) -> DoubleBattle {
    let mut b = DoubleBattle::new_trainer_rng(d, players, "TEST", "TEST", 0,
        enemies, EncounterRng::from_native_state(seed), true, 0);
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    b
}

pub(super) fn finish_first_round(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart) -> std::collections::BTreeSet<String> {
    let mut messages = std::collections::BTreeSet::new();
    for frame in 0..32_000 {
        messages.extend(b.messages.iter().cloned());
        if b.turn != 0 && matches!(b.phase, DPhase::Choose { .. }) {
            assert!(b.live_strike.is_none() && b.pending_turn.is_none());
            return messages;
        }
        assert!(b.outcome.is_none(), "fixture must remain in battle: {:?}", b.messages);
        input_frame(b, d, c, frame % 2 == 0);
    }
    panic!("round stalled: {:?} {:?}", b.phase, b.messages);
}

#[test]
fn live_faint_chooses_native_super_effective_reserve_instead_of_first_bench() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = mon(&d, "MEW", &["SPLASH"], 100);
    lead.hp = 1;
    let mut b = DoubleBattle::new_trainer_rng(
        &d,
        &[mon(&d, "CHARIZARD", &["AERIAL_ACE"], 200), mon(&d, "CHARIZARD", &["SPLASH"], 180)],
        "TEST", "TEST", 0,
        vec![lead, mon(&d, "MAGIKARP", &["SPLASH"], 80),
             mon(&d, "BULBASAUR", &["VINE_WHIP"], 60),
             mon(&d, "SQUIRTLE", &["WATER_GUN"], 40)],
        EncounterRng::from_native_state(202), true, 0,
    );
    // Admission options, before the first input. No post-admission state writes.
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    for frame in 0..24_000 {
        input_frame(&mut b, &d, &c, frame % 2 == 0);
        if b.enemy[0].mon.species != "MEW" {
            let trace = record(&b, "live-faint");
            assert_eq!(b.enemy[0].mon.species, "SQUIRTLE",
                "original TypeCalc chooses WATER GUN against either declared CHARIZARD");
            assert_eq!(b.enemy[1].mon.species, "MAGIKARP");
            assert_eq!(trace[0]["chosen"], 3);
            assert_eq!(trace[0]["input"]["target"], 1);
            return;
        }
    }
    panic!("replacement was not reached: {:?} {:?}", b.phase, b.messages);
}

#[test]
fn native_target_draw_uses_bit_flank_instead_of_the_low_bit() {
    let d = Pokedex::load();
    let mut b = board(&d,
        &[mon(&d, "CHARIZARD", &["SPLASH"], 200), mon(&d, "BLASTOISE", &["SPLASH"], 180)],
        vec![mon(&d, "MEW", &["SPLASH"], 100), mon(&d, "MAGIKARP", &["SPLASH"], 80),
            mon(&d, "BULBASAUR", &["VINE_WHIP"], 60), mon(&d, "SQUIRTLE", &["WATER_GUN"], 40)], 1);
    assert_eq!(b.rng.calls(), 0);
    let offset = b.pick_switch_in(&d, 0).unwrap();
    let trace = record(&b, "bit-flank");
    // Original Random(1) returns 16838: bit 0 is zero, bit 1 is set.
    assert_eq!(trace[0]["random"], 16838);
    assert_eq!(b.enemy_bench_slots[offset], 2, "VINE WHIP targets the right BLASTOISE");
    assert_eq!(b.rng.calls(), 1);
}

#[test]
fn live_spread_ko_replaces_both_foes_in_native_id_order_with_exp_barriers() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut left = mon(&d, "MEW", &["SPLASH"], 100); left.hp = 1;
    let mut right = mon(&d, "ABRA", &["SPLASH"], 80); right.hp = 1;
    let mut b = board(&d,
        &[mon(&d, "CHARIZARD", &["SURF"], 200), mon(&d, "CHARIZARD", &["SPLASH"], 180)],
        vec![left, right, mon(&d, "BULBASAUR", &["VINE_WHIP"], 60),
            mon(&d, "SQUIRTLE", &["WATER_GUN"], 40), mon(&d, "STARYU", &["WATER_GUN"], 30)], 202);
    b.grants_exp = true;
    let messages = finish_first_round(&mut b, &d, &c);
    let trace = record(&b, "spread-ko");
    assert_eq!(b.enemy_party_slots, [3, 4]);
    assert_eq!(b.fainted_foes.len(), 2);
    assert!(messages.iter().any(|line| line.contains("EXP.")), "real EXP pages must run");
    assert_eq!(trace.as_array().unwrap().len(), 2);
    assert_eq!(trace[0]["input"]["active"], 1);
    assert_eq!(trace[1]["input"]["active"], 3);
    assert_eq!(trace[0]["input"]["battlers"][3]["hp"], 0);
    assert_eq!(trace[1]["input"]["party_indexes"][1], 3);
    assert_eq!(trace[1]["input"]["pending"][1], 6);
    assert_eq!(trace[1]["input"]["current_move"]["id"], 0,
        "the first SwitchInClearSetData precedes the second local controller choice");
    assert_eq!(b.enemy_party_in_original_order().iter().map(|m| m.hp != 0).collect::<Vec<_>>(),
        vec![false, false, true, true, true]);
}

#[test]
fn live_two_ai_switches_reserve_original_slots_through_a_spikes_faint() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut doomed = mon(&d, "SQUIRTLE", &["WATER_GUN"], 60); doomed.hp = 1;
    let mut b = board(&d,
        &[mon(&d, "CHARIZARD", &["SPLASH"], 200), mon(&d, "CHARIZARD", &["SPLASH"], 180)],
        vec![mon(&d, "MEW", &["SPLASH"], 100), mon(&d, "ABRA", &["SPLASH"], 80),
            mon(&d, "BULBASAUR", &["VINE_WHIP"], 70), doomed,
            mon(&d, "STARYU", &["WATER_GUN"], 40), mon(&d, "ODDISH", &["ABSORB"], 30)], 202);
    // Initial declarations, before any battle input or AI choice.
    b.enemy[0].perish = 1;
    b.enemy[1].perish = 1;
    b.spikes[1] = 3;
    finish_first_round(&mut b, &d, &c);
    let trace = record(&b, "two-switch-spikes");
    let picks: Vec<_> = trace.as_array().unwrap().iter().map(|v|
        (v["mode"].as_u64().unwrap(), v["chosen"].as_u64().unwrap())).collect();
    assert_eq!(picks, vec![(1, 3), (1, 4), (0, 3), (0, 0), (0, 4)]);
    assert_eq!(trace[3]["input"]["pending"][3], 4,
        "the other foe's selected original party ID is reserved across the first entry KO");
    assert!(trace[2]["random"].is_null() && trace[4]["random"].is_null(),
        "cached action choices do not draw again");
    assert_eq!(b.enemy_party_slots, [0, 4]);
    assert_eq!(b.enemy_switch_pending, [6; 2]);
    assert_eq!(b.enemy_ai_choice, [6; 2]);
    let party = b.enemy_party_in_original_order();
    assert_eq!(party.len(), 6);
    assert_eq!(party[3].hp, 0);
    assert_eq!(party[1].species, "ABRA", "the recalled partner is still in original slot one");
}

#[test]
fn live_roar_with_only_two_living_party_members_never_announces_a_drag() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d,
        &[mon(&d, "CHARIZARD", &["ROAR"], 200), mon(&d, "CHARIZARD", &["SPLASH"], 180)],
        vec![mon(&d, "MEW", &["SPLASH"], 100), mon(&d, "MAGIKARP", &["SPLASH"], 80)], 202);
    let messages = finish_first_round(&mut b, &d, &c);
    assert!(!messages.iter().any(|line| line.contains("dragged out")),
        "Cmd_forcerandomswitch rejects a two-member double party before SuccessForceOut: {messages:?}");
    assert_eq!(b.enemy_party_slots, [0, 1]);
}
