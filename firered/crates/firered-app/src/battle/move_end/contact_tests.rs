//! Actual selected actions and controller returns; no audio device or save.
use super::super::*;

fn battle(dex: &Pokedex, ability: &str, player: bool) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![Mon::new(dex, "MACHAMP", 30, &["POUND"])],
        vec![Mon::new(dex, "PORYGON", 30, &["SPLASH"])],
        "TRAINER".into(),
        0,
    );
    b.player.ability = None;
    b.enemy.ability = Some(ability.into());
    b.player.hp = 500;
    b.player.max_hp = 500;
    b.player.speed = 500;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.speed = 10;
    if !player {
        std::mem::swap(&mut b.player, &mut b.enemy);
    }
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
    player: bool,
    seed: u32,
    mut observe: impl FnMut(&mut Battle),
) {
    let chosen = b.player.moves[0].0.clone();
    b.script = b.begin_live_turn(dex, chart, &chosen, true);
    assert!(
        matches!(b.script.first(), Some(Step::ExecuteSingleAction {player: p, ..}) if *p == player)
    );
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.rng = EncounterRng::from_native_state(seed);
    let completed = b.single_action_owner.completed();
    for frame in 0..20_000 {
        b.dex_registration_vblank();
        observe(b);
        if b.single_replacement_debug()
            .is_some_and(|r| r["contact"]["phase"] == "Wait")
        {
            let actor = b.single_replacement.contact.as_ref().unwrap().actor;
            let exec = b.native_sendout.as_ref().unwrap().owner.state.exec_mask;
            assert!(
                exec == 0 || exec == 1 << actor,
                "native printstring belongs to the attacker"
            );
        }
        if let Some(dir) = std::env::var_os("FIRERED_CONTACT_CAPTURE") {
            if b.native_text.as_ref().is_some_and(|text| text.complete()) {
                if let Some(id) = b
                    .native_text_debug()
                    .and_then(|t| t["string_id"].as_u64())
                    .filter(|id| matches!(id, 36 | 41 | 47 | 56 | 198 | 207 | 310))
                {
                    let dir = std::path::Path::new(&dir);
                    let path = dir.join(format!("contact-{id}.png"));
                    if !path.exists() {
                        std::fs::create_dir_all(dir).unwrap();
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
                        fb.save_png(&path).unwrap();
                    }
                }
            }
        }
        if b.single_action_owner.completed() > completed {
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update(dex, chart, &input);
    }
    panic!("contact action stalled: {}", b.debug_phase());
}

#[test]
fn static_returns_through_native_ability_text_animation_and_status_icon() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut covered = false;
        for seed in 0..16 {
            let mut b = battle(dex, "STATIC", player);
            let mut animated = false;
            let mut caption = false;
            action(&mut b, dex, &chart, player, seed, |b| {
                animated |= b
                    .move_anim
                    .as_ref()
                    .is_some_and(|a| a.script_label() == "Status_Paralysis");
                if b.native_text_debug().is_some_and(|t| t["string_id"] == 56) {
                    caption = true;
                    assert!(b.message.join(" ").contains("STATIC"));
                }
            });
            if (if player {
                b.player_status
            } else {
                b.enemy_status
            }) == StatusCondition::Paralysis
            {
                assert!(
                    animated && caption,
                    "actual contact must call the native ability status child"
                );
                assert_eq!(b.healthbox_status(player), StatusCondition::Paralysis);
                if player {
                    assert_eq!(b.party[0].status, Some(StatusCondition::Paralysis));
                }
                covered = true;
                break;
            }
        }
        assert!(covered);
    }
}

