//! Concealed-ghost cancellation is case 11 of AtkCanceller, not a replacement
//! for HandleAction_UseMove or for the remaining action/end-turn scripts.
use super::*;

fn board(player: bool, name: &str) -> Battle {
    let dex = Pokedex::shared();
    let mut b = Battle::new(
        dex,
        vec![Mon::new(dex, "SNORLAX", 30, &[name])],
        "MAROWAK",
        30,
        5,
    );
    b.ghost_battle = true;
    b.ghost_concealed = true;
    b.enemy.nickname = "GHOST".into();
    for mon in [&mut b.player, &mut b.enemy] {
        mon.ability = None;
        mon.held_item = None;
        mon.moves = vec![(name.into(), 10)];
        mon.hp = 160;
        mon.max_hp = 160;
    }
    b.party[0] = b.player.clone();
    b.obedience.exempt = true;
    b.anim_on = false;
    b.rng = EncounterRng::from_native_state(if player { 41 } else { 42 });
    b
}

fn status(b: &Battle, player: bool) -> StatusCondition {
    if player {
        b.player_status
    } else {
        b.enemy_status
    }
}

fn set_status(b: &mut Battle, player: bool, value: StatusCondition) {
    if player {
        b.player_status = value;
    } else {
        b.enemy_status = value;
    }
}

fn strike(b: &mut Battle, player: bool, name: &str) -> Vec<Step> {
    let pp = (b.player.moves.clone(), b.enemy.moves.clone());
    let mut steps = Vec::new();
    strike_inner(
        b,
        Pokedex::shared(),
        &TypeChart::load(),
        &mut steps,
        player,
        name.into(),
        false,
    );
    assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
    assert!(!steps
        .iter()
        .any(|s| matches!(s, Step::Attack { .. } | Step::CallerAnimation { .. })));
    steps
}

fn ghost_page(steps: &[Step]) -> bool {
    steps
        .iter()
        .any(|s| matches!(s, Step::ShowText(t) if t.contains("scared") || t.contains("Get out")))
}

// IDs describe the original C's script pointers in the fixture; they are
// deliberately independent of the app's Step enum or presentation timing.
fn script_sequence(steps: &[Step]) -> u32 {
    steps
        .iter()
        .filter_map(|step| {
            let text = match step {
                Step::ShowText(text) => text.clone(),
                Step::ShowTextPage(a, b) => format!("{a} {b}"),
                Step::Immobile { reason, .. } => reason.to_string(),
                _ => return None,
            };
            [
                ("woke up", 1),
                ("fast asleep", 2),
                ("frozen solid", 3),
                ("defrosted", 4),
                ("loafing", 5),
                ("recharging", 6),
                ("flinched", 7),
                ("disabled", 8),
                ("taunted", 9),
                ("imprisoned", 10),
                ("is confused", 11),
                ("snapped out", 12),
                ("paralyzed", 13),
                ("scared", 14),
                ("Get out", 15),
            ]
            .into_iter()
            .find_map(|(word, id)| text.contains(word).then_some(id))
        })
        .fold(0, |sequence, id| sequence * 32 + id)
}

