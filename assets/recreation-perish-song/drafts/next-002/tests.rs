use super::*;

fn original_rows() -> &'static Vec<serde_json::Value> {
    static ROWS: std::sync::OnceLock<Vec<serde_json::Value>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../assets/recreation-perish-song/oracle/original-001/expected.jsonl"
        ))
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
    })
}
fn board(d: &Pokedex) -> Battle {
    let mut b = Battle::new(
        d,
        vec![Mon::new(d, "SNORLAX", 50, &["PERISH_SONG", "SPLASH"])],
        "PIDGEY",
        4,
        7,
    );
    b.player.ability = None;
    b.enemy.ability = None;
    b.player.held_item = None;
    b.enemy.held_item = None;
    b.player.hp = 100;
    b.player.max_hp = 100;
    b.enemy.hp = 101;
    b.enemy.max_hp = 101;
    b.player.speed = 999;
    b.enemy.speed = 1;
    b.party[0] = b.player.clone();
    b
}
fn seed_native(b: &mut Battle, row: &serde_json::Value) {
    for player in [true, false] {
        let mon = &row["mons"][usize::from(!player)];
        let active = mon["status3"].as_u64().unwrap() & 32 != 0;
        let counter = if active {
            mon["timer"].as_u64().unwrap() as u8 + 1
        } else {
            0
        };
        let ability = (mon["ability"] == 43).then(|| "SOUNDPROOF".to_string());
        let hp = mon["hp"].as_u64().unwrap() as u16;
        if player {
            b.player_perish = counter;
            b.player.ability = ability;
            b.player.hp = hp;
        } else {
            b.enemy_perish = counter;
            b.enemy.ability = ability;
            b.enemy.hp = hp;
        }
    }
}
fn compare_projected_counters(b: &Battle, row: &serde_json::Value) {
    for (i, encoded) in [b.player_perish, b.enemy_perish].into_iter().enumerate() {
        let native = &row["mons"][i];
        let active = native["status3"].as_u64().unwrap() & 32 != 0;
        assert_eq!(encoded > 0, active, "case{} side{i}", row["case"]);
        if active {
            assert_eq!(
                encoded - 1,
                native["timer"].as_u64().unwrap() as u8,
                "case{} side{i}",
                row["case"]
            );
        }
    }
}

#[test]
fn original_complete_command_4096_two_battler_vectors_match_actual_application_leaf() {
    let d = Pokedex::load();
    let mut b = board(&d);
    let mut cases = 0;
    for pair in original_rows().windows(2) {
        let before = &pair[0];
        let after = &pair[1];
        if before["kind"] != "command" || before["count"] != 2 || before["result"] != -1 {
            continue;
        }
        assert_eq!(before["case"], after["case"]);
        seed_native(&mut b, before);
        let rng = (b.rng.state(), b.rng.calls());
        assert_eq!(
            b.try_set_perish_song(),
            after["command_failed"] == false,
            "case{}",
            before["case"]
        );
        compare_projected_counters(&b, after);
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        // Original pressure callback and native timerStartValue are preserved
        // in raw C proof. This compact host does not expose either as this
        // predicate's output; no claim that these two fields were compared.
        assert_eq!(after["pressure_calls"], 1);
        cases += 1;
    }
    assert_eq!(cases, 4096);
}

