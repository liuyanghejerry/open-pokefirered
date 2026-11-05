use super::{Effect, STATUS_ABILITY_EFFECT};
use crate::battle::party::tests::tap;
use crate::battle::*;

fn battle(dex: &Pokedex, name: &str, seed: u32) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![Mon::new(dex, "SNORLAX", 30, &[name])],
        vec![Mon::new(dex, "WOBBUFFET", 30, &["SPLASH"])],
        "TRAINER".into(),
        seed,
    );
    b.player.ability = None;
    b.enemy.ability = None;
    b.player.speed = 500;
    b.enemy.speed = 10;
    b.enemy.hp = 5000;
    b.enemy.max_hp = 5000;
    b.anim_on = false;
    b.text_speed = 2;
    b.battle_style_set = true;
    b.phase = BattlePhase::Menu;
    b
}

fn turn(b: &mut Battle, dex: &Pokedex, chart: &TypeChart, mut observe: impl FnMut(&mut Battle)) {
    tap(b, dex, chart, GbButton::A);
    tap(b, dex, chart, GbButton::A);
    for frame in 0..15000 {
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
    panic!("status child failed to return: {}", b.debug_phase());
}

#[test]
fn actual_tri_attack_selects_burn_freeze_and_paralysis() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut seen = [false; 3];
    for seed in 0..96 {
        let mut b = battle(dex, "TRI_ATTACK", seed);
        turn(&mut b, dex, &chart, |b| match b.enemy_status {
            StatusCondition::Burn => seen[0] = true,
            StatusCondition::Freeze => seen[1] = true,
            StatusCondition::Paralysis => seen[2] = true,
            _ => {}
        });
        if seen.iter().all(|yes| *yes) {
            break;
        }
    }
    assert_eq!(
        seen, [true; 3],
        "Tri Attack must choose among all three original effects"
    );
}

#[test]
fn actual_shield_dust_blocks_major_status_secondaries_after_damage() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for name in [
        "POISON_STING",
        "EMBER",
        "ICE_BEAM",
        "THUNDER_SHOCK",
        "TRI_ATTACK",
    ] {
        let mut hit = false;
        for seed in 0..24 {
            let mut b = battle(dex, name, seed);
            b.enemy.ability = Some("SHIELD_DUST".into());
            turn(&mut b, dex, &chart, |b| {
                assert_eq!(b.enemy_status, StatusCondition::None, "{name}/{seed}");
                assert_eq!(b.native_move_marker & move_end::SYNCHRONIZE_PENDING, 0);
            });
            hit |= b.enemy.hp < 5000;
        }
        assert!(hit, "{name} must actually damage the target");
    }
}

