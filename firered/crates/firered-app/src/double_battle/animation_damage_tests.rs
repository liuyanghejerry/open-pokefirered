//! The movie receives the original signed damage packet, before datahpupdate.
//! Original 037335f: Cmd_adjustnormaldamage -> Cmd_attackanimation ->
//! BtlController_EmitMoveAnimation bytes 6..9 -> AnimTask_IsHealingMove.
//! This does not certify Double Present's still-missing chooser/healing script.
use super::*;

fn board(dex: &Pokedex, chart: &TypeChart) -> DoubleBattle {
    let mon = |species, moves: &[&str], speed| {
        let mut mon = Mon::new(dex, species, 40, moves);
        mon.hp = 4000;
        mon.max_hp = 4000;
        mon.speed = speed;
        mon.ability = None;
        mon.held_item = None;
        mon.traded = false;
        mon
    };
    let mut b = DoubleBattle::new_trainer(
        dex,
        &[
            mon("DELIBIRD", &["PRESENT"], 400),
            mon("SQUIRTLE", &["SPLASH"], 300),
        ],
        "TEST",
        "TEST",
        0,
        vec![
            mon("RATTATA", &["SPLASH"], 200),
            mon("MEOWTH", &["SPLASH"], 100),
        ],
        41,
    );
    settle_intro(&mut b, dex, chart);
    b.player[0].stages.accuracy = 6;
    b
}

fn key(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart, key: GbButton) {
    let mut input = InputState::new();
    input.begin_frame();
    input.press(key);
    assert!(b.update_ui(dex, chart, &input));
}

fn choose_present(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
    assert_eq!(b.phase, DPhase::Choose { slot: 0 });
    key(b, dex, chart, GbButton::A); // FIGHT
    key(b, dex, chart, GbButton::A); // physical Present cell
    assert!(b.picking_target);
    for _ in 0..4 {
        if b.target_pick() == (Side::Enemy, 0) {
            break;
        }
        key(b, dex, chart, GbButton::Right);
    }
    assert_eq!(b.target_pick(), (Side::Enemy, 0));
    key(b, dex, chart, GbButton::A);
    assert_eq!(b.phase, DPhase::Choose { slot: 1 });
    key(b, dex, chart, GbButton::A); // partner FIGHT
    key(b, dex, chart, GbButton::A); // SPLASH, no target cursor
    assert_eq!(b.phase, DPhase::Resolve);
}

fn poison_native_query_return(anim: &mut crate::move_anim::MoveAnim<'_>) {
    assert_eq!(anim.frame, 0, "poison only before the actual movie starts");
    let script = firered_data::move_anims::MoveAnimsDb::shared()
        .script_for("PRESENT")
        .unwrap();
    assert_eq!(
        script
            .iter()
            .filter(|cmd| cmd.op() == "createvisualtask"
                && cmd.args()[0].sym() == Some("AnimTask_IsHealingMove"))
            .count(),
        1,
        "the actual native stream must execute its self-destroying query"
    );
    assert!(script
        .iter()
        .any(|cmd| cmd.op() == "jumpretfalse" && cmd.args()[0].sym() == Some("PresentDamage")));
    assert!(script
        .iter()
        .any(|cmd| cmd.op() == "jumprettrue" && cmd.args()[0].sym() == Some("PresentHeal")));
    // This query destroys itself in init, so it never enters spawn_log.
    // Poison its return in the *actual action's* unstarted movie instead:
    // if the VM skips the query, both damage and zero select the wrong tail.
    let mut args = [0; 8];
    args[7] = i32::from(anim.move_damage > 0);
    anim.set_table_arguments(&args);
}

fn branch_counts(anim: &crate::move_anim::MoveAnim<'_>) -> (usize, usize) {
    let count = |name| anim.spawn_log.iter().filter(|row| row.name == name).count();
    (
        count("gExplosionSpriteTemplate"),
        count("gPresentHealParticleSpriteTemplate") + count("gHealingBlueStarSpriteTemplate"),
    )
}

