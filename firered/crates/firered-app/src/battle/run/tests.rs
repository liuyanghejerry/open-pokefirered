use super::*;
use crate::battle::action_finished::{Kind, Stage, Terminal};
use crate::battle::BattlePhase;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{EncounterRng, Mon, StatusCondition};

fn battle(d: &Pokedex) -> Battle {
    let mut b = Battle::new(
        d,
        vec![Mon::new(d, "SNORLAX", 30, &["SPLASH"])],
        "PIDGEY",
        5,
        1,
    );
    b.player.ability = None;
    b.player.held_item = None;
    b.player.speed = 0;
    b.enemy.speed = 200;
    b.enemy.ability = None;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.anim_on = false;
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b
}

fn tick(b: &mut Battle, d: &Pokedex, c: &TypeChart, confirm: bool) {
    let mut input = InputState::new();
    if confirm {
        input.press(GbButton::A);
    }
    b.update(d, c, &input);
}

#[test]
fn run_selection_order_rng_and_action_entry_match_original_c() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for line in include_str!("../../../tests/fixtures/run_turn/trace.csv").lines() {
        let r: Vec<u32> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let (profile, seed) = (r[0], r[1]);
        let mut b = battle(d);
        b.enemy.moves = vec![
            ("SPLASH".into(), 40),
            ("".into(), 0),
            ("FOCUS_PUNCH".into(), 20),
            ("RAGE".into(), 20),
        ];
        b.rng = EncounterRng::from_native_state(seed);
        b.player.speed = if profile == 1 {
            200
        } else if profile == 2 {
            1
        } else {
            0
        };
        b.enemy.speed = if profile == 1 { 1 } else { 200 };
        b.run_tries = if profile == 2 { 2 } else { 0 };
        b.player.held_item = (profile == 3).then(|| "SMOKE_BALL".into());
        b.player.ability = (profile == 4).then(|| "RUN_AWAY".into());
        b.ghost_battle = profile == 5;
        b.ghost_concealed = profile == 5;
        b.player_rage = true;
        b.enemy_rage = true;
        b.fury_count[0] = 4;
        b.player_destiny = true;
        b.player_grudge = true;
        b.script = b.plan_run(d, &c);
        assert_eq!(u32::from(b.random_turn_number), r[2], "{line}");
        assert_eq!(b.enemy_selected_move_slot, Some(r[3] as usize), "{line}");
        assert_eq!(b.rng.calls(), u64::from(r[4]), "{line}");
        assert_eq!(b.rng.state(), r[5], "{line}");
        assert!(matches!(
            b.script.as_slice(),
            [
                Step::ExecutePlayerRun,
                Step::ExecuteSingleAction { player: false, .. },
                Step::FinishSingleTurn
            ]
        ));
        assert_eq!((r[7], r[8], r[9]), (0, 1, 0));
        assert!(b.turn_player_move.is_none() && b.last_player_first && !b.player_rage);
        assert_eq!(b.enemy_rage, r[10] != 0);
        assert!(b.native_move_marker & HITMARKER_RUN != 0);
        b.phase = BattlePhase::Resolving { t: 0 };
        assert!(b.execute_deferred_single_step(d, &c));
        assert_eq!(b.single_action_owner.native_attacker(), r[6] as usize);
        assert_eq!(b.run_tries, r[12] as u8);
        assert_eq!(b.rng.calls(), u64::from(r[13]));
        assert_eq!(b.rng.state(), r[14]);
        assert_eq!(u32::from(b.fury_count[0]), r[15]);
        assert_eq!(b.player_destiny, r[16] != 0);
        assert_eq!(b.player_grudge, r[17] != 0);
        assert!(
            b.outcome.is_none(),
            "exit waits for the actual ending script"
        );
        if r[11] == 4 {
            assert!(matches!(
                b.script.as_slice(),
                [Step::End(BattleOutcome::Ran)]
            ));
            assert_eq!(r[18], 3);
        } else {
            assert!(matches!(
                b.script[0],
                Step::SingleRunFailure { player: true }
            ));
            assert_eq!((r[18], r[19]), (10, 3));
        }
    }
}