#[test]
fn major_status_command_matches_original_c_gates_markers_and_random_draws() {
    let dex = Pokedex::shared();
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/status_effect/trace.csv").lines() {
        let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, effect, profile, sample) = (row[0] as usize, row[1] as u8, row[2], row[3]);
        let dest = if profile == 32 { actor } else { actor ^ 1 };
        let mut b = battle(dex, "SPLASH", 0);
        for mon in [&mut b.player, &mut b.enemy] {
            mon.hp = 100;
            mon.type_ids = vec![dex.type_id("TYPE_NORMAL").unwrap()];
            mon.ability = None;
            mon.status = None;
        }
        b.native_single_action_actor(actor);
        b.native_single_move_target(actor ^ 1);
        b.native_move_marker = 0;
        b.native_last_used_ability = 99;
        b.single_move_registers.synchronize_effect = 99;
        b.single_move_registers.result = 0;
        b.bide_phase = 2;
        b.enemy_bide_phase = 2;
        let (mon, status, toxic, sub, safeguard) = if dest == 0 {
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
            2 | 32 | 34 => *sub = 1,
            3 => *status = StatusCondition::Burn,
            4 => mon.ability = Some("SHIELD_DUST".into()),
            5 => *safeguard = 5,
            6..=11 => {
                mon.ability = Some(
                    [
                        "IMMUNITY",
                        "WATER_VEIL",
                        "LIMBER",
                        "MAGMA_ARMOR",
                        "INSOMNIA",
                        "VITAL_SPIRIT",
                    ][(profile - 6) as usize]
                        .into(),
                )
            }
            12..=17 => {
                mon.type_ids = vec![dex
                    .type_id(
                        [
                            "TYPE_POISON",
                            "TYPE_STEEL",
                            "TYPE_FIRE",
                            "TYPE_ICE",
                            "TYPE_GROUND",
                            "TYPE_ELECTRIC",
                        ][(profile - 12) as usize],
                    )
                    .unwrap()]
            }
            18 | 19 => {
                b.weather = 2;
                if profile == 19 {
                    let actor = if actor == 0 {
                        &mut b.player
                    } else {
                        &mut b.enemy
                    };
                    actor.ability = Some("CLOUD_NINE".into());
                }
            }
            20 | 21 => {
                if profile == 21 {
                    mon.ability = Some("SOUNDPROOF".into());
                }
                if actor == 0 {
                    b.player_uproar = 2;
                } else {
                    b.enemy_uproar = 2;
                }
            }
            22 => *toxic = 4,
            23 => {
                b.native_move_marker = STATUS_ABILITY_EFFECT;
                mon.ability = Some("SHIELD_DUST".into());
                *safeguard = 5;
            }
            24 => {
                b.native_move_marker = STATUS_ABILITY_EFFECT;
                mon.ability = Some("IMMUNITY".into());
            }
            25..=27 => {
                mon.ability =
                    Some(["IMMUNITY", "WATER_VEIL", "LIMBER"][(profile - 25) as usize].into())
            }
            28 => {
                mon.ability = Some("SHIELD_DUST".into());
                *safeguard = 5;
            }
            29 => mon.ability = Some("IMMUNITY".into()),
            30 => b.pokedude = Battle::new_pokedude(dex, 0, 1, 0).pokedude,
            31 => {
                if actor == 0 {
                    b.player.hp = 0;
                } else {
                    b.enemy.hp = 0;
                }
            }
            33 => {
                b.native_move_marker = STATUS_ABILITY_EFFECT;
                mon.type_ids = vec![dex.type_id("TYPE_POISON").unwrap()];
            }
            _ => {}
        }
        b.rng = EncounterRng::from_native_state(sample.wrapping_mul(0x9e37_79b9));
        let change = b.apply_single_major_status(
            Effect::from_byte(effect).unwrap(),
            matches!(profile, 28 | 29 | 33 | 34),
            matches!(profile, 25..=27),
            profile == 32,
            false,
        );
        let raw = |status, toxic: u8| {
            let bits = match status {
                StatusCondition::None => 0,
                StatusCondition::Sleep(t) => u32::from(t),
                StatusCondition::Poison if toxic > 0 => 128,
                StatusCondition::Poison => 8,
                StatusCondition::Burn => 16,
                StatusCondition::Freeze => 32,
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
            [row[4], row[5]],
            "{line}"
        );
        assert_eq!(b.native_move_marker, row[6], "{line}");
        assert_eq!(
            u32::from(b.single_move_registers.synchronize_effect),
            row[7],
            "{line}"
        );
        assert_eq!(u32::from(b.single_move_registers.result), row[8], "{line}");
        assert_eq!(u32::from(b.native_last_used_ability), row[9], "{line}");
        assert_eq!(
            change.status.map_or(0, |_| 1u32 << change.id),
            row[10],
            "{line}"
        );
        let child = if let Some(status) = change.status {
            let toxic = if change.id == 0 {
                b.player_toxic_turns
            } else {
                b.enemy_toxic_turns
            };
            Effect::from_status(status, toxic > 0).unwrap() as u32
        } else {
            match change.string_id {
                Some(201) => 7,
                Some(305) => 8,
                Some(199) => 9,
                Some(355) => match b.native_last_used_ability {
                    17 => 7,
                    41 => 8,
                    7 => 9,
                    _ => unreachable!(),
                },
                Some(362) => {
                    if effect == 3 {
                        8
                    } else {
                        7
                    }
                }
                None => 0,
                _ => unreachable!("{line}"),
            }
        };
        assert_eq!(child, row[11], "{line}");
        let chooser = match change.string_id {
            None => 99,
            Some(362) => 2,
            Some(355) => 1,
            _ if change.status.is_some() && matches!(profile, 23 | 24 | 33) => 1,
            _ => 0,
        };
        assert_eq!(chooser, row[12], "{line}");
        assert_eq!(b.rng.calls(), u64::from(row[13]), "{line}");
        assert_eq!(b.rng.state(), row[14], "{line}");
        let cancel_mask = u32::from(b.bide_phase == 0) | (u32::from(b.enemy_bide_phase == 0) << 1);
        assert_eq!(cancel_mask, row[15], "{line}");
        count += 1;
    }
    assert_eq!(count, 3920);
}

