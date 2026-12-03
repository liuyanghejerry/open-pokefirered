//! Live Game callbacks with the normal A-button menus. No audio device or save.
use super::*;
use firered_data::castform::Form;

#[test]
fn game_double_transform_copies_weather_form_at_mosaic_and_returns_moveend() {
    for animate in [false, true] {
        for substitute in [false, true] {
            let mut g = FireRedGame::new("PalletTown").unwrap();
            g.text_speed = 2;
            g.battle_anim = animate;
            let mon = |species: &str, mv: &str, speed: u16| {
                let mut m = Mon::new(&g.pokedex, species, 5, &[mv]);
                m.speed = speed;
                m.ability = Some(
                    if species == "CASTFORM" {
                        "FORECAST"
                    } else {
                        "NONE"
                    }
                    .into(),
                );
                m
            };
            g.party = vec![
                mon("DITTO", "TRANSFORM", 150),
                mon("CASTFORM", "SUNNY_DAY", 200),
            ];
            let enemy = vec![
                mon("CASTFORM", "SPLASH", 100),
                mon("CASTFORM", "SPLASH", 60),
            ];
            let mut b = DoubleBattle::new_trainer_shared(
                &g.pokedex,
                &g.party,
                "TRANSFORM_FIXTURE",
                "TRAINER",
                1,
                enemy,
                &mut g.rng,
            );
            if substitute {
                b.player[0].sub_hp = 10;
            }
            let pp = g.party[0].moves[0].1;
            let enemy_pp = b.enemy[0].mon.moves[0].1;
            g.double_battle = Some(Box::new(b));
            let mut before = false;
            let mut lag = false;
            let mut after = false;
            let mut frames = 0;
            let mut scripts = Vec::new();
            for frame in 0..24000 {
                let b = g.double_battle.as_ref().unwrap();
                let state = b.transform_projection();
                if !state["active"].is_null() {
                    assert_eq!(b.enemy[0].mon.moves[0].1, enemy_pp, "slower actor waits");
                    if let Some(a) = b.debug_animation() {
                        let label = a["label"].as_str().unwrap_or("");
                        if scripts.last().map(String::as_str) != Some(label) {
                            scripts.push(label.to_string());
                        }
                    }
                    let p = &state["pictures"][0];
                    if !p.is_null() {
                        assert_eq!(b.player[0].mon.species, "CASTFORM");
                        if p["applied"] == false {
                            before = true;
                            assert_eq!(b.player[0].castform_form, Form::Normal);
                        } else if p["published"] == false {
                            lag = true;
                            assert_eq!(b.player[0].castform_form, Form::Sun);
                        } else {
                            after = true;
                        }
                    }
                    if state["active"]["phase"] == "Animation" {
                        frames += 1;
                        if matches!(frames, 2 | 30 | 52 | 78 | 94) {
                            let rng = (g.rng.state(), g.rng.calls());
                            let art = raster(&mut g);
                            assert_eq!(art, raster(&mut g));
                            assert_eq!(rng, (g.rng.state(), g.rng.calls()));
                            assert_eq!(
                                state,
                                g.double_battle.as_ref().unwrap().transform_projection()
                            );
                            if animate && !substitute {
                                if let Ok(dir) = std::env::var("FIRERED_TRANSFORM_CAPTURE") {
                                    std::fs::write(
                                        std::path::Path::new(&dir)
                                            .join(format!("double_{frames}.rgba")),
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
            assert!(before && lag && after, "{before} {lag} {after}");
            assert!(frames >= 93, "OFF must still animate: {frames}");
            assert_eq!(b.player[0].castform_form, Form::Sun);
            assert_eq!(b.player[0].mon.type_ids, [10, 10]);
            assert_eq!(b.player[0].mon.moves[0].1, 5);
            assert_eq!(b.player_party[0].species, "DITTO");
            assert_eq!(b.player_party[0].moves[0], ("TRANSFORM".into(), pp - 1));
            assert!(b.transform_projection()["active"].is_null());
            assert_eq!(
                scripts,
                if substitute {
                    vec![
                        "Special_SubstituteToMon",
                        "Move_TRANSFORM",
                        "Special_MonToSubstitute",
                    ]
                } else {
                    vec!["Move_TRANSFORM"]
                }
            );
        }
    }
}
