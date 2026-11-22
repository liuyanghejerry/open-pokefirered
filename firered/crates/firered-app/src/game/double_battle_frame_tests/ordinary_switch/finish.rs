//! Ordinary input reaches the real switch tail; no controller/history is injected.
use super::*;

fn preconditions(id: usize, dies: bool, animate: bool) -> FireRedGame {
    let mut g = ordinary_game(id, animate, false);
    let b = g.double_battle.as_mut().unwrap();
    let reserve = if id & 1 == 0 {
        &mut b.player_party[2]
    } else {
        &mut b.enemy_bench[0]
    };
    reserve.ability = Some("IMMUNITY".into());
    reserve.status = Some(StatusCondition::Poison);
    reserve.hp = if dies { 1 } else { 160 };
    // MOVE_END scans every holder, whereas a normal ActionSwitch tail only
    // runs immunity and Mirror Move. ON_SWITCH_IN does not cure with Rawst.
    let holder = if id & 1 == 0 {
        &mut b.player[(id / 2) ^ 1]
    } else {
        &mut b.enemy[(id / 2) ^ 1]
    };
    holder.mon.held_item = Some("RAWST_BERRY".into());
    holder.status = StatusCondition::Burn;
    holder.mon.status = Some(StatusCondition::Burn);
    if id & 1 == 0 {
        b.player_party[(id / 2) ^ 1] = holder.mon.clone();
    }
    if dies {
        let mut survivor = Mon::new(&g.pokedex, "PIKACHU", 80, &["SPLASH"]);
        survivor.ability = Some("NONE".into());
        if id & 1 == 0 {
            b.player_party.push(survivor);
        } else {
            b.admit_test_enemy(survivor);
        }
    }
    // Mon::new's zero-IV identity and cached shiny flag are not mutually
    // consistent. Give both resource renderers the same non-shiny identity.
    for mon in b
        .player_party
        .iter_mut()
        .chain(&mut b.enemy_bench)
        .chain(b.player.iter_mut().map(|m| &mut m.mon))
        .chain(b.enemy.iter_mut().map(|m| &mut m.mon))
    {
        mon.ot_id = 0;
        mon.personality = 10000;
        mon.shiny = false;
    }
    g.party = b.player_party.clone();
    g
}

fn input(b: &DoubleBattle, id: usize, dies: bool, frame: usize) -> InputState {
    let mut input = InputState::new();
    if frame == 0 || frame % 2 != 0 {
        return input;
    }
    let button = if b.debug_phase() == "party" {
        let index = 2 + if dies {
            b.action_switch_debug()
                .map_or(0, |s| s["spikes_faints"].as_u64().unwrap() as usize)
        } else {
            0
        };
        let wanted = b.bench_order().iter().position(|&i| i == index).unwrap();
        let action = b.required_party_debug()
            .and_then(|state| state["action_cursor"].as_u64());
        if let Some(row) = action {
            // A used for the preceding message can reach a newly opened slot
            // menu. Navigate the visible actions before selecting a battler.
            if b.cursor != wanted { GbButton::B }
            else if row > 0 { GbButton::Up }
            else { GbButton::A }
        } else if b.cursor < wanted {
            GbButton::Down
        } else if b.cursor > wanted {
            GbButton::Up
        } else {
            GbButton::A
        }
    } else if matches!(b.phase, DPhase::Choose { slot } if id & 1 == 0 && slot == id / 2)
        && b.action_list
        && b.cursor < 2
    {
        GbButton::Down
    } else {
        GbButton::A
    };
    input.press(button);
    input
}