#[test]
fn chance_draw_precedes_guards_and_tri_selection_precedes_safeguard() {
    let dex = Pokedex::shared();
    for live in [false, true] {
        for name in ["TRI_ATTACK", "POISON_FANG", "ICE_BEAM", "SECRET_POWER"] {
            for guard in 0..5 {
                let mut b = battle(dex, name, 0);
                b.native_single_action_actor(0);
                b.native_single_move_target(1);
                match guard {
                    0 => b.enemy.ability = Some("SHIELD_DUST".into()),
                    1 => b.enemy_safeguard = 5,
                    2 => b.enemy_status = StatusCondition::Burn,
                    3 => b.enemy.hp = 0,
                    4 => {} // The hit just broke its substitute.
                    _ => unreachable!(),
                }
                let mut mv = dex.move_(name).unwrap().clone();
                if name == "SECRET_POWER" {
                    mv.effect = "EFFECT_SLEEP_HIT".into();
                }
                mv.secondary_effect_chance = 100;
                let mut expected = b.rng.clone();
                expected.next(100);
                if name == "TRI_ATTACK" && guard == 1 {
                    expected.next(3);
                }
                let mut steps = vec![];
                apply_single_riders(
                    &mut b,
                    dex,
                    true,
                    name.into(),
                    mv.clone(),
                    mv.clone(),
                    mv,
                    10,
                    &mut steps,
                    None,
                    false,
                    None,
                    live,
                    guard == 4,
                );
                assert_eq!(
                    b.enemy_status,
                    if guard == 2 {
                        StatusCondition::Burn
                    } else {
                        StatusCondition::None
                    }
                );
                assert_eq!(
                    (b.rng.state(), b.rng.calls()),
                    (expected.state(), expected.calls()),
                    "{name}/{guard}/{live}"
                );
                assert!(steps.is_empty());
            }
        }
    }
}

#[test]
fn pokedude_secondary_restriction_preserves_only_its_original_sleep_exception() {
    let dex = Pokedex::shared();
    for effect in [
        "EFFECT_CONFUSE_HIT",
        "EFFECT_PARALYZE_HIT",
        "EFFECT_SLEEP_HIT",
    ] {
        let mut b = battle(dex, "SECRET_POWER", 0);
        b.pokedude = Battle::new_pokedude(dex, 0, 1, 0).pokedude;
        b.native_single_action_actor(0);
        b.native_single_move_target(1);
        let mut mv = dex.move_("SECRET_POWER").unwrap().clone();
        mv.effect = effect.into();
        mv.secondary_effect_chance = 100;
        let mut expected = b.rng.clone();
        expected.next(100);
        let status = if effect == "EFFECT_SLEEP_HIT" {
            StatusCondition::Sleep(firered_data::roll_sleep_duration(expected.next(4)))
        } else {
            StatusCondition::None
        };
        let (_, confusion, _) = apply_single_riders(
            &mut b,
            dex,
            true,
            "SECRET_POWER".into(),
            mv.clone(),
            mv.clone(),
            mv,
            10,
            &mut vec![],
            None,
            false,
            None,
            true,
            false,
        );
        assert!(!confusion, "Pokédude's opponent cannot acquire confusion");
        assert_eq!(b.enemy_status, status);
        assert_eq!(
            (b.rng.state(), b.rng.calls()),
            (expected.state(), expected.calls())
        );
    }
}

fn capture(b: &mut Battle, label: &str) {
    use dotzuki_engine::{
        render::{FrameBuffer, Rgba},
        render_config::RenderConfig,
    };
    let before = (b.rng.state(), b.rng.calls(), b.single_replacement_debug());
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw(&mut fb);
    let pixels = fb.data.clone();
    b.draw(&mut fb);
    assert_eq!(fb.data, pixels);
    assert_eq!(
        before,
        (b.rng.state(), b.rng.calls(), b.single_replacement_debug())
    );
    if let Some(dir) = std::env::var_os("FIRERED_STATUS_EFFECT_CAPTURE") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        fb.save_png(&dir.join(format!("{label}.png"))).unwrap();
    }
}

