//! Encounter entry then ordinary Game input; no window, audio device or save.
use super::*;

fn game() -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.text_speed = 2;
    g.battle_anim = false;
    let mut mon = Mon::new(&g.pokedex, "SNORLAX", 50, &["POUND"]);
    mon.ot_id = g.trainer_id;
    mon.personality = 10000;
    mon.shiny = false;
    g.party = vec![mon];
    g
}

fn play(g: &mut FireRedGame, tutorial: bool) -> bool {
    let mut lesson = false;
    let mut action = false;
    let wallet = g.money;
    let expected_prize = g.battle.as_ref().unwrap().prize();
    let mut saw_prize = false;
    let initial_pp = g.battle.as_ref().unwrap().player.moves[0].1;
    for frame in 0..32_000 {
        let Some(b) = &g.battle else {
            assert!(action, "battle did not execute an attack");
            if expected_prize != 0 && g.battle_outcome == crate::battle::BattleOutcome::Won.code() {
                assert!(saw_prize, "trainer win must run the original prize printer");
            }
            return lesson;
        };
        if b.native_text_debug().is_some_and(|text| text["string_id"] == 30) {
            assert_eq!(g.money, wallet.saturating_add(expected_prize).min(999_999));
            saw_prize = true;
        } else if !saw_prize {
            assert_eq!(g.money, wallet);
        }
        assert_eq!(b.has_first_battle_tutorial(), tutorial);
        lesson |= b.debug_oak_page().is_some();
        if !tutorial {
            assert!(
                b.debug_oak_page().is_none(),
                "ordinary encounter displayed Oak"
            );
        }
        action |= b.player.moves[0].1 < initial_pp;
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    panic!(
        "battle did not return: {}",
        g.battle.as_ref().unwrap().debug_phase()
    );
}

#[test]
fn game_oak_lesson_does_not_follow_the_lab_battle_into_other_encounters() {
    let mut g = game();
    let lab = "RIVAL_OAKS_LAB_SQUIRTLE";
    g.early_rival_battle = Some((lab.into(), 3));
    g.start_trainer_battle(lab);
    assert!(
        play(&mut g, true),
        "the lab's actual damage lesson must still run"
    );
    assert!(
        g.early_rival_battle.is_none(),
        "the finished encounter releases its script flags"
    );

    g.start_trainer_battle("BUG_CATCHER_RICK");
    assert!(g.battle.is_some());
    assert!(!play(&mut g, false));

    g.start_wild_battle("PIDGEY", 3);
    assert!(g.battle.is_some());
    assert!(!play(&mut g, false));
}

#[test]
fn game_route22_rival_does_not_enable_oaks_lab_lesson() {
    let mut g = game();
    let rival = "RIVAL_ROUTE22_EARLY_SQUIRTLE";
    g.early_rival_battle = Some((rival.into(), 0));
    g.start_trainer_battle(rival);
    assert!(g.battle.is_some());
    assert_eq!(g.battle.as_ref().unwrap().loss_multistring, 2);
    assert!(!play(&mut g, false));
}

#[test]
fn game_early_rival_wins_bank_the_original_prize_once() {
    // Cmd_getmoneyreward also runs for FIRST_BATTLE. The special field
    // callback must not discard the amount printed by the winning battle.
    for (trainer, flags, wallet, expected) in [
        ("RIVAL_OAKS_LAB_SQUIRTLE", 3, 3000, 3080),
        ("RIVAL_ROUTE22_EARLY_SQUIRTLE", 0, 3000, 3144),
        ("RIVAL_OAKS_LAB_SQUIRTLE", 3, 999_960, 999_999),
    ] {
        let mut g = game();
        g.money = wallet;
        g.early_rival_battle = Some((trainer.into(), flags));
        g.start_trainer_battle(trainer);
        play(&mut g, flags & 2 != 0);
        assert_eq!(g.battle_outcome, crate::battle::BattleOutcome::Won.code());
        assert_eq!(g.money, expected, "{trainer}: the victory prize reaches the wallet");
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        assert!(g.early_rival_battle.is_none());
        for _ in 0..120 {
            g.update(&InputState::new());
        }
        assert_eq!(g.money, expected, "returning field callbacks cannot pay twice");
    }
}

#[test]
fn game_oak_lesson_admission_reads_the_original_rival_scripts_for_every_starter() {
    // Enter the real script immediately after the rival's approach. Do not
    // install the tutorial flags directly: this also exercises token decoding
    // and the trainer identity passed from the script to the battle owner.
    for (root, entry_prefix, trainer_prefix, tutorial) in [
        (
            "PalletTown_ProfessorOaksLab_EventScript_RivalBattleTriggerLeft",
            "PalletTown_ProfessorOaksLab_EventScript_RivalBattle",
            "RIVAL_OAKS_LAB_",
            true,
        ),
        (
            "Route22_EventScript_EarlyRivalTriggerBottom",
            "Route22_EventScript_EarlyRival",
            "RIVAL_ROUTE22_EARLY_",
            false,
        ),
    ] {
        for starter in ["Bulbasaur", "Charmander", "Squirtle"] {
            let mut g = game();
            let entry = format!("{entry_prefix}{starter}");
            assert!(g.start_native_script_at(root, &entry, None), "{entry}");
            for _ in 0..300 {
                if g.battle.is_some() {
                    break;
                }
                g.update(&InputState::new());
            }
            assert!(
                g.native_script.error.is_none(),
                "{entry}: {:?}",
                g.native_script.error
            );
            let b = g
                .battle
                .as_ref()
                .expect("the original script starts a battle");
            let trainer = format!("{trainer_prefix}{}", starter.to_ascii_uppercase());
            assert_eq!(b.trainer_id.as_deref(), Some(trainer.as_str()), "{entry}");
            assert_eq!(b.has_first_battle_tutorial(), tutorial, "{entry}");
            assert_eq!(b.trainer_opening_debug().is_some(), !tutorial, "{entry}");
        }
    }
}

fn pulse(g: &mut FireRedGame, button: GbButton) {
    g.update(&InputState::new());
    let mut input = InputState::new();
    input.press(button);
    g.update(&input);
    g.update(&InputState::new());
}

#[test]
fn game_run_warning_is_oak_only_in_the_lab_and_repeats_without_a_turn() {
    for tutorial in [false, true] {
        let mut g = game();
        let trainer = if tutorial {
            "RIVAL_OAKS_LAB_SQUIRTLE"
        } else {
            "BUG_CATCHER_RICK"
        };
        if tutorial {
            g.early_rival_battle = Some((trainer.into(), 3));
        }
        g.start_trainer_battle(trainer);
        for frame in 0..4000 {
            if g.battle.as_ref().unwrap().debug_phase_is_menu() {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        assert!(g.battle.as_ref().unwrap().debug_phase_is_menu());
        let before = {
            let b = g.battle.as_ref().unwrap();
            (
                b.player.hp,
                b.enemy.hp,
                b.player.moves.clone(),
                b.enemy.moves.clone(),
            )
        };
        pulse(&mut g, GbButton::Right);
        pulse(&mut g, GbButton::Down);
        for repeat in 0..2 {
            pulse(&mut g, GbButton::A);
            for _ in 0..1000 {
                g.update(&InputState::new());
            }
            let b = g.battle.as_ref().unwrap();
            assert!(!b.debug_phase_is_menu());
            assert_eq!(
                b.native_text_debug().unwrap()["string_id"],
                if tutorial { 227 } else { 225 }
            );
            let voice = b.oak_run_warning_debug();
            assert_eq!(voice.is_some(), tutorial);
            if let Some(voice) = voice {
                assert_eq!(voice["printer"]["waiting_new_ab"], true);
            }

            let rng = (g.rng.state(), g.rng.calls());
            let state = b.oak_run_warning_debug();
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            g.draw(&mut fb);
            let pixels = fb.data.clone();
            g.draw(&mut fb);
            assert!(fb.data == pixels, "draw does not advance the native window");
            assert_eq!((g.rng.state(), g.rng.calls()), rng);
            assert_eq!(g.battle.as_ref().unwrap().oak_run_warning_debug(), state);
            if repeat == 0 {
                if let Ok(dir) = std::env::var("FIRERED_RUN_CAPTURE") {
                    fb.save_png(&std::path::Path::new(&dir).join(if tutorial {
                        "oak.png"
                    } else {
                        "trainer.png"
                    }))
                    .unwrap();
                }
            }
            pulse(&mut g, GbButton::B);
            for _ in 0..1000 {
                if g.battle.as_ref().unwrap().debug_phase_is_menu() {
                    break;
                }
                g.update(&InputState::new());
            }
            let b = g.battle.as_ref().unwrap();
            assert!(
                b.debug_phase_is_menu(),
                "warning must return after the fade"
            );
            assert!(b.oak_run_warning_debug().is_none());
            assert_eq!(
                (
                    b.player.hp,
                    b.enemy.hp,
                    b.player.moves.clone(),
                    b.enemy.moves.clone()
                ),
                before
            );
        }
    }
}
