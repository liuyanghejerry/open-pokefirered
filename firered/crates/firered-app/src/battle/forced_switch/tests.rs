use super::*;
use crate::battle::{action_finished, BattlePhase, EncounterRng, Mon, TypeChart};
use dotzuki_renderer::input::{GbButton, InputState};

fn battle(dex: &Pokedex, player: bool, name: &str) -> Battle {
    let mut b = Battle::new_trainer(
        dex,
        vec![
            Mon::new(dex, "SNORLAX", 30, &[if player { name } else { "SPLASH" }]),
            Mon::new(dex, "TANGELA", 30, &["SPLASH"]),
        ],
        vec![
            Mon::new(dex, "PORYGON", 30, &[if player { "SPLASH" } else { name }]),
            Mon::new(dex, "RATTATA", 30, &["SPLASH"]),
        ],
        "TRAINER".into(),
        0,
    );
    b.player.ability = None;
    b.enemy.ability = None;
    b.party[0] = b.player.clone();
    b.obedience.exempt = true;
    b.anim_on = false;
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b
}

fn play(b: &mut Battle, dex: &Pokedex, observe: impl FnMut(&mut Battle)) {
    play_seed(b, dex, 0, observe);
}

fn play_seed(b: &mut Battle, dex: &Pokedex, seed: u32, mut observe: impl FnMut(&mut Battle)) {
    let chart = TypeChart::load();
    let chosen = b.player.moves[0].0.clone();
    b.script = b.begin_live_turn(dex, &chart, &chosen, true);
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.rng = EncounterRng::from_native_state(seed);
    let before = b.single_action_owner.completed();
    for frame in 0..20000 {
        b.dex_registration_vblank();
        observe(b);
        if b.single_action_owner.completed() >= before + 2 {
            return;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            let picking = b
                .single_party_debug()
                .is_some_and(|p| p["phase"] == "Picking");
            let reserve = b.party.iter().position(|m| m.hp != 0 && !m.is_egg);
            input.press(if picking && b.single_party_cursor() != reserve {
                GbButton::Down
            } else {
                GbButton::A
            });
        }
        b.update(dex, &chart, &input);
    }
    panic!("forced switch stalled: {}", b.debug_phase());
}

#[test]
fn actual_roar_and_whirlwind_switch_the_target_after_animation_then_apply_spikes() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        for anim in [false, true] {
            for name in ["ROAR", "WHIRLWIND"] {
                let mut b = battle(dex, player, name);
                b.anim_on = anim;
                // Both dolls survive the move's setup; phasing ignores the
                // target's doll and the outgoing user's swap must not flash it.
                if anim {
                    b.player_sub = 20;
                    b.enemy_sub = 20;
                }
                b.player_spikes = 1;
                b.enemy_spikes = 1;
                let (old, new, full) = if player {
                    (
                        b.enemy.species.clone(),
                        b.enemy_queue[0].species.clone(),
                        b.enemy_queue[0].hp,
                    )
                } else {
                    (
                        b.player.species.clone(),
                        b.party[1].species.clone(),
                        b.party[1].hp,
                    )
                };
                let pp = if player {
                    b.player.moves[0].1
                } else {
                    b.enemy.moves[0].1
                };
                let mut movie = false;
                let mut packet = false;
                let mut dragged = false;
                let mut phases = Vec::new();
                let mut pause = 0;
                play(&mut b, dex, |b| {
                    let target = if player { &b.enemy } else { &b.player };
                    if b.present_projection()
                        .is_some_and(|p| p["script"] == "Roar")
                    {
                        assert_eq!(
                            target.species, old,
                            "selection/movie must not install early"
                        );
                        movie |= b.move_anim.is_some();
                        pause +=
                            usize::from(b.present_projection().unwrap()["pc"] == "PauseAnimation");
                    }
                    if let Some(r) = b.single_replacement_debug() {
                        if r["reason"] == "ForcedSwitch" {
                            let phase = r["phase"].as_str().unwrap();
                            if phases.last().is_none_or(|s| s != phase) {
                                phases.push(phase.to_owned());
                            }
                            if phase == "DataUpdate" {
                                packet = true;
                                assert_eq!(
                                    target.species, old,
                                    "GetData response is not installed yet"
                                );
                            }
                            if phase == "WaitDraggedText" {
                                dragged = true;
                                assert_eq!(target.species, new);
                                assert_eq!(target.hp, full, "caption precedes entry hazards");
                                assert_eq!(b.native_text_debug().unwrap()["string_id"], 340);
                            }
                        }
                    }
                });
                assert_eq!(movie, anim, "{player}/{name}");
                assert_eq!(pause, if anim { 0 } else { 32 });
                assert!(packet && dragged, "{phases:?}");
                for absent in ["PrintRecall", "DrawSummary", "PrintIncoming", "HideSummary"] {
                    assert!(
                        !phases.iter().any(|s| s == absent),
                        "forced script has no {absent}"
                    );
                }
                let target = if player { &b.enemy } else { &b.player };
                assert_eq!(target.species, new);
                assert_eq!(target.hp, full - (full / 8).max(1));
                assert_eq!(
                    if player {
                        b.player.moves[0].1
                    } else {
                        b.enemy.moves[0].1
                    },
                    pp - 1
                );
                assert!(!b.single_replacement.cancel_remaining);
                assert!(b.single_replacement.forced_offscreen.is_none());
            }
        }
    }
}

