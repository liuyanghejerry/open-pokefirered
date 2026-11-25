//! New RELEASE graphics conformance; original fixtures are never generated here.
use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn frame(color: Rgba) -> FrameBuffer {
    FrameBuffer::new(RenderConfig::new(240, 160), color)
}

#[test]
fn release_yes_no_all_ten_user_frames_and_both_choices_match_source_rasters() {
    let expected = include_bytes!("../../../../../assets/recreation-storage-release/effects/graphics/references/yes-no-20.rgba");
    assert_eq!(expected.len(), 20 * 56 * 48 * 4);
    for style in 0..10u8 {
        for choice in 0..2u8 {
            let mut fb = frame(Rgba::new(0, 0, 0, 0));
            crate::storage_action_menu::draw_storage_yes_no(&mut fb, choice, style);
            let case = usize::from(style) * 2 + usize::from(choice);
            for y in 0..160usize {
                for x in 0..240usize {
                    let got = &fb.data[(y * 240 + x) * 4..(y * 240 + x + 1) * 4];
                    if (184..240).contains(&x) && (80..128).contains(&y) {
                        let offset = (case * 56 * 48 + (y - 80) * 56 + x - 184) * 4;
                        assert_eq!(got, &expected[offset..offset + 4],
                            "user frame{style} choice{choice} pixel({x},{y})");
                    } else {
                        assert_eq!(got, &[0, 0, 0, 0], "window changed outside its original border");
                    }
                }
            }
        }
    }
}

#[test]
fn release_affine_all_original_matrices_match_preserved_mgba_sampling_pixels() {
    let csv = include_str!("../../../../../assets/recreation-storage-release/effects/graphics/affine-reference-001/pixels.csv");
    let pixels = include_bytes!("../../../../../assets/recreation-storage-release/effects/graphics/affine-reference-001/pixels.rgba");
    let probe = include_bytes!("../../../../../assets/recreation-storage-release/effects/graphics/references/sampling-probe.rgba");
    let original_icon = include_bytes!("../../../../../assets/recreation-storage-release/effects/graphics/references/charmander-icon.rgba");
    let mut count = 0;
    for line in csv.lines().skip(1) {
        let row: Vec<&str> = line.split(',').collect();
        assert_eq!(row.len(), 7);
        let case: usize = row[0].parse().unwrap();
        let art = match row[1] { "0" => &probe[..], "1" => &original_icon[..], other => panic!("unknown art{other}") };
        let pa: i16 = row[2].parse().unwrap();
        let pd: i16 = row[3].parse().unwrap();
        let cx: i32 = row[4].parse().unwrap();
        let cy: i32 = row[5].parse().unwrap();
        let mut fb = frame(Rgba::rgb(13, 29, 47));
        draw_affine_icon(&mut fb, art, (cx, cy), pa, pd);
        for dy in -16..16i32 {
            for dx in -16..16i32 {
                let offset = (case * 1024 + (dy + 16) as usize * 32 + (dx + 16) as usize) * 4;
                let got = fb.get_pixel((cx + dx) as u32, (cy + dy) as u32)
                    .map(|p| p.to_array()).unwrap_or([0, 0, 0, 0]);
                assert_eq!(&got, &pixels[offset..offset + 4],
                    "mGBA case{case} matrix({pa},{pd}) center({cx},{cy}) pixel({dx},{dy})");
            }
        }
        let fnv = fb.data.iter().fold(14695981039346656037u64,
            |h, b| (h ^ u64::from(*b)).wrapping_mul(1099511628211));
        assert_eq!(format!("{fnv:016x}"), row[6], "full frame mGBA case{case}");
        count += 1;
    }
    assert_eq!(count, 1708);
    assert_eq!(pixels.len(), count * 4096);
}

#[test]
fn release_identity_uses_existing_original_32px_icon() {
    let original = include_bytes!("../../../../../assets/recreation-storage-release/effects/graphics/references/charmander-icon.rgba");
    let current = firered_data::icons::IconDb::shared().icon_for("CHARMANDER", 0).unwrap();
    assert_eq!(current.len(), original.len());
    for (texel, (got, expected)) in current.chunks_exact(4).zip(original.chunks_exact(4)).enumerate() {
        // Original OBJ palette index0 is transparent. The existing icon asset
        // retains palette0 RGB, while the independent raster zeroes those
        // hidden channels. Verify every alpha byte and every visibleRGBA byte.
        assert_eq!(got[3], expected[3], "original icon alpha texel{texel}");
        if expected[3] != 0 {
            assert_eq!(got, expected, "original icon opaqueRGBA texel{texel}");
        }
    }
    let mut affine = frame(Rgba::rgb(13, 29, 47));
    let mut normal = affine.clone();
    draw_affine_icon(&mut affine, current, (152, 80), 256, 256);
    crate::mon_markings::blit(&mut normal, current, 32, 32, 136, 64);
    assert_eq!(affine.data, normal.data);
}
