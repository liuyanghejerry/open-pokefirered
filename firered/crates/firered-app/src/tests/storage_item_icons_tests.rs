//! MOVE ITEMS' new isolated graphics/service checks.
use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn frame() -> FrameBuffer {
    FrameBuffer::new(RenderConfig::new(240, 160), Rgba::rgb(13, 29, 47))
}

#[test]
fn item_service_uses_active_hand_ownership_not_stale_moving_item() {
    let mut icons = ItemIcons::new(true);
    icons.try_load_at(IN_BOX, 0, 13, true);
    icons.from_mon_to_moving(IN_BOX, 0, 13);
    assert!(icons.is_active_item_moving());
    icons.give_moving_to_mon(IN_BOX, 1);
    for _ in 0..12 {
        icons.animate(CursorPose::default(), false);
    }
    assert!(!icons.is_active_item_moving());
    assert_eq!(icons.moving_item(), 13);
    assert_eq!((icons.icons()[0].area, icons.icons()[0].slot), (IN_BOX, 1));
}

#[test]
fn item_appear_busy_is_original_beginning_or_callback_predicate() {
    let mut icons = ItemIcons::new(true);
    icons.try_load_at(IN_BOX, 29, 13, true);
    assert!(icons.animation_active());
    icons.animate(CursorPose::default(), false);
    assert!(!icons.animation_active());
    assert!(!icons.icons()[0].affine.ended);
    assert_eq!((icons.icons()[0].x, icons.icons()[0].y), (232, 152));
    assert_eq!(icons.icons()[0].affine.scale_x, 88);
    icons.try_hide_at(IN_BOX, 29);
    for _ in 0..10 {
        icons.animate(CursorPose::default(), false);
    }
    assert!(
        icons.icons()[0].active,
        "callback observes END only next pass"
    );
    icons.animate(CursorPose::default(), false);
    assert!(!icons.icons()[0].active);
}

#[test]
fn item_full_three_slot_sentinel_preserves_existing_sprites() {
    let mut icons = ItemIcons::new(true);
    for slot in 0..3 {
        icons.try_load_at(IN_BOX, slot, 13, true);
    }
    let before = *icons.icons();
    icons.try_load_at(IN_PARTY, 0, 21, true);
    assert_eq!(*icons.icons(), before);
    icons.from_mon_to_moving(IN_BOX, 9, 21);
    assert_eq!(*icons.icons(), before);
    assert_eq!(
        icons.moving_item(),
        21,
        "source updates moving ID despite missing sprite"
    );
}

#[test]
fn item_info_has_twenty_five_tile_callbacks_and_clears_final_edge() {
    let mut slide = ItemInfoSlide::new();
    assert_eq!(slide.init_ops().len(), 3);
    for frame in 1..=25 {
        let (busy, ops) = slide.slide_in_with_ops(0);
        assert_eq!(slide.offset(), 25 - frame);
        assert_eq!(busy, frame != 25);
        assert_eq!(
            ops.iter().filter(|o| o.increment == 25).count(),
            frame as usize
        );
    }
    for frame in 1..=25 {
        let (busy, ops) = slide.slide_out_with_ops(0);
        assert_eq!(slide.offset(), frame);
        assert_eq!(busy, frame != 25);
        assert_eq!(ops.last(), Some(&info_clear(25 - frame)));
        if frame == 1 {
            assert_eq!(ops.first(), Some(&info_clear(25)));
        }
    }
    let mut fb = frame();
    let before = fb.data.clone();
    slide.draw(&mut fb, 13);
    assert_eq!(fb.data, before, "final cleared BG0 edge must stay clear");
}

#[test]
fn shared_item_picture_keeps_each_original_palette_and_padding() {
    assert_eq!(data::ICON_INDEX[13].0, data::ICON_INDEX[21].0);
    assert_eq!(data::ICON_INDEX[13].0, data::ICON_INDEX[22].0);
    assert_ne!(data::ICON_INDEX[13].1, data::ICON_INDEX[21].1);
    assert_ne!(data::ICON_INDEX[13].1, data::ICON_INDEX[22].1);
    for item in 0..=375 {
        for y in 0..32 {
            for x in 0..32 {
                if x >= 24 || y >= 24 {
                    assert_eq!(icon_pixel(item, x, y), None);
                }
            }
        }
    }
    assert_eq!(item_description(375), item_description(0));
    assert_eq!(icon_pixel(65535, 8, 8), icon_pixel(0, 8, 8));
}

