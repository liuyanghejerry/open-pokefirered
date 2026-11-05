use super::*;
use crate::battle::party::tests::{choose, tap, wait};
use crate::battle::{single_test_tick_until, BattlePhase};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{Mon, TypeChart};

fn board(d: &Pokedex, moves: &[&str]) -> Battle {
    let mut b = Battle::new(d, vec![Mon::new(d, "EEVEE", 40, moves)], "MAGIKARP", 10, 19);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.player.speed = 300;
    b.enemy.speed = 1;
    b.obedience.exempt = true;
    b.anim_on = false;
    b
}
fn select_move(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    single_test_tick_until(b, d, c, |b| matches!(b.phase, BattlePhase::Menu));
    tap(b, d, c, GbButton::A);
    tap(b, d, c, GbButton::A);
}

#[test]
fn single_baton_pass_no_reserve_fails_after_pp_and_sleep_cancels_before_choice() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for reserve in 0..3 {
        let mut b = board(&d, &["BATON_PASS"]);
        if reserve != 0 {
            let mut mon = Mon::new(&d, "SQUIRTLE", 20, &["SPLASH"]);
            if reserve == 1 {
                mon.is_egg = true;
            } else {
                mon.hp = 0;
            }
            b.party.push(mon);
        }
        let pp = b.player.moves[0].1;
        select_move(&mut b, &d, &c);
        let mut failed = false;
        for frame in 0..8000 {
            assert!(
                b.single_party_debug().is_none(),
                "no eligible receiver means no mandatory menu"
            );
            failed |= b.message.iter().any(|line| line.contains("But it failed!"));
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            b.update(&d, &c, &input);
        }
        assert!(failed);
        assert!(matches!(b.phase, BattlePhase::Menu));
        assert_eq!(b.player.species, "EEVEE");
        assert_eq!(b.player.moves[0].1, pp - 1);
        assert_eq!(b.enemy.moves[0].1, 39);
    }
    let mut b = board(&d, &["BATON_PASS"]);
    b.party.push(Mon::new(&d, "SQUIRTLE", 20, &["SPLASH"]));
    b.player_status = StatusCondition::Sleep(5);
    select_move(&mut b, &d, &c);
    single_test_tick_until(&mut b, &d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "EEVEE");
    assert_eq!(b.player.moves[0].1, 40);
    assert!(b.single_party_debug().is_none());
}

#[test]
fn single_called_baton_pass_returns_to_the_selected_action_and_passes_its_whitelist() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &["SLEEP_TALK", "BATON_PASS"]);
    b.party.push(Mon::new(&d, "SQUIRTLE", 20, &["SPLASH"]));
    b.player_status = StatusCondition::Sleep(5);
    b.player_stages.attack = 2;
    b.player_locked = true;
    b.player_ingrain = true;
    b.player_sub = 12;
    b.enemy.ability = Some("SHADOW_TAG".into());
    b.player.ability = Some("NATURAL_CURE".into());
    select_move(&mut b, &d, &c);
    single_test_tick_until(&mut b, &d, &c, |b| b.single_party_debug().is_some());
    wait(&mut b, &d, &c, |b| {
        b.single_party_debug().unwrap()["phase"] == "Picking"
    });
    assert_eq!(b.single_party_debug().unwrap()["purpose"], "BatonPass");
    assert_eq!(b.player.moves[0].1, 9);
    assert_eq!(b.player.moves[1].1, 40);
    assert_eq!(b.enemy.moves[0].1, 40);
    assert_eq!(b.single_action_owner.completed(), 0);
    choose(&mut b, &d, &c, 1);
    assert_eq!(
        b.player.species, "EEVEE",
        "the response resumes the existing script before installation"
    );
    single_test_tick_until(&mut b, &d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "SQUIRTLE");
    assert_eq!(b.player_stages.attack, 2);
    assert!(b.player_locked && b.player_ingrain);
    assert_eq!(b.player_sub, 12);
    assert_eq!(b.party[1].moves[0].1, 9);
    assert_eq!(b.party[1].moves[1].1, 40);
    assert_eq!(
        b.party[1].status, None,
        "switch-out abilities read the live battler's ability"
    );
    assert_eq!(b.enemy.moves[0].1, 39);
    assert_eq!(b.single_action_owner.completed(), 2);
}

#[test]
fn single_opponent_baton_pass_uses_its_reserve_and_retains_the_move_ticket() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &["SPLASH"]);
    b.is_trainer = true;
    b.enemy.moves = vec![("BATON_PASS".into(), 40)];
    b.admit_test_enemy_bench(vec![Mon::new(&d, "PIDGEY", 10, &["SPLASH"])]);
    b.enemy_stages.defense = 2;
    select_move(&mut b, &d, &c);
    single_test_tick_until(&mut b, &d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.enemy.species, "PIDGEY");
    assert_eq!(b.enemy_stages.defense, 2);
    assert_eq!(b.enemy_queue[0].moves[0].1, 39);
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(b.single_party_debug().is_none());
}
