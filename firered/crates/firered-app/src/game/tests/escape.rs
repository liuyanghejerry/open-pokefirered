// Actual RUN input, native animation/printer, paragraph confirmation and field return.
#[test]
fn roaming_opponent_flees_through_native_text_and_field_return_without_more_input() {
    let mut g = super::wild_opening_tests::fixture_at("PalletTown", "PIDGEY", false);
    g.battle_anim = false;
    g.party[0].ability = None;
    g.party[0].speed = 0;
    g.init_roamer();
    g.start_roamer_battle();
    march_to_menu(&mut g);
    let b = g.battle.as_mut().unwrap();
    assert!(b.roamer);
    b.enemy.speed = 200;
    let hp = b.player.hp;
    let pp = b.player.moves.clone();
    let foe = b.enemy.display_name().to_owned();
    tap_frame(&mut g, GbButton::A);
    tap_frame(&mut g, GbButton::A);
    let mut caption = false;
    let mut faded = false;
    for _ in 0..3000 {
        let Some(b) = g.battle.as_ref() else {
            break;
        };
        if b.native_text_debug().is_some_and(|v| v["string_id"] == 224) {
            assert_eq!(b.message.join("\n"), format!("Wild {foe} fled!"));
            caption = true;
        }
        assert!(b.oak_run_warning_debug().is_none());
        faded |= g.battle_exit_fade.is_some();
        g.update(&InputState::new());
    }
    assert!(caption && faded && g.battle.is_none());
    assert_eq!(g.battle_outcome, 6); // B_OUTCOME_MON_FLED
    assert_eq!((g.party[0].hp, g.party[0].moves.clone()), (hp, pp));
    assert!(g.sfx.recent().iter().any(|s| s.name == "SE_FLEE"));
    assert!(
        g.roamer.is_some(),
        "fleeing does not remove the roaming encounter"
    );
}

