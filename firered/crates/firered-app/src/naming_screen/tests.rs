use super::*;

fn input(key: Option<GbButton>, held: bool) -> InputState {
    let mut i = InputState::new();
    if held {
        if let Some(key) = key {
            i.press(key);
        }
    }
    i.begin_frame();
    if let Some(key) = key {
        i.press(key);
    }
    i
}

fn raw_pages() -> Vec<u8> {
    let mut raw = firered_data::quest_log::text::encode_name("AB");
    raw.pop();
    raw.push(254);
    raw.extend(firered_data::quest_log::text::encode_name("CD"));
    raw.pop();
    raw.push(251);
    raw.extend(firered_data::quest_log::text::encode_name("EF"));
    raw
}

fn glyphs(p: &MailMessage) -> usize {
    p.debug_snapshot()["painted"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| **b != 254)
        .count()
}

#[test]
fn pc_message_native_delays_acceleration_newline_and_page_release() {
    let idle = input(None, false);
    for (option, per) in [(0, 8), (1, 4), (2, 1)] {
        let mut p = MailMessage::new(raw_pages(), 2, option).unwrap();
        for frame in 0..5 * per {
            p.vblank();
            assert!(!p.run(&idle, false).unwrap());
            let expected = if frame < per {
                1
            } else if frame < 3 * per - 1 {
                2
            } else if frame < 4 * per - 1 {
                3
            } else {
                4
            };
            assert_eq!(glyphs(&p), expected, "option={option}, frame={frame}");
            assert_eq!(p.debug_snapshot()["waiting_new_ab"], frame == 5 * per - 1);
        }
        assert!(p.take_sounds().is_empty());
        p.run(&input(Some(GbButton::B), false), false).unwrap();
        assert_eq!(p.take_sounds(), vec![Sound::Se(5)]);
        assert_eq!(
            glyphs(&p),
            4,
            "releasing CLEAR does not print the next page"
        );
        for _ in 1..per {
            p.run(&idle, false).unwrap();
            assert_eq!(glyphs(&p), 4);
        }
        p.run(&idle, false).unwrap();
        assert_eq!(glyphs(&p), 5);
        for _ in 0..per {
            p.run(&idle, false).unwrap();
        }
        assert_eq!(glyphs(&p), 6);
        assert!(p.active(), "the last glyph is not EOS");
        for _ in 0..per {
            p.run(&idle, false).unwrap();
        }
        assert!(!p.active());
    }
    for key in [GbButton::A, GbButton::B] {
        for option in [0, 1] {
            let mut p = MailMessage::new(raw_pages(), 2, option).unwrap();
            p.run(&idle, false).unwrap();
            p.run(&input(Some(key), false), false).unwrap();
            assert_eq!(p.debug_snapshot()["sped_up"], true);
            assert_eq!(glyphs(&p), 1, "fresh A/B clears delay without printing");
            let held = input(Some(key), true);
            for count in 2..=4 {
                p.run(&held, false).unwrap();
                assert_eq!(glyphs(&p), count);
            }
            p.run(&held, false).unwrap();
            p.run(&held, false).unwrap();
            assert_eq!(p.debug_snapshot()["waiting_new_ab"], true);
            p.run(&idle, false).unwrap();
            p.run(&input(Some(key), false), false).unwrap();
            assert_eq!(p.take_sounds(), vec![Sound::Se(5)]);
            p.run(&held, false).unwrap();
            assert_eq!(glyphs(&p), 5, "speed-up survives the paragraph");
        }
    }
    let mut p = MailMessage::new(raw_pages(), 2, 1).unwrap();
    p.run(&input(Some(GbButton::A), false), false).unwrap();
    for _ in 0..3 {
        p.run(&input(Some(GbButton::A), true), false).unwrap();
    }
    assert_eq!(
        p.debug_snapshot()["sped_up"],
        false,
        "A on a glyph callback cannot latch speed-up"
    );
    assert_eq!(glyphs(&p), 1);
}

fn frame(screen: &mut NamingScreen, sfx: &mut SfxBus, key: Option<GbButton>) {
    let processed = crate::game::read_keys(&input(key, false));
    sfx.frame_tick();
    screen.tick(&processed, sfx);
}

fn pc_message_screen(raw: Vec<u8>) -> (NamingScreen, SfxBus) {
    crate::game::init_keys();
    let mon = firered_data::Mon::new(firered_data::Pokedex::shared(), "RATTATA", 2, &["TACKLE"]);
    let mut screen = NamingScreen::new_mon_nickname(&mon);
    let mut sfx = SfxBus::new();
    for _ in 0..100 {
        if screen.input_ready() {
            break;
        }
        frame(&mut screen, &mut sfx, None);
    }
    assert!(screen.input_ready());
    frame(&mut screen, &mut sfx, Some(GbButton::Start));
    frame(&mut screen, &mut sfx, None);
    frame(&mut screen, &mut sfx, Some(GbButton::A));
    assert_eq!(screen.phase, Phase::PressedOk);
    frame(&mut screen, &mut sfx, None);
    screen.show_pc_transfer_message(
        raw,
        2,
        TextFlags {
            can_ab_speed_up: true,
            auto_scroll: false,
        },
    );
    (screen, sfx)
}

#[test]
fn pc_message_eos_waits_for_fresh_a_and_page_release_sounds_once() {
    for held_a in [false, true] {
        let (mut screen, mut sfx) =
            pc_message_screen(firered_data::quest_log::text::encode_name("Z"));
        frame(&mut screen, &mut sfx, held_a.then_some(GbButton::A));
        assert!(screen.pc_message.as_ref().unwrap().active());
        assert_eq!(screen.phase, Phase::PcMessage);
        frame(&mut screen, &mut sfx, Some(GbButton::A)); // EOS
        if held_a {
            assert_eq!(screen.phase, Phase::PcMessage);
            assert!(!screen.pc_message.as_ref().unwrap().active());
            frame(&mut screen, &mut sfx, Some(GbButton::B));
            assert_eq!(screen.phase, Phase::PcMessage);
            frame(&mut screen, &mut sfx, Some(GbButton::A));
        }
        assert_eq!(screen.phase, Phase::FadeOut);
        assert!(!sfx.names_on(sfx.frame()).contains(&"SE_SELECT"));
    }
    let mut raw = firered_data::quest_log::text::encode_name("X");
    raw.pop();
    raw.push(251);
    raw.extend(firered_data::quest_log::text::encode_name("Y"));
    let (mut screen, mut sfx) = pc_message_screen(raw);
    frame(&mut screen, &mut sfx, None); // X
    frame(&mut screen, &mut sfx, None); // CLEAR
    frame(&mut screen, &mut sfx, Some(GbButton::B));
    assert_eq!(
        sfx.names_on(sfx.frame())
            .iter()
            .filter(|name| **name == "SE_SELECT")
            .count(),
        1
    );
    assert_eq!(glyphs(screen.pc_message.as_ref().unwrap()), 1);
    frame(&mut screen, &mut sfx, Some(GbButton::B)); // Y
    assert!(sfx.names_on(sfx.frame()).is_empty());
    assert_eq!(glyphs(screen.pc_message.as_ref().unwrap()), 2);
    frame(&mut screen, &mut sfx, Some(GbButton::B)); // EOS
    assert_eq!(screen.phase, Phase::PcMessage);
}