#[test]
fn actual_hit_status_runs_animation_native_text_and_wait64_before_its_icon() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut seen = [false; 6];
    for name in ["TRI_ATTACK", "POISON_FANG", "SECRET_POWER", "POISON_TAIL"] {
        for seed in 0..96 {
            let mut b = battle(dex, name, seed);
            b.terrain = firered_data::battle::TERRAIN_LONG_GRASS;
            b.anim_on = true;
            let enemy_pp = b.enemy.moves[0].1;
            let mut animation = false;
            let mut waits = 0;
            let mut icon = false;
            let mut current = None;
            turn(&mut b, dex, &chart, |b| {
                let Some(change) = b.single_replacement.status.as_ref() else {
                    return;
                };
                let Some(status) = change.status else {
                    return;
                };
                assert_eq!(change.id, 1);
                let (index, label, string_id) = match status {
                    StatusCondition::Burn => (0, "Status_Burn", 46),
                    StatusCondition::Freeze => (1, "Status_Freeze", 49),
                    StatusCondition::Paralysis => (2, "Status_Paralysis", 55),
                    StatusCondition::Poison if name == "POISON_FANG" => (3, "Status_Poison", 44),
                    StatusCondition::Sleep(_) => (4, "Status_Sleep", 35),
                    StatusCondition::Poison => (5, "Status_Poison", 40),
                    _ => unreachable!(),
                };
                current = Some(index);
                animation |= b
                    .move_anim
                    .as_ref()
                    .is_some_and(|a| a.script_label() == label);
                let Some(r) = b.single_replacement_debug() else {
                    return;
                };
                if r["reason"] == "StatusReturn" && r["status"]["phase"] == "Wait" {
                    assert!(animation);
                    assert_eq!(b.native_text_debug().unwrap()["string_id"], string_id);
                    assert_eq!(b.healthbox_status(false), StatusCondition::None);
                    assert_eq!(b.enemy.moves[0].1, enemy_pp);
                    if b.native_sendout.as_ref().unwrap().owner.state.exec_mask == 0 {
                        waits += 1;
                    }
                    if r["status"]["wait"] == 2 && !seen[index] {
                        capture(b, &format!("{name}_{label}"));
                        seen[index] = true;
                    }
                }
                if r["status"]["phase"] == "Return" {
                    assert_eq!(b.healthbox_status(false), status);
                    icon = true;
                }
            });
            if let Some(index) = current {
                assert_eq!(waits, 64, "{name}/{seed}");
                assert!(icon && seen[index]);
            }
            if name == "TRI_ATTACK" && seen[..3].iter().all(|v| *v)
                || name == "POISON_FANG" && seen[3]
                || name == "SECRET_POWER" && seen[4]
                || name == "POISON_TAIL" && seen[5]
            {
                break;
            }
        }
    }
    assert_eq!(seen, [true; 6]);
}

#[test]
fn specialized_damage_scripts_keep_their_status_secondary() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (name, expected) in [
        ("THUNDER", StatusCondition::Paralysis),
        ("BLAZE_KICK", StatusCondition::Burn),
        ("POISON_TAIL", StatusCondition::Poison),
    ] {
        let mut seen = false;
        for seed in 0..96 {
            let mut b = battle(dex, name, seed);
            turn(&mut b, dex, &chart, |b| seen |= b.enemy_status == expected);
            if seen {
                break;
            }
        }
        assert!(seen, "{name}'s original script must apply its secondary");
    }
}

#[test]
fn enemy_secondary_updates_player_party_before_text_and_then_synchronizes() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut covered = false;
    for seed in 0..96 {
        let mut b = battle(dex, "SPLASH", seed);
        b.player = Mon::new(dex, "ALAKAZAM", 30, &["SPLASH"]);
        b.player.hp = 5000;
        b.player.max_hp = 5000;
        b.player.speed = 500;
        b.player.ability = Some("SYNCHRONIZE".into());
        b.party[0] = b.player.clone();
        b.enemy.moves = vec![("SLUDGE_BOMB".into(), 10)];
        let mut original = false;
        let mut reflected = false;
        turn(&mut b, dex, &chart, |b| {
            let Some(r) = b.single_replacement_debug() else {
                return;
            };
            if r["reason"] != "StatusReturn" || r["status"]["phase"] != "Wait" {
                return;
            }
            let id = b.single_replacement.status.as_ref().unwrap().id;
            assert_eq!(b.player_status, StatusCondition::Poison);
            assert_eq!(b.party[0].status, Some(StatusCondition::Poison));
            if id == 0 {
                original = true;
                assert_eq!(b.enemy_status, StatusCondition::None);
                assert_eq!(b.native_text_debug().unwrap()["string_id"], 40);
                assert_eq!(b.healthbox_status(true), StatusCondition::None);
            } else {
                reflected = true;
                assert!(
                    original,
                    "target Synchronize waits for the original status child"
                );
                assert_eq!(b.enemy_status, StatusCondition::Poison);
                assert_eq!(b.native_text_debug().unwrap()["string_id"], 41);
                assert_eq!(b.healthbox_status(true), StatusCondition::Poison);
            }
        });
        if original {
            assert!(reflected);
            covered = true;
            break;
        }
    }
    assert!(covered);
}
