//! Encounter declarations followed by Game input. No window/audio/save I/O.
use super::*;

pub(super) fn choose_receiver(b: &DoubleBattle, frame: usize, index: usize) -> InputState {
    let mut input = InputState::new();
    if party_transition_owns_input(b) {
        return input;
    }
    if frame % 2 == 0 {
        let key = if b.debug_phase() == "party" {
            let row = b.bench_order().iter().position(|&i| i == index).unwrap();
            if b.cursor < row {
                GbButton::Down
            } else if b.cursor > row {
                GbButton::Up
            } else {
                GbButton::A
            }
        } else {
            GbButton::A
        };
        input.press(key);
    }
    input
}

fn fixture(id: usize, animate: bool, substitute: bool) -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = animate;
    let make = |name: &str, mv: &str, speed| {
        let mut mon = Mon::new(&g.pokedex, name, 50, &[mv]);
        mon.speed = speed;
        mon.ability = Some("NONE".into());
        mon.personality = 10000;
        mon.shiny = false;
        mon
    };
    let mut passer = make("STARMIE", "BATON_PASS", 300);
    passer.ability = Some("NATURAL_CURE".into());
    passer.status = Some(StatusCondition::Burn);
    let mut incoming = make("GROUDON", "SPLASH", 50);
    incoming.ability = Some("DROUGHT".into());
    g.party = vec![
        make("MAGIKARP", "SPLASH", 90),
        make("MAGIKARP", "SPLASH", 80),
    ];
    let mut enemies = vec![
        make("MAGIKARP", "SPLASH", 70),
        make("MAGIKARP", "SPLASH", 60),
    ];
    if id & 1 == 0 {
        g.party[id / 2] = passer;
        g.party.push(make("PIKACHU", "SPLASH", 40));
        g.party.push(incoming);
    } else {
        enemies[id / 2] = passer;
        enemies.push(incoming);
    }
    let mut b = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "BATON_FIXTURE",
        "TRAINER",
        1,
        enemies,
        &mut g.rng,
    );
    let actor = if id & 1 == 0 {
        &mut b.player[id / 2]
    } else {
        &mut b.enemy[id / 2]
    };
    actor.stages.attack = 2;
    actor.stages.defense = -3;
    actor.sub_hp = if substitute { 25 } else { 0 };
    actor.focus_energy = true;
    actor.rooted = true;
    actor.trapped = true;
    actor.mud_sport = true;
    actor.water_sport = true;
    g.double_battle = Some(Box::new(b));
    g
}

