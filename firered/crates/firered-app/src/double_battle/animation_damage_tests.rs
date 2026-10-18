//! The movie receives the original signed damage packet, before datahpupdate.
//! Original 037335f: Cmd_adjustnormaldamage -> Cmd_attackanimation ->
//! BtlController_EmitMoveAnimation bytes 6..9 -> AnimTask_IsHealingMove.
//! Present now reaches this query through its complete native prefix/chooser.
//! These retain the packet assertions alongside the dedicated script tests.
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
    assert_eq!(anim.script_label(), "Move_PRESENT");
    assert_eq!(
        anim.debug_script_pc(),
        0,
        "poison before the actual first script command; Launch CB2 may already have run"
    );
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

// Compare the real live draw path at the original C callback's offset
// against the same frozen scene with only that offset neutralized. No tick,
// damage, printer or VM state is advanced by this rendering control.
fn assert_live_healthbox_draw(b: &mut DoubleBattle, id: usize, dy: i16) {
    let render = |b: &DoubleBattle| {
        let mut f = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        b.draw(&mut f);
        f
    };
    let actual = render(b);
    let old = b.test_set_present_healthbox_y(0);
    assert_eq!(old, dy);
    let neutral = render(b);
    b.test_set_present_healthbox_y(old);
    let (ox, oy) = firered_data::battle_bg::healthbox_origin(
        firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[id],
    );
    let (dx, offset) = crate::studio_ui::hud_offset(crate::studio_ui::HUD_DOUBLES[id]);
    let ox = ox + dx + b.box_slide_dx(id, id & 1 != 0);
    let oy = oy + offset;
    let mut changed = 0;
    for y in 0..160 {
        for x in 0..240 {
            if actual.get_pixel(x, y) != neutral.get_pixel(x, y) {
                changed += 1;
                assert!(
                    (ox..ox + firered_data::battle_bg::HEALTHBOX_W as i32).contains(&(x as i32))
                );
                assert!(
                    (oy + i32::from(dy).min(0)
                        ..oy + firered_data::battle_bg::HEALTHBOX_DOUBLES_H as i32
                            + i32::from(dy).max(0))
                        .contains(&(y as i32)),
                    "only the selected healthbox moves"
                );
            }
        }
    }
    assert!(
        changed > 0,
        "the original callback's nonzero y2 must reach actual live framebuffer pixels"
    );
}

#[test]
fn controller_selected_present_damage_reaches_the_original_vm_damage_branch() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for live in [true, false] {
        let mut b = board(&dex, &chart);
        b.live_action_callbacks = live;
        choose_present(&mut b, &dex, &chart);
        if live {
            b.rng = EncounterRng::from_native_state(53);
            assert_eq!(
                b.player[0].mon.moves[0].1, 15,
                "native PP waits for used-text controller"
            );
            for _ in 0..2000 {
                if b.native_present_animation().is_some_and(|(_, a)| {
                    a.script_label() == "Move_PRESENT"
                        && a.debug_script_pc() == 0
                        && a.move_damage > 0
                }) {
                    break;
                }
                assert_eq!(b.enemy[0].mon.hp, 4000);
                let input = InputState::new();
                b.update_ui(&dex, &chart, &input);
                b.native_present_text_printer(&input, false);
            }
            assert_eq!(b.player[0].mon.moves[0].1, 14);
            let raw = b.native_present_animation().unwrap().1.move_damage;
            assert!(raw > 0 && raw < 4000);
            poison_native_query_return(b.test_native_present_animation_mut().unwrap());
            let mut counts = (0, 0);
            let mut healthbox = Vec::new();
            for _ in 0..2000 {
                if let Some((_, anim)) = b.native_present_animation() {
                    counts = branch_counts(anim);
                }
                let p = b.double_present_projection().unwrap();
                if let Some(effect) = p["healthbox_effect"].as_array() {
                    let step = effect[1].as_u64().unwrap();
                    let y = p["healthbox_offset"].as_i64().unwrap();
                    assert_eq!(
                        i64::from(b.present_healthbox_offset(1)),
                        y,
                        "actual target renderer consumes this callback offset"
                    );
                    if !healthbox.iter().any(|(n, _)| *n == step) {
                        if step <= 2 {
                            assert_live_healthbox_draw(&mut b, 1, y as i16);
                        }
                        healthbox.push((step, y));
                    }
                }
                if p["pc"] == "HealthBar" {
                    assert!(p["healthbox_effect"].is_null());
                    assert_eq!(b.present_healthbox_offset(1), 0);
                    healthbox.push((21, 0));
                    break;
                }
                assert_eq!(b.enemy[0].mon.hp, 4000, "data waits for the movie");
                let input = InputState::new();
                b.update_ui(&dex, &chart, &input);
                b.native_present_text_printer(&input, false);
            }
            assert_eq!(counts, (5, 0));
            let original: Vec<(u64, i64)> = include_str!(
                "../../../../assets/recreation-battle-pp/present-hit-controller-native/trace.jsonl"
            )
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|row| row["actor"] == 1 && row["frame"] != 0)
            .map(|row| (row["frame"].as_u64().unwrap(), row["y2"].as_i64().unwrap()))
            .collect();
            assert_eq!(original.len(), 21);
            assert_eq!(
                healthbox, original,
                "real action -> original sprite CB2 -> target healthbox draw offset"
            );
            assert_eq!(b.enemy[0].mon.hp, 4000);
            assert_eq!(b.player_party[0].hp, 4000);
            assert_eq!(b.player[1].mon.moves[0].1, 40, "later action waits");
        } else {
            assert_eq!(b.player[0].mon.moves[0].1, 14);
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
