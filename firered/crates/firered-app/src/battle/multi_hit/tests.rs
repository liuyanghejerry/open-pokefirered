use super::super::*;
use super::Phase;

fn capture(b: &mut Battle, name: &str) {
    let Ok(dir) = std::env::var("FIRERED_MULTI_HIT_CAPTURE") else {
        return;
    };
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let before = (
        b.rng.state(),
        b.rng.calls(),
        b.player.hp,
        b.enemy.hp,
        b.script_pos,
    );
    b.draw(&mut fb);
    let pixels = fb.data.clone();
    b.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(
        before,
        (
            b.rng.state(),
            b.rng.calls(),
            b.player.hp,
            b.enemy.hp,
            b.script_pos
        )
    );
    fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
        .unwrap();
}

fn battle(dex: &Pokedex, name: &str) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![Mon::new(dex, "MACHAMP", 30, &[name])],
        vec![Mon::new(dex, "PORYGON", 30, &["SPLASH"])],
        "TRAINER".into(),
        0,
    );
    b.player.ability = None;
    b.enemy.ability = None;
    b.player.speed = 500;
    b.enemy.speed = 10;
    b.player.hp = 500;
    b.player.max_hp = 500;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.party[0] = b.player.clone();
    b.obedience.exempt = true;
    b.anim_on = true;
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b
}

fn action(
    b: &mut Battle,
    dex: &Pokedex,
    chart: &TypeChart,
    name: &str,
    observe: impl FnMut(&mut Battle),
) {
    actions(b, dex, chart, name, 0, 1, observe);
}

#[test]
fn live_beat_up_reads_permanent_healthy_members_in_original_party_order() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for animated in [false, true] {
        let mut b = battle(&dex, "BEAT_UP");
        b.anim_on = animated;
        b.enemy.ability = Some("WONDER_GUARD".into());
        b.enemy.type_ids = vec![dex.type_id("TYPE_DARK").unwrap()];
        b.party.push(Mon::new(&dex, "RATTATA", 20, &["TACKLE"]));
        let mut egg = Mon::new(&dex, "ABRA", 5, &["TELEPORT"]);
        egg.is_egg = true;
        b.party.push(egg);
        let mut burned = Mon::new(&dex, "CHARMANDER", 20, &["SCRATCH"]);
        burned.status = Some(StatusCondition::Burn);
        b.party.push(burned);
        b.origin = vec![1, 0, 2, 3];
        let mut names = Vec::new();
        let mut hp = b.enemy.hp;
        let mut hits = 0;
        action(&mut b, &dex, &chart, "BEAT_UP", |b| {
            let text = b.message.join(" ");
            if text.ends_with("'s attack!") && names.last() != Some(&text) { names.push(text); }
            if b.enemy.hp < hp { hits += 1; hp = b.enemy.hp; }
        });
        assert_eq!(names, ["RATTATA's attack!", "MACHAMP's attack!"]);
        assert_eq!(hits, 2);
        assert_eq!(b.player.moves[0].1, dex.move_("BEAT_UP").unwrap().pp - 1);
    }
}

fn actions(
    b: &mut Battle,
    dex: &Pokedex,
    chart: &TypeChart,
    name: &str,
    seed: u32,
    count: u64,
    mut observe: impl FnMut(&mut Battle),
) {
    b.script = b.begin_live_turn(dex, chart, name, true);
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.rng = EncounterRng::from_native_state(seed);
    let completed = b.single_action_owner.completed();
    for frame in 0..20_000 {
        // Game's frame callback publishes B_WIN_MSG before running CB1;
        // Battle::update alone only drives the controller and text printer.
        b.dex_registration_vblank();
        observe(b);
        if b.single_action_owner.completed() >= completed + count {
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update(dex, chart, &input);
    }
    panic!("multi-hit action stalled: {}", b.debug_phase());
}

#[test]
fn actual_double_kick_commits_each_hit_only_after_its_own_animation_and_bar() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "DOUBLE_KICK");
    let hp = b.enemy.hp;
    let pp = b.player.moves[0].1;
    let mut first_animation = false;
    let mut hp_changes = Vec::new();
    let mut previous = hp;
    action(&mut b, dex, &chart, "DOUBLE_KICK", |b| {
        if b.move_anim.is_some() && !first_animation {
            assert_eq!(
                b.enemy.hp, hp,
                "first animation must precede the first actual HP write"
            );
            first_animation = true;
        }
        if b.enemy.hp != previous {
            hp_changes.push(b.enemy.hp);
            previous = b.enemy.hp;
        }
    });
    assert!(first_animation);
    assert_eq!(hp_changes.len(), 2, "each hit has its own datahpupdate");
    assert!(hp_changes[1] < hp_changes[0] && hp_changes[0] < hp);
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert_eq!(b.party[0].moves[0].1, pp - 1);
}