#[test]
fn actual_wild_force_out_recalls_target_and_finishes_without_move_end() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        let mut b = battle(dex, player, "WHIRLWIND");
        b.is_trainer = false;
        let mut recalled = false;
        let mut finish = false;
        play(&mut b, dex, |b| {
            if let Some(r) = b.single_replacement_debug() {
                assert_ne!(r["reason"], "ForcedSwitch");
                if r["reason"] == "ForcedExit" {
                    assert_eq!(r["player"], !player);
                    recalled |= r["phase"] == "WaitReturn";
                    assert_ne!(r["phase"], "GetData");
                    assert_ne!(r["phase"], "SwitchIn");
                }
            }
            if let Some(t) = b.single_action_owner.pending() {
                finish |= t.terminal == Some(action_finished::Terminal::FinishAction);
            }
        });
        assert!(recalled && finish);
        assert!(matches!(
            b.single_pending_outcome,
            Some(BattleOutcome::PlayerTeleported)
        ));
        assert_eq!(b.enemy.species, "PORYGON");
        assert_eq!(b.player.species, "SNORLAX");
    }
}

#[test]
fn actual_phasing_rejections_keep_original_order_pp_flags_and_waits() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        for (profile, caption, flags) in [
            (0, 204, 1),
            (1, 181, 1),
            (2, 24, 33),
            (3, 24, 1),
            (4, 229, 32),
            (5, 23, 1),
        ] {
            let mut b = battle(dex, player, "WHIRLWIND");
            if profile <= 3 {
                let target = if player { &mut b.enemy } else { &mut b.player };
                target.moves = Mon::new(dex, "PORYGON", 30, &["PROTECT"]).moves;
                if profile == 0 {
                    target.ability = Some("SUCTION_CUPS".into());
                }
                if profile <= 1 {
                    if player {
                        b.enemy_ingrain = true;
                    } else {
                        b.player_ingrain = true;
                    }
                }
                if profile == 3 {
                    if player {
                        b.player_lock_enemy = 2;
                    } else {
                        b.enemy_lock_player = 2;
                    }
                }
            } else if profile == 4 {
                if player {
                    b.enemy_queue[0].is_egg = true;
                } else {
                    b.party[1].is_egg = true;
                }
            } else {
                if player {
                    b.player_stages.accuracy = -6;
                    b.enemy_stages.evasion = 6;
                } else {
                    b.enemy_stages.accuracy = -6;
                    b.player_stages.evasion = 6;
                }
            }
            b.party[0] = b.player.clone();
            let pp = if player {
                b.player.moves[0].1
            } else {
                b.enemy.moves[0].1
            };
            let mut seen = false;
            let mut pause = 0;
            let mut wait = 0;
            play_seed(&mut b, dex, if profile == 5 { 1 } else { 0 }, |b| {
                if let Some(p) = b
                    .present_projection()
                    .filter(|p| p["script"] == "Roar" && p["exec"] == 0)
                {
                    pause += usize::from(p["pc"] == "PauseFailure");
                    if p["pc"] == "WaitMessage" {
                        wait += 1;
                        seen = true;
                        assert_eq!(
                            b.native_text_debug().unwrap()["string_id"],
                            caption,
                            "{player}/{profile}"
                        );
                        assert_eq!(p["flags"], flags, "{player}/{profile}");
                    }
                }
                if b.present_projection()
                    .is_some_and(|p| p["script"] == "Roar")
                {
                    assert!(b.move_anim.is_none(), "rejected Roar has no move animation");
                }
                assert!(!b
                    .single_replacement_debug()
                    .is_some_and(|r| r["reason"] == "ForcedSwitch"));
            });
            assert!(seen, "{player}/{profile}");
            assert_eq!((pause, wait), (32, 64));
            assert_eq!(
                if player {
                    b.player.moves[0].1
                } else {
                    b.enemy.moves[0].1
                },
                pp - 1
            );
            assert_eq!(
                b.rng.calls(),
                1,
                "Protect OR the normal accuracy draw, never a selection draw"
            );
            assert_eq!(
                (b.player.species.as_str(), b.enemy.species.as_str()),
                ("SNORLAX", "PORYGON")
            );
        }
    }
}

