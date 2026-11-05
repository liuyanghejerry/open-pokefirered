use super::*;
use crate::battle::party::tests::tap;

fn battle(dex: &Pokedex, species: &str, name: &str, seed: u32) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![Mon::new(dex, species, 30, &[name])],
        vec![Mon::new(dex, "UMBREON", 30, &["SPLASH"])],
        "TRAINER".into(),
        seed,
    );
    b.player.speed = 200;
    b.enemy.speed = 10;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.ability = Some("SYNCHRONIZE".into());
    b.anim_on = false;
    b.battle_style_set = true;
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b
}

fn turn(b: &mut Battle, dex: &Pokedex, chart: &TypeChart, mut observe: impl FnMut(&mut Battle)) {
    tap(b, dex, chart, GbButton::A);
    tap(b, dex, chart, GbButton::A);
    for frame in 0..12000 {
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
    panic!("Synchronize failed to return: {}", b.debug_phase());
}

#[test]
fn synchronize_cannot_poison_a_poison_type_using_toxic() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut landed = false;
    for seed in 0..32 {
        let mut b = battle(dex, "WEEZING", "TOXIC", seed);
        turn(&mut b, dex, &chart, |_| {});
        if b.enemy_status != StatusCondition::Poison {
            continue;
        }
        landed = true;
        assert_eq!(
            b.player_status,
            StatusCondition::None,
            "Synchronize's primary SetMoveEffect respects poison-type immunity"
        );
        assert_eq!(b.party[0].status, None);
        break;
    }
    assert!(landed, "the actual Toxic must land, not pass on a miss");
}

#[test]
fn sludge_bombs_secondary_poison_reflects_through_synchronize() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut landed = false;
    for seed in 0..32 {
        let mut b = battle(dex, "ALAKAZAM", "SLUDGE_BOMB", seed);
        b.player.ability = None;
        turn(&mut b, dex, &chart, |_| {});
        if b.enemy_status != StatusCondition::Poison {
            continue;
        }
        landed = true;
        assert_eq!(
            b.player_status,
            StatusCondition::Poison,
            "a successful secondary status must arm target Synchronize"
        );
        assert_eq!(b.party[0].status, Some(StatusCondition::Poison));
        break;
    }
    assert!(
        landed,
        "at least one deterministic secondary effect must occur"
    );
}