#[test]
fn actual_enemy_series_and_animation_off_keep_one_action_and_separate_hp_writes() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for animated in [false, true] {
        let mut b = battle(dex, "DOUBLE_KICK");
        std::mem::swap(&mut b.player, &mut b.enemy);
        b.party[0] = b.player.clone();
        b.anim_on = animated;
        let pp = b.enemy.moves[0].1;
        let completed = b.single_action_owner.completed();
        let mut hp = 500;
        let mut writes = Vec::new();
        action(&mut b, dex, &chart, "SPLASH", |b| {
            if let Some(p) = &b.pending_single_damage {
                assert_eq!(
                    b.player.hp, hp,
                    "animation and bar do not pre-commit the next hit"
                );
                assert!(!p.attacker_is_player);
            }
            if b.single_multi_hit.is_some() {
                assert_eq!(b.single_action_owner.completed(), completed);
            }
            if b.player.hp != hp {
                hp = b.player.hp;
                writes.push(hp);
                assert_eq!(b.party[0].hp, hp);
            }
        });
        assert_eq!(writes.len(), 2);
        assert_eq!(b.enemy.moves[0].1, pp - 1);
        assert!(b.single_multi_hit.is_none());
    }
}

#[test]
fn color_change_finishes_before_the_next_hits_damage_is_calculated() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "DOUBLE_KICK");
    b.enemy.ability = Some("COLOR_CHANGE".into());
    let mut attacks = Vec::new();
    let mut last = None;
    action(&mut b, dex, &chart, "DOUBLE_KICK", |b| {
        if let (Some(sequence), Some(p)) = (&b.single_multi_hit, &b.pending_single_damage) {
            if last != Some(sequence.series.index) {
                last = Some(sequence.series.index);
                attacks.push((p.eff_x10, b.enemy.type_ids.clone()));
            }
        }
    });
    assert_eq!(
        attacks,
        vec![
            (20, vec![dex.type_id("TYPE_NORMAL").unwrap(); 2]),
            (10, vec![dex.type_id("TYPE_FIGHTING").unwrap(); 2])
        ]
    );
}

#[test]
fn shell_bell_controllers_return_between_hits_for_either_attacker() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut b = battle(dex, "DOUBLE_KICK");
        b.player.hp = 250;
        b.player.held_item = Some("SHELL_BELL".into());
        if !player {
            std::mem::swap(&mut b.player, &mut b.enemy);
        }
        b.party[0] = b.player.clone();
        b.anim_on = false;
        let mut hp = 250;
        let mut heals = Vec::new();
        let mut next_seen = false;
        action(
            &mut b,
            dex,
            &chart,
            if player { "DOUBLE_KICK" } else { "SPLASH" },
            |b| {
                let actual = if player { b.player.hp } else { b.enemy.hp };
                if actual != hp {
                    assert!(actual > hp);
                    heals.push(actual - hp);
                    hp = actual;
                }
                if b.single_multi_hit
                    .as_ref()
                    .is_some_and(|s| s.series.index == 1)
                    && b.pending_single_damage.is_some()
                {
                    assert_eq!(
                        heals.len(),
                        1,
                        "first held-item HP controller must have returned"
                    );
                    next_seen = true;
                }
                if let Some((side, _, target)) = b.hp_anim {
                    if side == !player && target > actual {
                        assert_eq!(actual, hp, "healing bar precedes HP write");
                    }
                }
            },
        );
        assert!(next_seen);
        assert_eq!(heals.len(), 2);
        if player {
            assert_eq!(b.party[0].hp, b.player.hp);
        }
    }
}

