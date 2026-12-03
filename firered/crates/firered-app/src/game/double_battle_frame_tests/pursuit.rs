//! Only encounter preconditions are installed; every action uses normal input.
use super::*;

fn fixture(id: usize, animate: bool, lethal: bool) -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = animate;
    let make = |name: &str, moves: &[&str]| {
        let mut m = Mon::new(&g.pokedex, name, 80, moves);
        m.ability = Some("NONE".into());
        m
    };
    let mut defending = vec![make("UMBREON", &["SPLASH"]), make("UMBREON", &["SPLASH"])];
    defending[id / 2] = make("STARMIE", &["SPLASH"]);
    defending[id / 2].hp = if lethal { 1 } else { 500 };
    defending[id / 2].max_hp = 500;
    defending[id / 2].ability = Some("NATURAL_CURE".into());
    defending[id / 2].status = Some(StatusCondition::Poison);
    defending.push(make("GROUDON", &["SPLASH"]));
    let attacking = (0..2)
        .map(|i| {
            let mut m = make("UMBREON", &["PURSUIT", "PURSUIT"]);
            m.sp_atk = 70;
            m.speed = if i == 0 { 200 } else { 30 };
            m.moves[0].1 = 11;
            m.moves[1].1 = 7;
            m
        })
        .collect::<Vec<_>>();
    let (player, enemy) = if id & 1 == 0 {
        (defending, attacking)
    } else {
        (attacking, defending)
    };
    g.party = player;
    let mut b = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "PURSUIT_SWITCH",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    );
    if id & 1 != 0 {
        b.enemy[id / 2].perish = 1;
    }
    g.double_battle = Some(Box::new(b));
    // These initial seeds elect the switcher for both AI Pursuit actions.
    // Background entry and resource/data startup add 72 VBlanks before the original input
    // sequence. Inverse-LCG advancement of the previous mixed seeds (1, 4)
    // by 72 draws preserves that sequence's target/critical-roll preconditions.
    // No pending action, selected target, or RNG is changed after input starts.
    g.rng = firered_data::EncounterRng::new(if id == 2 { 0x5a99_419c } else { 0xf9a3_edf9 });
    g
}

fn input(b: &DoubleBattle, id: usize, frame: usize) -> InputState {
    // Release any physical key retained by the preceding Game fixture.
    let mut input = InputState::new();
    if frame == 0 || frame % 2 != 0 || party_transition_owns_input(b) {
        return input;
    }
    let button = if matches!(b.phase,DPhase::Choose{slot} if id&1==0&&slot==id/2) {
        if b.debug_phase() == "party" {
            if b.cursor < 2 {
                GbButton::Down
            } else {
                GbButton::A
            }
        } else if b.action_list && b.cursor < 2 {
            GbButton::Down
        } else {
            GbButton::A
        }
    } else if id & 1 != 0 && matches!(b.phase, DPhase::Choose { .. }) {
        if b.picking_target {
            if b.target_cursor != if id / 2 == 0 { 3 } else { 2 } {
                GbButton::Right
            } else {
                GbButton::A
            }
        } else if !b.action_list && b.cursor != 1 {
            GbButton::Right
        } else {
            GbButton::A
        }
    } else {
        GbButton::A
    };
    input.press(button);
    input
}