#[test]
fn synchronize_matches_original_primary_command_status_markers_and_gates() {
    let dex = Pokedex::shared();
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/synchronize/trace.csv").lines() {
        let row: Vec<u32> = line.split(',').map(|n| n.parse().unwrap()).collect();
        let (phase, actor, same, effect, profile) = (
            row[0] != 0,
            row[1] as usize,
            row[2] != 0,
            row[3] as u8,
            row[4],
        );
        let target = if same { actor } else { actor ^ 1 };
        let source = if phase { actor } else { target };
        let dest = if phase { target } else { actor };
        let mut b = battle(dex, "ALAKAZAM", "SPLASH", 3);
        for mon in [&mut b.player, &mut b.enemy] {
            mon.hp = 100;
            mon.ability = None;
            mon.type_ids = vec![dex.type_id("TYPE_NORMAL").unwrap()];
            mon.status = None;
        }
        let status = match effect {
            2 | 6 => StatusCondition::Poison,
            3 => StatusCondition::Burn,
            5 => StatusCondition::Paralysis,
            _ => unreachable!(),
        };
        if source == 0 {
            b.player.ability = Some("SYNCHRONIZE".into());
            b.player_status = status;
            b.player_toxic_turns = u8::from(effect == 6);
        } else {
            b.enemy.ability = Some("SYNCHRONIZE".into());
            b.enemy_status = status;
            b.enemy_toxic_turns = u8::from(effect == 6);
        }
        b.native_single_action_actor(actor);
        b.native_single_move_target(target);
        b.native_move_marker = SYNCHRONIZE_PENDING;
        b.native_last_used_ability = 99;
        b.single_move_registers.synchronize_effect = effect;
        let (mon, s, toxic, sub, safe) = if dest == 0 {
            (
                &mut b.player,
                &mut b.player_status,
                &mut b.player_toxic_turns,
                &mut b.player_sub,
                &mut b.player_safeguard,
            )
        } else {
            (
                &mut b.enemy,
                &mut b.enemy_status,
                &mut b.enemy_toxic_turns,
                &mut b.enemy_sub,
                &mut b.enemy_safeguard,
            )
        };
        match profile {
            1 => mon.hp = 0,
            2 => *sub = 1,
            3 => {
                *s = StatusCondition::Burn;
                *toxic = 0;
            }
            4..=6 => {
                mon.ability =
                    Some(["IMMUNITY", "WATER_VEIL", "LIMBER"][(profile - 4) as usize].into())
            }
            7..=9 => {
                mon.type_ids = vec![dex
                    .type_id(["TYPE_POISON", "TYPE_STEEL", "TYPE_FIRE"][(profile - 7) as usize])
                    .unwrap()]
            }
            10 => {
                mon.ability = Some("SHIELD_DUST".into());
                *safe = 5;
            }
            11 => b.native_move_marker = 0,
            12 => {
                if source == 0 {
                    b.player.ability = None;
                } else {
                    b.enemy.ability = None;
                }
            }
            13 => {
                if source == 0 {
                    b.player.hp = 0;
                } else {
                    b.enemy.hp = 0;
                }
            }
            14 => b.safari = true,
            15 | 16 => {
                mon.type_ids = vec![dex
                    .type_id(if profile == 15 {
                        "TYPE_ELECTRIC"
                    } else {
                        "TYPE_GROUND"
                    })
                    .unwrap()]
            }
            17 => {
                if source == 0 {
                    b.player_status = StatusCondition::None;
                    b.player_toxic_turns = 0;
                } else {
                    b.enemy_status = StatusCondition::None;
                    b.enemy_toxic_turns = 0;
                }
            }
            18 => {
                *s = StatusCondition::None;
                *toxic = 4;
            }
            _ => {}
        }
        let rng = (b.rng.state(), b.rng.calls());
        let applied = b.apply_single_synchronize(phase);
        assert_eq!(applied.is_some(), row[5] != 0, "{line}");
        assert_eq!(b.native_move_marker, row[6], "{line}");
        assert_eq!(
            u32::from(b.single_move_registers.synchronize_effect),
            row[7],
            "{line}"
        );
        let raw = |s, toxic: u8| {
            let bits = match s {
                StatusCondition::None => 0,
                StatusCondition::Poison if toxic > 0 => 128,
                StatusCondition::Poison => 8,
                StatusCondition::Burn => 16,
                StatusCondition::Paralysis => 64,
                _ => unreachable!(),
            };
            bits | (u32::from(toxic.saturating_sub(1)) << 8)
        };
        assert_eq!(
            [
                raw(b.player_status, b.player_toxic_turns),
                raw(b.enemy_status, b.enemy_toxic_turns)
            ],
            [row[8], row[9]],
            "{line}"
        );
        assert_eq!(u32::from(b.native_last_used_ability), row[10], "{line}");
        let data = applied
            .as_ref()
            .filter(|e| e.status.is_some())
            .map_or(0, |e| 1u32 << e.id);
        assert_eq!(data, row[11], "{line}");
        let child = applied
            .as_ref()
            .map_or(0, |e| match (e.status, e.string_id) {
                (Some(StatusCondition::Poison), _) => 2,
                (Some(StatusCondition::Burn), _) => 3,
                (Some(StatusCondition::Paralysis), _) => 5,
                (_, Some(355 | 362)) => match effect {
                    2 | 6 => 7,
                    3 => 8,
                    5 => 9,
                    _ => unreachable!(),
                },
                _ => 0,
            });
        assert_eq!(child, row[12], "{line}");
        let chooser = applied.as_ref().map_or(0, |e| match e.string_id {
            Some(362) => 2,
            Some(_) => 1,
            None => 0,
        });
        assert_eq!(chooser, row[13], "{line}");
        assert_eq!(row[14], 0);
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        count += 1;
    }
    assert_eq!(count, 608);
}

#[test]
fn toxic_reflection_ignores_users_substitute_and_safeguard_and_waits_for_its_icon() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut saw = false;
    for seed in 0..32 {
        let mut b = battle(dex, "ALAKAZAM", "TOXIC", seed);
        b.player.ability = None;
        b.player_sub = 20;
        b.player_safeguard = 5;
        let pp = b.enemy.moves[0].1;
        let mut waits = 0;
        let mut icon = false;
        turn(&mut b, dex, &chart, |b| {
            if let Some(effect) = b.single_replacement.status.as_ref() {
                if effect.id == 0 && effect.status.is_some() {
                    saw = true;
                    assert_eq!(b.player_status, StatusCondition::Poison);
                    assert_eq!(b.player_toxic_turns, 0, "Toxic reflects as ordinary poison");
                    assert_eq!(b.enemy.moves[0].1, pp);
                    if let Some(r) = b.single_replacement_debug() {
                        if r["reason"] == "StatusReturn" && r["status"]["phase"] == "Wait" {
                            assert_eq!(b.party[0].status, Some(StatusCondition::Poison));
                            assert_eq!(b.native_text_debug().unwrap()["string_id"], 41);
                            assert_eq!(b.healthbox_status(true), StatusCondition::None);
                            if b.native_sendout.as_ref().unwrap().owner.state.exec_mask == 0 {
                                waits += 1;
                            }
                        }
                        if r["status"]["phase"] == "Return" {
                            icon = true;
                            assert_eq!(b.healthbox_status(true), StatusCondition::Poison);
                        }
                    }
                }
            }
        });
        if saw {
            assert_eq!(waits, 64);
            assert!(icon);
            assert!(b.enemy_toxic_turns > 0);
            break;
        }
    }
    assert!(saw);
}

