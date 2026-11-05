use super::*;

#[path = "yawn_tests.rs"]
mod yawn;

fn battle(dex: &Pokedex, name: &str) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![Mon::new(dex, "ALAKAZAM", 30, &[name])],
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
    b.anim_on = false;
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
    action_seed(b, dex, chart, name, 0, observe);
}

fn action_seed(
    b: &mut Battle,
    dex: &Pokedex,
    chart: &TypeChart,
    name: &str,
    seed: u32,
    observe: impl FnMut(&mut Battle),
) {
    actions_seed(b, dex, chart, name, seed, 1, observe);
}

fn actions_seed(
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
    // The selected queue is frozen; no fixture mutation after execution starts.
    b.rng = EncounterRng::from_native_state(seed);
    let before = b.single_action_owner.completed();
    for frame in 0..15000 {
        // Game publishes CopyWindowToVram in VBlank after the previous CB2.
        b.dex_registration_vblank();
        observe(b);
        if b.single_action_owner.completed() >= before + count {
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update(dex, chart, &input);
    }
    panic!("direct status action stalled: {}", b.debug_phase());
}

#[test]
fn actual_direct_status_animates_before_data_then_waits_before_icon_for_both_sides() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        for anim in [false, true] {
            for (name, string_id) in [
                ("HYPNOSIS", 35),
                ("POISON_POWDER", 40),
                ("TOXIC", 44),
                ("WILL_O_WISP", 46),
                ("THUNDER_WAVE", 55),
            ] {
                let mut b = battle(dex, name);
                b.anim_on = anim;
                if !player {
                    std::mem::swap(&mut b.player, &mut b.enemy);
                    b.party[0] = b.player.clone();
                }
                let chosen = if player { name } else { "SPLASH" };
                let target = usize::from(player);
                let pp = if player {
                    b.player.moves[0].1
                } else {
                    b.enemy.moves[0].1
                };
                let mut main_animation = false;
                let mut status_animation = false;
                let mut native_text = false;
                let mut icon = false;
                let mut wait = 0;
                let mut empty_result_wait = 0;
                action(&mut b, dex, &chart, chosen, |b| {
                    let status = if target == 0 {
                        b.player_status
                    } else {
                        b.enemy_status
                    };
                    if let Some(a) = &b.move_anim {
                        if a.script_label().starts_with("Status_") {
                            status_animation = true;
                        } else if b.single_present.is_some() {
                            main_animation = true;
                            assert_eq!(
                                status,
                                StatusCondition::None,
                                "{name}: move animation before status"
                            );
                        }
                    }
                    if b.present_projection()
                        .is_some_and(|p| p["pc"] == "ResultWait")
                    {
                        empty_result_wait += 1;
                    }
                    if let Some(r) = b.single_replacement_debug() {
                        if r["reason"] == "StatusReturn" && r["status"]["phase"] == "Wait" {
                            assert_eq!(
                                b.native_text_debug().unwrap()["string_id"],
                                string_id,
                                "{name}/{player}"
                            );
                            assert_eq!(b.healthbox_status(target == 0), StatusCondition::None);
                            if target == 0 {
                                assert_eq!(b.party[0].status, b.player.status);
                            }
                            if b.native_sendout.as_ref().unwrap().owner.state.exec_mask == 0 {
                                wait += 1;
                            }
                            native_text = true;
                            if player && anim && r["status"]["wait"] == 2 {
                                capture(b, name);
                            }
                        }
                        if r["status"]["phase"] == "Return" {
                            icon = b.healthbox_status(target == 0) == status;
                        }
                    }
                });
                assert_eq!(main_animation, anim, "{name}/{player}");
                assert_eq!(status_animation, anim, "{name}/{player}");
                assert!(
                    native_text && icon,
                    "{name}/{player}: actual status child must return"
                );
                assert_eq!(wait, 64, "{name}/{player}: status caption wait");
                assert_eq!(
                    empty_result_wait,
                    usize::from(!matches!(name, "HYPNOSIS" | "WILL_O_WISP")),
                    "no second empty wait64"
                );
                assert_eq!(
                    if player {
                        b.player.moves[0].1
                    } else {
                        b.enemy.moves[0].1
                    },
                    pp - 1
                );
                if !anim {
                    assert_eq!(b.rng.calls(), if name == "HYPNOSIS" { 2 } else { 1 });
                }
            }
        }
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
    assert_eq!(pixels, fb.data);
    assert_eq!(
        before,
        (b.rng.state(), b.rng.calls(), b.single_replacement_debug())
    );
    if let Some(dir) = std::env::var_os("FIRERED_DIRECT_STATUS_CAPTURE") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        fb.save_png(&dir.join(format!("{label}.png"))).unwrap();
    }
}

