use super::*;

fn multi_board(player_attacks: bool, name: &str) -> Battle {
    let d = Pokedex::load(); let mut b = board();
    b.player = Mon::new(&d, "RATTATA", 40, &[if player_attacks { name } else { "SPLASH" }]);
    b.enemy = Mon::new(&d, "RATTATA", 40, &[if player_attacks { "SPLASH" } else { name }]);
    b.player.ability = None; b.enemy.ability = None;
    b.player.hp = 20000; b.player.max_hp = 20000;
    b.enemy.hp = 20000; b.enemy.max_hp = 20000;
    b.player.speed = if player_attacks { 999 } else { 1 };
    b.enemy.speed = if player_attacks { 1 } else { 999 };
    if player_attacks { b.enemy.ability = Some("BATTLE_ARMOR".into()); }
    else { b.player.ability = Some("BATTLE_ARMOR".into()); }
    b
}

#[test]
fn single_multi_hit_series_uses_whole_power_last_record_and_per_hit_hp_endpoints() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut counts = [false; 6];
    for player_attacks in [false, true] {
        for name in ["DOUBLE_KICK", "DOUBLE_SLAP", "TWINEEDLE", "TRIPLE_KICK"] {
            for seed_case in 0..16u32 {
                let seed = seed_case.wrapping_mul(0x9e3779b9);
                let mut b = multi_board(player_attacks, name);
                if player_attacks { b.enemy_status = StatusCondition::Sleep(4); }
                else { b.player_status = StatusCondition::Sleep(4); }
                b.rng = EncounterRng::new(seed);
                let pp = if player_attacks { b.player.moves[0].1 } else { b.enemy.moves[0].1 };
                let mut rng = b.rng.clone(); advance_wild_turn_choice_rng(&mut rng, &[0]); rng.next(100);
                let count = if name == "DOUBLE_SLAP" {
                    let first = rng.next(4); if first < 2 { first + 2 } else { rng.next(4) + 2 }
                } else if name == "TRIPLE_KICK" { 3 } else { 2 };
                counts[count as usize] = true;
                let mut damage = Vec::new();
                for hit in 0..count {
                    let mut mv = d.move_(name).unwrap().clone();
                    if name == "TRIPLE_KICK" { if hit > 0 { rng.next(100); } mv.power = (hit + 1) as u8 * 10; }
                    let (a, ds, defender, def_stages) = if player_attacks {
                        (&b.player, &b.player_stages, &b.enemy, &b.enemy_stages)
                    } else { (&b.enemy, &b.enemy_stages, &b.player, &b.player_stages) };
                    let base = calc_damage_ctx(&d, &c, a, ds, StatusCondition::None, defender, def_stages, &mv).0;
                    damage.push(firered_data::damage_spread(base as u32, rng.next(16) as u8).max(1) as u16);
                }
                rng.next(100); // final seteffectwithchance, even with no secondary effect
                let steps = b.plan_turn(&d, &c, if player_attacks { name } else { "SPLASH" });
                let hp = if player_attacks { b.enemy.hp } else { b.player.hp };
                assert_eq!(hp, 20000 - damage.iter().sum::<u16>(), "{name} {player_attacks} {seed}");
                assert_eq!(if player_attacks { b.enemy_took_phys } else { b.player_took_phys }, *damage.last().unwrap());
                assert_eq!(if player_attacks { b.player.moves[0].1 } else { b.enemy.moves[0].1 }, pp - 1);
                let hits: Vec<_> = steps.iter().filter_map(|s| if let Step::MultiAttack { damage, first, before_hp, after_hp, .. } = s {
                    Some((*damage, *first, *before_hp, *after_hp))
                } else { None }).collect();
                assert_eq!(hits.len(), count as usize);
                let target = usize::from(player_attacks); let mut before = 20000;
                for (i, hit) in hits.iter().enumerate() {
                    assert_eq!(hit.0, damage[i]); assert_eq!(hit.1, i == 0);
                    assert_eq!(hit.2[target], before); before -= damage[i]; assert_eq!(hit.3[target], before);
                }
                assert_eq!(b.rng.next(65536), rng.next(65536));
                b.script = steps; b.script_pos = b.script.iter().position(|s| matches!(s, Step::MultiAttack { .. })).unwrap();
                b.apply_step_text(); assert_eq!(b.hp_show[target], Some(20000));
                assert_eq!(b.strike_hp_target[target], Some(20000 - damage[0]));
                assert!(b.message.join(" ").contains("used"));
                b.script_pos = b.script.iter().position(|s| matches!(s, Step::MultiAttack { first: false, .. })).unwrap();
                b.apply_step_text(); assert!(!b.message.join(" ").contains("used"));
                b.prompt();
                assert_eq!(b.hp_show, [None, None], "menu clears intermediate hit HP");
                assert_eq!(b.strike_hp_target, [None, None], "menu clears pending hit endpoints");
            }
        }
    }
    assert!(counts[2..=5].iter().all(|n| *n));
}

#[test]
fn single_multi_hit_replay_scrolls_each_endpoint_with_and_without_script() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for scripted in [false, true] {
        for player_attacks in [false, true] {
            let mut b = multi_board(player_attacks, "DOUBLE_KICK");
            b.player.max_hp = 200; b.enemy.max_hp = 200;
            let target = usize::from(player_attacks); let actor = 1 - target;
            if player_attacks { b.enemy.hp = 140; b.player.hp = 180; }
            else { b.player.hp = 140; b.enemy.hp = 180; }
            let name = if scripted { "DOUBLE_KICK" } else { "NO_ANIMATION_SCRIPT" };
            assert_eq!(firered_data::move_anims::MoveAnimsDb::shared().script_for(name).is_some(), scripted);
            b.script = (0..2).map(|hit| {
                let mut before = [200, 200]; let mut after = [200, 200];
                before[target] = 200 - hit * 30; after[target] = 170 - hit * 30;
                before[actor] = 200 - hit * 10; after[actor] = 190 - hit * 10;
                Step::MultiAttack { attacker_is_player: player_attacks, move_name: name.into(),
                    damage: 30, eff_x10: 10, missed: false, dyn_power: None,
                    first: hit == 0, remaining:(2-hit) as u8, before_hp: before, after_hp: after }
            }).chain(std::iter::once(Step::ShowText("next".into()))).collect();
            b.script_pos = 0; b.phase = BattlePhase::Resolving { t: 0 }; b.apply_step_text();
            let mut saw_bar = [false; 2];
            for _ in 0..4000 {
                let hit = b.script_pos;
                b.update(&d, &c, &InputState::new());
                if let Some((_, enemy)) = b.hit_anim {
                    assert_eq!(usize::from(enemy), target, "hit feedback belongs to the victim");
                    let (enemy_x, player_x, _, _) = b.debug_hit_offsets();
                    assert_eq!(if target == 0 { enemy_x } else { player_x }, 0);
                    assert_ne!(if target == 0 { player_x } else { enemy_x }, 0);
                }
                if hit < 2 && b.script_pos == hit {
                    if let Some((enemy, shown, endpoint)) = b.hp_anim {
                        assert_eq!(usize::from(enemy), target);
                        assert_eq!(endpoint, 170 - hit as u16 * 30, "one hit's endpoint");
                        assert!(shown >= endpoint as i32 && shown <= (200 - hit * 30) as i32);
                        assert_eq!(b.hp_show[actor].unwrap_or(if actor == 0 { b.player.hp } else { b.enemy.hp }),
                            190 - hit as u16 * 10, "contact damage stays at this hit's endpoint");
                        saw_bar[hit] = true;
                    }
                }
                if b.script_pos >= 2 { break; }
            }
            assert_eq!(saw_bar, [true, true], "both hits scroll: scripted={scripted}, player={player_attacks}");
            assert_eq!(b.script_pos, 2);
            assert!(b.hp_anim.is_none());
            assert_eq!(b.hp_show[target].unwrap_or(140), 140);
            assert!(b.strike_hp_target.iter().all(Option::is_none));
        }
    }
}

