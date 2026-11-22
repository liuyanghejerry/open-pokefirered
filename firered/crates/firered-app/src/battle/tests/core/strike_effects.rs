use super::*;

fn use_move(
    b: &mut Battle,
    dex: &Pokedex,
    chart: &TypeChart,
    player: bool,
    name: &str,
) -> Vec<Step> {
    let mon = if player { &mut b.player } else { &mut b.enemy };
    mon.moves = vec![(name.into(), 10)];
    let mut steps = Vec::new();
    strike_inner(b, dex, chart, &mut steps, player, name.into(), false);
    steps
}

#[test]
fn variable_and_multi_hit_moves_scale_the_attack_stat_on_every_hit() {
    let dex = dex();
    let chart = chart();
    for name in [
        "RETURN",
        "FRUSTRATION",
        "LOW_KICK",
        "FLAIL",
        "FURY_CUTTER",
        "MAGNITUDE",
        "DOUBLE_KICK",
        "TWINEEDLE",
        "SPIT_UP",
        "SEISMIC_TOSS",
    ] {
        let run = |power: bool, attack, item: Option<&str>| {
            let mut b = strike_battle(name);
            b.player.hp = 1;
            b.player.friendship = 150;
            b.player_stockpile = 3;
            b.player.attack = attack;
            b.player.held_item = item.map(str::to_owned);
            b.player.ability = power.then(|| "HUGE_POWER".into());
            b.player.type_ids.clear();
            b.enemy.type_ids.clear();
            b.enemy.max_hp = 5000;
            b.enemy.hp = 5000;
            b.enemy.ability = Some("BATTLE_ARMOR".into());
            b.enemy.defense = 60;
            b.player_stages.accuracy = 6;
            b.rng = EncounterRng::new(1234);
            use_move(&mut b, &dex, &chart, true, name);
            (5000 - b.enemy.hp, b.rng.state())
        };
        let boosted = run(true, 59, Some("CHOICE_BAND"));
        assert_eq!(boosted, run(false, 177, None), "{name}");
        let plain = run(false, 59, None).0;
        if name == "SEISMIC_TOSS" {
            assert_eq!(boosted.0, plain);
        } else {
            assert!(
                boosted.0 > plain && plain > 0,
                "{name}: {boosted:?} / {plain}"
            );
        }
    }
}

#[test]
fn fury_cutter_counts_each_battler_and_stays_at_160() {
    let dex = dex();
    let chart = chart();
    let mut b = strike_battle("FURY_CUTTER");
    b.player.hp = 5000;
    b.enemy.hp = 5000;
    b.player.max_hp = 5000;
    b.enemy.max_hp = 5000;
    b.player_stages.accuracy = 6;
    b.enemy_stages.accuracy = 6;
    for power in [10, 20, 40, 80, 160, 160] {
        let steps = use_move(&mut b, &dex, &chart, true, "FURY_CUTTER");
        assert!(steps
            .iter()
            .any(|s| matches!(s, Step::Attack { dyn_power: Some(p), .. } if p.power == power)));
        if power == 10 {
            let steps = use_move(&mut b, &dex, &chart, false, "FURY_CUTTER");
            assert!(steps
                .iter()
                .any(|s| matches!(s, Step::Attack { dyn_power: Some(p), .. } if p.power == 10)));
        }
    }
    b.enemy_protect = true;
    use_move(&mut b, &dex, &chart, true, "FURY_CUTTER");
    assert_eq!(b.fury_count, [0, 1]);
}

