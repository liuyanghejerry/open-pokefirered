//! Game inputs drive replacement, item presentation and the parent callback.
//! These use the shared app without opening an audio device or touching saves.
use super::*;

#[test]
fn game_roar_intimidate_restores_lead_herb_before_returning_to_turn() {
    for animate in [true, false] {
        let mut g = fixture(false, animate);
        let b = g.double_battle.as_mut().unwrap();
        for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            mon.mon.ability = Some("NONE".into());
            mon.status = StatusCondition::None;
            mon.mon.status = Some(StatusCondition::None);
            mon.sub_hp = 0;
        }
        b.enemy_bench[0].ability = Some("INTIMIDATE".into());
        for slot in 0..2 {
            b.player[slot].mon.held_item = Some("WHITE_HERB".into());
            b.player_party[slot] = b.player[slot].mon.clone();
        }
        g.party = b.player_party.clone();
        let mut intimidated = false;
        let mut item_seen = false;
        let mut caption_seen = false;
        let mut partner_seen = false;
        let mut animation_frames = 0;
        let mut pause_frames = 0;
        for frame in 0..32_000 {
            let b = g.double_battle.as_ref().unwrap();
            intimidated |= b.entry_effect_projection()["active"]["ability"] == "INTIMIDATE";
            let item = b.held_item_projection();
            if !item["active"].is_null() {
                item_seen = true;
                assert!(intimidated && b.turn == 0);
                assert!(b.entry_effect_projection()["active"].is_null());
                if item["active"]["holder"] == 2 {
                    // Roar was the last action. The partner's herb belongs
                    // to ITEMS1 after ActionFinished's bank-zero-only check.
                    partner_seen = true;
                    assert!(caption_seen);
                    assert!(b.action_finished_projection()["pending"].is_null());
                    assert!(b.player[0].mon.held_item.is_none());
                    assert_eq!(b.player[1].stages.attack, 0);
                } else {
                    assert_eq!(item["active"]["holder"], 0);
                    assert_eq!(b.player[0].stages.attack, 0);
                    assert_eq!(
                        b.player[1].stages.attack, -1,
                        "NORMAL(TRUE) checks only bank 0"
                    );
                    assert_eq!(b.player[1].mon.held_item.as_deref(), Some("WHITE_HERB"));
                    let phase = item["active"]["phase"].as_str().unwrap();
                    pause_frames += usize::from(phase.starts_with("Pause("));
                    if phase == "Text" {
                        caption_seen = true;
                        assert_eq!(b.player[0].mon.held_item.as_deref(), Some("WHITE_HERB"));
                        assert!(b.box_text().unwrap().contains("WHITE HERB"));
                        assert_eq!(b.player_party[0].held_item.as_deref(), Some("WHITE_HERB"));
                    }
                    if let Some(anim) = b.debug_animation() {
                        if anim["label"] == "General_HeldItemEffect" {
                            animation_frames += 1;
                            assert_eq!(anim["actor_side"], "player");
                            assert_eq!(anim["actor_slot"], 0);
                            if animation_frames == 40 {
                                let rng = (g.rng.state(), g.rng.calls());
                                let before =
                                    g.double_battle.as_ref().unwrap().held_item_projection();
                                let pixels = raster(&mut g);
                                assert_eq!(pixels, raster(&mut g));
                                assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                                assert_eq!(
                                    before,
                                    g.double_battle.as_ref().unwrap().held_item_projection()
                                );
                                if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                                    std::fs::write(
                                        std::path::Path::new(&dir).join("held_item.rgba"),
                                        pixels,
                                    )
                                    .unwrap();
                                }
                            }
                        }
                    }
                }
            }
            let b = g.double_battle.as_ref().unwrap();
            if item_seen && b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        let b = g.double_battle.as_ref().unwrap();
        assert!(item_seen && caption_seen && partner_seen);
        assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
        assert_eq!(animation_frames > 32, animate);
        assert_eq!(pause_frames, if animate { 0 } else { 32 });
        assert!(b.player[0].mon.held_item.is_none());
        assert!(b.player_party[0].held_item.is_none());
        assert!(b.player_party[1].held_item.is_none());
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
    }
}