#[test]
fn game_ordinary_switch_tail_waits_for_immunity_and_skips_full_moveend_items() {
    for id in 0..4 {
        for animate in [false, true] {
            let mut g = preconditions(id, false, animate);
            let mut data = false;
            let mut caption = false;
            let mut icon = false;
            for frame in 0..24000 {
                let b = g.double_battle.as_ref().unwrap();
                if let Some(switch) = b.action_switch_debug() {
                    assert_eq!(b.action_finished_projection()["pending"]["stage"], "Script");
                    assert_eq!(b.action_finished_projection()["completed"], 0);
                    assert_eq!(switch["spikes_faints"], 0);
                    let holder = if id & 1 == 0 {
                        &b.player[(id / 2) ^ 1]
                    } else {
                        &b.enemy[(id / 2) ^ 1]
                    };
                    assert_eq!(holder.mon.held_item.as_deref(), Some("RAWST_BERRY"));
                    assert_eq!(holder.status, StatusCondition::Burn);
                    if let Some(page) = b.debug_strike_controller() {
                        let actor = if id & 1 == 0 {
                            &b.player[id / 2]
                        } else {
                            &b.enemy[id / 2]
                        };
                        if page["phase"] == "ImmunityDataController" {
                            data = true;
                            assert_eq!(actor.status, StatusCondition::None);
                            assert_eq!(actor.mon.status, Some(StatusCondition::Poison));
                        }
                        if page["phase"] == "ImmunityCaptionWait" {
                            caption = true;
                            assert!(data);
                            assert_eq!(actor.mon.status, Some(StatusCondition::None));
                            assert!(page["visible_statuses"][id]
                                .as_str()
                                .unwrap()
                                .contains("Poison"));
                        }
                        if page["phase"] == "ImmunityIconController" {
                            icon = true;
                            assert!(caption);
                            assert_eq!(page["visible_statuses"][id], "Some(None)");
                            let snapshot = b.studio_snapshot();
                            let rng = (g.rng.state(), g.rng.calls());
                            let art = raster(&mut g);
                            assert_eq!(art, raster(&mut g));
                            assert_eq!(
                                snapshot,
                                g.double_battle.as_ref().unwrap().studio_snapshot()
                            );
                            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                            if let Ok(dir) = std::env::var("FIRERED_SWITCH_TAIL_CAPTURE") {
                                if !animate && id < 2 {
                                    std::fs::write(
                                        std::path::Path::new(&dir)
                                            .join(format!("immunity_{id}.rgba")),
                                        art,
                                    )
                                    .unwrap();
                                }
                            }
                        }
                    }
                }
                let b = g.double_battle.as_ref().unwrap();
                if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                    break;
                }
                let keys = input(b, id, false, frame);
                g.update(&keys);
            }
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
            assert!(data && caption && icon);
            assert!(b.action_switch_debug().is_none());
        }
    }
}