#[test]
fn failed_run_executes_the_selected_opponent_then_residuals() {
    let mut g = super::wild_opening_tests::fixture_at("PalletTown", "PIDGEY", false);
    g.battle_anim = false;
    g.party[0].ability = None;
    g.party[0].held_item = None;
    g.party[0].speed = 0; // first speed threshold is exactly zero
    g.party[0].status = Some(firered_data::StatusCondition::Poison);
    g.start_wild_battle("PIDGEY", 5);
    march_to_menu(&mut g);
    let b = g.battle.as_mut().unwrap();
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.enemy.speed = 200;
    let (hp, max_hp, pp) = (b.player.hp, b.player.max_hp, b.player.moves.clone());
    for _ in 0..100 {
        g.update(&InputState::new());
    }
    battle_action_to(&mut g, 3);
    let mut menu = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut menu);
    tap_frame(&mut g, GbButton::A);
    let mut selected = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut selected);
    assert!(
        selected.data[112 * 240 * 4..] == menu.data[112 * 240 * 4..],
        "RUN selection retains the complete action menu until PrintString"
    );
    for _ in 0..1000 {
        g.update(&InputState::new());
        let b = g.battle.as_ref().unwrap();
        assert_eq!(
            (b.player.hp, b.enemy.moves[0].1),
            (hp, 40),
            "the original paragraph holds the selected foe and poison"
        );
    }
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.native_text_debug().unwrap()["string_id"], 274);
    assert_eq!(b.message.join("\n"), "Can't escape!");
    let rng = (g.rng.state(), g.rng.calls());
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert!(fb.data == pixels);
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    if let Ok(dir) = std::env::var("FIRERED_RUN_CAPTURE") {
        std::fs::create_dir_all(&dir).unwrap();
        fb.save_png(&std::path::Path::new(&dir).join("failed.png"))
            .unwrap();
    }
    for frame in 0..8000 {
        if g.battle.as_ref().unwrap().debug_phase_is_menu() {
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    let b = g.battle.as_ref().unwrap();
    assert!(
        b.debug_phase_is_menu(),
        "failed RUN returns after the whole turn"
    );
    assert_eq!(
        b.enemy.moves[0].1, 39,
        "the selected enemy move executes once"
    );
    assert_eq!(
        b.player.hp,
        hp - (max_hp / 8).max(1),
        "poison runs once after the action"
    );
    assert_eq!(b.player.moves, pp, "RUN never executes a player move");
    assert!(b.outcome.is_none());
}

#[test]
fn failed_run_enemy_ko_uses_the_real_use_next_and_required_party_flow() {
    let mut g = super::wild_opening_tests::fixture_at("PalletTown", "PIDGEY", false);
    g.battle_anim = false;
    g.party[0].ability = None;
    g.party[0].held_item = None;
    g.party[0].speed = 0;
    g.party[0].hp = 1;
    let mut reserve = Mon::new(&g.pokedex, "SQUIRTLE", 30, &["SPLASH"]);
    reserve.speed = 999;
    let reserve_hp = reserve.hp;
    g.party.push(reserve);
    g.start_wild_battle("PIDGEY", 5);
    march_to_menu(&mut g);
    let b = g.battle.as_mut().unwrap();
    b.enemy.moves = vec![("AERIAL_ACE".into(), 20)];
    b.enemy.speed = 200;
    battle_action_to(&mut g, 3);
    tap_frame(&mut g, GbButton::A);
    let mut question = false;
    for frame in 0..8000 {
        let b = g.battle.as_ref().unwrap();
        if b.single_replacement_debug()
            .is_some_and(|v| v["reason"] == "UseNext" && v["decision"]["phase"] == "Input")
        {
            question = true;
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    assert!(
        question,
        "the failed run's enemy attack reaches native UseNext"
    );
    let b = g.battle.as_ref().unwrap();
    assert_eq!((b.player.hp, b.enemy.moves[0].1), (0, 19));
    assert_eq!(b.native_text_debug().unwrap()["string_id"], 337);
    assert!(b.outcome.is_none());
    tap_frame(&mut g, GbButton::A); // YES
    for _ in 0..2000 {
        if g.battle
            .as_ref()
            .unwrap()
            .single_party_debug()
            .is_some_and(|v| v["phase"] == "Picking")
        {
            break;
        }
        g.update(&InputState::new());
    }
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.single_party_debug().unwrap()["purpose"], "Required");
    assert_eq!(b.debug_switch_cursor(), 0);
    tap_frame(&mut g, GbButton::Down);
    tap_frame(&mut g, GbButton::A);
    tap_frame(&mut g, GbButton::A); // SEND OUT
    for frame in 0..6000 {
        if g.battle.as_ref().unwrap().debug_phase_is_menu() {
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    let b = g.battle.as_ref().unwrap();
    assert!(b.debug_phase_is_menu());
    assert_eq!(b.player.species, "SQUIRTLE");
    assert_eq!(
        b.player.hp, reserve_hp,
        "no duplicate enemy action after replacement"
    );
    assert_eq!(b.enemy.moves[0].1, 19);
    // The battle owns its party until the normal field-return callback.
    battle_action_to(&mut g, 3);
    tap_frame(&mut g, GbButton::A);
    for frame in 0..2000 {
        if g.battle.is_none() {
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    assert!(g.battle.is_none());
    assert_eq!(g.battle_outcome, 4);
    assert_eq!(g.party[0].hp, 0);
    assert_eq!(g.party[1].hp, reserve_hp);
}

#[test]
fn wild_run_uses_its_native_ending_and_waits_for_confirmation_before_return() {
    for animations in [false, true] {
        for (map, item, ability, expected) in [
            ("PalletTown", false, false, 223),
            ("PalletTown", false, true, 339),
            ("PalletTown", true, true, 338),
            ("PokemonTower_3F", false, false, 223),
            ("PokemonTower_3F", true, true, 338),
        ] {
            let ghost = map.starts_with("PokemonTower");
            let species = if ghost { "GASTLY" } else { "PIDGEY" };
            let mut g = super::wild_opening_tests::fixture_at(map, species, false);
            g.battle_anim = animations;
            g.party[0].held_item = item.then(|| "SMOKE_BALL".into());
            g.party[0].ability = ability.then(|| "RUN_AWAY".into());
            g.party[0].speed = 999;
            g.start_wild_battle(species, 5);
            march_to_menu(&mut g);
            let b = g.battle.as_ref().unwrap();
            let (hp, pp, money) = (b.player.hp, b.player.moves.clone(), g.money);
            for _ in 0..100 {
                g.update(&InputState::new());
            }
            battle_action_to(&mut g, 3);
            let mut menu = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            g.draw(&mut menu);
            tap_frame(&mut g, GbButton::A);
            let (mut smoke, mut captured) = (false, false);
            for _ in 0..1000 {
                let b = g
                    .battle
                    .as_ref()
                    .expect("original paragraph holds the field return");
                assert_eq!(b.player.hp, hp);
                assert_eq!(b.player.moves, pp);
                assert!(g.battle_exit_fade.is_none());
                let debug = b.native_sendout_debug().unwrap();
                let live = debug["reaction"]["active"] == true
                    && debug["reaction"]["label"] == "General_SmokeballEscape";
                smoke |= live;
                let capture = live && debug["blend"][1] == 0x0808 && !captured;
                if capture {
                    captured = true;
                    let rng = (g.rng.state(), g.rng.calls());
                    let mut fb = FrameBuffer::new(
                        dotzuki_engine::render_config::RenderConfig::new(240, 160),
                        Rgba::BLACK,
                    );
                    g.draw(&mut fb);
                    let pixels = fb.data.clone();
                    g.draw(&mut fb);
                    assert_eq!(fb.data, pixels);
                    assert!(fb.data[112 * 240 * 4..]==menu.data[112 * 240 * 4..],
                        "the complete action menu, with no paragraph arrow, remains until PrintString");
                    assert_eq!((g.rng.state(), g.rng.calls()), rng);
                    if !ghost {
                        if let Ok(dir) = std::env::var("FIRERED_ESCAPE_CAPTURE") {
                            let dir = std::path::Path::new(&dir);
                            std::fs::create_dir_all(dir).unwrap();
                            fb.save_png(&dir.join("smoke.png")).unwrap();
                        }
                    }
                }
                g.update(&InputState::new());
                let b = g.battle.as_ref().unwrap();
                assert_eq!(
                    (g.rng.state(), g.rng.calls()),
                    (b.rng.state(), b.rng.calls())
                );
            }
            let b = g.battle.as_ref().unwrap();
            assert_eq!(b.native_text_debug().unwrap()["string_id"], expected);
            assert!(b.outcome.is_none());
            let message = b.message.join("\n");
            match expected {
                338 => assert!(message.contains("using its SMOKE BALL!"), "{message}"),
                339 => assert!(message.contains("using RUN AWAY!"), "{message}"),
                _ => assert_eq!(message, "Got away safely!"),
            }
            assert_eq!(smoke, animations && item);
            assert_eq!(captured, animations && item);
            let debug = b.native_sendout_debug().unwrap();
            for actor in 0..2 {
                let sprite = debug["sprites"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|s| s["id"] == debug["mon_sprites"][actor])
                    .unwrap();
                assert_eq!(
                    sprite["invisible"],
                    actor == 0 && animations && item,
                    "only the escaping player's picture fades"
                );
            }
            assert!(g.sfx.recent().iter().any(|s| s.name == "SE_FLEE"));
            if item && animations && !ghost {
                if let Ok(dir) = std::env::var("FIRERED_ESCAPE_CAPTURE") {
                    let mut fb = FrameBuffer::new(
                        dotzuki_engine::render_config::RenderConfig::new(240, 160),
                        Rgba::BLACK,
                    );
                    g.draw(&mut fb);
                    fb.save_png(&std::path::Path::new(&dir).join("item-message.png"))
                        .unwrap();
                }
            }
            press(&mut g, GbButton::A);
            let mut faded = false;
            for _ in 0..1000 {
                faded |= g.battle_exit_fade.is_some();
                if g.battle.is_none() {
                    break;
                }
                g.update(&InputState::new());
            }
            assert!(faded && g.battle.is_none());
            assert_eq!(g.battle_outcome, 4);
            assert_eq!(g.money, money);
            assert_eq!(g.party[0].hp, hp);
            assert_eq!(g.party[0].moves, pp);
            assert_eq!(
                g.party[0].held_item.as_deref(),
                item.then_some("SMOKE_BALL")
            );
            assert_eq!(g.dex_seen.contains(&species.to_string()), !ghost);
        }
    }
}