#[test]
fn twineedle_breaks_the_doll_then_poisons_only_after_the_count_message() {
    let mut dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut mv = dex.move_("TWINEEDLE").unwrap().clone();
    mv.secondary_effect_chance = 100;
    dex.apply_move_overrides([mv]);
    for sub in [1, 1000] {
        let mut b = battle(&dex, "TWINEEDLE");
        b.enemy_sub = sub;
        b.anim_on = false;
        let mut hp = 500;
        let mut writes = 0;
        let mut count_seen = false;
        let mut poison_seen = false;
        let mut captured = false;
        action(&mut b, &dex, &chart, "TWINEEDLE", |b| {
            if b.enemy.hp != hp {
                hp = b.enemy.hp;
                writes += 1;
            }
            if b.message.concat().contains("Hit 2 time(s)!") {
                count_seen = true;
                if b.single_multi_hit
                    .as_ref()
                    .is_some_and(|s| s.wait.is_some())
                {
                    assert!(
                        b.enemy_status.is_none(),
                        "effect waits for the count's printer and wait64"
                    );
                }
                if !captured && b.native_text.as_ref().is_some_and(|text| text.complete()) {
                    assert!(!b.message_waits_for_a());
                    capture(b, &format!("twineedle-sub-{sub}"));
                    captured = true;
                }
            }
            if b.enemy_status == StatusCondition::Poison {
                assert!(count_seen);
                poison_seen = true;
            }
        });
        assert!(count_seen);
        assert_eq!(writes, usize::from(sub == 1));
        assert_eq!(poison_seen, sub == 1);
    }
}

#[test]
fn a_knockout_waits_for_count_then_faints_once_before_replacing_the_target() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "DOUBLE_KICK");
    b.enemy.hp = 1;
    b.anim_on = false;
    let backup = Mon::new(dex, "PIDGEY", 30, &["SPLASH"]);
    let backup_hp = backup.hp;
    b.admit_test_enemy(backup);
    let mut count_seen = false;
    let mut faints = std::collections::BTreeSet::new();
    action(&mut b, dex, &chart, "DOUBLE_KICK", |b| {
        count_seen |= b.message.concat().contains("Hit 1 time(s)!");
        if matches!(
            b.script.get(b.script_pos),
            Some(Step::Faint {
                enemy_fainted: true
            })
        ) {
            assert!(count_seen);
            faints.insert(b.script_pos);
        }
    });
    assert!(count_seen);
    assert_eq!(faints.len(), 1);
    assert_eq!(b.enemy.species, "PIDGEY");
    assert_eq!(b.enemy.hp, backup_hp);
}

#[test]
fn endure_stops_the_loop_but_focus_band_keeps_its_flag_and_continues() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "DOUBLE_KICK");
    b.anim_on = false;
    b.enemy.hp = 1;
    b.enemy.moves = vec![("ENDURE".into(), 10)];
    b.enemy.speed = 1000;
    let mut count = String::new();
    actions(&mut b, dex, &chart, "DOUBLE_KICK", 0, 2, |b| {
        if b.message.concat().starts_with("Hit ") {
            count = b.message.concat();
        }
    });
    assert_eq!(b.enemy.hp, 1);
    assert_eq!(count, "Hit 1 time(s)!");

    let mut saved = false;
    for seed in 0..64 {
        let mut b = battle(dex, "DOUBLE_KICK");
        b.anim_on = false;
        b.enemy.hp = 1;
        b.enemy.held_item = Some("FOCUS_BAND".into());
        let mut second = false;
        actions(&mut b, dex, &chart, "DOUBLE_KICK", seed, 1, |b| {
            second |= b
                .single_multi_hit
                .as_ref()
                .is_some_and(|s| s.series.index == 1)
                && b.pending_single_damage.is_some();
        });
        if second {
            assert_eq!(b.enemy.hp, 1, "focusBanded is not cleared between hits");
            assert_eq!(b.enemy.held_item.as_deref(), Some("FOCUS_BAND"));
            saved = true;
            break;
        }
    }
    assert!(
        saved,
        "fixed seed range covers a first-hit Focus Band activation"
    );
}

#[test]
fn triple_kick_stops_on_a_later_miss_and_prints_only_the_landed_count() {
    let mut dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut mv = dex.move_("TRIPLE_KICK").unwrap().clone();
    mv.accuracy = 50;
    dex.apply_move_overrides([mv]);
    let mut covered = false;
    for seed in 0..32 {
        let mut b = battle(&dex, "TRIPLE_KICK");
        b.anim_on = false;
        let mut hp = 500;
        let mut hits = 0;
        let mut count = String::new();
        let mut miss_after_hit = false;
        actions(&mut b, &dex, &chart, "TRIPLE_KICK", seed, 1, |b| {
            if b.enemy.hp != hp {
                hp = b.enemy.hp;
                hits += 1;
            }
            if b.message.concat().starts_with("Hit ") {
                count = b.message.concat();
            }
            if hits > 0 && b.message.concat().contains("attack missed!") {
                miss_after_hit = true;
            }
        });
        if hits == 1 || hits == 2 {
            assert_eq!(count, format!("Hit {hits} time(s)!"));
            assert!(!miss_after_hit);
            covered = true;
            break;
        }
    }
    assert!(covered);
}