#[test]
fn single_draw_keeps_result_three_and_uses_local_loss_pages() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for actor in [false, true] {
        let mut b = multi_board(actor, "EXPLOSION");
        if actor { b.enemy.hp = 1; b.enemy_status = StatusCondition::Sleep(4); }
        else { b.player.hp = 1; b.player_status = StatusCondition::Sleep(4); }
        let steps = b.plan_turn(&d, &c, if actor { "EXPLOSION" } else { "SPLASH" });
        assert_eq!((b.player.hp, b.enemy.hp), (0, 0));
        assert!(steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::Drew))));
        assert!(!steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::Won | BattleOutcome::Lost))));
        b.script = steps; b.script_pos = b.script.iter().position(|s| matches!(s, Step::End(_))).unwrap();
        b.apply_step_text(); assert!(b.loss_shown); assert!(!b.victory_shown);
        b.script_pos = b.script.len() - 1; b.apply_step_text();
        assert_eq!(b.outcome, Some(BattleOutcome::Drew));
        assert_eq!(b.outcome.unwrap().code(), 3);
    }
    assert_eq!([BattleOutcome::Won.code(), BattleOutcome::Lost.code(), BattleOutcome::Drew.code(), BattleOutcome::Ran.code()], [1,2,3,4]);
}

#[test]
fn single_explosion_spends_user_hp_on_miss_immunity_and_protect_but_not_damp_or_sleep() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        for name in ["SELF_DESTRUCT", "EXPLOSION"] {
            let mut saw_miss = false;
            for case in 0..7 {
                for seed in 0..if case == 3 { 32 } else { 1 } {
                    let mut b = multi_board(player_attacks, name); b.rng = EncounterRng::new(seed);
                    if player_attacks { b.enemy_status = StatusCondition::Sleep(4); }
                    else { b.player_status = StatusCondition::Sleep(4); }
                    match case {
                        1 => { let t = if player_attacks { &mut b.enemy } else { &mut b.player };
                            t.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()]; }
                        2 => { if player_attacks { b.enemy.moves = vec![("PROTECT".into(), 20)]; b.enemy_status = StatusCondition::None; }
                            else { b.player.moves = vec![("PROTECT".into(), 20)]; b.player_status = StatusCondition::None; } }
                        3 => { if player_attacks { b.player_stages.accuracy = -6; } else { b.enemy_stages.accuracy = -6; } }
                        4 => { if player_attacks { b.enemy.ability = Some("DAMP".into()); } else { b.player.ability = Some("DAMP".into()); } }
                        5 => { if player_attacks { b.player.ability = Some("DAMP".into()); } else { b.enemy.ability = Some("DAMP".into()); } }
                        6 => { if player_attacks { b.player_status = StatusCondition::Sleep(4); } else { b.enemy_status = StatusCondition::Sleep(4); } }
                        _ => {},
                    }
                    let before = if player_attacks { b.player.hp } else { b.enemy.hp };
                    let pp = if player_attacks { b.player.moves[0].1 } else { b.enemy.moves[0].1 };
                    let steps = b.plan_turn(&d, &c, if player_attacks { name } else if case == 2 { "PROTECT" } else { "SPLASH" });
                    let hp = if player_attacks { b.player.hp } else { b.enemy.hp };
                    assert_eq!(hp, if case <= 3 { 0 } else { before }, "{name} player={player_attacks} case={case} seed={seed}");
                    assert_eq!(if player_attacks { b.player.moves[0].1 } else { b.enemy.moves[0].1 }, pp - u8::from(case != 6));
                    let drops: Vec<_> = steps.iter().enumerate().filter_map(|(i,s)| matches!(s, Step::ExplosionHpZero { .. }).then_some(i)).collect();
                    assert_eq!(drops.len(), usize::from(case <= 3));
                    let faints: Vec<_> = steps.iter().enumerate().filter_map(|(i,s)|
                        matches!(s, Step::Faint { enemy_fainted } if *enemy_fainted == !player_attacks).then_some(i)).collect();
                    assert_eq!(faints.len(), usize::from(case <= 3));
                    if case <= 3 {
                        assert!(drops[0] < faints[0]);
                        assert!(!steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "It blew itself up!")), "no invented result string");
                        if let Some(at) = steps.iter().position(|s| matches!(s, Step::Attack { move_name, .. } if move_name == name)) {
                            assert!(drops[0] < at);
                        }
                        b.script = steps.clone(); b.script_pos = drops[0]; b.apply_step_text();
                        assert_eq!(b.hp_show[usize::from(!player_attacks)], Some(0)); assert_eq!(b.step_beat, 0);
                    }
                    if case == 3 && steps.iter().any(|s| matches!(s, Step::Attack { missed: true, .. })) { saw_miss = true; }
                    if case == 1 { assert!(steps.iter().any(|s| matches!(s, Step::Attack { eff_x10: 0, .. }))); }
                }
            }
            assert!(saw_miss);
        }
    }
}

