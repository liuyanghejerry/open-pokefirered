#[test]
fn healing_game_callbacks_match_original_ball_monitor_and_palette() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../assets/healing_native/healing-cases.json"
    ))
    .unwrap();
    for kind in 0..2 {
        let case = cases
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["party"] == 2 && c["kind"] == kind && c["sound_mode"] == 1)
            .unwrap();
        let mut g = game_on(
            if kind == 0 {
                "ViridianCity_PokemonCenter_1F"
            } else {
                "PokemonLeague_HallOfFame"
            },
            7,
            4,
        );
        g.party.push(Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        assert!(g.run_field_effect(if kind == 0 {
            "FLDEFF_POKECENTER_HEAL"
        } else {
            "FLDEFF_HALL_OF_FAME_RECORD"
        }));
        for (frame, raw) in case["frames"].as_array().unwrap().iter().enumerate() {
            g.update(&InputState::new());
            let row: Vec<u32> = raw
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect();
            assert_eq!(
                g.poke_heal.is_some_and(|h| h.effect_active()),
                row[21] != 0,
                "kind{kind} frame{frame}: effect list"
            );
            let Some(h) = g.poke_heal else {
                assert_eq!(frame + 1, case["frames"].as_array().unwrap().len());
                continue;
            };
            assert_eq!(
                h.placed, row[12] as usize,
                "kind{kind} frame{frame}: placements"
            );
            assert_eq!(
                h.balls_visible(),
                row[13] != 0,
                "kind{kind} frame{frame}: ball lifetime"
            );
            let monitor = (row[14] != 0 && row[15] == 0).then_some(row[16] as usize);
            assert_eq!(h.monitor_art(), monitor, "kind{kind} frame{frame}: monitor");
            if ![58, 66, 130, 154, 178, 185].contains(&frame) {
                continue;
            }
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            g.draw(&mut fb);
            let rgb = |word: u32| {
                let ch = |n: u32| ((n & 31) << 3 | (n & 31) >> 2) as u8;
                [ch(word), ch(word >> 5), ch(word >> 10)]
            };
            if h.balls_visible() {
                let (x, y) = h.ball_origin();
                let p = fb.get_pixel((x - 1) as u32, (y - 3) as u32).unwrap();
                assert_eq!(
                    [p.r, p.g, p.b],
                    rgb(row[24 + 5]),
                    "kind{kind} frame{frame}: ball palette entry5"
                );
            }
            if kind == 0 {
                if let Some(image) = monitor {
                    let art = firered_data::field_art::heal_monitor();
                    for y in 0..16 {
                        for x in 0..32 {
                            let byte = art.pixels[image * 256 + (y * 32 + x) / 2];
                            let index = if x % 2 == 0 { byte >> 4 } else { byte & 15 };
                            if index == 0 {
                                continue;
                            }
                            let p = fb.get_pixel((112 + x) as u32, (16 + y) as u32).unwrap();
                            assert_eq!(
                                [p.r, p.g, p.b],
                                rgb(row[24 + index as usize]),
                                "frame{frame}: shared monitor palette {index} at {x},{y}"
                            );
                        }
                    }
                }
            }
        }
    }
}