#[test]
fn the_final_chance_draw_runs_once_and_kings_rock_uses_each_moveend_slice() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut totals = Vec::new();
    for rock in [false, true] {
        let mut b = battle(dex, "DOUBLE_KICK");
        b.anim_on = false;
        if rock {
            b.player.held_item = Some("KINGS_ROCK".into());
        }
        let mut before = None;
        let mut after = None;
        action(&mut b, dex, &chart, "DOUBLE_KICK", |b| {
            if let Some(s) = &b.single_multi_hit {
                if s.phase == Phase::Effect && before.is_none() {
                    before = Some(b.rng.calls());
                }
                if s.phase == Phase::Faint && after.is_none() {
                    after = Some(b.rng.calls());
                }
            }
        });
        assert_eq!(
            after.unwrap() - before.unwrap(),
            1,
            "one seteffectwithchance, even with effect zero"
        );
        totals.push(b.rng.calls());
    }
    // Two per-hit moveendto calls, then the final moveendfrom IMMUNITY.
    assert_eq!(totals[1] - totals[0], 3);
}

#[test]
fn contact_sleep_stops_the_next_hit_and_sleep_talk_keeps_its_chosen_move_exception() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut slept = false;
    for seed in 0..128 {
        let mut b = battle(dex, "DOUBLE_KICK");
        b.anim_on = false;
        b.enemy.ability = Some("EFFECT_SPORE".into());
        let mut hp = 500;
        let mut hits = 0;
        actions(&mut b, dex, &chart, "DOUBLE_KICK", seed, 1, |b| {
            if b.enemy.hp != hp {
                hp = b.enemy.hp;
                hits += 1;
            }
        });
        if matches!(b.player_status, StatusCondition::Sleep(_)) && hits == 1 {
            slept = true;
            break;
        }
    }
    assert!(slept);
    let mut b = battle(dex, "SLEEP_TALK");
    b.anim_on = false;
    b.player.moves.push(("DOUBLE_KICK".into(), 30));
    b.player_status = StatusCondition::Sleep(6);
    b.player.status = Some(b.player_status);
    b.party[0] = b.player.clone();
    let mut hp = 500;
    let mut hits = 0;
    action(&mut b, dex, &chart, "SLEEP_TALK", |b| {
        if b.enemy.hp != hp {
            hp = b.enemy.hp;
            hits += 1;
        }
        if let Some(s) = &b.single_multi_hit {
            assert_eq!(s.context.native_chosen.as_deref(), Some("SLEEP_TALK"));
        }
    });
    assert_eq!(hits, 2);
    assert_eq!(b.player.moves[1].1, 30);
}

#[test]
fn rough_skin_can_faint_the_attacker_before_another_hit_or_count_message() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "DOUBLE_KICK");
    b.anim_on = false;
    b.player.hp = 1;
    b.party[0] = b.player.clone();
    b.enemy.ability = Some("ROUGH_SKIN".into());
    let mut hp = 500;
    let mut hits = 0;
    let mut count = false;
    action(&mut b, dex, &chart, "DOUBLE_KICK", |b| {
        if b.enemy.hp != hp {
            hp = b.enemy.hp;
            hits += 1;
        }
        count |= b.message.concat().starts_with("Hit ");
    });
    assert_eq!(hits, 1);
    assert_eq!(b.player.hp, 0);
    assert!(!count);
    assert!(b.single_multi_hit.is_none());
}

#[test]
fn variable_series_uses_all_original_counts_with_one_pp_bill() {
    let mut dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut mv = dex.move_("FURY_ATTACK").unwrap().clone();
    mv.accuracy = 100;
    dex.apply_move_overrides([mv]);
    let mut counts = std::collections::BTreeSet::new();
    for seed in 0..64 {
        let mut b = battle(&dex, "FURY_ATTACK");
        b.anim_on = false;
        let pp = b.player.moves[0].1;
        let mut hp = 500;
        let mut hits = 0;
        actions(&mut b, &dex, &chart, "FURY_ATTACK", seed, 1, |b| {
            if b.enemy.hp != hp {
                hp = b.enemy.hp;
                hits += 1;
            }
        });
        assert_eq!(b.player.moves[0].1, pp - 1);
        counts.insert(hits);
    }
    assert_eq!(counts, [2, 3, 4, 5].into_iter().collect());
}
