//! Normal party input and the AI's Perish Song switch run the same Game bridge.
use super::*;

#[path = "ordinary_switch/finish.rs"]
mod finish;

#[test]
fn game_ordinary_switch_spikes_faint_and_second_sendout_keep_the_end2_parent() {
    for id in 0..4usize {
        let mut g = ordinary_game(id, false, true);
        let mut survivor = Mon::new(&g.pokedex, "PIKACHU", 80, &["SPLASH"]);
        survivor.ability = Some("NONE".into());
        let b = g.double_battle.as_mut().unwrap();
        if id & 1 == 0 {
            b.player_party[2].hp = 1;
            b.player_party.push(survivor);
            g.party = b.player_party.clone();
        } else {
            b.enemy_bench[0].hp = 1;
            b.admit_test_enemy(survivor);
        }
        let mut dead = false;
        let mut replacement = false;
        let mut faint_summary = false;
        let mut done = false;
        for frame in 0..32_000 {
            let b = g.double_battle.as_ref().unwrap();
            if let Some(r) = b.native_replacement_debug() {
                assert_summary_scope(&r);
                if r["reason"] == "Fainted" && r["phase"] == "IncomingText" {
                    faint_summary = !r["party_summary"]["bars"].as_array().unwrap().is_empty();
                }
                assert_eq!(r["target"], id);
                assert_eq!(
                    b.action_finished_projection()["completed"],
                    0,
                    "ordinary switch cannot finish before its faint/EXP/replacement child"
                );
                assert_eq!(b.weather, 0, "Spikes KO cannot activate Drought");
                if r["entry"] == "FaintText" {
                    dead = true;
                }
                if r["reason"] == "Fainted" && r["phase"] == "WaitSwitchIn" {
                    assert!(dead);
                    replacement = true;
                    assert_eq!(
                        b.action_finished_projection()["pending"]["terminal"],
                        "End2"
                    );
                }
            }
            if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                done = true;
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 && !party_transition_owns_input(b) {
                let button = if b.debug_phase() == "party" {
                    let index = if dead { 3 } else { 2 };
                    let target = b.bench_order().iter().position(|&i| i == index).unwrap();
                    if b.cursor < target {
                        GbButton::Down
                    } else if b.cursor > target {
                        GbButton::Up
                    } else {
                        GbButton::A
                    }
                } else if matches!(b.phase,DPhase::Choose{slot} if id&1==0 && slot==id/2)
                    && b.action_list
                    && b.cursor < 2
                {
                    GbButton::Down
                } else {
                    GbButton::A
                };
                input.press(button);
            }
            g.update(&input);
        }
        let b = g.double_battle.as_ref().unwrap();
        assert!(
            done && dead && replacement,
            "id={id}: {}",
            b.studio_snapshot()
        );
        assert_eq!(b.weather, 0);
        assert_eq!(faint_summary, id & 1 != 0);
        assert_eq!(b.action_finished_projection()["completed"], 4);
        let mon = if id & 1 == 0 {
            &b.player[id / 2].mon
        } else {
            &b.enemy[id / 2].mon
        };
        assert_ne!(mon.species, "GROUDON");
        assert!(mon.hp > 0);
        assert_eq!(mon.moves[0].1, 40);
        assert!(b.native_replacement_debug().is_none());
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
    }
}

#[test]
fn game_both_sides_switch_both_slots_in_native_order_without_losing_party_ids() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = false;
    let party: Vec<_> = ["STARMIE", "BLISSEY", "GROUDON", "PIKACHU"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            let mut mon = Mon::new(&g.pokedex, name, 80, &["SPLASH"]);
            mon.ability = Some(if index < 2 { "NATURAL_CURE" } else { "NONE" }.into());
            if index < 2 {
                mon.status = Some(StatusCondition::Poison);
            }
            mon
        })
        .collect();
    g.party = party.clone();
    let mut b = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "BOTH_SWITCH",
        "TRAINER",
        1,
        party,
        &mut g.rng,
    );
    for mon in &mut b.enemy {
        mon.perish = 1;
        mon.sub_hp = 30;
    }
    for mon in &mut b.player {
        mon.sub_hp = 30;
    }
    g.double_battle = Some(Box::new(b));
    let mut order = Vec::new();
    let mut incoming = Vec::new();
    let mut done = false;
    for frame in 0..32_000 {
        let b = g.double_battle.as_ref().unwrap();
        if let Some(r) = b.native_replacement_debug() {
            let id = r["target"].as_u64().unwrap();
            if order.last() != Some(&id) {
                order.push(id);
            }
            if r["phase"] == "WaitSwitchIn" && incoming.last().is_none_or(|&(last, _)| last != id) {
                incoming.push((id, r["party_index"].as_u64().unwrap()));
            }
            assert_eq!(r["reason"], "Switch");
            assert_eq!(
                b.action_finished_projection()["completed"]
                    .as_u64()
                    .unwrap(),
                order.len() as u64 - 1
            );
        }
        if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
            done = true;
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            let button = if let DPhase::Choose { slot } = b.phase {
                if b.debug_phase() == "party" {
                    if b.cursor < slot + 2 {
                        GbButton::Down
                    } else {
                        GbButton::A
                    }
                } else if b.action_list && b.cursor < 2 {
                    GbButton::Down
                } else {
                    GbButton::A
                }
            } else {
                GbButton::A
            };
            input.press(button);
        }
        g.update(&input);
    }
    let b = g.double_battle.as_ref().unwrap();
    assert!(done, "{}", b.studio_snapshot());
    assert_eq!(order, [0, 1, 2, 3]);
    assert_eq!(incoming, [(0, 2), (1, 2), (2, 3), (3, 3)]);
    assert_eq!(b.slot_party_index, [2, 3]);
    assert_eq!(b.player[0].mon.species, "GROUDON");
    assert_eq!(b.enemy[0].mon.species, "GROUDON");
    assert_eq!(b.player[1].mon.species, "PIKACHU");
    assert_eq!(b.enemy[1].mon.species, "PIKACHU");
    assert!(b
        .player
        .iter()
        .chain(&b.enemy)
        .all(|m| m.mon.moves[0].1 == 40 && m.sub_hp == 0));
    assert!(b.player_party[..2]
        .iter()
        .chain(&b.enemy_bench)
        .all(|m| matches!(m.status, None | Some(StatusCondition::None))));
    assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
}