#[test]
fn single_explosion_resolves_both_faints_before_replacements_and_skips_remaining_move() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for actor in [false, true] {
        for target_faints in [false, true] {
            let base = multi_board(actor, "EXPLOSION");
            let enemy = base.enemy.clone();
            let mut b = Battle::new(&d, vec![base.player.clone(), Mon::new(&d, "PIDGEY", 40, &["SPLASH"])],
                &enemy.species, enemy.level, 0);
            b.enemy = enemy;
            b.is_trainer = true;
            b.admit_test_enemy(Mon::new(&d, "PIDGEY", 40, &["SPLASH"]));
            if actor { b.enemy.moves = vec![("TACKLE".into(), 35)]; if target_faints { b.enemy.hp = 1; } }
            else { b.player.moves = vec![("TACKLE".into(), 35)]; if target_faints { b.player.hp = 1; } }
            let steps = b.plan_turn(&d, &c, if actor { "EXPLOSION" } else { "TACKLE" });
            let faints: Vec<_> = steps.iter().filter_map(|s| if let Step::Faint { enemy_fainted } = s {
                Some(*enemy_fainted)
            } else { None }).collect();
            assert_eq!(faints, if target_faints { vec![actor, !actor] } else { vec![!actor] });
            assert!(!steps.iter().any(|s| matches!(s, Step::End(_))), "both parties have replacements");
            assert!(!steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "TACKLE")), "remaining action cannot attack a replacement");
            if target_faints || actor { assert!(steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. }))); }
            assert!(b.enemy.hp > 0, "enemy survivor or replacement stays alive");
        }
    }
}

#[test]
fn effectiveness_feedback_covers_quarter_and_quadruple_matchups() {
    for player_attacks in [false, true] {
        for (eff, se, line) in [
            (2, Some(firered_data::sfx::SE_NOT_EFFECTIVE), Some("It's not very effective…")),
            (5, Some(firered_data::sfx::SE_NOT_EFFECTIVE), Some("It's not very effective…")),
            (10, Some(firered_data::sfx::SE_EFFECTIVE), None),
            (20, Some(firered_data::sfx::SE_SUPER_EFFECTIVE), Some("It's super effective!")),
            (40, Some(firered_data::sfx::SE_SUPER_EFFECTIVE), Some("It's super effective!")),
            (0, None, None),
        ] {
            let mut b = multi_board(player_attacks, "TACKLE"); b.pending_sfx.clear();
            b.script = vec![Step::Attack { attacker_is_player: player_attacks,
                move_name: "TACKLE".into(), damage: if eff == 0 { 0 } else { 10 },
                eff_x10: eff, missed: false, dyn_power: None }];
            b.script_pos = 0; b.apply_step_text();
            assert_eq!(b.pending_sfx.iter().map(|s| s.id).collect::<Vec<_>>(), se.into_iter().collect::<Vec<_>>());
            if let Some(req) = b.pending_sfx.first() {
                assert_eq!(req.pan, Some(if player_attacks { crate::sfx::SOUND_PAN_TARGET } else { crate::sfx::SOUND_PAN_ATTACKER }));
            }
            if eff == 0 {
                assert!(b.strike_result.as_ref().unwrap()[0].starts_with("It doesn't affect"));
            } else {
                assert_eq!(b.strike_result, line.map(|t| vec![t.to_string()]));
            }
        }
    }
}

#[test]
fn single_multi_hit_prints_effectiveness_once_after_series_before_count_and_faint() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        for (types, line) in [
            (vec!["TYPE_NORMAL"], Some("It's super effective!")),
            (vec!["TYPE_NORMAL", "TYPE_ICE"], Some("It's super effective!")),
            (vec!["TYPE_POISON"], Some("It's not very effective…")),
            (vec!["TYPE_POISON", "TYPE_FLYING"], Some("It's not very effective…")),
            (vec!["TYPE_NORMAL", "TYPE_FLYING"], None),
        ] {
            for faint in [false, true] {
                let mut b = multi_board(player_attacks, "DOUBLE_KICK");
                let target = if player_attacks { &mut b.enemy } else { &mut b.player };
                target.type_ids = types.iter().map(|t| d.type_id(t).unwrap()).collect();
                if faint { target.hp = 1; }
                if player_attacks { b.enemy_status = StatusCondition::Sleep(4); }
                else { b.player_status = StatusCondition::Sleep(4); }
                let steps = b.plan_turn(&d, &c, if player_attacks { "DOUBLE_KICK" } else { "SPLASH" });
                let hits: Vec<_> = steps.iter().enumerate().filter_map(|(i,s)|
                    matches!(s, Step::MultiAttack { .. }).then_some(i)).collect();
                assert_eq!(hits.len(), if faint { 1 } else { 2 });
                let counts: Vec<_> = steps.iter().enumerate().filter_map(|(i,s)|
                    matches!(s, Step::ShowText(t) if t.starts_with("Hit ")).then_some(i)).collect();
                assert_eq!(counts.len(), 1); assert!(counts[0] > *hits.last().unwrap());
                if faint {
                    let at = steps.iter().position(|s| matches!(s, Step::Faint { .. })).unwrap();
                    assert!(counts[0] < at, "count precedes faint");
                }
                let results: Vec<_> = steps.iter().enumerate().filter_map(|(i,s)| {
                    if let Step::ShowText(t) = s {
                        if t == "It's super effective!" || t == "It's not very effective…" { return Some((i,t.as_str())); }
                    }
                    None
                }).collect();
                assert_eq!(results.len(), usize::from(line.is_some()));
                if let Some(line) = line {
                    assert_eq!(results[0].1, line);
                    assert!(results[0].0 > *hits.last().unwrap());
                    assert!(results[0].0 < counts[0], "result precedes count");
                }
                b.script = steps;
                for at in hits {
                    b.script_pos = at; b.apply_step_text();
                    assert!(b.strike_result.is_none(), "no per-hit result page");
                }
                b.script_pos = counts[0]; b.apply_step_text();
                assert_eq!(b.message, [format!("Hit {} time(s)!", if faint { 1 } else { 2 }), String::new()]);
            }
        }
    }
}