#[test]
fn contact_synchronize_finishes_its_native_scroll_before_the_attackers_lum_berry() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut reflected = false;
    for seed in 0..32 {
        let mut b = battle(dex, "ALAKAZAM", "SCRATCH", seed);
        b.player.ability = Some("SYNCHRONIZE".into());
        b.player.held_item = Some("LUM_BERRY".into());
        b.party[0] = b.player.clone();
        b.enemy.ability = Some("STATIC".into());
        let pp = b.enemy.moves[0].1;
        turn(&mut b, dex, &chart, |b| {
            if b.single_replacement_debug()
                .is_some_and(|r| r["reason"] == "StatusReturn" && r["status"]["phase"] == "Wait")
                && b.single_replacement.status.as_ref().is_some_and(|s| s.id == 1)
            {
                reflected = true;
                assert_eq!(b.native_text_debug().unwrap()["string_id"], 56);
                assert!(b
                    .debug_native_message_raw_for_name_test()
                    .unwrap()
                    .contains(&0xfa));
                assert_eq!(b.enemy_status, StatusCondition::Paralysis);
                assert_eq!(b.player_status, StatusCondition::Paralysis);
                assert_eq!(b.player.held_item.as_deref(), Some("LUM_BERRY"));
                assert_eq!(b.enemy.moves[0].1, pp);
            }
            if b.single_replacement
                .held
                .as_ref()
                .is_some_and(|e| e.item == "LUM_BERRY")
            {
                assert!(reflected, "MoveEnd case 8 must wait for case 5");
            }
        });
        if reflected {
            assert_eq!(b.player_status, StatusCondition::None);
            assert_eq!(b.enemy_status, StatusCondition::Paralysis);
            assert_eq!(b.player_last_consumed.as_deref(), Some("LUM_BERRY"));
            break;
        }
    }
    assert!(reflected);
}

#[test]
fn synchronize_on_both_sides_does_not_loop_or_leak_into_the_next_action() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut covered = false;
    for seed in 0..32 {
        let mut b = battle(dex, "ALAKAZAM", "TOXIC", seed);
        b.player.ability = Some("SYNCHRONIZE".into());
        let mut returns = [0; 2];
        let mut was_return = false;
        turn(&mut b, dex, &chart, |b| {
            let returning = b
                .single_replacement_debug()
                .is_some_and(|r| r["reason"] == "StatusReturn");
            if returning && !was_return {
                let target = b.single_replacement.status.as_ref().unwrap().id as usize;
                returns[target] += 1;
            }
            was_return = returning;
        });
        if b.player_status != StatusCondition::Poison {
            continue;
        }
        assert_eq!(
            returns, [1, 1],
            "one initial status and one reflection; the existing status stops recursion"
        );
        assert_eq!(
            b.native_move_marker & (STATUS_ABILITY_EFFECT | SYNCHRONIZE_PENDING),
            0
        );
        b.player.moves = vec![("SPLASH".into(), 40)];
        turn(&mut b, dex, &chart, |b| {
            assert!(
                b.single_replacement.status.is_none(),
                "the next action must not replay an old status"
            );
        });
        covered = true;
        break;
    }
    assert!(covered);
}

fn capture(b: &mut Battle, name: &str) {
    use dotzuki_engine::{
        render::{FrameBuffer, Rgba},
        render_config::RenderConfig,
    };
    let before = (
        b.single_replacement_debug(),
        b.rng.state(),
        b.rng.calls(),
        b.player_status,
        b.enemy_status,
    );
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw(&mut fb);
    let pixels = fb.data.clone();
    b.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(
        before,
        (
            b.single_replacement_debug(),
            b.rng.state(),
            b.rng.calls(),
            b.player_status,
            b.enemy_status
        )
    );
    if let Some(dir) = std::env::var_os("FIRERED_SYNCHRONIZE_CAPTURE") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        fb.save_png(&dir.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn reflected_status_uses_its_actual_animation_and_original_message_before_the_icon() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (name, label, string_id) in [
        ("TOXIC", "Status_Poison", 41),
        ("WILL_O_WISP", "Status_Burn", 47),
        ("THUNDER_WAVE", "Status_Paralysis", 56),
    ] {
        let mut observed = false;
        for seed in 0..32 {
            let mut b = battle(dex, "SNORLAX", name, seed);
            b.player.ability = None;
            b.anim_on = true;
            let mut movie = false;
            let mut pictured = false;
            turn(&mut b, dex, &chart, |b| {
                if b.single_replacement
                    .status
                    .as_ref()
                    .is_some_and(|e| e.id == 0 && e.status.is_some())
                {
                    movie |= b
                        .move_anim
                        .as_ref()
                        .is_some_and(|a| a.script_label() == label);
                    if b.single_replacement_debug().is_some_and(|r| {
                        r["reason"] == "StatusReturn"
                            && r["status"]["phase"] == "Wait"
                            && r["status"]["wait"] == 2
                    }) {
                        assert!(movie, "{name}: its animation returns before printstring");
                        assert_eq!(b.native_text_debug().unwrap()["string_id"], string_id);
                        assert_eq!(b.healthbox_status(true), StatusCondition::None);
                        capture(b, label);
                        pictured = true;
                    }
                }
            });
            if movie {
                assert!(pictured);
                observed = true;
                break;
            }
        }
        assert!(observed, "{name} must land and run {label}");
    }
}