#[test]
fn original_c_canceller_order_status_and_rng_match_both_sides() {
    let mut checked = 0;
    for line in include_str!("../../../tests/fixtures/ghost_canceller/expected.txt").lines() {
        let row: Vec<u32> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let player = row[0] == 0;
        let profile = row[1];
        let name = match profile {
            4 => "SNORE",
            5 => "SLEEP_TALK",
            7 => "FLAME_WHEEL",
            12 => "GROWL",
            _ => "TACKLE",
        };
        let mut b = board(player, name);
        let primary = match profile {
            1 | 4 | 5 | 20 | 21 => StatusCondition::Sleep(2),
            2 => StatusCondition::Sleep(1),
            3 => StatusCondition::Sleep(3),
            6 | 7 | 19 => StatusCondition::Freeze,
            16 | 17 => StatusCondition::Paralysis,
            _ => StatusCondition::None,
        };
        set_status(&mut b, player, primary);
        let mon = if player { &mut b.player } else { &mut b.enemy };
        mon.ability = match profile {
            3 | 21 => Some("EARLY_BIRD".into()),
            8 => Some("TRUANT".into()),
            _ => None,
        };
        if player {
            b.player_truant = profile == 8;
            b.player_recharging = profile == 9;
            b.player_flinched = profile == 10;
            b.player_disabled = (profile == 11).then(|| (name.into(), 4));
            b.player_taunted = u8::from(profile == 12);
            b.enemy_imprison = profile == 13;
            b.player_confusion = match profile {
                14 | 17 | 19 => 2,
                15 => 1,
                _ => 0,
            };
            b.player_love = u8::from(matches!(profile, 18 | 19));
        } else {
            b.enemy_truant = profile == 8;
            b.enemy_recharging = profile == 9;
            b.enemy_flinched = profile == 10;
            b.enemy_disabled = (profile == 11).then(|| (name.into(), 4));
            b.enemy_taunted = u8::from(profile == 12);
            b.player_imprison = profile == 13;
            b.enemy_confusion = match profile {
                14 | 17 | 19 => 2,
                15 => 1,
                _ => 0,
            };
            b.enemy_love = u8::from(matches!(profile, 18 | 19));
        }
        if profile == 20 {
            // Uproar is on the other battler: don't replace this selected move.
            if player {
                b.enemy_uproar = 2;
            } else {
                b.player_uproar = 2;
            }
        }
        b.rng = EncounterRng::from_native_state(row[2]);
        let steps = strike(&mut b, player, name);
        assert_eq!(script_sequence(&steps), row[3], "script order: {line}");
        let expected_status = match row[4] {
            0 => StatusCondition::None,
            1..=7 => StatusCondition::Sleep(row[4] as u8),
            32 => StatusCondition::Freeze,
            64 => StatusCondition::Paralysis,
            n => panic!("unadmitted fixture primary status {n}"),
        };
        assert_eq!(status(&b, player), expected_status, "primary: {line}");
        assert_eq!(
            u32::from(if player {
                b.player_confusion
            } else {
                b.enemy_confusion
            }),
            row[5],
            "confusion: {line}"
        );
        let self_hit = steps.iter().any(|s| matches!(s, Step::SelfHit { .. }));
        assert_eq!(self_hit, row[8] != 0, "self hit: {line}");
        // The fixture ends before the confusion-damage script. The actual
        // script also runs adjustnormaldamage2's damage roll (no Focus Band).
        let mut expected_rng = EncounterRng::from_native_state(row[6]);
        if self_hit {
            expected_rng.next(16);
        }
        assert_eq!(b.rng.state(), expected_rng.state(), "RNG: {line}");
        assert_eq!(
            b.rng.calls(),
            row[7] as u64 + u64::from(self_hit),
            "draws: {line}"
        );
        if ghost_page(&steps) {
            assert!(
                !(if player {
                    b.player_couldnt_move
                } else {
                    b.enemy_couldnt_move
                }),
                "the ghost gate does not mark UNABLE_TO_USE_MOVE: {line}"
            );
        }
        checked += 1;
    }
    assert_eq!(checked, 1408);
}

#[test]
fn sleep_counts_down_before_the_ghost_gate_and_waking_resumes_the_same_action() {
    for player in [true, false] {
        for (turns, name, expected_ghost) in [
            (2, "TACKLE", false),
            (1, "TACKLE", true),
            (2, "SNORE", true),
            (2, "SLEEP_TALK", true),
        ] {
            let mut b = board(player, name);
            set_status(&mut b, player, StatusCondition::Sleep(turns));
            let steps = strike(&mut b, player, name);
            assert_eq!(
                status(&b, player),
                if turns == 1 {
                    StatusCondition::None
                } else {
                    StatusCondition::Sleep(1)
                }
            );
            assert_eq!(
                ghost_page(&steps),
                expected_ghost,
                "{player}/{turns}/{name}"
            );
            assert_eq!((b.player.hp, b.enemy.hp), (160, 160));
            assert_eq!(b.rng.calls(), 0);
        }
    }
}

#[test]
fn ghost_item_response_runs_the_enemy_action_and_real_endturn() {
    for terminal in [
        action_finished::Terminal::End,
        action_finished::Terminal::FinishAction,
    ] {
        let mut b = board(false, "TACKLE");
        b.player_status = StatusCondition::Poison;
        b.enemy_status = StatusCondition::Sleep(2);
        b.player.status = Some(b.player_status);
        b.party[0].status = Some(b.player_status);
        let pp = (b.player.moves.clone(), b.enemy.moves.clone());
        let turn = b.battle_turn;
        let steps = b.live_enemy_free_hit(Pokedex::shared(), terminal);
        b.play_steps(steps);
        let mut asleep = false;
        let mut out = false;
        for frame in 0..6000 {
            asleep |= b.message.iter().any(|s| s.contains("asleep"));
            out |= b.message.iter().any(|s| s.contains("Get out"));
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            b.update(Pokedex::shared(), &TypeChart::load(), &input);
        }
        assert!(matches!(b.phase, BattlePhase::Menu));
        assert!(
            asleep && !out,
            "the actual opponent action must check sleep"
        );
        assert_eq!(b.enemy_status, StatusCondition::Sleep(1));
        assert_eq!(
            (b.player.hp, b.enemy.hp),
            (140, 160),
            "poison still runs after item use"
        );
        assert_eq!(b.battle_turn, turn + 1);
        assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
        assert!(!b.single_action_active());
    }
}