#[test]
fn all_contact_statuses_use_ability_captions_and_keep_the_old_icon_until_ack() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (ability, status, label, string_id) in [
        ("POISON_POINT", StatusCondition::Poison, "Status_Poison", 41),
        ("FLAME_BODY", StatusCondition::Burn, "Status_Burn", 47),
        (
            "EFFECT_SPORE",
            StatusCondition::Sleep(0),
            "Status_Sleep",
            36,
        ),
        ("EFFECT_SPORE", StatusCondition::Poison, "Status_Poison", 41),
        (
            "EFFECT_SPORE",
            StatusCondition::Paralysis,
            "Status_Paralysis",
            56,
        ),
    ] {
        for player in [true, false] {
            for animations in [true, false] {
                let mut covered = false;
                for seed in 0..128 {
                    let mut b = battle(dex, ability, player);
                    b.anim_on = animations;
                    let mut animated = false;
                    let mut caption = false;
                    let mut old_icon = false;
                    action(&mut b, dex, &chart, player, seed, |b| {
                        animated |= b
                            .move_anim
                            .as_ref()
                            .is_some_and(|a| a.script_label() == label);
                        if b.native_text_debug()
                            .is_some_and(|t| t["string_id"] == string_id)
                        {
                            caption = true;
                            assert!(b.message.join(" ").contains(&ability.replace('_', " ")));
                            old_icon |= b.healthbox_status(player).is_none();
                        }
                    });
                    let actual = if player {
                        b.player_status
                    } else {
                        b.enemy_status
                    };
                    if std::mem::discriminant(&actual) != std::mem::discriminant(&status) {
                        continue;
                    }
                    assert_eq!(animated, animations, "{ability} {status:?} {player}");
                    assert!(caption && old_icon, "{ability} {status:?} {player}");
                    assert_eq!(b.healthbox_status(player), actual);
                    if let StatusCondition::Sleep(turns) = actual {
                        assert!((2..=5).contains(&turns));
                    }
                    if player {
                        assert_eq!(b.party[0].status, Some(actual));
                    }
                    covered = true;
                    break;
                }
                assert!(covered, "{ability} {status:?} {player} {animations}");
            }
        }
    }
}

#[test]
fn rough_skin_waits_for_the_hp_controller_and_preserves_the_damage_banks() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        for animations in [true, false] {
            let mut b = battle(dex, "ROUGH_SKIN", player);
            b.anim_on = animations;
            // Rough Skin bypasses the attacker's own substitute.
            if player {
                b.player_sub = 40;
            } else {
                b.enemy_sub = 40;
            }
            let mut bar = 0;
            let mut caption = false;
            action(&mut b, dex, &chart, player, 0, |b| {
                let hp = if player { b.player.hp } else { b.enemy.hp };
                if b.single_replacement_debug()
                    .is_some_and(|r| r["contact"]["phase"] == "DataHp")
                {
                    bar += 1;
                    assert_eq!(hp, 500, "datahpupdate waits for healthbarupdate");
                    assert_eq!(
                        b.single_move_registers.special[usize::from(!player)].physical_damage,
                        0
                    );
                    assert!(
                        b.single_move_registers.special[usize::from(player)].physical_damage > 0
                    );
                }
                if b.native_text_debug().is_some_and(|t| t["string_id"] == 207) {
                    caption = true;
                    assert_eq!(hp, 469);
                    assert_eq!(b.native_move_marker & ((1 << 8) | (1 << 20)), 0);
                    if player {
                        assert_eq!(b.party[0].hp, hp);
                    }
                }
            });
            assert!(bar > 1 && caption);
            assert_eq!(if player { b.player_sub } else { b.enemy_sub }, 40);
            assert_eq!(if player { b.player.hp } else { b.enemy.hp }, 469);
        }
    }
}

#[test]
fn cute_charm_animates_then_prints_and_returns_for_both_attackers() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        for animations in [true, false] {
            let mut covered = false;
            for seed in 0..16 {
                let mut b = battle(dex, "CUTE_CHARM", player);
                b.player.female = Some(false);
                b.enemy.female = Some(true);
                b.party[0] = b.player.clone();
                b.anim_on = animations;
                let mut animated = false;
                let mut caption = false;
                action(&mut b, dex, &chart, player, seed, |b| {
                    animated |= b
                        .move_anim
                        .as_ref()
                        .is_some_and(|a| a.script_label() == "Status_Infatuation");
                    if b.native_text_debug().is_some_and(|t| t["string_id"] == 310) {
                        assert_eq!(animated, animations);
                        assert!(b.message.join(" ").contains("CUTE CHARM"));
                        caption = true;
                    }
                });
                if (if player { b.player_love } else { b.enemy_love }) == 0 {
                    continue;
                }
                assert!(caption);
                covered = true;
                break;
            }
            assert!(covered);
        }
    }
}