#[test]
fn game_ordinary_switch_spikes_moveend_consumes_berry_before_mandatory_replacement() {
    for id in 0..4 {
        for animate in [false, true] {
            let mut g = preconditions(id, true, animate);
            let mut full = false;
            let mut berry = false;
            let mut second = false;
            let mut exp = false;
            let mut visibility = Vec::new();
            for frame in 0..32000 {
                let b = g.double_battle.as_ref().unwrap();
                if let Some(switch) = b.action_switch_debug() {
                    assert_eq!(b.action_finished_projection()["pending"]["stage"], "Script");
                    assert_eq!(b.action_finished_projection()["completed"], 0);
                    assert!(
                        b.player
                            .iter()
                            .chain(&b.enemy)
                            .all(|m| m.mon.moves[0].1 == 40),
                        "later actions must not pay PP yet"
                    );
                    let stage = switch["stage"].as_str().unwrap();
                    if stage.starts_with("SpikesExp") {
                        exp |= b.messages.iter().any(|m| m.contains("EXP"));
                        let holder = if id & 1 == 0 {
                            &b.player[(id / 2) ^ 1]
                        } else {
                            &b.enemy[(id / 2) ^ 1]
                        };
                        assert_eq!(holder.mon.held_item.as_deref(), Some("RAWST_BERRY"));
                        assert!(!full && !berry && !second);
                    }
                    if stage.starts_with("Tail") {
                        assert!(
                            stage.contains("Some("),
                            "spikes must not run the normal tail"
                        );
                        full = true;
                        assert_eq!(
                            switch["experience"],
                            serde_json::json!({
                                "events":0,"printer":false,"stats":false,"learning":false
                            })
                        );
                        if id & 1 != 0 {
                            assert!(exp, "EXP precedes the full tail");
                        }
                        assert_eq!(switch["current"], serde_json::Value::Null);
                        if let Some(page) = b.debug_strike_controller() {
                            berry |= !b.held_item_projection()["active"].is_null();
                            if page["phase"] == "MoveEndItems" {
                                assert!(b.native_replacement_debug().is_some());
                            }
                        }
                        if let Some(r) = b.native_replacement_debug() {
                            // Game runs the controller later in this same
                            // frame. Observe its actual acknowledgement and
                            // OBJ state, rather than expecting exec to linger.
                            let bank = if stage.contains("phase: TargetVisible") {
                                Some(id)
                            } else if stage.contains("phase: History") {
                                Some(if id & 1 == 0 { 1 } else { 0 })
                            } else {
                                None
                            };
                            if let Some(bank) = bank {
                                assert_eq!(r["exec"], 0);
                                assert_ne!(r["completed"].as_u64().unwrap() & (1 << bank), 0);
                                assert_eq!(r["controllers"][bank], "RunCommand");
                                assert_eq!(r["mon_hidden"][id], true, "a fainted OBJ stays freed");
                                visibility.push(bank);
                            }
                        }
                    }
                    if let Some(r) = b
                        .native_replacement_debug()
                        .filter(|r| r["reason"] == "Fainted")
                    {
                        second = true;
                        assert!(full && berry);
                        let holder = if id & 1 == 0 {
                            &b.player[(id / 2) ^ 1]
                        } else {
                            &b.enemy[(id / 2) ^ 1]
                        };
                        assert!(holder.mon.held_item.is_none());
                        assert_eq!(holder.status, StatusCondition::None);
                        assert_eq!(r["target"], id);
                    }
                }
                if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                    break;
                }
                let capture = !animate
                    && id < 2
                    && b.held_item_projection()["active"]["phase"] == "IconController";
                let keys = input(b, id, true, frame);
                if capture {
                    let snapshot = b.studio_snapshot();
                    let rng = (g.rng.state(), g.rng.calls());
                    let art = raster(&mut g);
                    assert_eq!(art, raster(&mut g));
                    assert_eq!(
                        snapshot,
                        g.double_battle.as_ref().unwrap().studio_snapshot()
                    );
                    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                    if let Ok(dir) = std::env::var("FIRERED_SWITCH_TAIL_CAPTURE") {
                        std::fs::write(
                            std::path::Path::new(&dir).join(format!("berry_{id}.rgba")),
                            art,
                        )
                        .unwrap();
                    }
                }
                g.update(&keys);
            }
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
            assert!(full && berry && second);
            assert_eq!(visibility, [id, if id & 1 == 0 { 1 } else { 0 }]);
            assert!(b.action_switch_debug().is_none());
            assert!(b.native_replacement_debug().is_none());
        }
    }
}

#[test]
fn game_ordinary_switch_two_spikes_kos_repeat_full_tail_before_each_replacement() {
    for id in [0, 2] {
        let mut g = preconditions(id, true, false);
        let b = g.double_battle.as_mut().unwrap();
        let survivor = b.player_party[3].clone();
        b.player_party[3].hp = 1;
        b.player_party.push(survivor);
        g.party = b.player_party.clone();
        let mut tails = Vec::new();
        let mut replacements = Vec::new();
        for frame in 0..32000 {
            let b = g.double_battle.as_ref().unwrap();
            if let Some(switch) = b.action_switch_debug() {
                assert_eq!(b.action_finished_projection()["pending"]["stage"], "Script");
                assert_eq!(b.action_finished_projection()["completed"], 0);
                assert!(b
                    .player
                    .iter()
                    .chain(&b.enemy)
                    .all(|m| m.mon.moves[0].1 == 40));
                let count = switch["spikes_faints"].as_u64().unwrap();
                if switch["stage"].as_str().unwrap().starts_with("Tail") {
                    assert!(switch["stage"].as_str().unwrap().contains("Some("));
                    if tails.last() != Some(&count) {
                        tails.push(count);
                    }
                }
                if let Some(r) = b
                    .native_replacement_debug()
                    .filter(|r| r["reason"] == "Fainted")
                {
                    let index = r["party_index"].as_u64().unwrap();
                    if replacements.last() != Some(&index) {
                        assert_eq!(tails.last(), Some(&count));
                        replacements.push(index);
                    }
                }
            }
            if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                break;
            }
            let keys = input(b, id, true, frame);
            g.update(&keys);
        }
        let b = g.double_battle.as_ref().unwrap();
        assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
        assert_eq!(tails, [1, 2]);
        assert_eq!(replacements, [3, 4]);
        assert_eq!(b.slot_party_index[id / 2], 4);
        assert_eq!(b.action_finished_projection()["completed"], 4);
        assert!(b.action_switch_debug().is_none() && b.native_replacement_debug().is_none());
    }
}