#[test]
fn failed_run_end2_precedes_focus_punch_and_keeps_the_original_run_marker() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.enemy.moves = vec![("FOCUS_PUNCH".into(), 20)];
    b.fury_count[0] = 4;
    b.player_destiny = true;
    b.player_grudge = true;
    let hp = b.player.hp;
    let turn = b.battle_turn;
    b.cursor = 3;
    tick(&mut b, d, &c, true);
    for _ in 0..1000 {
        assert!(!b.message.join(" ").contains("tightening"));
        tick(&mut b, d, &c, false);
    }
    assert_eq!(b.native_text_debug().unwrap()["string_id"], 274);
    assert_eq!(b.enemy.moves[0].1, 20);
    assert_eq!(b.player.hp, hp);
    let ticket = b.single_action_owner.pending().unwrap();
    assert_eq!(
        (ticket.kind, ticket.stage, ticket.terminal),
        (Kind::Run, Stage::Script, None)
    );
    assert_eq!(
        (b.fury_count[0], b.player_destiny, b.player_grudge),
        (0, false, false)
    );
    let mut run_returned = false;
    let mut foe_started = false;
    for frame in 0..8000 {
        if let Some(t) = b.single_action_owner.pending() {
            if t.kind == Kind::Run && t.terminal == Some(Terminal::End2) {
                run_returned = true;
            }
            if t.kind == Kind::Move {
                assert!(run_returned);
                foe_started = true;
            }
        }
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, d, &c, frame % 2 == 0);
    }
    assert!(run_returned && foe_started && matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.enemy.moves[0].1, 19);
    assert!(
        b.player.hp < hp,
        "Focus Punch executes despite the skipped setup"
    );
    assert_eq!(b.battle_turn, turn + 1);
    assert!(b.native_move_marker & HITMARKER_RUN != 0);
    // The original bit survives ActionFinished and BattleTurnPassed. A later
    // ordinary move must not manufacture a Focus Punch setup after that RUN.
    let steps = b.begin_live_turn(d, &c, "SPLASH", true);
    assert!(!steps.iter().any(|s| matches!(
        s,
        Step::PlayLabelAnim {
            label: "General_FocusPunchSetUp",
            ..
        }
    )));
}

#[test]
fn run_refusals_leave_rng_actions_and_residuals_untouched() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for ability in [false, true] {
        let mut b = battle(d);
        if ability {
            b.enemy.ability = Some("SHADOW_TAG".into());
        } else {
            b.player_locked = true;
        }
        b.player_status = StatusCondition::Poison;
        // First Menu frame runs HandleTurnActionSelectionState's opponent preselection once.
        tick(&mut b, d, &c, false);
        let rng = (b.rng.state(), b.rng.calls());
        let hp = b.player.hp;
        let turn = b.battle_turn;
        b.cursor = 3;
        tick(&mut b, d, &c, true);
        for frame in 0..1000 {
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            tick(&mut b, d, &c, frame % 2 == 0);
        }
        assert!(matches!(b.phase, BattlePhase::Menu));
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        assert_eq!(
            (b.player.hp, b.enemy.moves[0].1, b.run_tries, b.battle_turn),
            (hp, 40, 0, turn)
        );
        assert!(b.single_action_owner.pending().is_none());
    }
}

#[test]
fn failed_run_keeps_the_opponents_sleep_and_truant_admission() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for asleep in [true, false] {
        let mut b = battle(d);
        b.player_status = StatusCondition::Sleep(2);
        if asleep {
            b.enemy_status = StatusCondition::Sleep(2);
        } else {
            b.enemy.ability = Some("TRUANT".into());
            b.enemy_truant = true;
        }
        let turn = b.battle_turn;
        let mut admitted = false;
        b.cursor = 3;
        tick(&mut b, d, &c, true);
        for frame in 0..8000 {
            let text = b.message.join(" ");
            admitted |= text.contains(if asleep { "asleep" } else { "loafing" });
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            tick(&mut b, d, &c, frame % 2 == 0);
        }
        assert!(admitted && matches!(b.phase, BattlePhase::Menu));
        assert_eq!(b.enemy.moves[0].1, 40);
        assert_eq!(
            b.player_status,
            StatusCondition::Sleep(2),
            "RUN does not invoke the player's move gate"
        );
        assert_eq!(b.run_tries, 1);
        assert_eq!(b.battle_turn, turn + 1);
        if asleep {
            assert_eq!(b.enemy_status, StatusCondition::Sleep(1));
        } else {
            assert!(!b.enemy_truant);
        }
    }
}