#[test]
fn required_party_summary_and_reshow_keep_the_response_until_battle_fade_finishes() {
    for id in [0, 2] {
        let mut g = fixture(id, true, true);
        for frame in 0..20_000 {
            if g.double_battle.as_ref().unwrap().debug_phase() == "party" {
                break;
            }
            let input = choose_receiver(g.double_battle.as_ref().unwrap(), frame, 3);
            g.update(&input);
        }
        assert_eq!(g.double_battle.as_ref().unwrap().debug_phase(), "party");
        let original = g.double_battle.as_ref().unwrap().player_party.clone();
        let tap = |g: &mut FireRedGame, key| {
            let mut input = InputState::new();
            input.press(key);
            g.update(&input);
            input.begin_frame();
            input.release(key);
            g.update(&input);
        };
        // Second reserve, SUMMARY, then return to the same action window.
        for key in [
            GbButton::Down,
            GbButton::Down,
            GbButton::Down,
            GbButton::A,
            GbButton::Down,
            GbButton::A,
        ] {
            tap(&mut g, key);
        }
        for _ in 0..300 {
            if g.double_battle.as_ref().unwrap().debug_phase() == "summary" {
                break;
            }
            g.update(&InputState::new());
        }
        assert_eq!(g.double_battle.as_ref().unwrap().debug_phase(), "summary");
        assert_eq!(g.double_battle.as_ref().unwrap().player_party, original);
        tap(&mut g, GbButton::B);
        for _ in 0..300 {
            if g.double_battle.as_ref().unwrap().debug_phase() == "party" {
                break;
            }
            g.update(&InputState::new());
        }
        assert_eq!(g.double_battle.as_ref().unwrap().cursor, 3);
        tap(&mut g, GbButton::A);
        let mut phases = std::collections::BTreeSet::new();
        let mut loaders = Vec::new();
        for frame in 0..300 {
            let b = g.double_battle.as_ref().unwrap();
            let Some(state) = b.required_party_debug() else {
                break;
            };
            let phase = state["phase"].as_str().unwrap().to_string();
            phases.insert(phase.clone());
            assert_eq!(state["selected"], 3);
            assert_eq!(b.player[id / 2].mon.species, "STARMIE");
            assert_eq!(b.player[id / 2].status, StatusCondition::Burn);
            assert_eq!(b.player[id / 2].stages.attack, 2);
            assert_eq!(b.player[id / 2].sub_hp, 25);
            assert_eq!(b.player_party, original, "no writes before the response");
            assert!(b.native_replacement_debug().is_none());
            if phase == "Reshow" {
                loaders.push((
                    state["reshow"][0].as_u64().unwrap(),
                    state["reshow"][1].as_u64().unwrap(),
                ));
            }
            if phase == "BattleIn" {
                assert_eq!(state["mon_count"], 4);
                assert_eq!(state["behind_substitute"][id], true);
                assert_eq!(state["party_indexes"], serde_json::json!([0, 0, 1, 1]));
            }
            if ["PartyOut", "Reshow", "BattleIn"].contains(&phase.as_str()) {
                let before = b.studio_snapshot();
                let rng = (g.rng.state(), g.rng.calls());
                let pixels = raster(&mut g);
                assert_eq!(pixels, raster(&mut g));
                assert_eq!(before, g.double_battle.as_ref().unwrap().studio_snapshot());
                assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                if id == 0 && phase == "BattleIn" {
                    if let Ok(path) = std::env::var("FIRERED_PARTY_RETURN_CAPTURE") {
                        std::fs::write(path, pixels).unwrap();
                    }
                }
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::Down);
                input.press(GbButton::B);
            }
            g.update(&input);
        }
        // reshow_battle_screen.c: one state per CB2, case6 owns helper0..10.
        let expected: Vec<_> = (0..6)
            .map(|s| (s, 0))
            .chain((0..=10).map(|h| (6, h)))
            .chain((7..=20).map(|s| (s, 0)))
            .collect();
        assert_eq!(loaders, expected);
        assert_eq!(
            phases,
            [
                "PartyOut",
                "ReturnCallback",
                "BeginReshow",
                "Reshow",
                "BattleIn"
            ]
            .into_iter()
            .map(str::to_string)
            .collect()
        );
        let b = g.double_battle.as_ref().unwrap();
        assert!(b.required_party_debug().is_none());
        assert_eq!(b.player[id / 2].mon.species, "STARMIE");
        for _ in 0..100 {
            g.update(&InputState::new());
            if g.double_battle.as_ref().unwrap().player[id / 2].mon.species == "GROUDON" {
                break;
            }
        }
        assert_eq!(
            g.double_battle.as_ref().unwrap().slot_party_index[id / 2],
            3
        );
    }
}