#[test]
fn single_multi_hit_breaks_substitute_then_counter_uses_last_body_hit() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        let mut b = multi_board(player_attacks, "DOUBLE_KICK");
        if player_attacks { b.enemy.moves = vec![("COUNTER".into(), 20)]; b.enemy_sub = 1; }
        else { b.player.moves = vec![("COUNTER".into(), 20)]; b.player_sub = 1; }
        let steps = b.plan_turn(&d, &c, if player_attacks { "DOUBLE_KICK" } else { "COUNTER" });
        assert_eq!((b.player_sub, b.enemy_sub), (0, 0));
        let body = 20000 - if player_attacks { b.enemy.hp } else { b.player.hp };
        assert!(body > 0); assert_eq!(if player_attacks { b.enemy_took_phys } else { b.player_took_phys }, body);
        assert_eq!(if player_attacks { b.player.hp } else { b.enemy.hp }, 20000 - body * 2);
        let hits: Vec<_> = steps.iter().filter(|s| matches!(s, Step::MultiAttack { .. })).collect();
        assert_eq!(hits.len(), 2);
        if let Step::MultiAttack { before_hp, after_hp, .. } = hits[0] {
            assert_eq!(before_hp[usize::from(player_attacks)], after_hp[usize::from(player_attacks)]);
        }
    }
}

#[test]
fn single_multi_hit_stops_at_faint_endure_and_rough_skin() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        for gate in 0..3 {
            let mut b = multi_board(player_attacks, "DOUBLE_KICK");
            if player_attacks {
                if gate == 2 { b.player.hp = 1; b.enemy.ability = Some("ROUGH_SKIN".into()); }
                else { b.enemy.hp = 1; }
                b.enemy.moves = vec![(if gate == 1 { "ENDURE" } else { "SPLASH" }.into(), 20)];
            } else {
                if gate == 2 { b.enemy.hp = 1; b.player.ability = Some("ROUGH_SKIN".into()); }
                else { b.player.hp = 1; }
                b.player.moves = vec![(if gate == 1 { "ENDURE" } else { "SPLASH" }.into(), 20)];
            }
            let steps = b.plan_turn(&d, &c, if player_attacks { "DOUBLE_KICK" } else if gate == 1 { "ENDURE" } else { "SPLASH" });
            assert_eq!(steps.iter().filter(|s| matches!(s, Step::MultiAttack { .. })).count(), 1);
            if gate == 0 {
                assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 0);
                let count = steps.iter().position(|s| matches!(s, Step::ShowText(t) if t == "Hit 1 time(s)!")).unwrap();
                let faint = steps.iter().position(|s| matches!(s, Step::Faint { .. })).unwrap(); assert!(count < faint);
            }
            if gate == 1 { assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 1); }
            if gate == 2 {
                assert_eq!(if player_attacks { b.player.hp } else { b.enemy.hp }, 0);
                assert!(!steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.starts_with("Hit "))));
            }
        }
    }
}

#[test]
fn single_triple_kick_rolls_per_hit_and_stops_on_miss() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut counts = [false; 4];
    for player_attacks in [false, true] {
        for seed_case in 0..32u32 {
            let seed = seed_case.wrapping_mul(0x9e3779b9);
            let mut b = multi_board(player_attacks, "TRIPLE_KICK");
            if player_attacks { b.player_stages.accuracy = 0; b.enemy_status = StatusCondition::Sleep(4); }
            else { b.enemy_stages.accuracy = 0; b.player_status = StatusCondition::Sleep(4); }
            b.rng = EncounterRng::new(seed); let mut rng = b.rng.clone(); advance_wild_turn_choice_rng(&mut rng, &[0]);
            let pp = if player_attacks { b.player.moves[0].1 } else { b.enemy.moves[0].1 };
            let mut total = 0; let mut landed = 0;
            for hit in 1..=3 {
                if rng.next(100) >= 90 { break; }
                let mut mv = d.move_("TRIPLE_KICK").unwrap().clone(); mv.power = hit * 10;
                let (a, ast, target, dst) = if player_attacks {
                    (&b.player, &b.player_stages, &b.enemy, &b.enemy_stages)
                } else { (&b.enemy, &b.enemy_stages, &b.player, &b.player_stages) };
                let base = calc_damage_ctx(&d, &c, a, ast, StatusCondition::None, target, dst, &mv).0;
                total += firered_data::damage_spread(base as u32, rng.next(16) as u8).max(1) as u16;
                landed += 1;
            }
            rng.next(100); counts[landed] = true;
            let steps = b.plan_turn(&d, &c, if player_attacks { "TRIPLE_KICK" } else { "SPLASH" });
            assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 20000 - total);
            assert_eq!(if player_attacks { b.player.moves[0].1 } else { b.enemy.moves[0].1 }, pp - 1);
            assert_eq!(steps.iter().filter(|s| matches!(s, Step::MultiAttack { missed: false, .. })).count(), landed);
            assert_eq!(steps.iter().any(|s| matches!(s, Step::MultiAttack { missed: true, .. })), landed == 0);
            assert_eq!(b.rng.next(65536), rng.next(65536));
        }
    }
    assert!(counts.iter().all(|v| *v));
}

#[test]
fn single_twineedle_checks_poison_once_at_end_and_respects_blockers() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut poisoned = false;
    for player_attacks in [false, true] {
        for gate in 0..7 {
            for seed_case in 0..16u32 {
                let seed = seed_case.wrapping_mul(0x9e3779b9);
                let mut b = multi_board(player_attacks, "TWINEEDLE");
                let target = if player_attacks { &mut b.enemy } else { &mut b.player };
                target.ability = match gate { 1 => Some("SHIELD_DUST".into()),
                    2 => Some("IMMUNITY".into()), 6 => Some("SYNCHRONIZE".into()), _ => Some("BATTLE_ARMOR".into()) };
                if gate == 4 { target.type_ids = vec![d.type_id("TYPE_STEEL").unwrap()]; }
                if player_attacks { if gate == 3 { b.enemy_safeguard = 5; } if gate == 5 { b.enemy_sub = 10000; } }
                else { if gate == 3 { b.player_safeguard = 5; } if gate == 5 { b.player_sub = 10000; } }
                b.rng = EncounterRng::new(seed);
                let mut rng = b.rng.clone(); advance_wild_turn_choice_rng(&mut rng, &[0]); rng.next(100); rng.next(16); rng.next(16);
                let poison = rng.next(100) <= 20 && gate == 0;
                let steps = b.plan_turn(&d, &c, if player_attacks { "TWINEEDLE" } else { "SPLASH" });
                let target_poisoned = matches!(if player_attacks { b.enemy_status } else { b.player_status }, StatusCondition::Poison);
                if gate == 6 {
                    assert_eq!(matches!(if player_attacks { b.player_status } else { b.enemy_status }, StatusCondition::Poison), target_poisoned);
                } else { assert_eq!(target_poisoned, poison); }
                assert_eq!(steps.iter().filter(|s| matches!(s, Step::MultiAttack { .. })).count(), 2);
                if gate == 0 { assert_eq!(b.rng.next(65536), rng.next(65536)); poisoned |= poison; }
                if gate == 5 { assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 20000); }
            }
        }
    }
    assert!(poisoned);
}