#[test]
fn all_original_item_picture_palette_pairs_match_independent_source_pngs() {
    let expected = include_bytes!("../../../../../assets/recreation-storage-items/effects/graphics/pixel-reference-001/icons.rgba");
    assert_eq!(expected.len(), 376 * 4096);
    for item in 0..=375u16 {
        for y in 0..32i32 {
            for x in 0..32i32 {
                let offset = usize::from(item) * 4096 + (y as usize * 32 + x as usize) * 4;
                let got = icon_pixel(item, x, y)
                    .map(|p| p.to_array())
                    .unwrap_or([0; 4]);
                assert_eq!(
                    &got,
                    &expected[offset..offset + 4],
                    "source icon{item} at({x},{y})"
                );
            }
        }
    }
}

#[test]
fn all_original_item_descriptions_match_rom_text_and_original_font_png() {
    // Pointer-selected original gItems strings, independently encoded from C
    // source and rastered with the original indexed font PNG. The old fixture
    // selected unused gItemDescription_TM* strings instead of gItems targets.
    let expected = include_bytes!("../../../../../assets/recreation-storage-items/effects/graphics/pixel-reference-pointer-001/descriptions.indexed");
    let encoded = include_bytes!("../../../../../assets/recreation-storage-items/effects/graphics/pixel-reference-pointer-001/descriptions.encoded.bin");
    let spans = include_bytes!("../../../../../assets/recreation-storage-items/effects/graphics/pixel-reference-pointer-001/descriptions.index.bin");
    assert_eq!(expected.len(), 375 * 200 * 64);
    assert_eq!(spans.len(), 375 * 8);
    let colors = [
        [0, 0, 0, 0],
        [255, 255, 255, 255],
        [98, 98, 98, 255],
        [213, 213, 205, 255],
    ];
    for item in 0..375u16 {
        let span = usize::from(item) * 8;
        let start = u32::from_le_bytes(spans[span..span + 4].try_into().unwrap()) as usize;
        let len = u32::from_le_bytes(spans[span + 4..span + 8].try_into().unwrap()) as usize;
        assert_eq!(item_description(item), &encoded[start..start + len],
            "original gItems description pointer target {item}");
        let mut fb = frame();
        draw_item_info(&mut fb, item, 0);
        for y in 0..64usize {
            for x in 0..200usize {
                let shade = expected[usize::from(item) * 12800 + y * 200 + x] as usize;
                let got = fb.get_pixel(x as u32, (96 + y) as u32).unwrap().to_array();
                assert_eq!(
                    got, colors[shade],
                    "source description{item} pixel({x},{y})"
                );
            }
        }
    }
}

#[test]
fn item_description_slide_samples_original_rightmost_columns_first() {
    let expected = include_bytes!("../../../../../assets/recreation-storage-items/effects/graphics/pixel-reference-pointer-001/descriptions.indexed");
    let colors = [
        [0, 0, 0, 0],
        [255, 255, 255, 255],
        [98, 98, 98, 255],
        [213, 213, 205, 255],
    ];
    for item in [13u16, 21, 22, 121, 289, 290] {
        for offset in 0..=25u8 {
            let mut fb = frame();
            draw_item_info(&mut fb, item, offset);
            for y in 0..64usize {
                for x in 0..usize::from(25 - offset) * 8 {
                    let source_x = usize::from(offset) * 8 + x;
                    let shade = expected[usize::from(item) * 12800 + y * 200 + source_x] as usize;
                    assert_eq!(
                        fb.get_pixel(x as u32, (96 + y) as u32).unwrap().to_array(),
                        colors[shade],
                        "source tile-column slide item{item} offset{offset} pixel({x},{y})"
                    );
                }
            }
        }
    }
}

#[test]
fn item_affine_all_source_art_and_matrix_values_match_preserved_mgba_sampling() {
    let csv = include_str!("../../../../../assets/recreation-storage-items/effects/graphics/affine-pixel-001/pixels.csv");
    let mut count = 0;
    for line in csv.lines().skip(1) {
        let row: Vec<&str> = line.split(',').collect();
        assert_eq!(row.len(), 4);
        let item = row[1].parse::<u16>().unwrap();
        let pa = row[2].parse::<i16>().unwrap();
        let mut icon = ItemIcon::new();
        icon.item_id = item;
        icon.invisible = false;
        icon.affine.pa = pa;
        icon.affine.pd = pa;
        let mut hash = 14695981039346656037u64;
        for dy in -16..16 {
            for dx in -16..16 {
                let pixel = icon
                    .sample(dx, dy)
                    .map(|p| p.to_array())
                    .unwrap_or([13, 29, 47, 255]);
                for byte in pixel {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
                }
            }
        }
        assert_eq!(format!("{hash:016x}"), row[3], "mGBA item{item} matrix{pa}");
        count += 1;
    }
    assert_eq!(count, 16168);
}