#[test]
fn game_baton_pass_selects_before_departure_and_preserves_entry_moveend_parent() {
    for id in 0..4usize {
        for animate in [false, true] {
            let mut g = fixture(id, animate, true);
            let mut menu = false;
            let mut installed = false;
            let mut ball = false;
            let mut substitute = false;
            let mut entry = false;
            let mut move_animation = false;
            let mut waiting_frames = 0;
            let mut captured = std::collections::HashSet::new();
            for frame in 0..32_000 {
                let b = g.double_battle.as_ref().unwrap();
                assert!(!b
                    .messages
                    .iter()
                    .any(|s| s.contains("The baton was passed")));
                if let Some(anim) = b.debug_animation() {
                    move_animation |= anim["label"] == "Move_BATON_PASS";
                }
                if b.debug_phase() == "party" {
                    menu = true;
                    assert_eq!(id & 1, 0);
                    assert_eq!(b.player[id / 2].mon.species, "STARMIE");
                    assert_eq!(b.player[id / 2].status, StatusCondition::Burn);
                    assert!(b.native_replacement_debug().is_none());
                    // B cannot cancel a successful Baton Pass. Several idle
                    // frames must not auto-select the first legal reserve.
                    if waiting_frames < 12 {
                        let mut input = InputState::new();
                        if waiting_frames == 2 {
                            input.press(GbButton::B);
                        }
                        waiting_frames += 1;
                        g.update(&input);
                        continue;
                    }
                }
                if let Some(r) = b.native_replacement_debug() {
                    assert_summary_scope(&r);
                    assert_eq!(r["reason"], "BatonPass");
                    assert_eq!(r["target"], id);
                    let mut order = [0, 1, 2, 3, 4, 5];
                    if !matches!(r["phase"].as_str().unwrap(), "SwitchOutAbility" | "UpdateOrderBeforeRecall") {
                        order.swap(id / 2, if id & 1 == 0 {3} else {2});
                    }
                    assert_eq!(r["party_order"], serde_json::json!(order),
                        "Baton Pass changes order after departure ability and before recall");
                    let actor = if id & 1 == 0 {
                        &b.player[id / 2]
                    } else {
                        &b.enemy[id / 2]
                    };
                    if actor.mon.species == "GROUDON" {
                        installed = true;
                        assert_eq!(
                            (actor.stages.attack, actor.stages.defense, actor.sub_hp),
                            (2, -3, 25)
                        );
                        assert!(
                            actor.rooted
                                && actor.trapped
                                && actor.focus_energy
                                && actor.mud_sport
                                && actor.water_sport
                        );
                        assert_eq!(actor.status, StatusCondition::None);
                        if id & 1 == 0 {
                            assert_eq!(
                                b.slot_party_index[id / 2],
                                3,
                                "the chosen second reserve must enter"
                            );
                            assert_eq!(b.player_party[id / 2].status, Some(StatusCondition::None));
                        }
                    }
                    if r["phase"] == "WaitSwitchIn" {
                        assert!(installed);
                        ball |= r["ball_active"][id] == true;
                        assert_eq!(r["behind_substitute"][id], true);
                        if !r["recall"].is_null() {
                            assert_eq!(r["recall"]["label"], "Special_MonToSubstitute");
                            substitute = true;
                        }
                        assert_eq!(b.weather, 0, "Drought cannot precede send-out");
                    } else {
                        assert!(
                            r["recall"].is_null(),
                            "Baton Pass uses immediate return, no extra recall"
                        );
                    }
                }
                if let Some(parent) = b.replacement_return_debug() {
                    assert_eq!(parent["parent"], "BatonPass");
                    assert_eq!(b.action_finished_projection()["completed"], 0);
                    assert_eq!(
                        b.player[1 - id / 2].mon.moves[0].1,
                        40,
                        "next action crossed the parent return"
                    );
                }
                if !b.weather_effect_projection()["active"].is_null() {
                    assert!(installed && ball && substitute);
                    entry = true;
                }
                if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                    break;
                }
                let input = choose_receiver(b, frame, 3);
                let capture = if animate && id == 0 {
                    let anim = b.debug_animation();
                    let replacement = b.native_replacement_debug();
                    if b.debug_phase() == "party" {
                        Some("party")
                    } else if anim
                        .as_ref()
                        .is_some_and(|a| a["label"] == "Move_BATON_PASS" && a["frame"] == 8)
                    {
                        Some("ball")
                    } else if replacement
                        .as_ref()
                        .is_some_and(|r| r["phase"] == "EntryEffects")
                    {
                        Some("substitute")
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(name) = capture.filter(|name| captured.insert(*name)) {
                    let before = b.studio_snapshot();
                    let rng = (g.rng.state(), g.rng.calls());
                    let pixels = raster(&mut g);
                    assert_eq!(pixels, raster(&mut g));
                    assert_eq!(before, g.double_battle.as_ref().unwrap().studio_snapshot());
                    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                    if let Ok(dir) = std::env::var("FIRERED_BATON_CAPTURE") {
                        std::fs::write(
                            std::path::Path::new(&dir).join(format!("baton_{name}.rgba")),
                            pixels,
                        )
                        .unwrap();
                    }
                }
                g.update(&input);
            }
            let b = g.double_battle.as_ref().unwrap();
            assert!(
                installed && ball && substitute && entry,
                "id={id}, animate={animate}: {}",
                b.studio_snapshot()
            );
            assert_eq!(menu, id & 1 == 0);
            assert_eq!(move_animation, animate);
            assert_eq!(b.turn, 1);
            assert!(b.replacement_return_debug().is_none());
            assert!(b.native_replacement_debug().is_none());
            assert_eq!(b.action_finished_projection()["completed"], 4);
            assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
        }
    }
}

#[test]
fn game_baton_pass_without_a_reserve_fails_before_animation_and_party() {
    let mut g = fixture(0, true, false);
    let b = g.double_battle.as_mut().unwrap();
    // Active, fainted, egg: none is a legal receiver.
    b.player_party[2].hp = 0;
    b.player_party[3].is_egg = true;
    g.party = b.player_party.clone();
    let mut failed = false;
    for frame in 0..16_000 {
        let b = g.double_battle.as_ref().unwrap();
        assert_ne!(b.debug_phase(), "party");
        assert!(b.native_replacement_debug().is_none());
        if let Some(anim) = b.debug_animation() {
            assert_ne!(anim["label"], "Move_BATON_PASS");
        }
        failed |= b.messages.iter().any(|s| s.contains("But it failed"));
        if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
            break;
        }
        let input = choose_receiver(b, frame, 3);
        g.update(&input);
    }
    let b = g.double_battle.as_ref().unwrap();
    assert!(failed);
    assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
    assert_eq!(b.slot_party_index[0], 0);
    assert_eq!(b.player[0].mon.moves[0].1, g.party[0].moves[0].1 - 1);
    assert_eq!(b.player[0].status, StatusCondition::Burn);
}

