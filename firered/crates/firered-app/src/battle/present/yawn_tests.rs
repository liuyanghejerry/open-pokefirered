//! Real selected actions for EffectYawn; expiry has its own end-turn tests.
use super::*;

fn capture_caption(b: &mut Battle, label: &str) {
    let before = b.present_projection();
    capture(b, label);
    assert_eq!(
        b.present_projection(),
        before,
        "drawing must not advance the Yawn script"
    );
}

#[test]
fn actual_yawn_sets_drowsiness_before_animation_and_waits_for_its_native_caption() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        for animations in [true, false] {
            let mut b = battle(dex, "YAWN");
            b.anim_on = animations;
            if !player {
                std::mem::swap(&mut b.player, &mut b.enemy);
                b.party[0] = b.player.clone();
            }
            let pp = if player {
                b.player.moves[0].1
            } else {
                b.enemy.moves[0].1
            };
            let caption = format!(
                "{} made\n{} drowsy!",
                b.present_name(player),
                b.present_name(!player)
            );
            let mut movie = false;
            let mut text = false;
            let mut wait = 0;
            action(
                &mut b,
                dex,
                &chart,
                if player { "YAWN" } else { "SPLASH" },
                |b| {
                    if let Some(a) = &b.move_anim {
                        assert!(!a.script_label().starts_with("Status_"));
                        if b.single_present.is_some() {
                            movie = true;
                            assert_eq!(if player { b.enemy_yawn } else { b.player_yawn }, 2);
                        }
                    }
                    assert!(b.player_status.is_none() && b.enemy_status.is_none());
                    if b.native_text_debug().is_some_and(|t| t["string_id"] == 182) {
                        text = true;
                        assert_eq!(b.message.join("\n"), caption);
                        assert_eq!(if player { b.enemy_yawn } else { b.player_yawn }, 2);
                    }
                    if b.present_projection()
                        .is_some_and(|p| p["pc"] == "DrowsyWait" && p["exec"] == 0)
                    {
                        wait += 1;
                        if animations && wait == 2 {
                            capture_caption(
                                b,
                                if player {
                                    "YAWN-player"
                                } else {
                                    "YAWN-opponent"
                                },
                            );
                        }
                    }
                },
            );
            assert!(text, "Yawn must use the original attacker/target caption");
            assert_eq!(movie, animations);
            assert_eq!(wait, 64);
            assert_eq!(
                if player {
                    b.player.moves[0].1
                } else {
                    b.enemy.moves[0].1
                },
                pp - 1
            );
            assert_eq!(b.party[0].moves[0].1, b.player.moves[0].1);
            assert_eq!((b.player.hp, b.enemy.hp), (500, 500));
            if !animations {
                assert_eq!(b.rng.calls(), 0, "Yawn has no accuracy draw");
            }
        }
    }
}

#[test]
fn yawn_prechecks_keep_ability_substitute_safeguard_and_sleep_failure_order() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    // Competing rejection conditions deliberately coexist. These expected
    // messages follow EffectYawn's opcode order in battle_scripts_1.s.
    for player in [true, false] {
        for (profile, string_id) in [
            (0, 311),
            (1, 311),
            (2, 229),
            (3, 80),
            (4, 229),
            (5, 229),
            (6, 229),
        ] {
            let mut b = battle(dex, "YAWN");
            b.enemy_sub = if profile <= 2 { 40 } else { 0 };
            b.enemy_safeguard = if profile <= 3 { 5 } else { 0 };
            b.enemy_uproar = if profile <= 4 { 2 } else { 0 };
            b.enemy_status = if profile <= 5 {
                StatusCondition::Burn
            } else {
                StatusCondition::None
            };
            b.enemy.status = status_option(b.enemy_status);
            b.enemy_yawn = 1;
            b.enemy.ability = match profile {
                0 => Some("VITAL_SPIRIT".into()),
                1 => Some("INSOMNIA".into()),
                _ => None,
            };
            if !player {
                std::mem::swap(&mut b.player, &mut b.enemy);
                std::mem::swap(&mut b.player_status, &mut b.enemy_status);
                std::mem::swap(&mut b.player_sub, &mut b.enemy_sub);
                std::mem::swap(&mut b.player_safeguard, &mut b.enemy_safeguard);
                std::mem::swap(&mut b.player_uproar, &mut b.enemy_uproar);
                std::mem::swap(&mut b.player_yawn, &mut b.enemy_yawn);
            }
            b.party[0] = b.player.clone();
            let mut seen = false;
            let mut pause = 0;
            let mut wait = 0;
            let pp = if player {
                b.player.moves[0].1
            } else {
                b.enemy.moves[0].1
            };
            action(
                &mut b,
                dex,
                &chart,
                if player { "YAWN" } else { "SPLASH" },
                |b| {
                    seen |= b
                        .native_text_debug()
                        .is_some_and(|t| t["string_id"] == string_id);
                    assert!(b.move_anim.is_none());
                    if let Some(p) = b.present_projection().filter(|p| p["exec"] == 0) {
                        pause += usize::from(p["pc"] == "Pause");
                        wait += usize::from(p["pc"] == "WaitMessage");
                        if player
                            && p["pc"] == "WaitMessage"
                            && p["direct_status"]["wait"] == 2
                            && profile <= 3
                        {
                            capture_caption(b, &format!("YAWN-rejected-{profile}"));
                        }
                    }
                },
            );
            assert!(
                seen,
                "profile {profile}, player={player}, expected {string_id}"
            );
            assert_eq!((pause, wait), (32, 64));
            assert_eq!(
                if player { b.enemy_yawn } else { b.player_yawn },
                1,
                "rejection must not refresh drowsiness"
            );
            assert_eq!(
                if player {
                    b.player.moves[0].1
                } else {
                    b.enemy.moves[0].1
                },
                pp - 1
            );
            assert_eq!(b.party[0].moves[0].1, b.player.moves[0].1);
            assert_eq!(b.rng.calls(), 0);
        }
    }
}