#[test]
fn original_complete_end_pass_requests_match_actual_leaf_for_representable_absence() {
    let d = Pokedex::load();
    let mut b = board(&d);
    let rows = original_rows();
    let mut cases = 0;
    let mut requests = 0;
    let mut at = 0;
    while at < rows.len() {
        let initial = &rows[at];
        let case = initial["case"].as_u64().unwrap();
        let start = at;
        while at < rows.len() && rows[at]["case"] == case {
            at += 1;
        }
        if initial["kind"] != "pass" {
            continue;
        }
        // Native source has a separate absent mask; current portable owner
        // maps an already-down side to absence. Keep every unrepresentable C
        // vector in evidence, and state the exact bridge subset here.
        let absent = initial["absent"].as_u64().unwrap();
        if (0..2).any(|i| ((absent >> i) & 1 != 0) != (initial["mons"][i]["hp"] == 0)) {
            continue;
        }
        seed_native(&mut b, initial);
        b.live_endturn_execution = true;
        for row in &rows[start + 1..at] {
            if !matches!(row["executed"].as_u64(), Some(1 | 2)) {
                continue;
            }
            let player = row["active_battler"] == 0;
            let count = row["prepared_value"].as_u64().unwrap() as u8;
            let before_hp = (b.player.hp, b.enemy.hp);
            let mut steps = Vec::new();
            b.ent_perish(&d, player, &mut steps);
            compare_projected_counters(&b, row);
            let name = if player {
                "SNORLAX".to_string()
            } else {
                b.foe_name()
            };
            assert_eq!(
                b.perish_count_caption(player, count),
                vec![
                    format!("{name}'s PERISH count"),
                    format!("fell to {count}!")
                ]
            );
            if count == 0 {
                assert!(
                    matches!(steps.first(),Some(Step::ArmSinglePerish {player:p,..}) if *p==player)
                );
                assert!(
                    matches!(steps.get(1),Some(Step::TrySingleResidualFaint {player:p}) if *p==player)
                );
            } else {
                assert!(
                    matches!(steps.first(),Some(Step::ShowText(t)) if t==&format!("{name}'s PERISH count\nfell to {count}!"))
                );
                assert_eq!(steps.len(), 1);
            }
            assert_eq!(
                (b.player.hp, b.enemy.hp),
                before_hp,
                "request leaf must not write HP before its real controller"
            );
            requests += 1;
        }
        cases += 1;
    }
    assert_eq!(cases, 200);
    assert_eq!(requests, 160);
}

#[test]
fn original_ai_128_vectors_require_active_native_zero_not_inactive_zero() {
    let d = Pokedex::load();
    let mut b = board(&d);
    let mut cases = 0;
    for line in include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-perish-song/oracle/original-ai-001/expected.jsonl"
    ))
    .lines()
    {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        b.enemy_perish = if row["active"] == true {
            row["timer"].as_u64().unwrap() as u8 + 1
        } else {
            0
        };
        assert_eq!(b.perish_song_needs_switch(), row["result"] == 1, "{row}");
        cases += 1;
    }
    assert_eq!(cases, 128);
}

#[test]
fn persistent_original_source_sequence_is_three_two_one_zero_then_inactive() {
    let d = Pokedex::load();
    let mut b = board(&d);
    b.live_endturn_execution = true;
    assert!(b.try_set_perish_song());
    assert_eq!((b.player_perish, b.enemy_perish), (4, 4));
    let expected: Vec<_> = original_rows()
        .iter()
        .filter(|r| {
            r["kind"] == "persistent-countdown" && matches!(r["executed"].as_u64(), Some(1 | 2))
        })
        .map(|r| {
            (
                r["active_battler"].as_u64().unwrap(),
                r["prepared_value"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        expected,
        vec![
            (0, 3),
            (1, 3),
            (0, 2),
            (1, 2),
            (0, 1),
            (1, 1),
            (0, 0),
            (1, 0)
        ]
    );
    for (side, count) in expected {
        let mut steps = Vec::new();
        b.ent_perish(&d, side == 0, &mut steps);
        if count != 0 {
            assert!(
                matches!(steps.first(),Some(Step::ShowText(t)) if t.contains(&format!("fell to {count}!")))
            );
        } else {
            assert!(matches!(steps.first(), Some(Step::ArmSinglePerish { .. })));
        }
    }
    assert_eq!((b.player_perish, b.enemy_perish), (0, 0));
    for player in [true, false] {
        let mut steps = Vec::new();
        b.ent_perish(&d, player, &mut steps);
        assert!(steps.is_empty());
    }
}

#[test]
fn partial_eligibility_succeeds_without_resetting_old_side_and_soundproof_is_independent() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut successes = 0;
    let mut failures = 0;
    for pair in original_rows().windows(2) {
        let input = &pair[0];
        let after = &pair[1];
        if input["kind"] != "command"
            || input["count"] != 2
            || input["result"] != -1
            || input["absent"] != 0
            || input["mons"][0]["hp"] != 100
            || input["mons"][1]["hp"] != 101
            || input["mons"][0]["timer"] != 1
            || input["mons"][1]["timer"] != 1
        {
            continue;
        }
        let mut b = board(&d);
        seed_native(&mut b, input);
        b.enemy_status = StatusCondition::Sleep(5);
        let steps = b.plan_turn(&d, &c, "PERISH_SONG");
        let success = after["command_failed"] == false;
        assert_eq!(steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:true,move_name,..} if move_name=="PERISH_SONG")),success);
        assert_eq!(
            steps
                .iter()
                .any(|s| matches!(s,Step::ShowText(t) if t=="But it failed!")),
            !success
        );
        if success {
            assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="All affected POKéMON will\nfaint in three turns!")));
            for (i, encoded) in [b.player_perish, b.enemy_perish].into_iter().enumerate() {
                let native = &after["mons"][i];
                let active = native["status3"].as_u64().unwrap() & 32 != 0;
                assert_eq!(
                    encoded,
                    if active {
                        native["timer"].as_u64().unwrap() as u8
                    } else {
                        0
                    },
                    "existing status is not reset before the end-pass"
                );
            }
            successes += 1;
        } else {
            failures += 1;
        }
    }
    assert!(successes > 0 && failures > 0);
}