#[test]
fn singles_support_moves_spend_pp_without_damage_and_lightning_rod_takes_the_hit() {
    let dex = dex();
    let chart = chart();
    for player in [true, false] {
        for name in ["HELPING_HAND", "FOLLOW_ME"] {
            let mut b = strike_battle(name);
            let before = (b.player.hp, b.enemy.hp);
            let steps = use_move(&mut b, &dex, &chart, player, name);
            assert_eq!((b.player.hp, b.enemy.hp), before);
            assert_eq!(
                if player {
                    b.player.moves[0].1
                } else {
                    b.enemy.moves[0].1
                },
                9
            );
            assert_eq!(b.follow_me[usize::from(!player)], name == "FOLLOW_ME");
            assert_eq!(
                steps
                    .iter()
                    .any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")),
                name == "HELPING_HAND"
            );
        }
        let hit = |ability: Option<&str>| {
            let mut b = strike_battle("THUNDER_SHOCK");
            let target = if player { &mut b.enemy } else { &mut b.player };
            target.ability = ability.map(str::to_owned);
            let before = target.hp;
            use_move(&mut b, &dex, &chart, player, "THUNDER_SHOCK");
            if player {
                (before - b.enemy.hp, b.enemy_stages.sp_atk)
            } else {
                (before - b.player.hp, b.player_stages.sp_atk)
            }
        };
        let rod = hit(Some("LIGHTNING_ROD"));
        assert_eq!(rod, hit(None));
        assert!(rod.0 > 0 && rod.1 == 0);
    }
}

#[test]
fn enemy_kick_crash_uses_faint_replacement_and_pays_exp_once() {
    let dex = dex();
    let chart = chart();
    for reserves in [false, true] {
        let mut b = strike_battle("PROTECT");
        b.is_trainer = true;
        if reserves {
            b.admit_test_enemy(Mon::new(&dex, "SQUIRTLE", 20, &["TACKLE"]));
        }
        b.player_protect = true;
        b.enemy.hp = 1;
        let steps = use_move(&mut b, &dex, &chart, false, "HI_JUMP_KICK");
        assert_eq!(
            steps
                .iter()
                .filter(|s| matches!(
                    s,
                    Step::Faint {
                        enemy_fainted: true
                    }
                ))
                .count(),
            1
        );
        assert_eq!(
            steps
                .iter()
                .any(|s| matches!(s, Step::End(BattleOutcome::Won))),
            !reserves
        );
        assert_eq!(b.fainted_enemies.len(), 1);
        if reserves {
            assert_eq!(b.enemy.species, "SQUIRTLE");
        }
    }
}

#[test]
fn live_crash_waits_for_the_healthbar_then_sends_the_trainers_reserve() {
    let dex = dex();
    let chart = chart();
    let mut b = strike_battle("PROTECT");
    settle_intro(&mut b, &dex, &chart);
    b.is_trainer = true;
    b.admit_test_enemy(Mon::new(&dex, "SQUIRTLE", 20, &["SPLASH"]));
    b.enemy.moves = vec![("HI_JUMP_KICK".into(), 10)];
    b.enemy.hp = 1;
    b.obedience.exempt = true;
    let exp = b.debug_party_exp(0);
    b.script = b.begin_live_turn(&dex, &chart, "PROTECT", true);
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    single_test_tick_until(&mut b, &dex, &chart, |b| {
        matches!(b.script.get(b.script_pos), Some(Step::RollKickCrash { .. }))
    });
    let calls = b.rng.calls();
    b.update(&dex, &chart, &InputState::new());
    assert_eq!(b.rng.calls(), calls + 1);
    assert_eq!(b.enemy.hp, 1);
    assert!(matches!(b.hp_anim, Some((true, _, 0))));
    single_test_tick_until(&mut b, &dex, &chart, |b| b.single_faint.is_some());
    assert_eq!((b.enemy.species.as_str(), b.enemy.hp), ("PIDGEOT", 0));
    assert_eq!(b.debug_party_exp(0), exp);
    single_test_tick_until(&mut b, &dex, &chart, |b| {
        matches!(b.phase, BattlePhase::Menu)
    });
    assert_eq!(b.enemy.species, "SQUIRTLE");
    assert_eq!(b.fainted_enemies.len(), 1);
    assert!(b.debug_party_exp(0) > exp);
}