#[test]
fn single_fixed_foresight_uses_identified_types_for_wonder_guard() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        for (name, amount) in [("SONIC_BOOM", 20), ("SUPER_FANG", 500),
            ("SEISMIC_TOSS", 40), ("ENDEAVOR", 980)] {
            for guard in [false, true] {
                let mut b = board();
                b.player = Mon::new(&d, "RATTATA", 40, &[name, "SPLASH"]);
                b.player.ability = None;
                b.enemy.moves = vec![(if player_attacks { "SPLASH" } else { name }.into(), 20)];
                b.player.hp = if player_attacks { 20 } else { 1000 }; b.player.max_hp = 1000;
                b.enemy.hp = if player_attacks { 1000 } else { 20 }; b.enemy.max_hp = 1000;
                let target = if player_attacks { &mut b.enemy } else { &mut b.player };
                target.type_ids = vec![d.type_id("TYPE_GHOST").unwrap(), d.type_id("TYPE_NORMAL").unwrap()];
                target.ability = guard.then(|| "WONDER_GUARD".into());
                if player_attacks { b.enemy_foresight = true; } else { b.player_foresight = true; }
                b.plan_turn(&d, &c, if player_attacks { name } else { "SPLASH" });
                let expected = if guard && name != "SEISMIC_TOSS" { 1000 } else { 1000 - amount };
                assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, expected,
                    "{name}, player {player_attacks}, guard {guard}");
            }
        }
    }
}

#[test]
fn single_fixed_wonder_guard_waits_for_accuracy_without_damage_rng() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        for (name, accuracy, ty) in [("SONIC_BOOM", 29, "TYPE_NORMAL"),
            ("SUPER_FANG", 29, "TYPE_NORMAL"), ("DRAGON_RAGE", 33, "TYPE_NORMAL"),
            ("SEISMIC_TOSS", 33, "TYPE_POISON"), ("NIGHT_SHADE", 33, "TYPE_WATER")] {
            let mut missed = false; let mut landed = false;
            for seed in 0..16 {
                let mut b = board();
                b.player = Mon::new(&d, "RATTATA", 40, &[name, "SPLASH"]);
                b.player.ability = None;
                b.enemy.moves = vec![(if player_attacks { "SPLASH" } else { name }.into(), 20)];
                b.player.hp = 1000; b.player.max_hp = 1000;
                b.enemy.hp = 1000; b.enemy.max_hp = 1000;
                let target = if player_attacks { &mut b.enemy } else { &mut b.player };
                target.type_ids = vec![d.type_id(ty).unwrap()]; target.ability = Some("WONDER_GUARD".into());
                b.player.speed = if player_attacks { 999 } else { 1 };
                b.enemy.speed = if player_attacks { 1 } else { 999 };
                if player_attacks { b.player_stages.accuracy = -6; b.enemy_status = StatusCondition::Sleep(4); }
                else { b.enemy_stages.accuracy = -6; b.player_status = StatusCondition::Sleep(4); }
                b.rng = EncounterRng::new(seed);
                let mut expected = b.rng.clone(); advance_wild_turn_choice_rng(&mut expected, &[0]);
                let hit = expected.next(100) < accuracy;
                let steps = b.plan_turn(&d, &c, if player_attacks { name } else { "SPLASH" });
                assert_eq!((b.player.hp, b.enemy.hp), (1000, 1000), "{name} {player_attacks} {seed}");
                assert_eq!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t)
                    if t == "damage with WONDER GUARD!")), hit, "{name} {player_attacks} {seed}");
                assert_eq!(b.rng.next(65536), expected.next(65536));
                missed |= !hit; landed |= hit;
            }
            assert!(missed && landed);
        }
    }
}

fn reflection_board(player_reflects: bool, mirror: bool) -> Battle {
    let d = Pokedex::load();
    let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
    let hit = if mirror { "DRAGON_RAGE" } else { "SEISMIC_TOSS" };
    let mut b = board();
    b.player = Mon::new(&d, "RATTATA", 40, &[reflect, hit, "SPLASH"]);
    b.player.ability = None;
    b.player.hp = 5000; b.player.max_hp = 5000;
    b.enemy.hp = 5000; b.enemy.max_hp = 5000;
    b.player.speed = if player_reflects { 1 } else { 999 };
    b.enemy.speed = if player_reflects { 999 } else { 1 };
    b.enemy.moves = vec![(if player_reflects { hit } else { reflect }.into(), 20)];
    b
}

#[test]
fn single_reflections_use_fixed_damage_immunity_and_wonder_guard_rules() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_reflects in [false, true] {
        for mirror in [false, true] {
            for kind in 0..6 {
                let mut b = reflection_board(player_reflects, mirror);
                let target = if player_reflects { &mut b.enemy } else { &mut b.player };
                let target_type = match kind {
                    1 => if mirror { "TYPE_DARK" } else { "TYPE_GHOST" },
                    2 | 3 => if mirror { "TYPE_FIGHTING" } else { "TYPE_ROCK" },
                    4 => "TYPE_STEEL",
                    _ => "TYPE_NORMAL",
                };
                target.type_ids = vec![d.type_id(target_type).unwrap()];
                if kind == 3 || kind == 4 { target.ability = Some("WONDER_GUARD".into()); }
                if kind == 5 { target.ability = Some("PRESSURE".into()); }
                b.player_reflect = 5; b.enemy_reflect = 5;
                b.player_light_screen = 5; b.enemy_light_screen = 5;
                b.player_focus = true; b.enemy_focus = true;
                let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
                let hit = if mirror { "DRAGON_RAGE" } else { "SEISMIC_TOSS" };
                let pp_before = if player_reflects { b.player.moves[0].1 } else { b.enemy.moves[0].1 };
                let steps = b.plan_turn(&d, &c, if player_reflects { reflect } else { hit });
                let expected = if kind == 1 || (mirror && kind == 4) { 5000 } else { 4920 };
                assert_eq!(if player_reflects { b.enemy.hp } else { b.player.hp }, expected,
                    "{reflect}, player {player_reflects}, kind {kind}");
                assert_eq!(steps.iter().filter(|s| matches!(s, Step::Attack { move_name, .. }
                    if move_name == reflect)).count(), 1);
                assert_eq!(if player_reflects { b.player.moves[0].1 } else { b.enemy.moves[0].1 },
                    pp_before - if kind == 5 { 2 } else { 1 });
            }
        }
    }
}

