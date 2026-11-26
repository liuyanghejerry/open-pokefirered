//! Frozen original-C Bag/Berry/TM actor projection, normal caller only.
//! No artificial global-disable/pause API is added to the production owner.
use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn view(kind: i32, initial: i32) -> BagView<'static> {
    BagView {
        screen: match kind {
            0 => BagScreen::Main,
            1 => BagScreen::BerryPouch,
            _ => BagScreen::TmCase,
        },
        rows: &[],
        cursor: 0,
        items_above: 0,
        max_showed: 1,
        selected_item: if kind == 2 { initial as u16 } else { 13 },
        female: false,
        frame: 0,
        pocket: initial as u8,
        visual_pocket: initial as u8,
        pocket_switch_revealed_rows: None,
        selected_cursor: false,
        message: None,
        message_chars: None,
        win0_v: 0,
        fade_bg: 0,
        fade_obj: 0,
        wobble_remaining: 0,
        scroll_arrows: false,
        switch_arrows: false,
    }
}

fn actor(kind: i32, initial: i32, action: i32, target: i32) -> BagSprites {
    let mut s = BagSprites::new(&view(kind, initial));
    if matches!(action, 1 | 2 | 4) {
        for _ in 0..12 {
            s.animate();
        }
    }
    match kind {
        0 => {
            if action == 1 {
                s.pocket_changed(target as u8);
            }
            if action >= 2 {
                s.wobble.shake();
            }
            if action == 4 {
                for _ in 0..6 {
                    s.animate();
                }
                s.wobble.shake();
            }
        }
        1 => {
            if action >= 1 {
                s.wobble.shake();
            }
            if action == 4 {
                for _ in 0..6 {
                    s.animate();
                }
                s.wobble.shake();
            }
        }
        _ if action == 1 => s.item_changed(target as u16),
        _ => {}
    }
    s
}

fn assert_row(s: &BagSprites, kind: i32, r: &[&str]) {
    let n = |i: usize| r[i].parse::<i32>().unwrap();
    let (x, y, y2, priority, callback) = match kind {
        0 => (
            40,
            68,
            i32::from(s.bag_y2),
            1,
            if s.wobble.wait {
                2
            } else if s.bag_switching {
                1
            } else {
                0
            },
        ),
        1 => (40, 76, 0, 1, if s.wobble.wait { 3 } else { 0 }),
        _ => (
            i32::from(s.disc_x),
            i32::from(s.disc_y),
            i32::from(s.disc_y2),
            2,
            if s.disc_swapping { 4 } else { 0 },
        ),
    };
    assert_eq!(
        (x, y, 0, y2, priority, callback),
        (n(4), n(5), n(6), n(7), n(8), n(9)),
        "C case{} frame{} geometry/callback",
        r[0],
        r[1]
    );
    if n(1) != 0 {
        // Original tileStart is a controlled0. Before Animate, StartSpriteAnim
        // can retain the preceding OAM tile; that non-drawn service snapshot
        // is not represented by the renderer's selected art.
        let tile = match kind {
            0 => i32::from(s.bag_frame) * 64,
            1 => 0,
            _ => {
                if s.disc_item >= 339 {
                    16
                } else {
                    0
                }
            }
        };
        assert_eq!(tile, n(15), "C case{} frame{} actual art tile", r[0], r[1]);
    }
    if kind != 2 {
        let w = &s.wobble;
        let (pa, pb, pc, pd) = w.matrix();
        let actual = [
            w.beginning as i32,
            w.ended as i32,
            i32::from(w.anim),
            i32::from(w.command),
            i32::from(w.delay),
            i32::from(w.rotation),
            pa,
            pb,
            pc,
            pd,
        ];
        let expected = [
            n(17),
            n(18),
            n(20),
            n(21),
            n(22),
            n(25),
            n(26),
            n(27),
            n(28),
            n(29),
        ];
        assert_eq!(
            actual, expected,
            "C case{} frame{} complete represented affine state",
            r[0], r[1]
        );
        assert_eq!(
            (n(16), n(19), n(23), n(24)),
            (1, 0, 256, 256),
            "Normal caller fixed affine/paused/identityscale domain"
        );
    }
}