#[test]
fn yawn_no_calc_checks_semi_invulnerability_without_a_miss_roll_or_incoming_clear() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        for hidden in ["FLY", "DIG", "DIVE", "BOUNCE"] {
            for locked in [true, false] {
                let mut b = battle(dex, "YAWN");
                b.enemy.moves = Mon::new(dex, "PORYGON", 30, &[hidden]).moves;
                if player {
                    b.enemy_chargeup = Some(hidden.into());
                    b.player_lock_enemy = if locked { 2 } else { 0 };
                    b.enemy_last_hit_type = Some(9);
                } else {
                    std::mem::swap(&mut b.player, &mut b.enemy);
                    b.invuln_lock = Some(hidden.into());
                    b.invuln_phase = 1;
                    b.enemy_lock_player = if locked { 2 } else { 0 };
                    b.player_last_hit_type = Some(9);
                }
                b.party[0] = b.player.clone();
                let target = usize::from(player);
                b.single_history.landed[target] = Some("TACKLE".into());
                let mut seen = false;
                let mut failure_boundary = false;
                action(
                    &mut b,
                    dex,
                    &chart,
                    if player { "YAWN" } else { hidden },
                    |b| {
                        seen |= b
                            .native_text_debug()
                            .is_some_and(|t| t["string_id"] == if locked { 182 } else { 229 });
                        if !locked && b.present_projection().is_some_and(|p| p["pc"] == "Pause") {
                            failure_boundary = true;
                            assert_eq!(b.single_move_registers.result, 0);
                            assert_eq!(b.single_history.landed[target].as_deref(), Some("TACKLE"));
                            assert_eq!(
                                if player {
                                    b.enemy_last_hit_type
                                } else {
                                    b.player_last_hit_type
                                },
                                Some(9)
                            );
                        }
                    },
                );
                assert!(seen, "{hidden}/{player}/{locked}");
                assert_eq!(failure_boundary, !locked);
                assert_eq!(
                    if player { b.enemy_yawn } else { b.player_yawn },
                    if locked { 2 } else { 0 }
                );
                assert_eq!(b.rng.calls(), 0);
            }
        }
    }
}

#[test]
fn locked_yawn_keeps_the_cancelers_protect_flags_but_still_makes_the_target_drowsy() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for locked in [true, false] {
        for animations in [true, false] {
            let mut b = battle(dex, "YAWN");
            b.anim_on = animations;
            b.enemy.moves = Mon::new(dex, "PORYGON", 30, &["PROTECT"]).moves;
            b.player_lock_enemy = if locked { 2 } else { 0 };
            let mut seen = false;
            let mut yawn_movie = false;
            actions_seed(&mut b, dex, &chart, "YAWN", 0, 2, |b| {
                if b.present_projection()
                    .is_some_and(|p| p["current"] == "YAWN")
                {
                    yawn_movie |= b.move_anim.is_some();
                    assert_ne!(
                        b.single_move_registers.result & 1,
                        0,
                        "original attackcanceler marks Protect before the script"
                    );
                }
                seen |= b
                    .native_text_debug()
                    .is_some_and(|t| t["string_id"] == if locked { 182 } else { 24 });
            });
            assert!(seen);
            assert!(
                !yawn_movie,
                "Cmd_attackanimation pauses on NO_EFFECT, even when SetYawn succeeds"
            );
            assert_eq!(b.enemy_yawn, if locked { 2 } else { 0 });
            assert_eq!(b.player.moves[0].1, dex.move_("YAWN").unwrap().pp - 1);
            if !animations {
                assert_eq!(b.rng.calls(), 1, "only Protect rolls");
            }
        }
    }
}