#[test]
fn game_baton_pass_herb_returns_to_moveend_and_then_next_action() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = false;
    let make = |species: &str, mv: &str, speed: u16| {
        let mut m = Mon::new(&g.pokedex, species, 60, &[mv]);
        m.ability = Some("NONE".into());
        m.speed = speed;
        m
    };
    g.party = vec![
        make("PORYGON", "BATON_PASS", 300),
        make("MAGIKARP", "SPLASH", 100),
        make("PIKACHU", "SPLASH", 50),
    ];
    g.party[2].held_item = Some("WHITE_HERB".into());
    let enemy = vec![
        make("MAGIKARP", "SPLASH", 80),
        make("MAGIKARP", "SPLASH", 60),
    ];
    let mut b = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "HELD_FIXTURE",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    );
    b.player[0].stages.attack = -3;
    b.player[0].stages.defense = 2;
    let old_pp = g.party[0].moves[0].1;
    g.double_battle = Some(Box::new(b));
    let mut item_seen = false;
    for frame in 0..20_000 {
        let b = g.double_battle.as_ref().unwrap();
        if !b.held_item_projection()["active"].is_null() {
            item_seen = true;
            assert_eq!(b.player[0].mon.species, "PIKACHU");
            assert_eq!(
                (b.player[0].stages.attack, b.player[0].stages.defense),
                (0, 2)
            );
            assert_eq!(b.turn, 0);
        }
        if item_seen && b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
            break;
        }
        g.update(&super::baton_pass::choose_receiver(b, frame, 2));
    }
    let b = g.double_battle.as_ref().unwrap();
    assert!(item_seen);
    assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
    assert_eq!(b.slot_party_index[0], 2);
    assert!(b.player_party[2].held_item.is_none());
    assert_eq!(b.player_party[0].moves[0].1, old_pp - 1);
    assert!(b.held_item_projection()["active"].is_null());
}