#[test]
fn run_refusal_uses_the_native_paragraph_without_spending_a_turn() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for (ability, trainer, id) in [(false, false, 226), (true, false, 33), (false, true, 225)] {
        let mut b = battle(d);
        b.is_trainer = trainer;
        if ability {
            b.enemy.ability = Some("SHADOW_TAG".into());
        } else if !trainer {
            b.player_locked = true;
        }
        // First Menu frame runs HandleTurnActionSelectionState's opponent preselection once.
        tick(&mut b, d, &c, false);
        let rng = (b.rng.state(), b.rng.calls());
        let turn = b.battle_turn;
        b.cursor = 3;
        tick(&mut b, d, &c, true);
        for _ in 0..1000 {
            tick(&mut b, d, &c, false);
        }
        assert!(
            b.native_text_debug().is_some(),
            "RUN refusal uses the actual printer"
        );
        assert_eq!(b.native_text_debug().unwrap()["string_id"], id);
        assert!(
            !matches!(b.phase, BattlePhase::Menu),
            "the paragraph waits for confirmation"
        );
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        assert_eq!(
            (b.battle_turn, b.run_tries, b.enemy.moves[0].1),
            (turn, 0, 40)
        );
        for frame in 0..1000 {
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            tick(&mut b, d, &c, frame % 2 == 0);
        }
        assert!(matches!(b.phase, BattlePhase::Menu));
        assert_eq!(b.cursor, 3);
        assert_eq!(b.single_action_owner.completed(), 0);
    }
}

#[test]
fn fleeing_opponent_uses_plain_eos_and_exits_without_a_confirmation() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.roamer = true;
    b.enemy.ability = Some("LEVITATE".into());
    let pp = (b.player.moves.clone(), b.enemy.moves.clone());
    b.script = b.begin_live_turn(d, &c, "SPLASH", true);
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let mut native = false;
    for _ in 0..1200 {
        native |= b.native_text_debug().is_some_and(|v| v["string_id"] == 224);
        if b.outcome.is_some() {
            break;
        }
        tick(&mut b, d, &c, false);
    }
    assert!(native, "WildMonFled uses the original raw text");
    assert_eq!(b.outcome, Some(BattleOutcome::Fled));
    assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
}

#[test]
fn oak_run_warning_is_repeatable_and_does_not_spend_a_turn() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.is_trainer = true;
    b.configure_early_rival(3);
    // First Menu frame runs HandleTurnActionSelectionState's opponent preselection once.
    tick(&mut b, d, &c, false);
    let rng = (b.rng.state(), b.rng.calls());
    let turn = b.battle_turn;
    for _ in 0..2 {
        b.cursor = 3;
        tick(&mut b, d, &c, true);
        for _ in 0..1000 {
            tick(&mut b, d, &c, false);
        }
        assert_eq!(b.native_text_debug().unwrap()["string_id"], 227);
        let voice = b.oak_run_warning_debug().expect("OAK owns the controller");
        assert_eq!(voice["state"], 4);
        assert_eq!(voice["printer"]["waiting_new_ab"], true);
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        assert_eq!(
            (b.battle_turn, b.run_tries, b.enemy.moves[0].1),
            (turn, 0, 40)
        );
        for frame in 0..1000 {
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            tick(&mut b, d, &c, frame % 2 == 0);
        }
        assert!(matches!(b.phase, BattlePhase::Menu));
        assert!(b.oak_run_warning_debug().is_none());
        assert_eq!(b.cursor, 3);
        assert_eq!(b.single_action_owner.completed(), 0);
    }
}

#[test]
fn opponent_trapped_after_selection_finishes_run_then_the_remaining_action() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = battle(d);
    b.roamer = true;
    b.enemy.ability = Some("LEVITATE".into());
    b.script = b.begin_live_turn(d, &c, "SPLASH", true);
    assert!(matches!(b.script[0], Step::ExecuteSingleRun));
    // The AI froze RUN before a preceding effect established the trap.
    b.enemy_locked = true;
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let mut native = false;
    for _ in 0..1200 {
        native |= b.native_text_debug().is_some_and(|v| v["string_id"] == 357);
        if b.single_action_owner.completed() != 0 {
            break;
        }
        tick(&mut b, d, &c, false);
    }
    assert!(native);
    assert_eq!(
        b.single_action_owner.completed(),
        1,
        "plain EOS needs no A/B"
    );
    assert!(b.outcome.is_none());
    for frame in 0..4000 {
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, d, &c, frame % 2 == 0);
    }
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.moves[0].1, 39);
    assert_eq!(b.enemy.moves[0].1, 40);
    assert_eq!(b.single_action_owner.completed(), 2);
}