#[test]
fn controller_selected_present_damage_reaches_the_original_vm_damage_branch() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for live in [true, false] {
        let mut b = board(&dex, &chart);
        b.live_action_callbacks = live;
        choose_present(&mut b, &dex, &chart);
        assert_eq!(b.player[0].mon.moves[0].1, 14);
        if live {
            for _ in 0..1000 {
                let page = b.live_strike.as_ref().expect("actual Present action");
                if page.phase == DoubleStrikePhase::Animation {
                    break;
                }
                assert_eq!(b.enemy[0].mon.hp, 4000);
                b.update_ui(&dex, &chart, &InputState::new());
            }
            let page = b.live_strike.as_ref().unwrap();
            assert_eq!(page.phase, DoubleStrikePhase::Animation);
            let hit = page.prepared.as_ref().unwrap();
            assert!(hit.dmg > 0 && hit.dmg < 4000);
            assert_eq!(page.anim.as_ref().unwrap().move_damage, hit.dmg as i32);
            poison_native_query_return(b.live_strike.as_mut().unwrap().anim.as_mut().unwrap());
            for _ in 0..1000 {
                if b.live_strike.as_ref().unwrap().phase == DoubleStrikePhase::AnimationController {
                    break;
                }
                assert_eq!(b.enemy[0].mon.hp, 4000, "data waits for the movie");
                b.update_ui(&dex, &chart, &InputState::new());
            }
            let page = b.live_strike.as_ref().unwrap();
            assert_eq!(page.phase, DoubleStrikePhase::AnimationController);
            assert_eq!(branch_counts(page.anim.as_ref().unwrap()), (5, 0));
            assert_eq!(b.enemy[0].mon.hp, 4000);
            assert_eq!(b.player_party[0].hp, 4000);
            assert_eq!(b.player[1].mon.moves[0].1, 40, "later action waits");
        } else {
            let queued = b.animation_queue.front().expect("actual queued movie");
            assert_eq!(queued.positions, [0, 1]);
            assert_eq!(queued.anim.script_label(), "Move_PRESENT");
            let actual_loss = 4000 - b.enemy[0].mon.hp;
            assert!(actual_loss > 0 && actual_loss < 4000);
            assert_eq!(queued.anim.move_damage, i32::from(actual_loss));
            poison_native_query_return(&mut b.animation_queue.front_mut().unwrap().anim);
            let mut counts = (0, 0);
            for _ in 0..1000 {
                if let Some(active) = &b.active_animation {
                    counts = branch_counts(&active.anim);
                }
                if !b.tick_move_animation() {
                    break;
                }
            }
            assert_eq!(counts, (5, 0));
        }
    }
}

#[test]
fn actual_strike_packets_keep_overkill_substitute_and_native_survival_zero() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    // Seismic Toss's original fixed value is the level (40), not HP lost.
    // The specified seed makes its second draw 13608: Focus Band succeeds.
    // These are declared action-boundary test states, not natural field QA.
    for actor in 0..4 {
        for (name, hp, sub, endure, band, expected) in [
            ("SEISMIC_TOSS", 5, 0, false, false, 40),
            ("SEISMIC_TOSS", 5, 7, true, false, 40),
            ("SEISMIC_TOSS", 5, 0, true, false, 4),
            ("SEISMIC_TOSS", 1, 0, true, false, 0),
            ("SEISMIC_TOSS", 5, 0, false, true, 4),
            ("FALSE_SWIPE", 1, 0, false, false, 0),
            ("PRESENT", 1, 0, true, false, 0),
        ] {
            let mut b = board(&dex, &chart);
            b.live_action_callbacks = false;
            let (side, slot) = battler_at(actor);
            let target_side = side.other();
            {
                let user = b.battler_mut(side, slot);
                user.mon.moves = vec![(name.into(), 20)];
                user.stages.accuracy = 6;
            }
            {
                let target = b.battler_mut(target_side, 0);
                target.mon.hp = hp;
                target.sub_hp = sub;
                target.endured = endure;
                target.mon.held_item = band.then(|| "FOCUS_BAND".into());
            }
            b.messages.clear();
            b.animation_queue.clear();
            b.rng = EncounterRng::from_native_state(53);
            let action = Action {
                side,
                slot,
                move_name: name.into(),
                target_side,
                target: 0,
                is_switch: false,
                is_item: false,
                item: None,
            };
            b.execute_action(&dex, &chart, &action);
            assert_eq!(b.animation_queue.len(), 1, "{name}, actor {actor}");
            let movie = &mut b.animation_queue.front_mut().unwrap().anim;
            assert_eq!(movie.move_damage, expected, "{name}, actor {actor}");
            if name == "PRESENT" {
                poison_native_query_return(movie);
                for _ in 0..1000 {
                    if movie.is_done() {
                        break;
                    }
                    movie.tick();
                }
                assert!(movie.is_done());
                assert_eq!(
                    branch_counts(movie),
                    (0, 13),
                    "zero is native healing-query true"
                );
            }
            let target = b.battler(target_side, 0);
            assert_eq!(
                target.mon.hp,
                if sub > 0 {
                    hp
                } else if expected == 40 {
                    0
                } else {
                    1
                }
            );
            if sub > 0 {
                assert_eq!(target.sub_hp, 0);
            }
        }
    }
}