#[test]
fn move_items_bg3_keeps_source_indices_palette_and_scroll_wrapping() {
    let expected = include_bytes!("../../../../../assets/recreation-storage-items/effects/graphics/pixel-reference-001/move-items-bg3.rgba");
    assert_eq!(expected.len(), 32 * 32 * 4);
    for y in -64..64i32 {
        for x in -64..64i32 {
            let offset = (y.rem_euclid(32) as usize * 32 + x.rem_euclid(32) as usize) * 4;
            assert_eq!(
                &move_items_bg3_pixel(x, y).to_array(),
                &expected[offset..offset + 4],
                "original indexed BG3 at({x},{y})"
            );
            assert!(matches!(move_items_bg3_index(x, y), 8..=10));
        }
    }
}

fn original_icon_case(op: u8, area: u8, pos: u8, item: u16, present: bool) -> ItemIcons {
    let mut icons = ItemIcons::new(true);
    let cursor = CursorPose {
        x: 100,
        y: 60,
        y2: -3,
        priority: 1,
    };
    if matches!(op, 1 | 2 | 4 | 6 | 8) {
        icons.try_load_at(area, pos, item, present);
    }
    if matches!(op, 4 | 5 | 8) {
        icons.init_in_cursor(14);
    }
    if op == 7 {
        icons.init_in_cursor(item);
    }
    if matches!(op, 1 | 2 | 4 | 5 | 6 | 7 | 8) {
        for _ in 0..20 {
            icons.animate(cursor, false);
        }
    }
    match op {
        0 => icons.try_load_at(area, pos, item, present),
        1 => icons.try_hide_at(area, pos),
        2 => icons.from_mon_to_moving(area, pos, item),
        3 => icons.init_in_cursor(item),
        4 => icons.switch_mons_with_moving(area, pos, item),
        5 => icons.give_moving_to_mon(area, pos),
        6 => icons.take_mons(area, pos),
        7 => icons.move_from_cursor_to_bag(),
        8 => icons.move_with_party_menu(),
        9 => {
            icons.icons[0].set_active(true);
            icons.icons[0].affine.start(item as u8);
        }
        10 => {
            for slot in 0..3 {
                icons.try_load_at(IN_BOX, slot, 13, true);
            }
            icons.try_load_at(area, pos, 14, true);
        }
        _ => panic!("unknown original operation{op}"),
    }
    icons
}

#[test]
fn all_three_item_sprites_match_complete_unchanged_original_c_services_and_interpreter() {
    let cases = include_str!("../../../../../assets/recreation-storage-items/oracle/fixtures/icon-cases.csv");
    let rows = include_str!("../../../../../assets/recreation-storage-items/oracle/fixtures/icons.csv");
    let header: Vec<&str> = rows.lines().next().unwrap().split(',').collect();
    assert_eq!(header.len(), 38);
    let mut observations = rows.lines().skip(1);
    let mut count = 0;
    for line in cases.lines().skip(1) {
        let c: Vec<u16> = line.split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(c.len(), 8);
        let mut icons = original_icon_case(c[1] as u8, c[2] as u8, c[3] as u8, c[4], c[5] != 0);
        for frame in 0..=24u16 {
            if frame != 0 {
                for icon in &mut icons.icons {
                    icon.affine.paused = c[7] == 2 && frame <= 3;
                }
                let cursor = CursorPose {
                    x: 100 + (frame % 5) as i16,
                    y: 60 + (frame % 3) as i16,
                    y2: -3 + (frame % 2) as i16,
                    priority: 1,
                };
                icons.animate(cursor, c[7] == 1 && frame <= 3);
            }
            for slot in 0..3usize {
                let row: Vec<&str> = observations.next().unwrap().split(',').collect();
                assert_eq!(row.len(), 38);
                assert_eq!(row[0].parse::<u16>().unwrap(), c[0]);
                assert_eq!(row[1].parse::<u16>().unwrap(), frame);
                assert_eq!(
                    row[2],
                    if frame == 0 {
                        "service_after"
                    } else {
                        "animate_after"
                    }
                );
                assert_eq!(row[3].parse::<usize>().unwrap(), slot);
                let i = icons.icons[slot];
                let a = i.affine;
                let callback = match i.callback {
                    Callback::Dummy => 0,
                    Callback::WaitAnim => 1,
                    Callback::ToHand => 2,
                    Callback::SetPosToCursor => 3,
                    Callback::ToMon => 4,
                    Callback::SwapToHand => 5,
                    Callback::SwapToMon => 6,
                    Callback::HideParty => 7,
                };
                let got = [
                    i.active as i64,
                    i.area as i64,
                    i.slot as i64,
                    i.invisible as i64,
                    i.x as i64,
                    i.y as i64,
                    i.x2 as i64,
                    i.y2 as i64,
                    i.priority as i64,
                    callback,
                    a.beginning as i64,
                    a.ended as i64,
                    a.paused as i64,
                    a.anim as i64,
                    a.command as i64,
                    a.delay as i64,
                    a.scale_x as i64,
                    a.scale_y as i64,
                    a.pa as i64,
                    a.pd as i64,
                    i.data[0] as i64,
                    i.data[1] as i64,
                    i.data[2] as i64,
                    i.data[3] as i64,
                    i.data[4] as i64,
                    i.data[5] as i64,
                    i.data[6] as i64,
                    i.data[7] as u16 as i64,
                ];
                for (column, value) in (4..32).zip(got) {
                    assert_eq!(
                        value,
                        row[column].parse::<i64>().unwrap(),
                        "original C case{} frame{frame} slot{slot} field{}",
                        c[0],
                        header[column]
                    );
                }
                assert_eq!(
                    icons.moving_item(),
                    row[32].parse::<u16>().unwrap(),
                    "original stale movingID"
                );
                assert_eq!(
                    icons.animation_active(),
                    row[34] == "1",
                    "original busy case{} frame{frame}",
                    c[0]
                );
                assert_eq!(
                    icons.is_active_item_moving(),
                    row[35] == "1",
                    "original area2 ownership case{} frame{frame}",
                    c[0]
                );
                // Column33 is the controlled original global matrix allocator;
                // columns36/37 are explicitly synthetic tile/palette services.
                // Independent original-ROM pixels qualify production art.
                assert_eq!(row[33], "7", "oracle domain reserves exactly3matrices");
                count += 1;
            }
        }
    }
    assert!(observations.next().is_none());
    assert_eq!(count, 80025);
}