#[test]
fn paralysis_typecalc_observes_foresight_but_does_not_use_wonder_guard() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (name, kind, foresight, ability, success) in [
        ("THUNDER_WAVE", "TYPE_GROUND", false, None, false),
        ("GLARE", "TYPE_GHOST", false, None, false),
        ("GLARE", "TYPE_GHOST", true, None, true),
        (
            "THUNDER_WAVE",
            "TYPE_GRASS",
            false,
            Some("WONDER_GUARD"),
            true,
        ),
        (
            "STUN_SPORE",
            "TYPE_STEEL",
            false,
            Some("WONDER_GUARD"),
            true,
        ),
    ] {
        let mut b = battle(dex, name);
        b.enemy.type_ids = vec![dex.type_id(kind).unwrap()];
        b.enemy.ability = ability.map(str::to_string);
        b.enemy_foresight = foresight;
        let mut immune_caption = false;
        let mut flags = 0;
        action(&mut b, dex, &chart, name, |b| {
            immune_caption |= b.native_text_debug().is_some_and(|t| t["string_id"] == 27);
            flags |= b.single_move_registers.result;
        });
        assert_eq!(
            b.enemy_status == StatusCondition::Paralysis,
            success,
            "{name}/{kind}/{foresight}"
        );
        assert_eq!(immune_caption, !success);
        assert_eq!(flags, if success { 0 } else { 0x28 });
        assert_eq!(b.rng.calls(), u64::from(success));
    }
}

#[test]
fn direct_status_animation_receives_typecalcs_damage_register_without_hp_damage() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut b = battle(dex, "THUNDER_WAVE");
    b.enemy.type_ids = vec![dex.type_id("TYPE_GRASS").unwrap()];
    b.anim_on = true;
    let mut seen = false;
    action(&mut b, dex, &chart, "THUNDER_WAVE", |b| {
        if b.present_projection().is_some_and(|p| p["movie"] == "Main") {
            seen = true;
            assert_eq!(b.single_move_registers.damage, 1);
            assert_eq!(b.move_anim.as_ref().unwrap().move_damage, 1);
            assert_eq!(b.enemy_status, StatusCondition::None);
        }
    });
    assert!(seen);
    assert_eq!(b.enemy.hp, 500);
    assert_eq!(b.enemy_status, StatusCondition::Paralysis);
}

#[test]
fn original_accuracy_and_safeguard_branch_after_the_specific_prechecks() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (protect, lock, safeguard, seed, string_id, calls) in [
        (false, false, false, 2, 23, 1),
        (true, true, false, 0, 24, 1),
        (false, true, true, 2, 80, 0),
        (false, false, true, 2, 23, 1),
    ] {
        let mut b = battle(dex, "HYPNOSIS");
        if protect {
            b.enemy.moves = Mon::new(dex, "PORYGON", 30, &["PROTECT"]).moves;
        }
        b.player_lock_enemy = if lock { 2 } else { 0 };
        b.enemy_safeguard = if safeguard { 5 } else { 0 };
        let mut seen = false;
        actions_seed(
            &mut b,
            dex,
            &chart,
            "HYPNOSIS",
            seed,
            if protect { 2 } else { 1 },
            |b| {
                seen |= b
                    .native_text_debug()
                    .is_some_and(|t| t["string_id"] == string_id);
            },
        );
        assert!(
            seen,
            "protect={protect}, lock={lock}, safeguard={safeguard}, seed={seed}: {string_id}"
        );
        assert_eq!(b.rng.calls(), calls);
        assert_eq!(b.enemy_status, StatusCondition::None);
    }
}

