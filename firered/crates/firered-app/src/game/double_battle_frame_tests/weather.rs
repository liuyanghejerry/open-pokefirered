//! Real Game input, framebuffer and callback returns; no audio device or save.
use super::*;
use firered_data::castform::Form;

fn weather_game(roar: bool, animate: bool) -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.text_speed = 2;
    g.battle_anim = animate;
    let mon = |species: &str, mv: &str, speed: u16| {
        let mut m = Mon::new(&g.pokedex, species, 60, &[mv]);
        m.speed = speed;
        m.ability = Some(
            if species == "CASTFORM" {
                "FORECAST"
            } else if species == "GROUDON" {
                "DROUGHT"
            } else {
                "NONE"
            }
            .into(),
        );
        m
    };
    g.party = vec![
        mon(
            if roar { "CHARIZARD" } else { "CASTFORM" },
            if roar { "ROAR" } else { "RAIN_DANCE" },
            300,
        ),
        mon("CASTFORM", "SPLASH", 200),
    ];
    let mut enemy = vec![
        mon(if roar { "PORYGON" } else { "CASTFORM" }, "SPLASH", 150),
        mon("CASTFORM", "SPLASH", 100),
    ];
    if roar {
        enemy.push(mon("GROUDON", "SPLASH", 50));
    }
    g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "WEATHER_FIXTURE",
        "TRAINER",
        1,
        enemy,
        &mut g.rng,
    )));
    g
}

fn press(frame: usize) -> InputState {
    let mut input = InputState::new();
    if frame % 2 == 0 {
        input.press(GbButton::A);
    }
    input
}

#[test]
fn game_castform_after_roar_weather_runs_both_pictures_and_returns_to_turn() {
    for animate in [false, true] {
        let mut g = weather_game(true, animate);
        let mut forms = Vec::new();
        let mut weather = false;
        let mut frames = [0; 4];
        let mut replacement = false;
        for frame in 0..32000 {
            let b = g.double_battle.as_ref().unwrap();
            replacement |= b.native_replacement_debug().is_some();
            let projection = b.weather_effect_projection();
            if !projection["active"].is_null() {
                assert!(replacement);
                assert_eq!(b.turn, 0);
                weather = true;
            }
            if let Some(a) = b.debug_animation().filter(|_| {
                matches!(
                    projection["active"]["phase"].as_str(),
                    Some("FormAnimation" | "FormController")
                )
            }) {
                let id = 2 * a["actor_slot"].as_u64().unwrap() as usize
                    + usize::from(a["actor_side"] == "enemy");
                if forms.last() != Some(&id) {
                    forms.push(id);
                }
                frames[id] += 1;
                if animate && matches!(frames[id], 2 | 30 | 52 | 78 | 94) {
                    let rng = (g.rng.state(), g.rng.calls());
                    let before = g.double_battle.as_ref().unwrap().studio_snapshot();
                    let art = raster(&mut g);
                    assert_eq!(art, raster(&mut g));
                    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                    assert_eq!(before, g.double_battle.as_ref().unwrap().studio_snapshot());
                    if let Ok(dir) = std::env::var("FIRERED_REPLACEMENT_CAPTURE") {
                        std::fs::write(
                            std::path::Path::new(&dir)
                                .join(format!("castform_{id}_{}.rgba", frames[id])),
                            art,
                        )
                        .unwrap();
                    }
                }
            }
            let b = g.double_battle.as_ref().unwrap();
            if weather && b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
                break;
            }
            g.update(&press(frame));
        }
        let b = g.double_battle.as_ref().unwrap();
        assert!(weather);
        assert_eq!(forms, [2, 3]);
        assert!(
            frames[2] >= 92 && frames[3] >= 92,
            "form changes ignore battle-animation option: animate={animate}, frames={frames:?}"
        );
        assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
        assert_eq!(b.player[1].castform_form, Form::Sun);
        assert_eq!(b.enemy[1].castform_form, Form::Sun);
        assert_eq!(b.player[1].mon.type_ids, [10, 10]);
        assert_eq!(b.enemy[1].mon.type_ids, [10, 10]);
        assert_eq!(b.player_party[1].type_ids, [0, 0]);
        assert!(b.native_replacement_debug().is_none());
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
    }
}