#[test]
fn game_baton_pass_spikes_ko_returns_through_end2_and_does_not_pass_twice() {
    for id in [0, 2] {
        let mut g = fixture(id, false, true);
        let b = g.double_battle.as_mut().unwrap();
        b.player_party[3].hp = 1;
        b.spikes[0] = 3;
        g.party = b.player_party.clone();
        let mut dead = false;
        let mut faint_swap = false;
        let mut second = false;
        let mut end2 = false;
        for frame in 0..32_000 {
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(b.weather, 0, "the intended receiver faints before Drought");
            if let Some(r) = b.native_replacement_debug() {
                if r["recall"]["label"] == "Special_SubstituteToMon" {
                    faint_swap = true;
                }
                dead |= r["entry"] == "FaintText";
                if r["reason"] == "Fainted" && r["phase"] == "WaitSwitchIn" {
                    assert!(dead && faint_swap);
                    second = true;
                    let mon = &b.player[id / 2];
                    assert_eq!(mon.mon.species, "PIKACHU");
                    assert_eq!(
                        (mon.stages.attack, mon.stages.defense, mon.sub_hp),
                        (0, 0, 0)
                    );
                    assert!(!mon.trapped && !mon.rooted && !mon.focus_energy);
                    assert_eq!(r["behind_substitute"][id], false);
                    assert_eq!(b.action_finished_projection()["completed"], 0);
                }
            }
            if b.action_finished_projection()["completed"] == 1 {
                assert_eq!(b.action_finished_projection()["last"]["terminal"], "End2");
                end2 = true;
            }
            if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                break;
            }
            let input = choose_receiver(b, frame, if dead { 2 } else { 3 });
            g.update(&input);
        }
        let b = g.double_battle.as_ref().unwrap();
        assert!(
            dead && faint_swap && second && end2,
            "{}",
            b.studio_snapshot()
        );
        assert_eq!(b.turn, 1);
        assert_eq!(b.player_party[3].hp, 0);
        assert_eq!(b.slot_party_index[id / 2], 2);
        assert!(b.replacement_return_debug().is_none());
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
    }
}
