//! Residual KOs enter replacement without a Roar or move-action owner.
//! All post-encounter progress uses Game's normal D-pad/A inputs, no device.
use super::*;

#[test]
fn game_residual_faints_use_sendout_before_spikes_and_repeat_until_reserves_exhausted() {
    for id in 0..4usize {
        for animate in [false, true] {
            for cascade in [false, true] {
                let mut g = FireRedGame::new("PalletTown").unwrap();
                g.text_speed = 2;
                g.battle_anim = animate;
                let make = || {
                    let mut m = Mon::new(&g.pokedex, "PORYGON", 100, &["SPLASH"]);
                    m.ability = Some("NONE".into());
                    m
                };
                let mut player = vec![make(), make()];
                let mut enemy = vec![make(), make()];
                let defending = if id & 1 == 0 { &mut player } else { &mut enemy };
                defending[id / 2].hp = 1;
                defending[id / 2].status = Some(StatusCondition::Poison);
                for _ in 0..if cascade { 2 } else { 1 } {
                    let mut m = Mon::new(&g.pokedex, "GROUDON", 80, &["SPLASH"]);
                    m.ability = Some("DROUGHT".into());
                    m.max_hp = 160;
                    m.hp = if cascade { 1 } else { 160 };
                    m.ot_id = 0;
                    m.personality = 0;
                    m.shiny = true;
                    defending.push(m);
                }
                g.party = player;
                let mut b = DoubleBattle::new_trainer_shared(
                    &g.pokedex,
                    &g.party,
                    "FAINT_REPLACEMENT",
                    "TRAINER",
                    1,
                    enemy,
                    &mut g.rng,
                );
                b.spikes[id & 1] = 1;
                g.double_battle = Some(Box::new(b));
                let mut reserves = Vec::new();
                let mut ball_frames = 0;
                let mut incoming_caption = false;
                let mut spikes_bar = false;
                let mut fainted = std::collections::HashSet::new();
                let mut party_seen = false;
                let mut finished = false;
                for frame in 0..40_000 {
                    let b = g.double_battle.as_ref().expect("surviving partner");
                    if let Some(r) = b.native_replacement_debug() {
                        assert_eq!(r["target"], id);
                        assert_eq!(r["fainted_replacement"], true);
                        assert_eq!(r["party_order"][id / 2], r["party_index"],
                            "faint selection changes order before DrawSummary/GetMonData");
                        let phase = r["phase"].as_str().unwrap();
                        assert!(!matches!(
                            phase,
                            "SwitchOutAbility" | "Return" | "WaitReturn"
                        ));
                        assert_eq!(
                            b.weather,
                            if phase == "AwaitScript" { 2 } else { 0 },
                            "Drought follows sendout and Spikes, before the parent script returns"
                        );
                        let mon = if id & 1 == 0 {
                            &b.player[id / 2].mon
                        } else {
                            &b.enemy[id / 2].mon
                        };
                        if phase == "IncomingText" {
                            incoming_caption = true;
                            assert_eq!(r["mon_hidden"][id], true);
                            assert_eq!(r["mon_obj_count"], 3, "no hidden corpse OBJ retained");
                            assert_eq!(mon.hp, if cascade { 1 } else { 160 });
                        }
                        if phase == "WaitSwitchIn" {
                            let party_index = r["party_index"].as_u64().unwrap();
                            if reserves.last() != Some(&party_index) {
                                reserves.push(party_index);
                            }
                            assert_eq!(r["mon_obj_count"], 4);
                            assert_eq!(mon.hp, if cascade { 1 } else { 160 });
                            if r["ball_active"][id] == true {
                                ball_frames += 1;
                            }
                        }
                        if r["entry"] == "DataHp" {
                            spikes_bar = true;
                            assert_eq!(
                                mon.hp,
                                if cascade { 1 } else { 160 },
                                "bar before datahpupdate"
                            );
                        }
                        if r["entry"] == "FaintText" {
                            fainted.insert(r["party_index"].as_u64().unwrap());
                        }
                        if phase == "AwaitReplacement" {
                            let menu = b.required_party_debug();
                            let expected =
                                if let Some(m) = menu.as_ref().filter(|m| m["phase"] == "Reshow") {
                                    let next = m["reshow"][0].as_u64().unwrap() as usize;
                                    if next == 0 {
                                        3
                                    } else {
                                        // ResetSpriteData, then states11..14
                                        // recreate only the three living actors.
                                        (0..4)
                                            .filter(|&actor| actor != id && next > 11 + actor)
                                            .count()
                                    }
                                } else {
                                    3
                                };
                            assert_eq!(r["mon_obj_count"], expected);
                            assert_eq!(
                                r["mon_hidden"][id], true,
                                "Reshow cannot resurrect the corpse"
                            );
                            assert_eq!(mon.hp, 0);
                        }
                        if phase == "WaitSwitchIn" && ball_frames == 30 {
                            let rng = (g.rng.state(), g.rng.calls());
                            let pixels = raster(&mut g);
                            assert_eq!(pixels, raster(&mut g));
                            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                            assert_eq!(
                                Some(r),
                                g.double_battle.as_ref().unwrap().native_replacement_debug()
                            );
                            if !cascade && !animate && id < 2 {
                                if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                                    std::fs::write(
                                        std::path::Path::new(&dir)
                                            .join(format!("residual_sendout_{id}.rgba")),
                                        pixels,
                                    )
                                    .unwrap();
                                }
                            }
                        }
                    }
                    let b = g.double_battle.as_ref().unwrap();
                    if !reserves.is_empty()
                        && b.turn == 1
                        && matches!(b.phase, DPhase::Choose { .. })
                    {
                        finished = true;
                        break;
                    }
                    let mut input = InputState::new();
                    if frame % 2 == 0 && !party_transition_owns_input(b) {
                        let button = if b.debug_phase() == "party" {
                            party_seen = true;
                            let target = b
                                .bench_order()
                                .iter()
                                .position(|&index| {
                                    b.player_party[index].hp > 0
                                        && !b.slot_party_index.contains(&index)
                                })
                                .expect("party opens only with an eligible reserve");
                            if b.cursor < target {
                                GbButton::Down
                            } else if b.cursor > target {
                                GbButton::Up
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
                    finished,
                    "id={id} animate={animate} cascade={cascade}: {}",
                    b.studio_snapshot()
                );
                assert!(incoming_caption && spikes_bar);
                assert!(ball_frames > 30);
                assert_eq!(reserves.len(), if cascade { 2 } else { 1 });
                assert_eq!(fainted.len(), if cascade { 2 } else { 0 });
                assert_eq!(party_seen, id & 1 == 0);
                assert_eq!(b.weather, if cascade { 0 } else { 2 });
                let mon = if id & 1 == 0 {
                    &b.player[id / 2].mon
                } else {
                    &b.enemy[id / 2].mon
                };
                assert_eq!(mon.hp, if cascade { 0 } else { 140 });
                assert_eq!(mon.moves[0].1, 40, "replacement does not inherit an action");
                assert!(b.native_replacement_debug().is_none());
                assert!(g
                    .native_field_tasks
                    .pool
                    .slots
                    .iter()
                    .all(|task| !task.active));
            }
        }
    }
}