#[test]
fn yawn_safeguard_end2_skips_move_end_but_other_rejections_run_it() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for safeguard in [true, false] {
        let mut b = battle(dex, "YAWN");
        b.player.ability = Some("WATER_VEIL".into());
        b.player_status = StatusCondition::Burn;
        b.player.status = Some(StatusCondition::Burn);
        b.party[0] = b.player.clone();
        if safeguard {
            b.enemy_safeguard = 5;
        } else {
            b.enemy_sub = 40;
        }
        let mut cure = false;
        action(&mut b, dex, &chart, "YAWN", |b| {
            cure |= b.native_text_debug().is_some_and(|t| t["string_id"] == 356);
        });
        assert_eq!(cure, !safeguard);
        assert_eq!(
            b.player_status,
            if safeguard {
                StatusCondition::Burn
            } else {
                StatusCondition::None
            }
        );
        assert_eq!(b.rng.calls(), 0);
    }
}

fn full_turn(
    b: &mut Battle,
    dex: &Pokedex,
    chart: &TypeChart,
    name: &str,
    mut observe: impl FnMut(&mut Battle),
) {
    b.script = b.begin_live_turn(dex, chart, name, true);
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    for frame in 0..20000 {
        b.dex_registration_vblank();
        observe(b);
        if matches!(b.phase, BattlePhase::Menu) {
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update(dex, chart, &input);
    }
    panic!("Yawn turn stalled: {}", b.debug_phase());
}

#[test]
fn actual_yawn_then_a_later_substitute_or_safeguard_still_sleeps_at_the_next_endturn() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for defence in ["SUBSTITUTE", "SAFEGUARD"] {
        let mut b = battle(dex, "YAWN");
        b.anim_on = true;
        b.player.moves = Mon::new(dex, "ALAKAZAM", 30, &["YAWN", "SPLASH"]).moves;
        b.enemy.moves = Mon::new(dex, "PORYGON", 30, &[defence]).moves;
        b.party[0] = b.player.clone();
        let mut drowsy = false;
        full_turn(&mut b, dex, &chart, "YAWN", |b| {
            drowsy |= b.native_text_debug().is_some_and(|t| t["string_id"] == 182);
        });
        assert!(drowsy);
        assert_eq!(b.enemy_yawn, 1);
        assert!(b.enemy_status.is_none());
        assert!(if defence == "SUBSTITUTE" {
            b.enemy_sub > 0
        } else {
            b.enemy_safeguard > 0
        });
        let mut asleep = false;
        full_turn(&mut b, dex, &chart, "SPLASH", |b| {
            asleep |= b.native_text_debug().is_some_and(|t| t["string_id"] == 35);
        });
        assert!(asleep);
        assert_eq!(b.enemy_yawn, 0);
        assert!(matches!(b.enemy_status, StatusCondition::Sleep(2..=5)));
        assert_eq!(b.player.moves[0].1, dex.move_("YAWN").unwrap().pp - 1);
    }
}

#[test]
fn magic_coat_yawn_uses_the_rebound_attacker_and_pays_the_original_users_pp_once() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "YAWN");
    b.enemy.moves = Mon::new(dex, "PORYGON", 30, &["MAGIC_COAT"]).moves;
    let mut caption = false;
    actions_seed(&mut b, dex, &chart, "YAWN", 0, 2, |b| {
        if b.native_text_debug().is_some_and(|t| t["string_id"] == 182) {
            caption = true;
            assert_eq!(b.message.join("\n"), "Foe PORYGON made\nALAKAZAM drowsy!");
        }
    });
    assert!(caption);
    assert_eq!((b.player_yawn, b.enemy_yawn), (2, 0));
    assert_eq!(b.player.moves[0].1, dex.move_("YAWN").unwrap().pp - 1);
    assert_eq!(b.enemy.moves[0].1, dex.move_("MAGIC_COAT").unwrap().pp - 1);
    assert_eq!(b.rng.calls(), 0);
}

#[test]
fn game_input_from_the_trainer_intro_reaches_a_published_yawn_caption() {
    let dex = Pokedex::shared();
    let mut game = crate::game::FireRedGame::new("Route1").unwrap();
    game.text_speed = 2;
    let mut b = battle(dex, "YAWN");
    b.phase = BattlePhase::Intro;
    b.anim_on = true;
    game.party = b.party.clone();
    game.rng = b.rng.clone();
    game.battle = Some(Box::new(b));
    let mut reached_menu = false;
    for frame in 0..20000 {
        let b = game
            .battle
            .as_mut()
            .expect("no outcome before the first Yawn");
        reached_menu |= matches!(b.phase, BattlePhase::Menu);
        if b.present_projection().is_some_and(|p| {
            p["pc"] == "DrowsyWait" && p["exec"] == 0 && p["direct_status"]["wait"] == 2
        }) {
            assert!(
                reached_menu,
                "the actual intro must hand off to input first"
            );
            assert_eq!(b.native_text_debug().unwrap()["string_id"], 182);
            assert_eq!(b.message.join("\n"), "ALAKAZAM made\nFoe PORYGON drowsy!");
            assert_eq!(b.enemy_yawn, 2);
            assert_eq!(b.player.moves[0].1, dex.move_("YAWN").unwrap().pp - 1);
            capture_caption(b, "YAWN-game");
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        game.update(&input);
    }
    panic!(
        "Game Yawn did not publish: {}",
        game.battle.as_ref().unwrap().debug_phase()
    );
}