#[test]
fn live_zero_waits_for_real_bar_data_ack_and_bypasses_substitute_without_bide_credit() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let idle = InputState::new();
    for player in [true, false] {
        let mut b = board(&d);
        let start = if player { b.player.hp } else { b.enemy.hp };
        b.player_sub = 77;
        b.enemy_sub = 73;
        b.bide_stored = 43;
        b.enemy_bide_stored = 47;
        b.script = vec![
            Step::ArmSinglePerish { player, start },
            Step::TrySingleResidualFaint { player },
            Step::FinishSinglePerish { player },
            Step::AdvanceSingleEndTurn {
                cursor: 52,
                order: [true, false],
                was_alive: [true, true],
            },
        ];
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
        let mut phases = [false; 7];
        let mut wrote = false;
        let mut faint = false;
        for _ in 0..2400 {
            if let Some(p) = b.single_residual {
                assert_eq!(p.kind, 5);
                if usize::from(p.phase) < phases.len() {
                    phases[usize::from(p.phase)] = true;
                }
                assert!(
                    b.move_anim.is_none(),
                    "Perish life has no Poison/Burn/status animation"
                );
                assert_eq!(
                    if player { b.player.hp } else { b.enemy.hp },
                    if p.phase < 6 { start } else { 0 }
                );
                if p.phase >= 6 {
                    wrote = true;
                }
                assert_eq!((b.player_sub,b.enemy_sub,b.bide_stored,b.enemy_bide_stored),(77,73,43,47),
                    "passive life damage bypasses substitute without credit; later faint cleanup may clear volatiles");
            }
            if b.single_faint.is_some() {
                assert!(wrote);
                faint = true;
            }
            if b.outcome.is_some() {
                break;
            }
            b.update(&d, &c, &idle);
        }
        assert!(phases[0] && phases[1] && phases[3] && phases[4] && phases[5] && phases[6]);
        assert!(!phases[2]);
        assert!(wrote && faint);
        assert_eq!(
            b.outcome,
            Some(if player {
                BattleOutcome::Lost
            } else {
                BattleOutcome::Won
            })
        );
    }
}

#[test]
fn live_perish_pass_uses_actual_saved_turn_order_in_both_directions() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let idle = InputState::new();
    for order in [[true, false], [false, true]] {
        let mut b = board(&d);
        b.player_perish = 4;
        b.enemy_perish = 4;
        b.script = vec![Step::AdvanceSingleEndTurn {
            cursor: 50,
            order,
            was_alive: [true, true],
        }];
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        let mut observed = Vec::new();
        let mut prior = (4, 4);
        for _ in 0..2400 {
            let counters = (b.player_perish, b.enemy_perish);
            if counters.0 != prior.0 {
                observed.push(true);
            }
            if counters.1 != prior.1 {
                observed.push(false);
            }
            prior = counters;
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            b.update(&d, &c, &idle);
        }
        assert_eq!(observed, order);
        assert_eq!((b.player_perish, b.enemy_perish), (3, 3));
        assert!(matches!(b.phase, BattlePhase::Menu));
    }
}