#[test]
fn actual_phasing_checks_semi_invulnerability_before_normal_accuracy() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        for hidden in ["FLY", "DIG", "DIVE", "BOUNCE"] {
            for locked in [false, true] {
                let mut b = battle(dex, player, "WHIRLWIND");
                let target = if player { &mut b.enemy } else { &mut b.player };
                target.moves = Mon::new(dex, "PORYGON", 30, &[hidden]).moves;
                if player {
                    b.player_lock_enemy = if locked { 2 } else { 0 };
                } else {
                    b.enemy_lock_player = if locked { 2 } else { 0 };
                }
                b.party[0] = b.player.clone();
                let mut checked = false;
                play(&mut b, dex, |b| {
                    if let Some(p) = b
                        .present_projection()
                        .filter(|p| p["script"] == "Roar" && p["pc"] == "PauseFailure")
                    {
                        assert!(!locked);
                        assert_eq!(p["flags"], 0, "semi jump does not set MISSED");
                        checked = true;
                    }
                });
                assert_eq!(checked, !locked, "{player}/{hidden}");
                let target = if player { &b.enemy } else { &b.player };
                assert_eq!(
                    target.species,
                    if locked {
                        if player {
                            "RATTATA"
                        } else {
                            "TANGELA"
                        }
                    } else {
                        if player {
                            "PORYGON"
                        } else {
                            "SNORLAX"
                        }
                    }
                );
                if !locked {
                    assert_eq!(b.rng.calls(), 0, "no accuracy or level/selection draws");
                }
            }
        }
    }
}

#[test]
fn forced_departure_cures_only_the_target_and_uses_its_physical_party_slot() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        let mut b = battle(dex, player, "ROAR");
        b.player.ability = Some("NATURAL_CURE".into());
        b.enemy.ability = Some("NATURAL_CURE".into());
        b.player_status = StatusCondition::Poison;
        b.enemy_status = StatusCondition::Poison;
        b.player.status = Some(StatusCondition::Poison);
        b.enemy.status = Some(StatusCondition::Poison);
        b.party[0] = b.player.clone();
        play(&mut b, dex, |_| {});
        if player {
            assert_eq!(b.player_status, StatusCondition::Poison);
            let outgoing = b
                .enemy_queue_slots
                .iter()
                .position(|&slot| slot == 0)
                .unwrap();
            assert_eq!(b.enemy_queue[outgoing].status, None);
            assert_eq!(b.enemy_slot, 1);
        } else {
            assert_eq!(b.enemy_status, StatusCondition::Poison);
            let outgoing = b.origin.iter().position(|&slot| slot == 0).unwrap();
            assert_eq!(b.party[outgoing].status, None);
            assert_eq!(b.origin[0], 1);
        }
    }
}