#[test]
fn direct_safeguard_end2_skips_move_end_but_substitute_failure_runs_it() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for safeguard in [true, false] {
        let mut b = battle(dex, "POISON_POWDER");
        b.player.ability = Some("WATER_VEIL".into());
        b.player_status = StatusCondition::Burn;
        b.player.status = Some(StatusCondition::Burn);
        b.party[0] = b.player.clone();
        b.player_lock_enemy = 2;
        if safeguard {
            b.enemy_safeguard = 5;
        } else {
            b.enemy_sub = 10;
        }
        let mut cure = false;
        action(&mut b, dex, &chart, "POISON_POWDER", |b| {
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

#[test]
fn direct_status_keeps_accuracy_time_flash_fire_and_gen_three_volt_absorb_rules() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (seed, fire_type, frozen, boosted, caption, draws, ends_boosted) in [
        (0, false, false, false, 203, 1, true),
        (0, false, false, true, 311, 1, true),
        (2, false, false, false, 23, 1, false),
        (0, true, false, false, 27, 0, false),
        (0, false, true, false, 229, 0, false),
    ] {
        let mut b = battle(dex, "WILL_O_WISP");
        b.enemy.ability = Some("FLASH_FIRE".into());
        b.enemy_flash_fire = boosted;
        if fire_type {
            b.enemy.type_ids = vec![dex.type_id("TYPE_FIRE").unwrap()];
        }
        if frozen {
            b.enemy_status = StatusCondition::Freeze;
            b.enemy.status = Some(StatusCondition::Freeze);
        }
        let pp = b.player.moves[0].1;
        let mut seen = false;
        action_seed(&mut b, dex, &chart, "WILL_O_WISP", seed, |b| {
            seen |= b
                .native_text_debug()
                .is_some_and(|t| t["string_id"] == caption);
        });
        assert!(seen, "{caption}");
        assert_eq!(b.enemy_flash_fire, ends_boosted);
        assert_eq!(b.player.moves[0].1, pp - 1);
        assert_eq!(b.rng.calls(), draws);
        assert_eq!(
            b.enemy_status,
            if frozen {
                StatusCondition::Freeze
            } else {
                StatusCondition::None
            }
        );
    }
    let mut b = battle(dex, "THUNDER_WAVE");
    b.enemy.ability = Some("VOLT_ABSORB".into());
    b.enemy.hp = 250;
    action(&mut b, dex, &chart, "THUNDER_WAVE", |_| {});
    assert_eq!(b.enemy_status, StatusCondition::Paralysis);
    assert_eq!(
        b.enemy.hp, 250,
        "Gen III requires a damaging move to activate Volt Absorb"
    );
}

#[test]
fn direct_sleep_uses_uproar_before_ability_prevention() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (player_uproar, enemy_uproar, ability, caption, draws) in [
        (0, 2, "INSOMNIA", 117, 0),
        (0, 2, "VITAL_SPIRIT", 117, 0),
        (0, 0, "INSOMNIA", 119, 0),
        (0, 2, "SOUNDPROOF", 35, 2),
    ] {
        let mut b = battle(dex, "HYPNOSIS");
        b.player_uproar = player_uproar;
        b.enemy_uproar = enemy_uproar;
        b.enemy.ability = Some(ability.into());
        let mut seen = false;
        action(&mut b, dex, &chart, "HYPNOSIS", |b| {
            seen |= b
                .native_text_debug()
                .is_some_and(|t| t["string_id"] == caption);
        });
        assert!(seen, "{ability}/{caption}");
        assert_eq!(b.rng.calls(), draws);
        assert_eq!(
            matches!(b.enemy_status, StatusCondition::Sleep(_)),
            ability == "SOUNDPROOF"
        );
    }
}

#[test]
fn direct_status_child_returns_before_synchronize_and_permanent_party_sync() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut b = battle(dex, "THUNDER_WAVE");
        if !player {
            std::mem::swap(&mut b.player, &mut b.enemy);
        }
        if player {
            b.enemy.ability = Some("SYNCHRONIZE".into());
        } else {
            b.player.ability = Some("SYNCHRONIZE".into());
        }
        b.party[0] = b.player.clone();
        let mut messages = Vec::new();
        action(
            &mut b,
            dex,
            &chart,
            if player { "THUNDER_WAVE" } else { "SPLASH" },
            |b| {
                if let Some(t) = b.native_text_debug() {
                    let id = t["string_id"].as_u64().unwrap();
                    if [55, 56].contains(&id) && messages.last() != Some(&id) {
                        messages.push(id);
                    }
                }
            },
        );
        assert_eq!(messages, [55, 56]);
        assert_eq!(b.player_status, StatusCondition::Paralysis);
        assert_eq!(b.enemy_status, StatusCondition::Paralysis);
        assert_eq!(b.party[0].status, Some(StatusCondition::Paralysis));
        assert_eq!(b.rng.calls(), 1);
    }
}

#[test]
fn original_direct_status_prechecks_choose_their_specific_message_before_accuracy() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (name, kind, status, ability, string_id) in [
        ("TOXIC", "TYPE_POISON", StatusCondition::Burn, None, 229),
        (
            "POISON_POWDER",
            "TYPE_POISON",
            StatusCondition::Burn,
            None,
            27,
        ),
        (
            "WILL_O_WISP",
            "TYPE_FIRE",
            StatusCondition::None,
            Some("WATER_VEIL"),
            27,
        ),
        (
            "HYPNOSIS",
            "TYPE_NORMAL",
            StatusCondition::Sleep(2),
            Some("INSOMNIA"),
            37,
        ),
        (
            "THUNDER_WAVE",
            "TYPE_GROUND",
            StatusCondition::None,
            Some("LIMBER"),
            199,
        ),
    ] {
        let mut b = battle(dex, name);
        b.enemy.type_ids = vec![dex.type_id(kind).unwrap()];
        b.enemy_status = status;
        b.enemy.status = status_option(status);
        b.enemy.ability = ability.map(str::to_string);
        let pp = b.player.moves[0].1;
        let mut seen = false;
        action(&mut b, dex, &chart, name, |b| {
            seen |= b
                .native_text_debug()
                .is_some_and(|text| text["string_id"] == string_id);
        });
        assert_eq!(
            b.rng.calls(),
            0,
            "{name}: rejected before accuracy, without RNG"
        );
        assert!(seen, "{name}: original message {string_id} must appear");
        assert_eq!(b.player.moves[0].1, pp - 1);
        assert_eq!(b.party[0].moves[0].1, pp - 1);
    }
}