fn assert_visible_disc_palette(s: &BagSprites, initial: i32, r: &[&str]) -> usize {
    let bank = r[38].parse::<i32>().unwrap();
    if bank < 0 {
        return 0;
    } // Original initial NONE palette never tinted.
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    let v = view(2, initial);
    draw(&mut fb, &v, s, firered_data::ItemDb::shared());
    let palette = if bank == 16 {
        DISC_PAL2
    } else {
        &DISC_PAL1[bank as usize * 32..bank as usize * 32 + 32]
    };
    let tile_base = r[15].parse::<usize>().unwrap() * 32;
    let (cx, cy) = (
        r[4].parse::<i32>().unwrap(),
        r[5].parse::<i32>().unwrap() + r[7].parse::<i32>().unwrap(),
    );
    let mut compared = 0;
    for py in 0..32usize {
        for px in 0..32usize {
            let (x, y) = (cx - 16 + px as i32, cy - 16 + py as i32);
            if !(0..80).contains(&x) || !(24..96).contains(&y) {
                continue;
            }
            let entry = word(TM_CASE_MAP, (y as usize / 8) * 32 + x as usize / 8);
            let (mut tx, mut ty) = (x as usize % 8, y as usize % 8);
            if entry & 1024 != 0 {
                tx = 7 - tx;
            }
            if entry & 2048 != 0 {
                ty = 7 - ty;
            }
            if tile_pixel(TM_TILES, usize::from(entry & 1023) * 32, 1, tx, ty) != 0 {
                continue;
            }
            let color = tile_pixel(DISC_TILES, tile_base, 4, px, py);
            if color == 0 {
                continue;
            }
            assert_eq!(
                fb.get_pixel(x as u32, y as u32).unwrap().to_array(),
                rgb(word(palette, color as usize), 0).to_array(),
                "C case{} source selected palettebank{} disc texel({px},{py})",
                r[0],
                bank
            );
            compared += 1;
        }
    }
    compared
}

#[test]
fn bag_sprites_match_all_262_original_normal_cases_and_8646_boundaries() {
    let cases = include_str!("../../../../../assets/recreation-storage-items/oracle/fixtures/bag-sprite-cases.csv");
    let rows = include_str!("../../../../../assets/recreation-storage-items/oracle/fixtures/bag-sprites.csv");
    let mut source_rows = rows.lines().skip(1);
    let (
        mut normal_cases,
        mut normal_rows,
        mut excluded_cases,
        mut excluded_rows,
        mut palette_texels,
    ) = (0, 0, 0, 0, 0);
    for c in cases.lines().skip(1) {
        let c: Vec<i32> = c.split(',').map(|s| s.parse().unwrap()).collect();
        let (id, kind, initial, action, target, gate) = (c[0], c[1], c[2], c[3], c[4], c[5]);
        let mut s = actor(kind, initial, action, target);
        if gate == 0 {
            normal_cases += 1;
        } else {
            excluded_cases += 1;
        }
        for frame in 0..=32 {
            let row = source_rows
                .next()
                .expect("All314 source cases retain33 rows");
            let r: Vec<&str> = row.split(',').collect();
            assert_eq!(r.len(), 40);
            assert_eq!(
                (r[0].parse::<i32>().unwrap(), r[1].parse::<i32>().unwrap()),
                (id, frame)
            );
            assert_eq!(
                r[2],
                if frame == 0 {
                    "service_after"
                } else {
                    "animate_after"
                }
            );
            if frame != 0 {
                s.animate();
            }
            if gate == 0 {
                normal_rows += 1;
                assert_row(&s, kind, &r);
                if kind == 2 && frame == 32 {
                    palette_texels += assert_visible_disc_palette(&s, initial, &r);
                }
            } else {
                excluded_rows += 1;
            }
        }
    }
    assert!(source_rows.next().is_none());
    assert_eq!(
        (normal_cases, normal_rows, excluded_cases, excluded_rows),
        (262, 8646, 52, 1716)
    );
    assert!(
        palette_texels > 1000,
        "Original actual loaded typepalettes must be visibly tested"
    );
}
