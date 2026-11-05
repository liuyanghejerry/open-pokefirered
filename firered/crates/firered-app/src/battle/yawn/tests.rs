//! Admitted drowsiness at an end-turn table boundary, then real controllers.
//! Initial Yawn move admission belongs to its own script.
use super::super::*;

fn battle(dex: &Pokedex) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![Mon::new(dex, "SNORLAX", 30, &["SPLASH"])],
        vec![Mon::new(dex, "PORYGON", 30, &["SPLASH"])],
        "TRAINER".into(),
        0,
    );
    b.player.ability = None;
    b.enemy.ability = None;
    b.player.hp = 500;
    b.player.max_hp = 500;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.party[0] = b.player.clone();
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.anim_on = false;
    b.phase = BattlePhase::Menu;
    b
}

fn end_turn(
    b: &mut Battle,
    dex: &Pokedex,
    chart: &TypeChart,
    player: bool,
    mut observe: impl FnMut(&mut Battle),
) {
    b.play_steps(vec![Step::AdvanceSingleEndTurn {
        cursor: if player { 25 } else { 46 },
        order: [true, false],
        was_alive: [true, true],
    }]);
    for frame in 0..8000 {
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
    panic!("Yawn expiry did not return: {}", b.debug_phase());
}

#[test]
fn expiry_resamples_sleep_guards_and_only_draws_after_successful_admission() {
    let dex = Pokedex::shared();
    let mut durations = std::collections::BTreeSet::new();
    for player in [true, false] {
        for guard in 0..7 {
            for seed in 0..16 {
                let mut b = battle(dex);
                if player {
                    b.player_yawn = 1;
                } else {
                    b.enemy_yawn = 1;
                }
                let mon = if player { &mut b.player } else { &mut b.enemy };
                mon.ability = match guard {
                    1 => Some("INSOMNIA".into()),
                    2 => Some("VITAL_SPIRIT".into()),
                    4 => Some("SOUNDPROOF".into()),
                    _ => None,
                };
                if matches!(guard, 3 | 4) {
                    b.enemy_uproar = 2;
                }
                if guard == 5 {
                    if player {
                        b.player_status = StatusCondition::Burn;
                    } else {
                        b.enemy_status = StatusCondition::Burn;
                    }
                }
                if guard == 6 {
                    if player {
                        b.player_sub = 50;
                        b.player_safeguard = 5;
                    } else {
                        b.enemy_sub = 50;
                        b.enemy_safeguard = 5;
                    }
                }
                b.rng = EncounterRng::from_native_state(seed);
                let mut expected = b.rng.clone();
                let success = matches!(guard, 0 | 4 | 6);
                let duration = if success {
                    Some(firered_data::roll_sleep_duration(expected.next(4)))
                } else {
                    None
                };
                let mut steps = Vec::new();
                b.ent_yawn(player, &mut steps);
                assert_eq!(if player { b.player_yawn } else { b.enemy_yawn }, 0);
                assert_eq!(
                    (b.rng.state(), b.rng.calls()),
                    (expected.state(), expected.calls())
                );
                let status = if player {
                    b.player_status
                } else {
                    b.enemy_status
                };
                assert_eq!(matches!(status, StatusCondition::Sleep(_)), success);
                if let Some(turns) = duration {
                    assert_eq!(status, StatusCondition::Sleep(turns));
                    durations.insert(turns);
                }
                if guard == 5 {
                    assert_eq!(status, StatusCondition::Burn);
                }
                assert_eq!(!steps.is_empty(), success);
            }
        }
    }
    assert_eq!(durations, std::collections::BTreeSet::from([2, 3, 4, 5]));
}

#[test]
fn expiry_waits_for_status_movie_text_icon_and_visible_before_held_cure() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        for animations in [true, false] {
            for berry in [true, false] {
                let mut b = battle(dex);
                b.anim_on = animations;
                if player {
                    b.player_yawn = 1;
                } else {
                    b.enemy_yawn = 1;
                }
                let mon = if player { &mut b.player } else { &mut b.enemy };
                if berry {
                    mon.held_item = Some("CHESTO_BERRY".into());
                }
                b.party[0] = b.player.clone();
                b.rng = EncounterRng::from_native_state(0);
                let mut animated = false;
                let mut caption = false;
                let mut old_icon = false;
                let mut visible = false;
                end_turn(&mut b, dex, &chart, player, |b| {
                    animated |= b
                        .move_anim
                        .as_ref()
                        .is_some_and(|a| a.script_label() == "Status_Sleep");
                    if b.native_text_debug().is_some_and(|t| t["string_id"] == 35) {
                        caption = true;
                        assert!(b.message.join(" ").contains("fell asleep!"));
                        old_icon |= b.healthbox_status(player).is_none();
                        let mon = if player { &b.player } else { &b.enemy };
                        if b.single_replacement.status.is_some() && berry {
                            assert_eq!(mon.held_item.as_deref(), Some("CHESTO_BERRY"));
                        }
                    }
                    if b.single_replacement_debug()
                        .is_some_and(|r| r["status"]["phase"] == "Visible")
                    {
                        visible = true;
                        assert!(matches!(
                            b.healthbox_status(player),
                            StatusCondition::Sleep(_)
                        ));
                        if player {
                            assert_eq!(b.party[0].status, b.player.status);
                        }
                    }
                });
                assert!(caption && old_icon && visible);
                assert_eq!(animated, animations);
                let status = if player {
                    b.player_status
                } else {
                    b.enemy_status
                };
                assert_eq!(status.is_none(), berry);
                assert_eq!(if player { b.player_yawn } else { b.enemy_yawn }, 0);
                if berry {
                    assert_eq!(
                        if player {
                            &b.player.held_item
                        } else {
                            &b.enemy.held_item
                        },
                        &None
                    );
                }
            }
        }
    }
}