fn ordinary_game(id: usize, animate: bool, substitute: bool) -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = animate;
    let make = |species: &str| {
        let mut m = Mon::new(&g.pokedex, species, 80, &["SPLASH"]);
        m.ability = Some("NONE".into());
        m
    };
    let mut player = vec![make("PORYGON"), make("PORYGON")];
    let mut enemy = player.clone();
    let party = if id & 1 == 0 { &mut player } else { &mut enemy };
    party[id / 2] = make("STARMIE");
    party[id / 2].ability = Some("NATURAL_CURE".into());
    party[id / 2].status = Some(StatusCondition::Poison);
    let mut reserve = make("GROUDON");
    reserve.ability = Some("DROUGHT".into());
    reserve.max_hp = 160;
    reserve.hp = 160;
    party.push(reserve);
    g.party = player;
    let mut b = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "ORDINARY_SWITCH",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    );
    b.spikes[id & 1] = 1;
    let actor = if id & 1 == 0 {
        &mut b.player[id / 2]
    } else {
        &mut b.enemy[id / 2]
    };
    actor.sub_hp = if substitute { 30 } else { 0 };
    if id & 1 != 0 {
        actor.perish = 1;
    }
    g.double_battle = Some(Box::new(b));
    g
}

#[test]
fn game_ordinary_switch_recalls_before_party_write_and_sendout_in_all_four_slots() {
    for id in 0..4usize {
        for animate in [false, true] {
            for substitute in [false, true] {
                let mut g = ordinary_game(id, animate, substitute);
                let mut seen = std::collections::HashSet::new();
                let mut specials = Vec::new();
                let mut recall_frames = 0;
                let mut ball_frames = 0;
                let mut summary_wait_frames = 0;
                let mut summary_raster = false;
                let mut done = false;
                for frame in 0..32_000 {
                    let b = g.double_battle.as_ref().unwrap();
                    if let Some(r) = b.native_replacement_debug() {
                        assert_summary_scope(&r);
                        assert_eq!(r["target"], id);
                        assert_eq!(r["reason"], "Switch");
                        assert_eq!(b.turn, 0);
                        assert_eq!(
                            b.weather,
                            if r["phase"] == "AwaitScript" { 2 } else { 0 },
                            "entry weather follows all switch-in callbacks"
                        );
                        let phase = r["phase"].as_str().unwrap();
                        if r["controllers"][id] == "WaitPartySummary" {
                            summary_wait_frames += 1;
                            assert_eq!(phase, "SelectIncoming");
                            assert!(r["packet"].is_null());
                            assert!(b.player.iter().chain(&b.enemy).all(|m|m.mon.moves[0].1 == 40));
                        }
                        seen.insert(phase.to_string());
                        let actor = if id & 1 == 0 {
                            &b.player[id / 2]
                        } else {
                            &b.enemy[id / 2]
                        };
                        if matches!(phase, "PrintOutgoing" | "OutgoingText" | "SwitchOutAbility") {
                            assert_eq!(actor.status, StatusCondition::Poison);
                        }
                        if matches!(
                            phase,
                            "Return" | "WaitReturn" | "DrawSummary" | "SelectIncoming" | "GetData" | "DataUpdate"
                        ) {
                            assert_eq!(
                                actor.mon.species, "STARMIE",
                                "recall must retain outgoing party identity"
                            );
                            assert_eq!(actor.status, StatusCondition::None);
                        }
                        if let Some(label) = r["recall"]["label"].as_str() {
                            if specials.last().is_none_or(|last: &String| last != label) {
                                specials.push(label.into());
                            }
                            if label.starts_with("Special_SwitchOut") {
                                recall_frames += 1;
                            }
                            assert!(
                                b.player
                                    .iter()
                                    .chain(&b.enemy)
                                    .all(|m| m.mon.moves[0].1 == 40),
                                "other actions cannot consume PP during recall"
                            );
                        }
                        if phase == "IncomingText" {
                            assert_eq!(r["mon_hidden"][id], true);
                            assert_eq!(r["mon_obj_count"], 3);
                            assert_eq!(actor.mon.species, "GROUDON");
                            assert_eq!(actor.mon.hp, 160);
                            if id & 1 != 0 {
                                let bars = r["party_summary"]["bars"].as_array().unwrap();
                                assert_eq!(bars.len(),1);
                                assert_eq!(bars[0]["x2"],0);
                                assert_eq!(bars[0]["blend"],false);
                                let tiles: Vec<_> = bars[0]["balls"].as_array().unwrap().iter().map(|ball|ball["tile"].as_u64().unwrap()).collect();
                                assert_eq!(tiles,[0,0,0,1,1,1]);
                            }
                        }
                        if phase == "WaitSwitchIn" {
                            if r["ball_active"][id] == true {
                                ball_frames += 1;
                            }
                            assert_eq!(actor.mon.hp, 160, "Spikes must await sendout");
                        }
                        if phase == "IncomingText" && id & 1 != 0 && !summary_raster {
                            summary_raster = true;
                            let rng = (g.rng.state(),g.rng.calls());
                            let pixels = raster(&mut g);
                            assert_eq!(pixels,raster(&mut g));
                            assert_eq!(rng,(g.rng.state(),g.rng.calls()));
                            assert_eq!(Some(r.clone()),g.double_battle.as_ref().unwrap().native_replacement_debug());
                            if !animate && !substitute {
                                if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                                    std::fs::write(std::path::Path::new(&dir).join(format!("party_summary_{id}.rgba")),pixels).unwrap();
                                }
                            }
                        }
                        if recall_frames == 20
                            && r["recall"]["label"]
                                .as_str()
                                .is_some_and(|s| s.starts_with("Special_SwitchOut"))
                        {
                            let rng = (g.rng.state(), g.rng.calls());
                            let pixels = raster(&mut g);
                            assert_eq!(pixels, raster(&mut g));
                            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                            assert_eq!(
                                Some(r),
                                g.double_battle.as_ref().unwrap().native_replacement_debug()
                            );
                            if !animate && substitute && id < 2 {
                                if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                                    std::fs::write(
                                        std::path::Path::new(&dir)
                                            .join(format!("ordinary_recall_{id}.rgba")),
                                        pixels,
                                    )
                                    .unwrap();
                                }
                            }
                        }
                    }
                    let b = g.double_battle.as_ref().unwrap();
                    if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                        done = true;
                        break;
                    }
                    let mut input = InputState::new();
                    if frame % 2 == 0 {
                        let button = if matches!(b.phase, DPhase::Choose { slot } if id & 1 == 0 && slot == id/2)
                        {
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
                        } else {
                            GbButton::A
                        };
                        input.press(button);
                    }
                    g.update(&input);
                }
                let b = g.double_battle.as_ref().unwrap();
                assert!(
                    done,
                    "id={id} animate={animate} substitute={substitute}: {}",
                    b.studio_snapshot()
                );
                let recall = if id & 1 == 0 {
                    "Special_SwitchOutPlayerMon"
                } else {
                    "Special_SwitchOutOpponentMon"
                };
                let expected = if substitute {
                    vec!["Special_SubstituteToMon", recall]
                } else {
                    vec![recall]
                };
                assert_eq!(specials, expected);
                assert!(
                    // Shrink alone has initialization, ten scale writes and
                    // hide. The full script waits on tasks/sound, not age 30.
                    recall_frames >= 12 && ball_frames > 30,
                    "id={id} sub={substitute}: recall={recall_frames} ball={ball_frames}"
                );
                assert!(seen.contains("EntryEffects") && seen.contains("SelectIncoming"));
                assert!(seen.contains("DrawSummary") && seen.contains("HideSummary"));
                assert_eq!(summary_wait_frames,if id & 1 != 0 {94} else {0});
                let actor = if id & 1 == 0 {
                    &b.player[id / 2]
                } else {
                    &b.enemy[id / 2]
                };
                assert_eq!(actor.mon.species, "GROUDON");
                assert_eq!(actor.mon.hp, 140);
                assert_eq!(actor.mon.moves[0].1, 40);
                assert_eq!(actor.sub_hp, 0);
                assert_eq!(b.weather, 2);
                let outgoing = if id & 1 == 0 {
                    &b.player_party[id / 2]
                } else {
                    &b.enemy_bench[0]
                };
                assert_eq!(outgoing.species, "STARMIE");
                assert!(matches!(
                    outgoing.status,
                    None | Some(StatusCondition::None)
                ));
                assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
                assert!(b.native_replacement_debug().is_none());
            }
        }
    }
}