#[test]
fn live_fatal_pass_completes_faints_exp_replacements_and_native_combined_team_result() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let idle = InputState::new();
    let mut cases = 0;
    for line in include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-perish-song/oracle/original-teams-001/expected.jsonl"
    ))
    .lines()
    {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        let mask = row["perish_mask"].as_u64().unwrap() as u8;
        let backups = row["backup_mask"].as_u64().unwrap() as u8;
        let order = [row["order"][0] == 0, row["order"][1] == 0];
        let mut party = vec![Mon::new(&d, "SNORLAX", 50, &["SPLASH"])];
        if backups & 1 != 0 {
            party.push(Mon::new(&d, "RATTATA", 50, &["SPLASH"]));
        }
        let mut b = Battle::new(&d, party, "PIDGEY", 4, 7);
        b.player.ability = None;
        b.enemy.ability = None;
        b.player.held_item = None;
        b.enemy.held_item = None;
        b.player.hp = 100;
        b.player.max_hp = 100;
        b.enemy.hp = 101;
        b.enemy.max_hp = 101;
        b.party[0] = b.player.clone();
        b.is_trainer = backups & 2 != 0;
        if backups & 2 != 0 {
            b.enemy_queue.push(Mon::new(&d, "RATTATA", 4, &["SPLASH"]));
        }
        b.player_perish = if mask & 1 != 0 { 1 } else { 0 };
        b.enemy_perish = if mask & 2 != 0 { 1 } else { 0 };
        let before_turn = b.battle_turn;
        let before_exp = b.party.iter().map(|m| m.exp).sum::<u32>();
        b.script = vec![Step::AdvanceSingleEndTurn {
            cursor: 50,
            order,
            was_alive: [true, true],
        }];
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        let mut faints = Vec::new();
        let mut faint_live = false;
        let mut stopped = false;
        for _ in 0..12000 {
            if let Some(f) = b.single_faint.as_ref() {
                if !faint_live {
                    faints.push(!f.enemy);
                }
                faint_live = true;
            } else {
                faint_live = false;
            }
            if b.outcome.is_some() || matches!(b.phase, BattlePhase::Menu) {
                stopped = true;
                break;
            }
            b.update(&d, &c, &idle);
        }
        assert!(stopped, "full actual callback course timed out: {row}");
        let expected = match row["outcome"].as_u64().unwrap() {
            0 => None,
            1 => Some(BattleOutcome::Won),
            2 => Some(BattleOutcome::Lost),
            3 => Some(BattleOutcome::Drew),
            _ => unreachable!(),
        };
        assert_eq!(
            b.outcome, expected,
            "complete original checkteamslost fixture: {row}"
        );
        let expected_faints: Vec<_> = order
            .into_iter()
            .filter(|p| mask & if *p { 1 } else { 2 } != 0)
            .collect();
        assert_eq!(
            faints, expected_faints,
            "both native-zero scripts must finish in saved order before End: {row}"
        );
        assert_eq!((b.player_perish, b.enemy_perish), (0, 0));
        assert_eq!(
            b.battle_turn,
            before_turn + u32::from(expected.is_none()),
            "terminal pass does not increment native turn counter"
        );
        assert_eq!(
            b.fainted_enemies.len(),
            usize::from(mask & 2 != 0),
            "exactly one enemy EXP owner invocation"
        );
        if expected.is_none() {
            assert!(b.player.hp > 0 && b.enemy.hp > 0);
            if mask & 1 != 0 {
                assert_eq!(b.player.species, "RATTATA");
                assert!(b.party.iter().any(|m| m.species == "SNORLAX" && m.hp == 0));
            }
            if mask & 2 != 0 {
                assert_eq!(b.enemy.species, "RATTATA");
                assert!(b.enemy_queue.is_empty());
            }
        }
        if mask == 2 {
            assert!(
                b.party.iter().map(|m| m.exp).sum::<u32>() > before_exp,
                "living participants actually receive the enemy's EXP"
            );
        }
        cases += 1;
    }
    assert_eq!(cases, 32);
}
