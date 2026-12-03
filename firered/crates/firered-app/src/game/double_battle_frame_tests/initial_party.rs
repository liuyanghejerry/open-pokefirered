//! Physical party IDs survive initial selection, normal input and settlement.
use super::*;

fn party(g: &FireRedGame) -> Vec<Mon> {
    let mut party: Vec<_> = [
        "BULBASAUR",
        "DRAGONITE",
        "STARMIE",
        "CHARMANDER",
        "ALAKAZAM",
        "MEWTWO",
    ]
    .iter()
    .map(|name| Mon::new(&g.pokedex, name, 80, &["PSYCHIC"]))
    .collect();
    for (i, mon) in party.iter_mut().enumerate() {
        mon.personality = 10000 + i as u32;
        mon.ability = Some("NONE".into());
        mon.ot_id = g.trainer_id;
    }
    party[0].is_egg = true;
    party[0].level = 100;
    party[1].hp = 0;
    party[1].level = 90;
    party[2].ability = Some("NATURAL_CURE".into());
    party[2].status = Some(StatusCondition::Poison);
    party[3].is_bad_egg = true;
    party[3].level = 100;
    party
}

#[test]
fn game_initial_party_slots_survive_switch_experience_and_battle_settlement() {
    let mut g = super::fixture(false, false);
    g.double_battle = None;
    g.party = party(&g);
    let before = g.party.clone();
    g.start_trainer_battle("YOUNG_COUPLE_LEA_JED");
    let b = g.double_battle.as_ref().unwrap();
    assert_eq!(b.slot_party_index, [2, 4]);
    assert_eq!(b.bench_order(), [2, 4, 0, 1, 3, 5]);
    assert_eq!(b.sent_in, [false, false, true, false, true, false]);
    assert_eq!(b.player[0].mon.species, "STARMIE");
    assert_eq!(b.player[1].mon.species, "ALAKAZAM");
    let mut saw_opening = false;
    let mut saw_switch = false;
    let mut saw_choice = false;
    let mut switched = false;
    for frame in 0..24_000 {
        let Some(b) = &g.double_battle else {
            break;
        };
        if let Some(o) = b.native_opening_debug() {
            assert_eq!(o["party_indexes"], serde_json::json!([2, 0, 4, 1]));
            saw_opening = true;
        }
        if let Some(r) = b.native_replacement_debug() {
            saw_switch = true;
            if r["phase"] == "WaitSwitchIn" {
                assert_eq!(b.slot_party_index, [5, 4]);
                assert_eq!(b.player[0].mon.species, "MEWTWO");
                assert!(matches!(
                    b.player_party[2].status,
                    None | Some(StatusCondition::None)
                ));
                switched = true;
            }
        }
        if matches!(b.phase, DPhase::Choose { .. }) {
            saw_choice = true;
        }
        if b.slot_party_index[0] == 5 {
            assert_eq!(b.sent_in, [false, false, true, false, true, true]);
        }
        let mut input = InputState::new();
        if frame % 2 == 0 && !party_transition_owns_input(b) {
            let button = if matches!(b.phase, DPhase::Choose { slot: 0 }) && !switched {
                if b.debug_phase() == "party" {
                    let target = b.bench_order().iter().position(|&id| id == 5).unwrap();
                    if b.cursor != target {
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
    assert!(saw_opening && saw_choice && saw_switch && switched);
    assert!(
        g.double_battle.is_none(),
        "{}",
        g.double_battle.as_ref().unwrap().studio_snapshot()
    );
    assert_eq!(g.battle_outcome, crate::battle::BattleOutcome::Won.code());
    for slot in [0, 1, 3] {
        assert_eq!(
            g.party[slot], before[slot],
            "unavailable physical party slot {slot}"
        );
    }
    assert!(matches!(
        g.party[2].status,
        None | Some(StatusCondition::None)
    ));
    assert_eq!(
        g.party[2].moves, before[2].moves,
        "the outgoing mon used no move"
    );
    for slot in [2, 4, 5] {
        assert!(g.party[slot].exp > before[slot].exp, "participant {slot}");
    }
    for slot in [4, 5] {
        assert!(
            g.party[slot].moves[0].1 < before[slot].moves[0].1,
            "PP returns to physical slot {slot}"
        );
    }
    assert_eq!(
        g.party.iter().map(|m| &m.species).collect::<Vec<_>>(),
        before.iter().map(|m| &m.species).collect::<Vec<_>>()
    );
}

#[test]
fn double_enemy_initial_slots_keep_reserves_and_intro_packets_in_original_order() {
    let mut g = super::fixture(false, false);
    let enemy = party(&g);
    let before = enemy.clone();
    g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "INITIAL_ENEMY",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    )));
    let b = g.double_battle.as_ref().unwrap();
    assert_eq!(
        b.enemy
            .iter()
            .map(|p| p.mon.species.as_str())
            .collect::<Vec<_>>(),
        ["STARMIE", "ALAKAZAM"]
    );
    for (slot, mon) in [0, 1, 3, 5].into_iter().zip(&b.enemy_bench) {
        assert_eq!(mon, &before[slot]);
    }
    let mut reached = false;
    for frame in 0..3000 {
        if let Some(o) = g.double_battle.as_ref().unwrap().native_opening_debug() {
            assert_eq!(o["party_indexes"], serde_json::json!([0, 2, 1, 4]));
            if o["text"]["waiting_new_ab"] == true {
                let bar = o["party_summary"]["bars"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|b| b["y"] == 40)
                    .unwrap();
                let mut balls = bar["balls"].as_array().unwrap().clone();
                balls.sort_by_key(|ball| std::cmp::Reverse(ball["x"].as_i64().unwrap()));
                let tiles: Vec<_> = balls.iter().map(|b| b["tile"].as_u64().unwrap()).collect();
                // CreatePartyStatusSummarySprites counts valid rows, then
                // uses that count as its empty tail boundary without packing
                // holes. Keep the original odd Egg-in-the-middle display.
                assert_eq!(tiles, [0, 3, 2, 0, 1, 1]);
                assert!(g.dex_seen.iter().any(|s| s == "STARMIE"));
                assert!(g.dex_seen.iter().any(|s| s == "ALAKAZAM"));
                assert!(g
                    .dex_seen
                    .iter()
                    .all(|s| s != "MEWTWO" && s != "CHARMANDER" && s != "BULBASAUR"));
                reached = true;
                break;
            }
        }
        let input = InputState::new();
        g.update(&input);
        assert!(frame < 2999);
    }
    assert!(reached);
}

#[test]
fn tower_double_admission_rejects_eggs_and_scales_from_non_egg_levels_including_faints() {
    for kind in 0..4 {
        let mut g = super::fixture(false, false);
        g.double_battle = None;
        let mut members = party(&g);
        if kind < 3 {
            members = vec![
                members[2].clone(),
                members[if kind == 0 {
                    0
                } else if kind == 1 {
                    3
                } else {
                    1
                }]
                .clone(),
            ];
        }
        g.party = members;
        g.tower = Some(firered_data::trainer_tower::TowerChallenge::start(1));
        let mut run = ScriptRun {
            ram: Default::default(),
            engine: ScriptEngine::Legacy,
            label: "TrainerTower_EventScript_Owner".into(),
            owner: None,
            frames: vec![],
            last_trainer: None,
            text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        g.vars.set(
            "VAR_0x8004",
            firered_data::trainer_tower::FUNC_CHECK_DOUBLES,
        );
        g.call_trainer_tower_func(&mut run);
        assert_eq!(g.vars.get("VAR_RESULT"), if kind < 3 { 2 } else { 0 });
        g.start_tower_battle(0);
        assert!(
            g.battle.is_none(),
            "a refused double must not turn into a single battle"
        );
        if kind < 3 {
            assert!(g.double_battle.is_none());
            assert!(!g.tower_timer_running);
            g.start_trainer_battle("YOUNG_COUPLE_LEA_JED");
            assert!(g.double_battle.is_none() && g.trainer_intro.is_none());
            assert!(!g.trainer_party_ot_pending);
        } else {
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(b.slot_party_index, [2, 4]);
            assert!(
                b.enemy.iter().all(|m| m.mon.level == 90),
                "fainted level 90 counts; level 100 Eggs do not"
            );
        }
    }
}