#[test]
fn selection_counts_target_party_before_level_rng_and_rejects_raw_physical_slots() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        let mut b = battle(dex, true, "ROAR");
        if player {
            b.party.push(Mon::new(dex, "RALTS", 100, &["SPLASH"]));
            b.install_player_switch_packet(2, b.party[2].clone(), false);
            b.party[2].hp = 0;
            b.party[1].is_egg = true;
        } else {
            b.admit_test_enemy(Mon::new(dex, "RALTS", 100, &["SPLASH"]));
            b.install_enemy_from_queue(1, true);
            for (slot, mon) in b.enemy_queue_slots.iter().zip(&mut b.enemy_queue) {
                if *slot == 0 {
                    mon.hp = 0;
                } else {
                    mon.is_egg = true;
                }
            }
        }
        b.rng = EncounterRng::from_native_state(0);
        assert_eq!(b.select_single_forced_switch(dex, player), None);
        assert_eq!(b.rng.calls(), 0, "whole-party refusal precedes level draw");
        if player {
            b.party[1].is_egg = false;
        } else {
            b.enemy_queue.iter_mut().for_each(|m| m.is_egg = false);
        }
        assert_eq!(
            b.select_single_forced_switch(dex, player),
            None,
            "seed0's level roll rejects"
        );
        assert_eq!(b.rng.calls(), 1);
        if player {
            b.enemy.level = 100;
        } else {
            b.player.level = 100;
        }
        b.rng = EncounterRng::from_native_state(0);
        let selected = b.select_single_forced_switch(dex, player).unwrap();
        assert!(matches!(selected, Selection::Reserve { physical: 1, .. }));
        assert!(
            b.rng.calls() > 1,
            "rejected dead/active physical slots still consume RNG"
        );
        assert_eq!(
            if player {
                b.origin[0] as u8
            } else {
                b.enemy_slot
            },
            2,
            "selection does not install"
        );
    }
}

#[test]
fn spikes_ko_after_forced_entry_returns_the_original_lead_and_finishes_once() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        let mut b = battle(dex, player, "ROAR");
        b.battle_style_set = true;
        if player {
            b.enemy_queue[0].hp = 1;
            b.player_spikes = 3;
        } else {
            b.party[1].hp = 1;
            b.enemy_spikes = 3;
        }
        let exp = b.player.exp;
        let mut captions = Vec::new();
        let mut forced_menu = false;
        play(&mut b, dex, |b| {
            if let Some(t) = b.native_text_debug() {
                let id = t["string_id"].as_u64().unwrap();
                if captions.last() != Some(&id) {
                    captions.push(id);
                }
            }
            if let Some(p) = b.single_party_debug() {
                forced_menu = true;
                assert_eq!(p["purpose"], "Required");
            }
        });
        let at = |id| captions.iter().position(|&n| n == id).unwrap();
        assert!(
            at(340) < at(149) && at(149) < at(if player { 29 } else { 28 }),
            "{captions:?}"
        );
        assert_eq!(forced_menu, !player);
        assert_eq!(b.single_action_owner.completed(), 2);
        assert!(b.single_replacement.cancel_remaining);
        assert!(b.single_pending_outcome.is_none());
        assert_eq!(
            (b.player.species.as_str(), b.enemy.species.as_str()),
            ("SNORLAX", "PORYGON")
        );
        if player {
            assert_eq!(b.enemy_slot, 0);
            assert!(b.enemy_queue.is_empty());
            assert!(b.player.exp > exp, "the Spikes KO awards experience");
            assert_eq!(
                b.enemy_retired
                    .iter()
                    .find(|(slot, _)| *slot == 1)
                    .unwrap()
                    .1
                    .hp,
                0
            );
        } else {
            assert_eq!(b.origin[0], 0);
            assert_eq!(b.party[1].hp, 0);
            assert_eq!(b.player.exp, exp);
        }
    }
}

