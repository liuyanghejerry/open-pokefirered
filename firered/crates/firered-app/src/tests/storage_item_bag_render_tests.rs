//! PCBOX-only additive original-screen graphics checks.
use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn view(screen: BagScreen, female: bool) -> BagView<'static> {
    BagView {
        screen,
        rows: &[],
        cursor: 0,
        items_above: 0,
        max_showed: 1,
        selected_item: 375,
        female,
        frame: 0,
        pocket: 0,
        visual_pocket: 0,
        pocket_switch_revealed_rows: None,
        selected_cursor: false,
        message: None,
        message_chars: None,
        win0_v: 0,
        fade_bg: 0,
        fade_obj: 0,
        wobble_remaining: 0,
        scroll_arrows: true,
        switch_arrows: screen == BagScreen::Main,
    }
}

fn frame() -> FrameBuffer {
    FrameBuffer::new(RenderConfig::new(240, 160), Rgba::rgb(13, 29, 47))
}

#[test]
fn tm_discs_use_original_sorted_number_geometry_and_deferred_swap() {
    // View construction and complete original-C fixtures are added after the
    // controller's renderer contract/source fixture freeze.
    let expected = [
        (289, 40, 47),
        (338, 28, 53),
        (339, 41, 46),
        (346, 40, 46),
        (0, 27, 54),
    ];
    for (item, x, y) in expected {
        let mut s = BagSprites {
            screen: BagScreen::TmCase,
            pocket: 0,
            item,
            item_visible: true,
            bag_y2: 0,
            bag_frame: 0,
            bag_age: 0,
            bag_switching: false,
            wobble: Wobble::new(),
            disc_item: item,
            disc_pending: 0,
            disc_x: 0,
            disc_y: 0,
            disc_y2: 0,
            disc_state: 0,
            disc_swapping: false,
            arrow_age: 0,
            arrows_present: true,
        };
        s.set_disc_position(item);
        assert_eq!((s.disc_x, s.disc_y), (x, y));
    }
}

#[test]
fn bag_sprite_wobble_keeps_source_callback_before_affine_order() {
    let mut w = Wobble::new();
    w.animate();
    w.animate();
    assert!(w.ended);
    w.shake();
    let mut angles = Vec::new();
    for _ in 0..15 {
        w.animate();
        angles.push((w.rotation as i16) >> 8);
    }
    assert_eq!(angles, [-2, -4, -2, 0, 2, 4, 2, 0, -2, -4, -2, 0, 0, 0, 0]);
    assert!(w.ended);
    assert!(!w.wait);
}

#[test]
fn original_indexed_backgrounds_and_tm_foreground_match_source_pngs() {
    let cases: [(BagScreen, bool, &[u8]); 6] = [
        (
            BagScreen::Main,
            false,
            include_bytes!("../../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/bag-male.rgba"),
        ),
        (
            BagScreen::Main,
            true,
            include_bytes!("../../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/bag-female.rgba"),
        ),
        (
            BagScreen::TmCase,
            false,
            include_bytes!("../../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/tm-male.rgba"),
        ),
        (
            BagScreen::TmCase,
            true,
            include_bytes!("../../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/tm-female.rgba"),
        ),
        (
            BagScreen::BerryPouch,
            false,
            include_bytes!("../../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/berry-male.rgba"),
        ),
        (
            BagScreen::BerryPouch,
            true,
            include_bytes!("../../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/berry-female.rgba"),
        ),
    ];
    for (screen, female, expected) in cases {
        let v = view(screen, female);
        let mut fb = frame();
        match screen {
            BagScreen::Main => draw_bg(&mut fb, &v, BAG_TILES, BAG_MAP, false),
            BagScreen::TmCase => {
                draw_bg(&mut fb, &v, TM_TILES, TM_BACK_MAP, false);
                draw_bg(&mut fb, &v, TM_TILES, TM_CASE_MAP, true);
            }
            BagScreen::BerryPouch => draw_bg(&mut fb, &v, POUCH_TILES, POUCH_MAP, false),
        }
        for y in 0..160u32 {
            for x in 0..240u32 {
                let at = (y as usize * 240 + x as usize) * 4;
                assert_eq!(
                    fb.get_pixel(x, y).unwrap().to_array().as_slice(),
                    &expected[at..at + 4],
                    "{screen:?} female={female} at({x},{y})"
                );
            }
        }
    }
}

#[test]
fn initial_hidden_cancel_disc_has_no_visible_palette_dependency() {
    for female in [false, true] {
        let v = view(BagScreen::TmCase, female);
        let s = BagSprites::new(&v);
        let mut baseline = frame();
        draw_bg(&mut baseline, &v, TM_TILES, TM_BACK_MAP, false);
        draw_bg(&mut baseline, &v, TM_TILES, TM_CASE_MAP, true);
        let mut with_disc = frame();
        draw_bg(&mut with_disc, &v, TM_TILES, TM_BACK_MAP, false);
        draw_obj(
            &mut with_disc,
            DISC_TILES,
            DISC_PAL1,
            32,
            0,
            (i32::from(s.disc_x), i32::from(s.disc_y + s.disc_y2)),
            (256, 0, 0, 256),
            0,
        );
        draw_bg(&mut with_disc, &v, TM_TILES, TM_CASE_MAP, true);
        assert_eq!(
            with_disc.data, baseline.data,
            "initial CANCEL disc is completely behind original case BG1"
        );
    }
}

#[test]
fn wobble_coefficients_match_independent_mgba_bios_service_at_all_visited_angles() {
    let csv = include_str!("../../../../../assets/recreation-storage-items/effects/baggraphics/matrix-service-001/matrices.csv");
    for row in csv.lines().skip(1) {
        let n: Vec<i32> = row.split(',').map(|s| s.parse().unwrap()).collect();
        let mut w = Wobble::new();
        w.rotation = (n[0] as u16) << 8;
        assert_eq!(w.matrix(), (n[1], n[2], n[3], n[4]), "rotation {}", n[0]);
    }
}

#[test]
fn source_arrows_are_created_initially_then_removed_during_pocket_switch() {
    let mut s = BagSprites::new(&view(BagScreen::Main, false));
    assert!(s.arrows_present);
    assert_eq!(s.arrow_age, 0);
    s.animate();
    assert_eq!(s.arrow_age, 1);
    s.pocket_changed(2);
    assert!(!s.arrows_present);
    s.animate();
    assert_eq!(s.arrow_age, 1);
    s.scroll_arrows_created();
    assert_eq!(s.arrow_age, 0);
    s.scroll_arrows_removed();
    assert!(!s.arrows_present);
}

#[test]
fn source_black_fade_operates_on_rgb5_before_expansion() {
    for value in 0..=0x7fffu16 {
        for fade in 0..=16u8 {
            let expected = [0u16, 5, 10].map(|shift| {
                let c = ((value >> shift) & 31u16) as i32;
                ((c + ((-c * i32::from(fade)) >> 4)) * 255 / 31) as u8
            });
            // Original BlendPalette adds the signed, shifted delta.
            assert_eq!(
                rgb(value, fade).to_array(),
                [expected[0], expected[1], expected[2], 255],
                "palette {value:04x} coeff {fade}"
            );
        }
    }
}