#[test]
fn game_castform_rain_move_finishes_moveend_and_expiry_restores_four_normal_forms() {
    let mut g = weather_game(false, false);
    let pp = g.party[0].moves[0].1;
    let mut rain = Vec::new();
    let mut normal = Vec::new();
    let mut first_turn = false;
    for frame in 0..48000 {
        let b = g.double_battle.as_ref().unwrap();
        let weather = b.weather_effect_projection();
        if let Some(id) = weather["active"]["change"]["actor"].as_u64() {
            let sequence = if b.weather == 1 {
                &mut rain
            } else {
                &mut normal
            };
            if sequence.last() != Some(&id) {
                sequence.push(id);
            }
        }
        if b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
            first_turn = true;
            assert_eq!(b.weather, 1);
            assert!(b
                .player
                .iter()
                .chain(&b.enemy)
                .all(|m| m.castform_form == Form::Rain && m.mon.type_ids == [11, 11]));
        }
        if b.turn == 5 && matches!(b.phase, DPhase::Choose { .. }) {
            break;
        }
        g.update(&press(frame));
    }
    let b = g.double_battle.as_ref().unwrap();
    assert!(first_turn);
    assert_eq!(b.turn, 5, "{}", b.studio_snapshot());
    assert_eq!(rain, [0, 1, 2, 3]);
    assert_eq!(normal, [0, 1, 2, 3]);
    assert_eq!(b.weather, 0);
    assert!(b
        .player
        .iter()
        .chain(&b.enemy)
        .all(|m| m.castform_form == Form::Normal && m.mon.type_ids == [0, 0]));
    assert_eq!(b.player_party[0].moves[0].1, pp - 5);
}

#[test]
fn game_castform_baton_pass_weather_then_white_herb_preserves_moveend_parent() {
    let mut g = weather_game(false, false);
    let mut passer = Mon::new(&g.pokedex, "PORYGON", 60, &["BATON_PASS"]);
    passer.ability = Some("NONE".into());
    passer.speed = 300;
    g.party[0] = passer;
    let mut receiver = Mon::new(&g.pokedex, "CASTFORM", 60, &["SPLASH"]);
    receiver.held_item = Some("WHITE_HERB".into());
    receiver.speed = 50;
    g.party.push(receiver);
    let old = g.double_battle.take().unwrap();
    let mut b = DoubleBattle::new_trainer_shared(
        &g.pokedex,
        &g.party,
        "WEATHER_FIXTURE",
        "TRAINER",
        1,
        old.enemy.iter().map(|b| b.mon.clone()).collect(),
        &mut g.rng,
    );
    b.weather = 2;
    b.weather_permanent = true;
    b.player[0].stages.attack = -3;
    g.double_battle = Some(Box::new(b));
    let mut form = false;
    let mut herb = false;
    for frame in 0..24000 {
        let b = g.double_battle.as_ref().unwrap();
        if b.slot_party_index[0] == 2 {
            form |= !b.weather_effect_projection()["active"].is_null();
            if !b.held_item_projection()["active"].is_null() {
                assert!(form);
                herb = true;
                assert_eq!(b.player[0].castform_form, Form::Sun);
                assert_eq!(b.player[0].stages.attack, 0);
                let retained = b
                    .native_replacement_debug()
                    .expect("weather child must keep its replacement parent resources");
                assert_eq!(retained["forms"][0], Form::Sun as u8);
            }
        }
        if herb && b.turn == 1 && matches!(b.phase, DPhase::Choose { .. }) {
            break;
        }
        g.update(&super::baton_pass::choose_receiver(b, frame, 2));
    }
    let b = g.double_battle.as_ref().unwrap();
    assert!(form && herb);
    assert_eq!(b.turn, 1, "{}", b.studio_snapshot());
    assert_eq!(b.slot_party_index[0], 2);
    assert!(b.player_party[2].held_item.is_none());
    assert_eq!(b.player_party[2].type_ids, [0, 0]);
    assert_eq!(b.player_party[0].moves[0].1, g.party[0].moves[0].1 - 1);
}