#[test]
fn game_moveend_items_wait_for_all_holders_before_shell_bell_history_and_next_action() {
    for animate in [false, true] {
        for (move_name, substitute) in [
            ("SPLASH", false),
            ("AERIAL_ACE", false),
            ("OVERHEAT", false),
            ("SUPERPOWER", false),
            ("OVERHEAT", true),
            ("SUPERPOWER", true),
        ] {
            let self_drop = matches!(move_name, "OVERHEAT" | "SUPERPOWER");
            let mut g = FireRedGame::new("PalletTown").unwrap();
            g.text_speed = 2;
            g.battle_anim = animate;
            let make = |mv: &str, speed: u16, item: &str| {
                let mut m = Mon::new(&g.pokedex, "PORYGON", 5, &[mv]);
                m.speed = speed;
                m.ability = Some("NONE".into());
                m.held_item = Some(item.into());
                m
            };
            g.party = vec![
                make(
                    move_name,
                    300,
                    if self_drop {
                        "WHITE_HERB"
                    } else {
                        "SHELL_BELL"
                    },
                ),
                make("SPLASH", 100, "LUM_BERRY"),
            ];
            g.party[0].hp -= 5;
            g.party[1].status = Some(StatusCondition::Sleep(3));
            let mut enemy = vec![
                make("SPLASH", 80, "PECHA_BERRY"),
                make("SPLASH", 60, "MENTAL_HERB"),
            ];
            // Keep the target alive through the self-drop moves. Accuracy
            // is a positive stage that White Herb must leave unchanged.
            enemy[0].max_hp = 400;
            enemy[0].hp = 400;
            enemy[0].status = Some(StatusCondition::Poison);
            let mut b = DoubleBattle::new_trainer_shared(
                &g.pokedex,
                &g.party,
                "MOVEEND_ITEMS_FIXTURE",
                "TRAINER",
                1,
                enemy,
                &mut g.rng,
            );
            b.player[0].stages.accuracy = 6;
            b.player[1].confusion = 4;
            b.player[1].nightmare = true;
            b.enemy[1].infatuated = true;
            if substitute {
                b.enemy[0].sub_hp = 200;
            }
            let before_hp = b.player[0].mon.hp;
            let later_pp = [
                b.enemy[0].mon.moves[0].1,
                b.player[1].mon.moves[0].1,
                b.enemy[1].mon.moves[0].1,
            ];
            g.double_battle = Some(Box::new(b));
            let mut holders = Vec::new();
            let mut text_frames = [0; 4];
            let mut saw_self_drop = false;
            for frame in 0..24000 {
                let b = g.double_battle.as_ref().unwrap();
                saw_self_drop |= b.player[0].stages.attack < 0
                    || b.player[0].stages.defense < 0
                    || b.player[0].stages.sp_atk < 0;
                let effect = b.held_item_projection();
                if let Some(holder) = effect["active"]["holder"].as_u64() {
                    let id = holder as usize;
                    if holders.last() != Some(&id) {
                        holders.push(id);
                    }
                    assert_eq!(
                        b.player[0].mon.hp, before_hp,
                        "Shell Bell waits for all item subroutines"
                    );
                    assert_eq!(
                        [
                            b.enemy[0].mon.moves[0].1,
                            b.player[1].mon.moves[0].1,
                            b.enemy[1].mon.moves[0].1
                        ],
                        later_pp
                    );
                    assert_eq!(
                        b.action_finished_projection()["pending"]["native_attacker"],
                        0
                    );
                    assert!(
                        b.player[0].last_move.is_none(),
                        "history waits for item return"
                    );
                    if id == 0 {
                        assert!(saw_self_drop, "{move_name} applies its drop before moveend");
                        assert_eq!(
                            (
                                b.player[0].stages.attack,
                                b.player[0].stages.defense,
                                b.player[0].stages.sp_atk,
                                b.player[0].stages.accuracy
                            ),
                            (0, 0, 0, 6)
                        );
                    }
                    if id < 2 {
                        assert!(matches!(b.player[1].status, StatusCondition::Sleep(_)));
                    }
                    if id < 3 {
                        assert!(b.enemy[1].infatuated);
                    }
                    if effect["active"]["phase"] == "Text" {
                        text_frames[id] += 1;
                        if id == 2 {
                            assert!(b
                                .box_text()
                                .unwrap()
                                .ends_with("cured its confusion problem!"));
                        }
                        if text_frames[id] == 60 {
                            let rng = (g.rng.state(), g.rng.calls());
                            let art = raster(&mut g);
                            assert_eq!(art, raster(&mut g));
                            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                            assert_eq!(
                                effect,
                                g.double_battle.as_ref().unwrap().held_item_projection()
                            );
                            if animate
                                && (move_name == "AERIAL_ACE"
                                    || move_name == "SUPERPOWER" && !substitute && id == 0)
                            {
                                if let Ok(dir) = std::env::var("FIRERED_MOVEEND_ITEMS_CAPTURE") {
                                    std::fs::write(
                                        std::path::Path::new(&dir)
                                            .join(format!("holder_{id}.rgba")),
                                        art,
                                    )
                                    .unwrap();
                                }
                            }
                        }
                    }
                }
                let b = g.double_battle.as_ref().unwrap();
                if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                    break;
                }
                let mut input = InputState::new();
                if frame % 2 == 0 {
                    input.press(GbButton::A);
                }
                g.update(&input);
            }
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
            assert_eq!(
                holders,
                if self_drop {
                    vec![0, 1, 2, 3]
                } else {
                    vec![1, 2, 3]
                }
            );
            assert!(text_frames[1..].iter().all(|&n| n >= 64));
            assert_eq!(b.player[0].mon.hp > before_hp, move_name == "AERIAL_ACE");
            assert_eq!(b.player[0].last_move.as_deref(), Some(move_name));
            assert_eq!(saw_self_drop, self_drop);
            if self_drop {
                assert!(text_frames[0] >= 64);
                assert!(b.player_party[0].held_item.is_none());
            }
            if substitute {
                assert_eq!(b.enemy[0].mon.hp, 400);
                assert!(b.enemy[0].sub_hp < 200);
            }
            assert_eq!(b.player[1].status, StatusCondition::None);
            assert_eq!(b.player[1].confusion, 0);
            assert!(!b.player[1].nightmare && !b.enemy[1].infatuated);
            assert!(b.enemy.iter().all(|p| p.mon.held_item.is_none()));
            assert!(b.player_party[1].held_item.is_none());
        }
    }
}