#[test]
fn game_pursuit_precedes_recall_and_returns_to_the_same_switch_in_all_four_slots() {
    for id in 0..4 {
        for animate in [false, true] {
            for lethal in [false, true] {
                let mut g = fixture(id, animate, lethal);
                let mut order = Vec::new();
                let mut recalled = false;
                let mut incoming = false;
                let mut exp = false;
                let mut done = false;
                let mut captured = false;
                let mut admission = None;
                for frame in 0..40_000 {
                    let b = g.double_battle.as_ref().unwrap();
                    if let Some(p) = b.pursuit_debug() {
                        if admission.is_none() {
                            admission = Some(p.clone());
                        }
                        assert_eq!(b.action_finished_projection()["completed"], 0);
                        assert!(
                            b.native_replacement_debug().is_none(),
                            "Pursuit precedes the shared recall resources"
                        );
                        if let Some(actor) = p["hit"]["actor"].as_u64() {
                            let (actions, battlers) = b.turn_actions.snapshot();
                            let slot = battlers.iter().position(|&id| id == actor as usize).unwrap();
                            assert_eq!(actions[slot], 11,
                                "Cmd_jumpifpursuit replaces the pursuing battler's ordered action with TRY_FINISH");
                            if order.last() != Some(&actor) {
                                order.push(actor);
                            }
                            let target = if id & 1 == 0 {
                                &b.player[id / 2]
                            } else {
                                &b.enemy[id / 2]
                            };
                            assert_eq!(target.mon.species, "STARMIE");
                            if p["hit"]["movie"] == "Main"
                                && !captured
                                && b.debug_animation()
                                    .is_some_and(|a| a["frame"].as_u64().is_some_and(|n| n >= 12))
                            {
                                let rng = (g.rng.state(), g.rng.calls());
                                let pixels = raster(&mut g);
                                assert_eq!(pixels, raster(&mut g));
                                assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                                captured = true;
                                if let Ok(dir) = std::env::var("FIRERED_PURSUIT_CAPTURE") {
                                    if id < 2 && !lethal {
                                        std::fs::write(
                                            std::path::Path::new(&dir)
                                                .join(format!("pursuit_{id}.rgba")),
                                            pixels,
                                        )
                                        .unwrap();
                                    }
                                }
                            }
                        }
                        if p["waiting_exp"] == true {
                            exp = true;
                        }
                    }
                    let b = g.double_battle.as_ref().unwrap();
                    if let Some(r) = b.native_replacement_debug() {
                        assert!(!order.is_empty(), "id={id} animate={animate} lethal={lethal}: {r}");
                        assert_eq!(b.action_finished_projection()["completed"], 0);
                        if r["recall"].is_object() {
                            recalled = true;
                        }
                        if r["phase"] == "WaitSwitchIn" {
                            incoming = true;
                        }
                    }
                    if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                        done = true;
                        break;
                    }
                    let buttons = input(b, id, frame);
                    g.update(&buttons);
                }
                let b = g.double_battle.as_ref().unwrap();
                assert!(
                    done && incoming,
                    "id={id} animate={animate} lethal={lethal}: {}",
                    b.studio_snapshot()
                );
                let right = if id & 1 == 0 { 3 } else { 2 };
                let left = right ^ 2;
                assert_eq!(order,if lethal {vec![right]}else{vec![right,left]},"id={id} animate={animate} lethal={lethal}; admission={admission:?}; snapshot={}",b.studio_snapshot());
                assert_eq!(recalled, !lethal, "fainted switcher skips returnatktoball");
                if lethal && id & 1 != 0 {
                    assert!(exp, "getexp must return before installing the reserve");
                }
                let outgoing = if id & 1 == 0 {
                    &b.player_party[id / 2]
                } else {
                    b.enemy_bench
                        .iter()
                        .find(|m| m.species == "STARMIE")
                        .unwrap()
                };
                assert_eq!(outgoing.hp == 0, lethal);
                assert!(outgoing.hp < 500);
                assert!(matches!(
                    outgoing.status,
                    None | Some(StatusCondition::None)
                ));
                let replaced = if id & 1 == 0 {
                    &b.player[id / 2]
                } else {
                    &b.enemy[id / 2]
                };
                assert_eq!(replaced.mon.species, "GROUDON");
                assert_eq!(replaced.mon.moves[0].1, 40);
                assert_eq!(b.action_finished_projection()["completed"], 4);
                if id & 1 != 0 {
                    for m in &b.player {
                        assert_eq!(
                            m.mon.moves[0].1, 11,
                            "physical PP cell, not first matching name"
                        );
                        assert_eq!(
                            m.mon.moves[1].1, 6,
                            "intercept or remaining normal move exactly once"
                        );
                    }
                }
                assert!(b.pursuit_debug().is_none());
                assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
            }
        }
    }
}

#[test]
fn game_pursuit_substitutes_and_bounded_moveend_return_before_recall() {
    for animate in [false, true] {
        let mut g = fixture(1, animate, false);
        let b = g.double_battle.as_mut().unwrap();
        b.enemy[0].sub_hp = 1;
        b.enemy[0].mon.held_item = Some("LUM_BERRY".into());
        for actor in &mut b.player {
            actor.sub_hp = 30;
            actor.mon.hp = 50;
            actor.mon.max_hp = 200;
            actor.mon.held_item = Some("SHELL_BELL".into());
            actor.last_move = Some("TACKLE".into());
        }
        let mut returned = false;
        let mut fade = false;
        let mut out = false;
        let mut back = false;
        for frame in 0..20_000 {
            let b = g.double_battle.as_ref().unwrap();
            if let Some(p) = b.pursuit_debug() {
                out |= p["hit"]["movie"] == "SubstituteOut";
                back |= p["hit"]["movie"] == "SubstituteIn";
            }
            if let Some(c) = b.debug_strike_controller() {
                fade |= c["phase"] == "SubstituteFadeAnimation";
            }
            if let Some(r) = b.native_replacement_debug() {
                assert_eq!(r["phase"], "SwitchOutAbility");
                assert_eq!(b.enemy[0].sub_hp, 0);
                assert!(b.enemy[0].mon.hp < 500);
                assert_eq!(b.enemy[0].status, StatusCondition::Poison);
                assert_eq!(b.enemy[0].mon.held_item.as_deref(), Some("LUM_BERRY"));
                for actor in &b.player {
                    assert_eq!(actor.mon.hp, 50, "Pursuit must not run Shell Bell");
                    assert_eq!(
                        actor.last_move.as_deref(),
                        Some("TACKLE"),
                        "Pursuit must not run UPDATE_LAST_MOVES"
                    );
                    assert_eq!(actor.sub_hp, 30);
                    assert_eq!(actor.mon.moves[1].1, 6);
                }
                returned = true;
                break;
            }
            let buttons = input(b, 1, frame);
            g.update(&buttons);
        }
        assert!(returned && fade);
        assert_eq!((out, back), (animate, animate));
    }
}