#[test]
fn single_reflections_hit_substitute_without_spilling_and_counter_respects_foresight() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_reflects in [false, true] {
        for mirror in [false, true] {
            let mut b = reflection_board(player_reflects, mirror);
            if player_reflects { b.enemy_sub = 1; } else { b.player_sub = 1; }
            let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
            let hit = if mirror { "DRAGON_RAGE" } else { "SEISMIC_TOSS" };
            b.plan_turn(&d, &c, if player_reflects { reflect } else { hit });
            assert_eq!(if player_reflects { b.enemy.hp } else { b.player.hp }, 5000);
            assert_eq!((b.player_sub, b.enemy_sub), (0, 0));
        }
        let mut b = reflection_board(player_reflects, false);
        if player_reflects {
            b.enemy.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()]; b.enemy_foresight = true;
        } else {
            b.player.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()]; b.player_foresight = true;
        }
        b.plan_turn(&d, &c, if player_reflects { "COUNTER" } else { "SEISMIC_TOSS" });
        assert_eq!(if player_reflects { b.enemy.hp } else { b.player.hp }, 4920);
    }
}

#[test]
fn single_failed_reflections_skip_pressure_accuracy_and_animation() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_reflects in [false, true] {
        for mirror in [false, true] {
            let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
            let mut expected_rng = None;
            for pressure in [false, true] {
                let mut b = reflection_board(player_reflects, mirror);
                if player_reflects {
                    b.enemy.moves = vec![("SPLASH".into(), 20)];
                    b.enemy.ability = pressure.then(|| "PRESSURE".into());
                } else { b.player.ability = pressure.then(|| "PRESSURE".into()); }
                let before = if player_reflects { b.player.moves[0].1 } else { b.enemy.moves[0].1 };
                let steps = b.plan_turn(&d, &c, if player_reflects { reflect } else { "SPLASH" });
                assert_eq!(if player_reflects { b.player.moves[0].1 } else { b.enemy.moves[0].1 }, before - 1);
                assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")));
                assert!(!steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == reflect)));
                let mut rng = EncounterRng::new(23); advance_wild_turn_choice_rng(&mut rng, &[0]);
                let next = b.rng.next(65536);
                assert_eq!(next, rng.next(65536), "no failed-reflection accuracy roll");
                if let Some(expected) = expected_rng { assert_eq!(next, expected); }
                expected_rng = Some(next);
            }
        }
    }
}

#[test]
fn single_reflections_use_focus_band_and_shared_faint_pipeline() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_reflects in [false, true] {
        for mirror in [false, true] {
            let mut saved = false; let mut fainted = false;
            for seed in 0..32 {
                let mut b = reflection_board(player_reflects, mirror);
                b.rng = EncounterRng::new(seed);
                let target = if player_reflects { &mut b.enemy } else { &mut b.player };
                target.hp = 1; target.held_item = Some("FOCUS_BAND".into());
                let mut rng = EncounterRng::new(seed);
                advance_wild_turn_choice_rng(&mut rng, &[0]); // Native one-slot wild choice
                rng.next(100); rng.next(100); // incoming hit, reflection
                let survives = rng.next(100) < 10;
                let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
                let hit = if mirror { "DRAGON_RAGE" } else { "SEISMIC_TOSS" };
                let steps = b.plan_turn(&d, &c, if player_reflects { reflect } else { hit });
                let target = if player_reflects { &b.enemy } else { &b.player };
                assert_eq!(target.hp, if survives { 1 } else { 0 });
                assert_eq!(target.held_item.as_deref(), Some("FOCUS_BAND"));
                assert_eq!(steps.iter().any(|s| matches!(s, Step::Faint { enemy_fainted }
                    if *enemy_fainted == player_reflects)), !survives);
                assert_eq!(steps.iter().any(|s| matches!(s, Step::ShowText(t)
                    if t == "The FOCUS BAND saved it!")), survives);
                saved |= survives; fainted |= !survives;
            }
            assert!(saved && fainted);
        }
    }
}

#[test]
fn single_reflections_roll_accuracy_without_crit_or_damage_variance() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_reflects in [false, true] {
        for mirror in [false, true] {
            let mut missed = false; let mut landed = false;
            for seed in 0..32 {
                let mut b = reflection_board(player_reflects, mirror);
                b.rng = EncounterRng::new(seed);
                if player_reflects { b.player_stages.accuracy = -6; }
                else { b.enemy_stages.accuracy = -6; }
                let mut rng = EncounterRng::new(seed);
                advance_wild_turn_choice_rng(&mut rng, &[0]); rng.next(100);
                let hit = rng.next(100) < 33; // stage -6 = 3/9 accuracy
                let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
                let strike = if mirror { "DRAGON_RAGE" } else { "SEISMIC_TOSS" };
                let steps = b.plan_turn(&d, &c, if player_reflects { reflect } else { strike });
                assert_eq!(if player_reflects { b.enemy.hp } else { b.player.hp }, if hit { 4920 } else { 5000 });
                assert!(steps.iter().any(|s| matches!(s, Step::Attack { move_name, missed, .. }
                    if move_name == reflect && *missed == !hit)));
                assert_eq!(b.rng.next(65536), rng.next(65536));
                missed |= !hit; landed |= hit;
            }
            assert!(missed && landed);
        }
    }
}

#[test]
fn single_counter_records_current_body_hit_and_clears_next_turn() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_counters in [false, true] {
        let mut b = board();
        b.player = Mon::new(&d, "RATTATA", 40, &["COUNTER", "TACKLE", "SPLASH"]);
        b.player.ability = None;
        b.player.hp = 5000; b.player.max_hp = 5000;
        b.enemy.hp = 5000; b.enemy.max_hp = 5000;
        b.player.speed = if player_counters { 1 } else { 999 };
        b.enemy.speed = if player_counters { 999 } else { 1 };
        b.enemy.moves = vec![(if player_counters { "TACKLE" } else { "COUNTER" }.into(), 20)];
        b.plan_turn(&d, &c, if player_counters { "COUNTER" } else { "TACKLE" });
        let (hit, reflected, record) = if player_counters {
            (5000 - b.player.hp, 5000 - b.enemy.hp, b.player_took_phys)
        } else {
            (5000 - b.enemy.hp, 5000 - b.player.hp, b.enemy_took_phys)
        };
        assert!(hit > 0);
        assert_eq!(record, hit);
        assert_eq!(reflected, hit * 2);
        let hp = (b.player.hp, b.enemy.hp);
        b.enemy.moves = vec![(if player_counters { "SPLASH" } else { "COUNTER" }.into(), 20)];
        b.plan_turn(&d, &c, if player_counters { "COUNTER" } else { "SPLASH" });
        assert_eq!((b.player.hp, b.enemy.hp), hp);
        assert_eq!((b.player_took_phys, b.enemy_took_phys), (0, 0));
    }
}