#[test]
fn forced_entry_cancels_only_the_targets_old_choice_and_releases_it_next_turn() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        let mut b = battle(dex, true, "ROAR");
        b.enemy.moves = Mon::new(dex, "PORYGON", 30, &["ROAR"]).moves;
        b.player.speed = if player { 500 } else { 1 };
        b.enemy.speed = if player { 1 } else { 500 };
        let pp = dex.move_("ROAR").unwrap().pp;
        play(&mut b, dex, |_| {});
        assert_eq!(
            b.single_action_owner.projection()["last"]["kind"],
            "ForcedFinished"
        );
        if player {
            assert_eq!(b.enemy.species, "RATTATA");
            assert_eq!(b.player.species, "SNORLAX");
            assert_eq!(b.enemy.moves[0].1, dex.move_("SPLASH").unwrap().pp);
            assert_eq!(
                b.enemy_queue[0].moves[0].1, pp,
                "the forced-out mon never used Roar"
            );
        } else {
            assert_eq!(b.player.species, "TANGELA");
            assert_eq!(b.enemy.species, "PORYGON");
            assert_eq!(b.player.moves[0].1, dex.move_("SPLASH").unwrap().pp);
            assert_eq!(b.party[1].moves[0].1, pp);
        }
        // The new Splash user now acts before priority -6 Roar. A stale
        // cancellation latch would incorrectly skip its next-turn PP bill.
        play(&mut b, dex, |_| {});
        let (actor, outgoing) = if player {
            (&b.player, &b.enemy_queue[0])
        } else {
            (&b.enemy, &b.party[1])
        };
        assert_eq!(actor.moves[0].1, pp - 2);
        assert_eq!(outgoing.moves[0].0, "SPLASH");
        assert_eq!(outgoing.moves[0].1, dex.move_("SPLASH").unwrap().pp - 1);
    }
}

fn capture(b: &mut Battle, label: &str) {
    use dotzuki_engine::{
        render::{FrameBuffer, Rgba},
        render_config::RenderConfig,
    };
    let before = (
        b.rng.state(),
        b.rng.calls(),
        b.single_replacement_debug(),
        b.present_projection(),
    );
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw(&mut fb);
    let pixels = fb.data.clone();
    b.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(
        before,
        (
            b.rng.state(),
            b.rng.calls(),
            b.single_replacement_debug(),
            b.present_projection()
        )
    );
    if let Some(dir) = std::env::var_os("FIRERED_FORCED_SWITCH_CAPTURE") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        fb.save_png(&dir.join(format!("{label}.png"))).unwrap();
    }
}

#[test]
fn game_input_from_intro_reaches_both_native_forced_sendouts_and_published_captions() {
    let dex = Pokedex::shared();
    for player in [true, false] {
        let mut game = crate::game::FireRedGame::new("Route1").unwrap();
        let mut b = battle(dex, player, "WHIRLWIND");
        b.phase = BattlePhase::Intro;
        b.anim_on = true;
        game.text_speed = 2;
        game.party = b.party.clone();
        game.rng = b.rng.clone();
        game.battle = Some(Box::new(b));
        let mut reached_menu = false;
        let mut caption = false;
        for frame in 0..20000 {
            let b = game
                .battle
                .as_mut()
                .expect("no outcome before the first force-out");
            reached_menu |= matches!(b.phase, BattlePhase::Menu);
            if b.single_replacement_debug()
                .is_some_and(|r| r["reason"] == "ForcedSwitch" && r["phase"] == "WaitDraggedText")
                && b.native_text.as_ref().is_some_and(|t| t.complete())
            {
                assert!(reached_menu);
                assert_eq!(b.native_text_debug().unwrap()["string_id"], 340);
                assert_eq!(
                    b.message.join("\n"),
                    if player {
                        "Foe RATTATA was\ndragged out!"
                    } else {
                        "TANGELA was\ndragged out!"
                    }
                );
                capture(b, &format!("game-{player}"));
                caption = true;
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            game.update(&input);
        }
        assert!(
            caption,
            "{player}: Game never reached native dragged-out caption"
        );
    }
}