fn apply_bg_ops(map: &mut [u16; 1024], ops: &[BgOp]) {
    for op in ops {
        let mut tile = op.tile;
        for y in op.y..op.y + op.height {
            for x in op.x..op.x + op.width {
                let at = usize::from(y) * 32 + usize::from(x);
                map[at] = if op.palette < 16 {
                    (tile & 0xfff) + u16::from(op.palette) * 4096
                } else if op.palette == 16 {
                    (map[at] & 0xfc00) | (tile & 0x3ff)
                } else {
                    tile
                };
                tile = (tile & 0xfc00) + (tile.wrapping_add(op.increment) & 0x3ff);
            }
        }
    }
}

#[test]
fn item_info_all_original_bg_tilemaps_and_callback_boundaries_match_complete_c_services() {
    let rows = include_str!("../../../../../assets/recreation-storage-items/oracle/fixtures/info-slides.csv");
    let expected = include_bytes!("../../../../../assets/recreation-storage-items/oracle/fixtures/info-tilemaps.bin");
    let mut map = [0u16; 1024];
    let mut current_case = usize::MAX;
    let mut slide = ItemInfoSlide::new();
    let mut count = 0;
    for line in rows.lines().skip(1) {
        let row: Vec<&str> = line.split(',').collect();
        assert_eq!(row.len(), 12);
        let case = row[0].parse::<usize>().unwrap();
        let seed = row[1].parse::<u8>().unwrap();
        let base = row[2].parse::<u16>().unwrap();
        if case != current_case {
            current_case = case;
            slide = ItemInfoSlide::new();
            for (i, tile) in map.iter_mut().enumerate() {
                *tile = match seed {
                    0 => 0,
                    1 => 0xabcd,
                    2 => (i as u16).wrapping_mul(17).wrapping_add(0x710),
                    _ => panic!("seed{seed}"),
                };
            }
        }
        let before = slide.offset();
        let (busy, ops) = match row[3] {
            "0" => (-1, slide.init_ops()),
            "1" => {
                let (busy, ops) = slide.slide_in_with_ops(base);
                (busy as i8, ops)
            }
            "2" => {
                let (busy, ops) = slide.slide_out_with_ops(base);
                (busy as i8, ops)
            }
            other => panic!("source direction{other}"),
        };
        if row[3] != "0" {
            assert_eq!(before, row[5].parse::<u8>().unwrap());
        }
        assert_eq!(slide.offset(), row[6].parse::<u8>().unwrap());
        assert_eq!(busy, row[7].parse::<i8>().unwrap());
        apply_bg_ops(&mut map, &ops);
        let offset = row[10].parse::<usize>().unwrap();
        let mut hash = 14695981039346656037u64;
        for (i, tile) in map.iter().enumerate() {
            assert_eq!(
                *tile,
                u16::from_le_bytes([expected[offset + i * 2], expected[offset + i * 2 + 1]]),
                "original INFO case{case} {} callback{} tile{i}",
                row[3],
                row[4]
            );
            for byte in tile.to_le_bytes() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
            }
        }
        assert_eq!(hash, row[11].parse::<u64>().unwrap());
        count += 1;
    }
    assert_eq!(count, 495);
    assert_eq!(expected.len(), 495 * 2048);
}