#[test]
fn game_pursuit_grudge_and_destiny_bond_return_to_the_original_switch() {
    for id in 0..2 {
        for animate in [false, true] {
            let mut g = fixture(id, animate, true);
            let b = g.double_battle.as_mut().unwrap();
            let target = if id == 0 {
                &mut b.player[0]
            } else {
                &mut b.enemy[0]
            };
            target.grudge = true;
            target.destiny_bond = true;
            let actor_id = if id == 0 { 3 } else { 2 };
            let hp = if id == 0 {
                b.enemy[1].mon.hp
            } else {
                b.player[1].mon.hp
            };
            let mut returned = false;
            let mut exp = false;
            let mut faint_order = Vec::new();
            let mut selected = None;
            let mut caption = false;
            let mut bar = false;
            for frame in 0..20_000 {
                let b = g.double_battle.as_ref().unwrap();
                if let Some(p) = b.pursuit_debug() {
                    exp |= p["waiting_exp"] == true;
                    if let Some(cell) = p["hit"]["slot"].as_u64() {
                        selected = Some(cell as usize);
                    }
                }
                let mut capture = None;
                if let Some(c) = b.debug_strike_controller() {
                    if let Some(fainted) = c["faint"]["battler"].as_u64() {
                        if faint_order.last() != Some(&fainted) {
                            faint_order.push(fainted);
                        }
                    }
                    if c["hp_effect"]["actor"] == actor_id {
                        let actor = if id == 0 { &b.enemy[1] } else { &b.player[1] };
                        assert_eq!(actor.mon.hp, hp, "DB waits for its data command");
                        if id == 1 {
                            assert_eq!(b.player_party[1].hp, hp);
                        }
                        assert_eq!(b.action_finished_projection()["completed"], 0);
                        if c["phase"] == "PostHpCaptionWait" && c["typed"] == true && !caption {
                            caption = true;
                            capture = Some("caption");
                        }
                        if c["phase"] == "PostHpBar"
                            && c["post_healthbar"]["shown"]
                                .as_u64()
                                .is_some_and(|v| v > 0 && v <= u64::from(hp / 2))
                            && !bar
                        {
                            bar = true;
                            capture = Some("bar");
                        }
                    }
                }
                if let Some(r) = b.native_replacement_debug() {
                    assert_eq!(r["phase"], "SwitchOutAbility");
                    let (target, actor) = if id == 0 {
                        (&b.player[0], &b.enemy[1])
                    } else {
                        (&b.enemy[0], &b.player[1])
                    };
                    assert_eq!(target.mon.hp, 0);
                    assert!(target.fainted);
                    assert_eq!(actor.mon.hp, 0);
                    let cell = selected.unwrap();
                    assert_eq!(
                        actor.mon.moves[cell].1, 0,
                        "Grudge drains the chosen duplicate cell"
                    );
                    assert_eq!(actor.mon.moves[cell ^ 1].1, if cell == 1 { 11 } else { 7 });
                    if id == 1 {
                        assert_eq!(b.player_party[1].moves[cell].1, 0);
                    }
                    assert_eq!(b.action_finished_projection()["completed"], 0);
                    returned = true;
                    break;
                }
                if let Some(stage) = capture {
                    let rng = (g.rng.state(), g.rng.calls());
                    let state = b.debug_strike_controller();
                    let pixels = raster(&mut g);
                    assert_eq!(pixels, raster(&mut g));
                    assert_eq!(
                        state,
                        g.double_battle.as_ref().unwrap().debug_strike_controller()
                    );
                    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                    if !animate {
                        if let Ok(dir) = std::env::var("FIRERED_DESTINY_CAPTURE") {
                            std::fs::write(
                                std::path::Path::new(&dir)
                                    .join(format!("destiny_{id}_{stage}.rgba")),
                                pixels,
                            )
                            .unwrap();
                        }
                    }
                }
                let buttons = input(g.double_battle.as_ref().unwrap(), id, frame);
                g.update(&buttons);
            }
            assert!(
                returned && caption && bar,
                "id={id}, animate={animate}, returned={returned}, caption={caption}, bar={bar}"
            );
            assert_eq!(
                exp,
                id == 1,
                "only the fainted opponent's getexp interrupts Pursuit before its switch resumes"
            );
            assert_eq!(faint_order, vec![actor_id as u64, id as u64]);
        }
    }
}