#[test]
fn drowsiness_counts_two_endturn_slots_and_expiry_ignores_a_later_substitute() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut b = battle(dex);
        if player {
            b.player_yawn = 2;
            b.player_sub = 50;
            b.player_safeguard = 5;
        } else {
            b.enemy_yawn = 2;
            b.enemy_sub = 50;
            b.enemy_safeguard = 5;
        }
        let rng = b.rng.state();
        end_turn(&mut b, dex, &chart, player, |_| {});
        assert_eq!(b.rng.state(), rng);
        assert_eq!(if player { b.player_yawn } else { b.enemy_yawn }, 1);
        assert!(b.player_status.is_none() && b.enemy_status.is_none());
        let mut animated = false;
        end_turn(&mut b, dex, &chart, player, |b| {
            animated |= b
                .move_anim
                .as_ref()
                .is_some_and(|a| a.script_label() == "Status_Sleep");
        });
        assert!(!animated);
        assert!(matches!(
            if player {
                b.player_status
            } else {
                b.enemy_status
            },
            StatusCondition::Sleep(_)
        ));
        assert_eq!(if player { b.player_sub } else { b.enemy_sub }, 50);
    }
}

#[test]
fn sleep_at_endturn_cancels_a_real_fly_preparation_and_restores_the_sprite() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut b = battle(dex);
        b.anim_on = true;
        b.player.moves = vec![("FLY".into(), 15)];
        b.player.speed = 500;
        b.enemy.speed = 10;
        if !player {
            std::mem::swap(&mut b.player, &mut b.enemy);
        }
        if player {
            b.player_yawn = 1;
        } else {
            b.enemy_yawn = 1;
        }
        b.party[0] = b.player.clone();
        let chosen = b.player.moves[0].0.clone();
        b.script = b.begin_live_turn(dex, &chart, &chosen, true);
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        let mut prepared = false;
        let mut sleeping = false;
        let mut made_visible = false;
        for frame in 0..20000 {
            b.dex_registration_vblank();
            prepared |= semi_target_move(&b, !player).is_some();
            sleeping |= b
                .move_anim
                .as_ref()
                .is_some_and(|a| a.script_label() == "Status_Sleep");
            made_visible |= b
                .single_replacement_debug()
                .is_some_and(|r| r["status"]["phase"] == "Visible");
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            b.update(dex, &chart, &input);
        }
        assert!(matches!(b.phase, BattlePhase::Menu));
        assert!(prepared && sleeping && made_visible);
        assert!(semi_target_move(&b, !player).is_none());
        assert!(matches!(
            if player {
                b.player_status
            } else {
                b.enemy_status
            },
            StatusCondition::Sleep(2..=5)
        ));
        let native = &b.native_sendout.as_ref().unwrap().owner;
        let sprite = native
            .live_battler_sprite(u8::from(!player))
            .expect("sleeping battler sprite");
        assert!(!native.sprites.slot(sprite).invisible);
        assert_eq!(
            if player {
                b.player.moves[0].1
            } else {
                b.enemy.moves[0].1
            },
            14
        );
    }
}
