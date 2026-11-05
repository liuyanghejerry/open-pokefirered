// Real Game bag/party inputs and return, with no output device or personal save.
#[test]
fn concealed_ghost_items_keep_enemy_cancellation_and_endturn_through_field_return() {
    for (item, enemy_asleep) in [("POTION", false), ("POKE_BALL", true)] {
        let mut g = super::wild_opening_tests::fixture_at("PokemonTower_3F", "GASTLY", false);
        g.party[0].max_hp = 160;
        g.party[0].hp = 100;
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.party[0].ability = None;
        g.bag.slots.clear();
        g.bag.add(item, 2);
        g.start_wild_battle("GASTLY", 5);
        march_to_menu(&mut g);
        let b = g.battle.as_mut().unwrap();
        assert!(b.debug_phase_is_menu() && b.ghost_concealed);
        if enemy_asleep {
            // Admitted action boundary: the opponent's sleep gate must win
            // over its ghost script even after a dodged capture.
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(2));
        }
        let pp = (b.player.moves.clone(), b.enemy.moves.clone());
        let enemy_hp = b.enemy.hp;
        battle_bag_use(&mut g, item);
        if item == "POTION" {
            assert!(g.battle.as_ref().unwrap().debug_item_target().is_some());
            press(&mut g, GbButton::A); // choose the lead in the actual party picker
        }
        let (mut asleep, mut out, mut poison, mut dodge) = (false, false, false, false);
        let mut finished = false;
        for frame in 0..6000 {
            let b = g.battle.as_ref().unwrap();
            let message = b.message.join("\n");
            asleep |= message.contains("asleep");
            out |= message.contains("Get out");
            poison |= message.contains("poison");
            dodge |= message.contains("dodged");
            assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
            assert_eq!(b.enemy.hp, enemy_hp);
            assert!(b.caught.is_none());
            assert!(b.debug_oak_page().is_none());
            if b.debug_phase_is_menu() {
                finished = true;
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        assert!(
            finished && poison,
            "{item}: the real residual script must finish"
        );
        assert_eq!((asleep, out), (enemy_asleep, !enemy_asleep));
        assert_eq!(dodge, item == "POKE_BALL");
        let hp = if item == "POTION" { 100 } else { 80 };
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.player.hp, hp, "exactly one poison bill, after the item");
        assert_eq!(b.bag.count(item), 1);
        assert!(!g.dex_seen.contains(&"GASTLY".into()));
        battle_action(&mut g, 3); // real RUN action, then the field callback
        for frame in 0..2000 {
            if g.battle.is_none() { break; }
            let mut input=InputState::new();
            // Original GOTAWAYSAFELY includes a paragraph confirmation.
            if frame%2==0 {input.press(GbButton::A);}
            g.update(&input);
        }
        assert!(g.battle.is_none());
        assert_eq!(g.battle_outcome, 4);
        assert_eq!(g.party[0].hp, hp);
        assert_eq!(
            g.party[0].status,
            Some(firered_data::StatusCondition::Poison)
        );
        assert_eq!(g.bag.count(item), 1);
        assert!(!g.dex_seen.contains(&"GASTLY".into()));
    }
}

#[test]
fn concealed_ghost_real_turn_waits_for_both_general_animations_and_can_repeat() {
    for animations in [false, true] {
        let mut g = super::wild_opening_tests::fixture_at("PokemonTower_3F", "GASTLY", false);
        g.battle_anim = animations;
        g.start_wild_battle("GASTLY", 5);
        march_to_menu(&mut g);
        let b = g.battle.as_ref().unwrap();
        let hp = (b.player.hp, b.enemy.hp);
        let pp = (b.player.moves.clone(), b.enemy.moves.clone());
        for round in 0..2 {
            assert!(choose_move(&mut g, 0));
            let mut labels = std::collections::BTreeSet::new();
            let mut messages = std::collections::BTreeSet::new();
            let mut captured = std::collections::BTreeSet::new();
            let mut finished = false;
            for frame in 0..3000 {
                let b = g.battle.as_ref().unwrap();
                assert_eq!((b.player.hp, b.enemy.hp), hp);
                assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
                assert_eq!(
                    (g.rng.state(), g.rng.calls()),
                    (b.rng.state(), b.rng.calls())
                );
                if let Some(text) = b.native_text_debug() {
                    if let Some(id) = text["string_id"]
                        .as_u64()
                        .filter(|id| [378, 379].contains(id))
                    {
                        messages.insert(id);
                    }
                }
                let debug = b.native_sendout_debug().unwrap();
                let reaction = &debug["reaction"];
                if reaction["active"] == true {
                    let label = reaction["label"].as_str().unwrap();
                    labels.insert(label.to_string());
                    let key = if label == "General_MonScared"
                        && debug["sprites"].as_array().unwrap().iter().any(|s| {
                            s["callback"] == "SprayWaterDroplet"
                                && s["data"][3].as_i64().unwrap() > 7
                        }) {
                        Some("scared")
                    } else if label == "General_GhostGetOut"
                        && debug["blend"][0] == 0x3f42
                        && debug["blend"][1].as_u64().unwrap() & 255 >= 10
                    {
                        Some("get-out")
                    } else {
                        None
                    };
                    if let Some(key) = key.filter(|key| captured.insert(key.to_string())) {
                        let mut fb = FrameBuffer::new(
                            dotzuki_engine::render_config::RenderConfig::new(240, 160),
                            Rgba::BLACK,
                        );
                        let rng = (g.rng.state(), g.rng.calls());
                        g.draw(&mut fb);
                        let pixels = fb.data.clone();
                        g.draw(&mut fb);
                        assert_eq!(fb.data, pixels);
                        assert_eq!((g.rng.state(), g.rng.calls()), rng);
                        if round == 0 {
                            if let Ok(path) = std::env::var("FIRERED_GHOST_CAPTURE") {
                                let path = std::path::Path::new(&path);
                                std::fs::create_dir_all(path).unwrap();
                                fb.save_png(&path.join(format!("{key}.png"))).unwrap();
                            }
                        }
                    }
                }
                if g.battle.as_ref().unwrap().debug_phase_is_menu() {
                    finished = true;
                    break;
                }
                let mut input = InputState::new();
                if frame % 2 == 0 {
                    input.press(GbButton::A);
                }
                g.update(&input);
            }
            assert!(finished, "animations={animations},round={round}");
            assert_eq!(messages.into_iter().collect::<Vec<_>>(), [378, 379]);
            assert_eq!(labels.len(), if animations { 2 } else { 0 });
            if animations {
                assert_eq!(captured.len(), 2);
            }
            assert!(!g.dex_seen.contains(&"GASTLY".into()));
        }
        assert!(battle_action(&mut g, 3));
        for frame in 0..2000 {
            if g.battle.is_none() { break; }
            let mut input=InputState::new();
            // Original GOTAWAYSAFELY includes a paragraph confirmation.
            if frame%2==0 {input.press(GbButton::A);}
            g.update(&input);
        }
        assert!(g.battle.is_none());
        assert_eq!(g.party[0].hp, hp.0);
    }
}
