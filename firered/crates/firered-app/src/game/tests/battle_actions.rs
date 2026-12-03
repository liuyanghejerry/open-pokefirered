fn capture_after_retained_actions(
    g: &mut FireRedGame,
    unused: crate::battle::turn_actions::Action,
    safari: bool,
) {
    let retained = g.battle_actions.snapshot();
    assert_eq!(retained.0[2], unused as u8);
    g.text_speed = 2;
    g.battle_anim = false;
    if safari {
        g.safari_active = true;
        g.safari_steps = 20;
        g.bag.add("SAFARI_BALL", 5);
    } else {
        g.bag.add("MASTER_BALL", 1);
    }
    g.start_wild_battle("RATTATA", 2);
    assert_eq!(g.battle.as_ref().unwrap().turn_actions.snapshot(), retained);
    if safari {
        let battle = g.battle.as_mut().unwrap();
        battle.enemy.hp = 1;
        battle.enemy.max_hp = 1000;
        battle.debug_set_safari_catch_factor(20);
        wait_for_safari_test_command(g);
        capture060_key(g, GbButton::A);
    } else {
        march_to_menu(g);
        battle_bag_use(g, "MASTER_BALL");
    }
    caught_naming_wait_for_choice(g);
    capture060_key(g, GbButton::B);
    g.update(&InputState::new()); // trygivecaughtmonnick case 4
    g.update(&InputState::new()); // givecaughtmon
    assert!(g.battle.as_ref().unwrap().caught_was_delivered());
    assert_eq!(g.battle.as_ref().unwrap().outcome, None);
    g.update(&InputState::new()); // setbyte CAUGHT
    for _ in 0..2 {
        g.update(&InputState::new()); // ActionFinished for each selected slot
        assert!(g.battle_exit_fade.is_none());
    }
    let state = g.battle.as_ref().unwrap().debug_substitute_state();
    assert_eq!(state["action_finished"]["completed"], 2);
    assert_eq!(
        g.battle.as_ref().unwrap().turn_actions.snapshot().0[2],
        unused as u8
    );
    g.update(&InputState::new()); // HandleEndTurn_FinishBattle reads slot 2
    let skips_command = matches!(
        unused,
        crate::battle::turn_actions::Action::TryFinish
            | crate::battle::turn_actions::Action::Finished
    );
    assert_eq!(
        g.battle_exit_fade.is_some(),
        skips_command,
        "original FinishBattle only skips finishturn for actions 11/12, not old-man action 9"
    );
    if !skips_command {
        g.update(&InputState::new());
        assert!(g.battle_exit_fade.is_some());
    }
    caught_naming_wait(g, |g| g.battle.is_none());
    assert_eq!(g.battle_actions.snapshot().0[2], unused as u8);
    assert_eq!(g.battle_outcome, 7);
    assert_eq!(g.vars.get("VAR_RESULT"), 7);
    assert_eq!(g.party.last().unwrap().species, "RATTATA");
    if safari {
        assert!(g.safari_active);
        assert_eq!(g.safari_steps, 20);
        assert_eq!(g.bag.count("SAFARI_BALL"), 4);
    }
}

#[test]
fn battle_actions_capture_ending_reads_retained_slot_instead_of_assuming_zero() {
    use crate::battle::turn_actions::Action;
    // Declared power-on/RAM preconditions, then real encounter admission,
    // Bag, capture, naming NO, outcome callbacks and field return.
    for unused in [
        Action::Move,
        Action::Item,
        Action::Switch,
        Action::Run,
        Action::Watch,
        Action::Ball,
        Action::Bait,
        Action::Rock,
        Action::SafariRun,
        Action::OldMan,
        Action::Script,
        Action::TryFinish,
        Action::Finished,
        Action::NothingFainted,
    ] {
        for safari in [false, true] {
            let mut g = if safari {
                game_on("SafariZone_Center", 26, 31)
            } else {
                game_on("Route1", 10, 6)
            };
            g.battle_actions.select([
                (1, Action::Move),
                (0, Action::Switch),
                (3, unused),
                (2, Action::Item),
            ]);
            capture_after_retained_actions(&mut g, unused, safari);
        }
    }
}

#[test]
fn battle_actions_actual_double_replacement_survives_whiteout_and_next_capture() {
    use crate::double_battle::{DPhase, DoubleBattle, Side};
    let mut g = game_on("Route1", 10, 6);
    g.text_speed = 2;
    g.battle_anim = false;
    let make = |species: &str, name: &str, speed: u16| {
        let mut mon = Mon::new(&g.pokedex, species, 50, &[name]);
        mon.speed = speed;
        mon.ability = None;
        mon.held_item = None;
        mon.ot_id = g.trainer_id;
        mon
    };
    let mut party = vec![make("CHARIZARD", "ROAR", 10), make("MEWTWO", "SPLASH", 200)];
    let foes = vec![
        make("PORYGON", "SPLASH", 150),
        make("PORYGON", "SPLASH", 100),
        make("PORYGON", "SPLASH", 50),
    ];
    for mon in &mut party {
        mon.hp = 1;
        mon.status = Some(firered_data::StatusCondition::Poison);
    }
    g.party = party;
    let mut db = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "ACTION_MEMORY",
        "TRAINER",
        0,
        foes,
        &mut g.rng,
    );
    db.grants_exp = false;
    db.obedience.exempt = true;
    g.double_battle = Some(Box::new(db));
    for _ in 0..8000 {
        if matches!(
            g.double_battle.as_ref().unwrap().phase,
            DPhase::Choose { .. }
        ) {
            break;
        }
        mash_frame(&mut g, GbButton::A);
    }
    let db = g.double_battle.as_mut().unwrap();
    assert!(matches!(db.phase, DPhase::Choose { .. }));
    // Normal controller selections; no raw action slot, cancellation flag,
    // faint, outcome or pending script is injected into the running battle.
    db.choose_action_at(&g.pokedex, &g.chart, 0, "ROAR", Side::Enemy, 1);
    db.choose_action_at(&g.pokedex, &g.chart, 1, "SPLASH", Side::Player, 1);
    let mut dragged_in = false;
    let mut last = None;
    for _ in 0..24000 {
        let Some(db) = &g.double_battle else {
            break;
        };
        let snapshot = db.turn_actions.snapshot();
        dragged_in |= snapshot.0[2] == 12;
        last = Some(snapshot);
        mash_frame(&mut g, GbButton::A);
    }
    assert!(
        g.double_battle.is_none(),
        "actual double battle must finish"
    );
    assert!(
        dragged_in,
        "Roar must finish switchineffects for the third ordered battler"
    );
    let last = last.unwrap();
    assert_eq!(last.1[2], 3);
    assert_eq!(last.0[2], 12);
    assert_eq!(
        g.battle_actions.snapshot(),
        last,
        "whiteout does not reset these EWRAM arrays"
    );
    // Finish the real whiteout's field loading before admitting another fight.
    for _ in 0..8000 {
        whiteout_recovery_input(&mut g);
        if g.whiteouts > 0
            && g.whiteout_blackout.is_none()
            && g.whiteout_recovery_fade.is_none()
            && g.whiteout_text.is_none()
            && g.script_run.is_none()
            && g.dialogue.is_none()
        {
            break;
        }
    }
    assert_eq!(g.whiteouts, 1);
    assert!(
        g.whiteout_blackout.is_none()
            && g.whiteout_recovery_fade.is_none()
            && g.whiteout_text.is_none()
    );
    assert!(g.party.iter().all(|mon| mon.hp > 0));
    capture_after_retained_actions(&mut g, crate::battle::turn_actions::Action::Finished, false);
}