#[test]
fn static_bypasses_safeguard_shield_dust_and_the_attackers_substitute() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut covered = false;
        for seed in 0..16 {
            let mut b = battle(dex, "STATIC", player);
            if player {
                b.player.ability = Some("SHIELD_DUST".into());
                b.player_safeguard = 5;
                b.player_sub = 40;
            } else {
                b.enemy.ability = Some("SHIELD_DUST".into());
                b.enemy_safeguard = 5;
                b.enemy_sub = 40;
            }
            b.party[0] = b.player.clone();
            let mut animated = false;
            let mut caption = false;
            action(&mut b, dex, &chart, player, seed, |b| {
                animated |= b
                    .move_anim
                    .as_ref()
                    .is_some_and(|a| a.script_label() == "Status_Paralysis");
                caption |= b.native_text_debug().is_some_and(|t| t["string_id"] == 56);
            });
            if (if player {
                b.player_status
            } else {
                b.enemy_status
            })
            .is_none()
            {
                continue;
            }
            assert!(
                caption && !animated,
                "own substitute suppresses the animation, not the status"
            );
            assert_eq!(if player { b.player_sub } else { b.enemy_sub }, 40);
            assert_eq!(b.healthbox_status(player), StatusCondition::Paralysis);
            covered = true;
            break;
        }
        assert!(covered);
    }
}

#[test]
fn contact_status_synchronize_and_held_cure_return_in_order() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut covered = false;
        for seed in 0..16 {
            let mut b = battle(dex, "STATIC", player);
            let actor = if player { &mut b.player } else { &mut b.enemy };
            actor.ability = Some("SYNCHRONIZE".into());
            actor.held_item = Some("CHERI_BERRY".into());
            b.party[0] = b.player.clone();
            b.anim_on = false;
            let mut captions = Vec::new();
            action(&mut b, dex, &chart, player, seed, |b| {
                if b.native_text_debug().is_some_and(|t| t["string_id"] == 56) {
                    let text = b.message.join(" ");
                    if captions.last() != Some(&text) {
                        captions.push(text);
                    }
                }
            });
            if captions.is_empty() {
                continue;
            }
            assert_eq!(captions.len(), 2);
            assert!(captions[0].contains("STATIC"));
            assert!(captions[1].contains("SYNCHRONIZE"));
            assert_eq!(
                if player {
                    b.player_status
                } else {
                    b.enemy_status
                },
                StatusCondition::None
            );
            assert_eq!(
                if player {
                    b.enemy_status
                } else {
                    b.player_status
                },
                StatusCondition::Paralysis
            );
            assert_eq!(
                if player {
                    &b.player.held_item
                } else {
                    &b.enemy.held_item
                },
                &None
            );
            covered = true;
            break;
        }
        assert!(covered);
    }
}

#[test]
fn fresh_target_substitute_prevents_contact_children_even_when_it_breaks() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for ability in ["COLOR_CHANGE", "ROUGH_SKIN", "STATIC", "CUTE_CHARM"] {
        for player in [true, false] {
            let mut b = battle(dex, ability, player);
            if player {
                b.enemy_sub = 1;
            } else {
                b.player_sub = 1;
            }
            b.anim_on = false;
            action(&mut b, dex, &chart, player, 0, |b| {
                assert!(b.single_replacement.contact.is_none());
            });
            assert_eq!(b.player.hp, 500);
            assert_eq!(b.enemy.hp, 500);
            assert!(b.player_status.is_none() && b.enemy_status.is_none());
            assert_eq!(if player { b.enemy_sub } else { b.player_sub }, 0);
        }
    }
}

#[test]
fn color_change_handles_noncontact_hits_and_rough_skin_still_runs_after_target_ko() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for player in [true, false] {
        let mut b = battle(dex, "COLOR_CHANGE", player);
        let actor = if player { &mut b.player } else { &mut b.enemy };
        actor.moves = vec![("WATER_GUN".into(), 25)];
        b.party[0] = b.player.clone();
        b.anim_on = false;
        let mut color = false;
        action(&mut b, dex, &chart, player, 0, |b| {
            if b.native_text_debug().is_some_and(|t| t["string_id"] == 198) {
                color = true;
                assert!(b.message.join(" ").contains("WATER type!"));
                assert_eq!(
                    if player {
                        &b.enemy.type_ids
                    } else {
                        &b.player.type_ids
                    },
                    &vec![dex.type_id("TYPE_WATER").unwrap(); 2]
                );
            }
        });
        assert!(color);
        let mut b = battle(dex, "ROUGH_SKIN", player);
        if player {
            b.enemy.hp = 1;
        } else {
            b.player.hp = 1;
        }
        b.party[0] = b.player.clone();
        b.anim_on = false;
        let mut rough = false;
        action(&mut b, dex, &chart, player, 0, |b| {
            if b.native_text_debug().is_some_and(|t| t["string_id"] == 207) {
                rough = true;
                assert_eq!(if player { b.enemy.hp } else { b.player.hp }, 0);
            }
        });
        assert!(rough);
        assert_eq!(if player { b.player.hp } else { b.enemy.hp }, 469);
    }
}