#[test]
fn single_counter_does_not_record_broken_substitute_damage() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_counters in [false, true] {
        let mut b = board();
        b.player = Mon::new(&d, "RATTATA", 40, &["COUNTER", "TACKLE"]);
        b.player.ability = None;
        b.player.hp = 5000; b.player.max_hp = 5000;
        b.enemy.hp = 5000; b.enemy.max_hp = 5000;
        if player_counters { b.player_sub = 1; } else { b.enemy_sub = 1; }
        b.enemy.moves = vec![(if player_counters { "TACKLE" } else { "COUNTER" }.into(), 20)];
        b.plan_turn(&d, &c, if player_counters { "COUNTER" } else { "TACKLE" });
        assert_eq!((b.player_sub, b.enemy_sub), (0, 0));
        assert_eq!((b.player.hp, b.enemy.hp), (5000, 5000));
        assert_eq!((b.player_took_phys, b.enemy_took_phys), (0, 0));
    }
}

#[test]
fn single_special_damage_record_uses_hp_after_endure() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_endures in [false, true] {
        let mut b = board();
        b.player = Mon::new(&d, "RATTATA", 40, &["ENDURE", "DRAGON_RAGE"]);
        b.player.ability = None;
        b.player.hp = if player_endures { 20 } else { 5000 };
        b.player.max_hp = 5000;
        b.enemy.hp = if player_endures { 5000 } else { 20 };
        b.enemy.max_hp = 5000;
        b.enemy.moves = vec![(if player_endures { "DRAGON_RAGE" } else { "ENDURE" }.into(), 20)];
        b.plan_turn(&d, &c, if player_endures { "ENDURE" } else { "DRAGON_RAGE" });
        assert_eq!(if player_endures { b.player.hp } else { b.enemy.hp }, 1);
        assert_eq!(if player_endures { b.player_took_special } else { b.enemy_took_special }, 19);
    }
}

#[test]
fn single_switch_preserves_turn_damage_records_like_rom() {
    for (player, baton) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut b = board();
        b.player_took_phys = 11; b.player_took_special = 12;
        b.enemy_took_phys = 21; b.enemy_took_special = 22;
        // SwitchInClearSetData clears DisableStruct and last-move fields,
        // but leaves ProtectStruct's per-turn damage records untouched.
        b.switch_in_clear(player, baton);
        assert_eq!((b.player_took_phys, b.player_took_special), (11, 12));
        assert_eq!((b.enemy_took_phys, b.enemy_took_special), (21, 22));
    }
}

fn board() -> Battle {
    let d = Pokedex::load();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "RATTATA", 40,
        &["SUPER_FANG", "ENDURE"])], "RATTATA", 40, 23);
    b.player.ability = None; b.enemy.ability = None;
    b.player_stages.accuracy = 6; b.enemy_stages.accuracy = 6;
    b
}

#[test]
fn single_fang_one_hp_bypasses_endure_and_band_for_both_sides() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        let mut next_rng = None;
        for band in [false, true] {
            let mut b = board();
            let target = if player_attacks { &mut b.enemy } else { &mut b.player };
            target.hp = 1;
            target.held_item = band.then(|| "FOCUS_BAND".into());
            b.enemy.moves = vec![(if player_attacks { "ENDURE" } else { "SUPER_FANG" }.into(), 20)];
            let steps = b.plan_turn(&d, &c, if player_attacks { "SUPER_FANG" } else { "ENDURE" });
            assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 0);
            assert!(!steps.iter().any(|s| matches!(s, Step::ShowText(t)
                if t.contains("endured the hit") || t.contains("BAND saved"))));
            let value = b.rng.next(65536);
            if let Some(expected) = next_rng { assert_eq!(value, expected); }
            next_rng = Some(value);
        }
    }
}

#[test]
fn single_fang_ignores_reflect_and_respects_ghost_immunity() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        for immune in [false, true] {
            let mut b = board();
            b.enemy.moves = vec![(if player_attacks { "SPLASH" } else { "SUPER_FANG" }.into(), 20)];
            let target = if player_attacks { &mut b.enemy } else { &mut b.player };
            target.hp = 101; target.max_hp = 101;
            if immune { target.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()]; }
            b.player_reflect = 5; b.enemy_reflect = 5;
            b.plan_turn(&d, &c, if player_attacks { "SUPER_FANG" } else { "SPLASH" });
            assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp },
                if immune { 101 } else { 51 });
        }
    }
}

#[test]
fn single_fixed_damage_both_sides_ignore_screens_and_type_multipliers() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (name, amount, target_type) in [("SONIC_BOOM", 20, "TYPE_ROCK"),
        ("DRAGON_RAGE", 40, "TYPE_STEEL"), ("SEISMIC_TOSS", 40, "TYPE_ROCK"),
        ("NIGHT_SHADE", 40, "TYPE_PSYCHIC")] {
        for player_attacks in [false, true] {
            let mut b = board();
            b.player = Mon::new(&d, "RATTATA", 40, &[name, "SPLASH"]);
            b.player.ability = None;
            b.enemy.moves = vec![(if player_attacks { "SPLASH" } else { name }.into(), 20)];
            let target = if player_attacks { &mut b.enemy } else { &mut b.player };
            target.hp = 1000; target.max_hp = 1000;
            target.type_ids = vec![d.type_id(target_type).unwrap()];
            b.player_reflect = 5; b.enemy_reflect = 5;
            b.player_light_screen = 5; b.enemy_light_screen = 5;
            b.player_focus = true; b.enemy_focus = true;
            let steps = b.plan_turn(&d, &c, if player_attacks { name } else { "SPLASH" });
            assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 1000 - amount,
                "{name}, player {player_attacks}");
            assert!(!steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("critical"))));
        }
    }
}

