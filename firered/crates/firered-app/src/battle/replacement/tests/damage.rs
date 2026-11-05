//! Actual selected move -> DataHP -> MoveEnd -> ActionFinished. These tests
//! observe the same prepared hit and callbacks used by Game, not text cues.
use super::*;
use crate::battle::action_finished::{Services, Terminal};

#[test]
fn single_damage_records_actual_loss_but_retains_overkill_and_first_hit() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for player in [true, false] {
        for (name, endure, substitute) in [
            ("POUND", false, false),
            ("FALSE_SWIPE", false, false),
            ("POUND", true, false),
            ("POUND", false, true),
        ] {
            for previous in [0, 13] {
                let mut b = battle(d);
                for mon in [&mut b.player, &mut b.enemy] {
                    mon.hp = 5;
                    mon.max_hp = 160;
                    mon.attack = 10_000;
                    mon.defense = 1;
                    mon.moves = vec![(name.into(), 30)];
                    mon.ability = None;
                }
                b.party[0] = b.player.clone();
                if player {
                    b.enemy_endure = endure;
                    b.enemy_sub = if substitute { 3 } else { 0 };
                } else {
                    b.player_endure = endure;
                    b.player_sub = if substitute { 3 } else { 0 };
                }
                let target = usize::from(player);
                b.single_move_registers.special[target].first_damage = previous;
                b.play_steps(vec![Step::ExecuteSingleAction {
                    player,
                    move_name: name.into(),
                    rebound: false,
                    selection: None,
                }]);
                let mut observed = false;
                for frame in 0..4000 {
                    if let Some(p) = &b.pending_single_post {
                        assert!(p.damage > 5, "the actual attack must overkill this target");
                        let loss = if substitute {
                            3
                        } else if endure || name == "FALSE_SWIPE" {
                            4
                        } else {
                            5
                        };
                        let packet = if !substitute && (endure || name == "FALSE_SWIPE") {
                            4
                        } else {
                            i32::from(p.damage)
                        };
                        let bank = b.single_move_registers.special[target];
                        assert_eq!(b.single_move_registers.damage, packet);
                        assert_eq!(
                            bank.first_damage,
                            if previous == 0 { loss } else { previous }
                        );
                        assert_eq!(bank.physical_damage, if substitute { 0 } else { loss });
                        assert_eq!(bank.special_damage, 0);
                        observed = true;
                        break;
                    }
                    tick(&mut b, d, &c, frame);
                }
                assert!(observed, "{player} {name} {endure} {substitute} {previous}");
            }
        }
    }
}

#[test]
fn single_live_damage_commits_action_banks_only_at_datahp_and_clears_at_action_finished() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for player in [true, false] {
        for name in ["POUND", "WATER_GUN", "HIDDEN_POWER", "WEATHER_BALL"] {
            for substitute in [false, true] {
                let mut b = battle(d);
                let target = usize::from(player);
                for mon in [&mut b.player, &mut b.enemy] {
                    mon.hp = 160;
                    mon.max_hp = 160;
                    mon.attack = 30;
                    mon.sp_atk = 30;
                    mon.defense = 100;
                    mon.sp_def = 100;
                    mon.moves = vec![(name.into(), 30)];
                    mon.ability = None;
                }
                b.party[0] = b.player.clone();
                if substitute {
                    if player {
                        b.enemy_sub = 3;
                    } else {
                        b.player_sub = 3;
                    }
                }
                b.play_steps(vec![Step::ExecuteSingleAction {
                    player,
                    move_name: name.into(),
                    rebound: false,
                    selection: None,
                }]);
                let mut armed = false;
                let mut committed = false;
                for frame in 0..5000 {
                    if b.pending_single_damage.is_some() {
                        armed = true;
                        assert_eq!(b.single_move_registers.special[target].first_damage, 0);
                    }
                    if let Some(p) = &b.pending_single_post {
                        if p.data_committed && !committed {
                            let hp = if player { b.enemy.hp } else { b.player.hp };
                            let sub = if player { b.enemy_sub } else { b.player_sub };
                            let loss = if substitute {
                                p.before_sub - sub
                            } else {
                                p.before_hp - hp
                            };
                            assert!(loss > 0);
                            let bank = b.single_move_registers.special[target];
                            assert_eq!(bank.first_damage, i32::from(loss));
                            assert_eq!(b.single_move_registers.damage, i32::from(p.damage));
                            let physical = name != "WATER_GUN";
                            assert_eq!(
                                bank.physical_damage,
                                if !substitute && physical {
                                    i32::from(loss)
                                } else {
                                    0
                                }
                            );
                            assert_eq!(
                                bank.special_damage,
                                if !substitute && !physical {
                                    i32::from(loss)
                                } else {
                                    0
                                }
                            );
                            if !substitute {
                                assert_eq!(
                                    if physical {
                                        bank.physical_source
                                    } else {
                                        bank.special_source
                                    },
                                    (target ^ 1) as u8
                                );
                            }
                            if name == "HIDDEN_POWER" {
                                assert_ne!(b.single_move_registers.dynamic_type & 0xC0, 0);
                            }
                            if name == "WEATHER_BALL" {
                                assert_eq!(b.single_move_registers.dynamic_type, 0x80);
                            }
                            committed = true;
                        }
                    }
                    if committed && !b.single_action_active() {
                        break;
                    }
                    tick(&mut b, d, &c, frame);
                }
                assert!(armed && committed, "{player} {name} {substitute}");
                assert!(!b.single_action_active());
                assert_eq!(b.single_move_registers.damage, 0);
                assert_eq!(b.single_move_registers.dynamic_type, 0);
                assert!(b
                    .single_move_registers
                    .special
                    .iter()
                    .all(|s| *s == Default::default()));
            }
        }
    }
}

#[test]
fn nothing_is_fainted_does_not_clear_the_prior_damage_banks() {
    let mut b = battle(Pokedex::shared());
    b.single_damage_record(1, 300, 27, Some(true));
    b.single_move_registers.dynamic_type = 0x8A;
    let bank = b.single_move_registers.special;
    Services::action_finished(&mut b, 0, Terminal::NothingIsFainted);
    assert_eq!(b.single_move_registers.special, bank);
    assert_eq!(b.single_move_registers.damage, 300);
    assert_eq!(b.single_move_registers.dynamic_type, 0x8A);
    Services::action_finished(&mut b, 0, Terminal::End2);
    assert!(b
        .single_move_registers
        .special
        .iter()
        .all(|s| *s == Default::default()));
    assert_eq!(b.single_move_registers.damage, 0);
    assert_eq!(b.single_move_registers.dynamic_type, 0);
}