#[test]
fn single_fixed_damage_both_sides_preserve_normal_and_ghost_immunities() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (name, immune_type) in [("SONIC_BOOM", "TYPE_GHOST"),
        ("SEISMIC_TOSS", "TYPE_GHOST"), ("NIGHT_SHADE", "TYPE_NORMAL")] {
        for player_attacks in [false, true] {
            let mut b = board();
            b.player = Mon::new(&d, "RATTATA", 40, &[name, "SPLASH"]);
            b.player.ability = None;
            b.enemy.moves = vec![(if player_attacks { "SPLASH" } else { name }.into(), 20)];
            let target = if player_attacks { &mut b.enemy } else { &mut b.player };
            target.hp = 1000; target.max_hp = 1000;
            target.type_ids = vec![d.type_id(immune_type).unwrap()];
            let steps = b.plan_turn(&d, &c, if player_attacks { name } else { "SPLASH" });
            assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 1000);
            assert!(steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage: 0, eff_x10: 0, .. }
                if move_name == name)));
        }
    }
}

#[test]
fn single_psywave_rules_damage_immunity_and_rng_for_both_sides() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut observed_miss = false; let mut observed_rejection = false;
    for player_attacks in [false, true] {
        for kind in 0..3 {
            for seed in 0..32 {
                let mut b = board();
                b.player = Mon::new(&d, "RATTATA", 7,
                    &[if player_attacks { "PSYWAVE" } else { "SPLASH" }]);
                b.enemy.level = 7;
                b.player.ability = None; b.enemy.ability = None;
                b.player_stages.accuracy = 0; b.enemy_stages.accuracy = 0;
                b.enemy.moves = vec![(if player_attacks { "SPLASH" } else { "PSYWAVE" }.into(), 20)];
                b.player.hp = 2000; b.player.max_hp = 2000;
                b.enemy.hp = 2000; b.enemy.max_hp = 2000;
                b.player.speed = if player_attacks { 999 } else { 1 };
                b.enemy.speed = if player_attacks { 1 } else { 999 };
                if player_attacks { b.enemy_status = StatusCondition::Sleep(4); }
                else { b.player_status = StatusCondition::Sleep(4); }
                let target = if player_attacks { &mut b.enemy } else { &mut b.player };
                target.type_ids = vec![d.type_id(if kind == 1 { "TYPE_DARK" } else { "TYPE_NORMAL" }).unwrap()];
                if kind == 2 { target.ability = Some("WONDER_GUARD".into()); }
                b.player_light_screen = 5; b.enemy_light_screen = 5;
                b.rng = firered_data::EncounterRng::new(seed);
                let mut expected = b.rng.clone();
                // Native wild controller rejects the three empty slots.
                advance_wild_turn_choice_rng(&mut expected, &[0]);
                let lands = move_hits(d.move_("PSYWAVE").unwrap().accuracy as u32, expected.next(100));
                let mut damage = 0;
                if lands {
                    let bucket = loop {
                        let n = expected.next(16);
                        if n <= 10 { break n; }
                        observed_rejection = true;
                    };
                    if kind == 0 { damage = (7 * (50 + bucket * 10) / 100).max(1) as u16; }
                } else { observed_miss = true; }
                let steps = b.plan_turn(&d, &c, if player_attacks { "PSYWAVE" } else { "SPLASH" });
                assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, 2000 - damage,
                    "player {player_attacks} kind {kind} seed {seed}");
                assert_eq!(b.rng.next(65536), expected.next(65536),
                    "RNG player {player_attacks} kind {kind} seed {seed}");
                assert_eq!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, second)
                    if second == "damage with WONDER GUARD!")), kind == 2 && lands);
            }
        }
    }
    assert!(observed_miss && observed_rejection);
}

#[test]
fn single_endeavor_rules_exact_gap_and_immunity_without_crit_or_screens() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for player_attacks in [false, true] {
        for kind in 0..3 {
            let mut b = board();
            b.player = Mon::new(&d, "RATTATA", 40,
                &[if player_attacks { "ENDEAVOR" } else { "SPLASH" }]);
            b.player.ability = None;
            b.enemy.moves = vec![(if player_attacks { "SPLASH" } else { "ENDEAVOR" }.into(), 20)];
            let (user, target) = if player_attacks { (&mut b.player, &mut b.enemy) }
                else { (&mut b.enemy, &mut b.player) };
            user.hp = 20; user.max_hp = 1000;
            target.hp = 101; target.max_hp = 1000;
            target.ability = if kind == 2 { Some("WONDER_GUARD".into()) } else { None };
            target.type_ids = vec![d.type_id(if kind == 1 { "TYPE_GHOST" } else { "TYPE_NORMAL" }).unwrap()];
            if player_attacks { b.enemy_status = StatusCondition::Sleep(4); }
            else { b.player_status = StatusCondition::Sleep(4); }
            b.player.speed = if player_attacks { 999 } else { 1 };
            b.enemy.speed = if player_attacks { 1 } else { 999 };
            b.player_focus = true; b.enemy_focus = true;
            b.player_reflect = 5; b.enemy_reflect = 5;
            b.rng = firered_data::EncounterRng::new(23);
            let mut expected = b.rng.clone();
            advance_wild_turn_choice_rng(&mut expected, &[0]); expected.next(100);
            let steps = b.plan_turn(&d, &c, if player_attacks { "ENDEAVOR" } else { "SPLASH" });
            assert_eq!(if player_attacks { b.enemy.hp } else { b.player.hp }, if kind == 0 { 20 } else { 101 });
            assert_eq!(b.rng.next(65536), expected.next(65536));
            assert!(!steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("critical"))));
        }
    }
}

#[test]
fn single_endeavor_rules_hp_failure_precedes_accuracy_and_wonder_guard() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for user_hp in [101, 102] {
        let mut b = board();
        b.player = Mon::new(&d, "RATTATA", 40, &["ENDEAVOR"]);
        b.player.ability = None; b.player.hp = user_hp;
        b.enemy.hp = 101; b.enemy.ability = Some("WONDER_GUARD".into());
        b.enemy.moves = vec![("SPLASH".into(), 40)]; b.enemy_status = StatusCondition::Sleep(4);
        b.player.speed = 999; b.enemy.speed = 1;
        let pp = b.player.moves[0].1;
        b.rng = firered_data::EncounterRng::new(23);
        let mut expected = b.rng.clone(); advance_wild_turn_choice_rng(&mut expected, &[0]);
        let steps = b.plan_turn(&d, &c, "ENDEAVOR");
        assert_eq!(b.enemy.hp, 101); assert_eq!(b.player.moves[0].1, pp - 1);
        assert_eq!(b.rng.next(65536), expected.next(65536));
        assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")));
        assert!(!steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, second)
            if second.contains("WONDER GUARD"))));
    }
}
