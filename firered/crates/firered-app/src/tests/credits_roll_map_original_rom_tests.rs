// Include as a child test module of credits_roll_map.rs, so calibration also
// checks its private source-state counters without adding production APIs.
// Oracle: raw-bg-002/receipt.json, native BPRE0 VRAM + GPU shadow values.
// VIDEO +64 sampling can interrupt an ARM callback: displayed shadow pan is
// the comparison input. Tile animations are identified directly from VRAM;
// All 499200 pixels are compared; animation target cells and actual VRAM frame
// matches are reported independently, without tuning a clock to the image.
use super::*;
use dotzuki_engine::render_config::RenderConfig;
use std::path::PathBuf;

#[test]
fn credits_roll_thirteen_native_rom_full_raw_background_animation_palette_and_banks() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-credits-roll/oracle/raw-bg-002");
    let receipt: serde_json::Value = serde_json::from_slice(
        &std::fs::read(base.join("receipt.json")).expect("native original ROM reference"),
    )
    .unwrap();
    assert_eq!(receipt["maps"], 13);
    let mut failures = Vec::new();
    for record in receipt["records"].as_array().unwrap() {
        let which = record["map"].as_u64().unwrap() as usize;
        let capture = record["capture_frame"].as_u64().unwrap();
        let label = format!("map-{which:02}-plus64-f{capture:05}");
        let rgb = std::fs::read(base.join(format!("{label}.rgb555le"))).unwrap();
        let native_banks = std::fs::read(base.join(format!("{label}.palette-bank.u8"))).unwrap();
        let animated = std::fs::read(base.join(format!("{label}.animated-mask.u8"))).unwrap();
        let initial = GameMap::load("IndigoPlateau_Exterior").unwrap();
        let mut scene = CreditsMapScene::new(initial, 0, 0);
        let mut outer = 0;
        for calls in 0..32 {
            if scene.load_step(which as u8, &mut outer).done {
                break;
            }
            assert!(calls < 31, "original outer loader completes");
        }
        let shadow_x = record["camera"]["bg1_x"].as_i64().unwrap() as i32;
        let shadow_y = record["camera"]["bg1_y"].as_i64().unwrap() as i32;
        let signed_mod = |n: i32| (n + 128).rem_euclid(256) - 128;
        let dx = signed_mod(shadow_x);
        let dy = signed_mod(shadow_y - 40);
        let pan = if MAPS[which].dx != 0 {
            dx.abs()
        } else {
            dy.abs()
        };
        assert_eq!((dx, dy), (MAPS[which].dx * pan, MAPS[which].dy * pan));
        // Native first CameraCB consumes LOADMAP's duration1 without moving;
        // every later active field callback advances exactly one pixel.
        for _ in 0..=pan {
            scene.tick(true);
        }
        assert_eq!(scene.pan_pixels, pan as u16);
        // Independently compare all original animated tile bytes, including
        // targets outside the visible viewport. Each original native VRAM
        // range has one unique source frame match recorded by the decoder.
        let vram_path = record["inputs"]["vram"]["path"].as_str().unwrap();
        let relative = vram_path.strip_prefix("assets/").or_else(|| vram_path.split_once("/assets/").map(|(_, path)| path))
            .expect("frozen VRAM input is under assets");
        let native_vram = std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets").join(relative),
        ).unwrap();
        let mut animation_errors = 0;
        let mut animation_first = None;
        let mut animated_tile_count = 0;
        for animation in record["native_animated_tiles"].as_array().unwrap() {
            assert_eq!(
                animation["matching_original_frame_indices"]
                    .as_array()
                    .unwrap()
                    .len(),
                1,
                "native VRAM identifies one original frame"
            );
            let start = animation["tile_offset"].as_u64().unwrap() as usize;
            let count = animation["tiles"].as_u64().unwrap() as usize;
            for tile_index in start..start + count {
                animated_tile_count += 1;
                let actual = scene
                    .map
                    .tile(tile_index as u16)
                    .expect("original animation target tile");
                for pixel in 0..64 {
                    let packed = native_vram[tile_index * 32 + pixel / 2];
                    let expected = (packed >> ((pixel & 1) * 4)) & 15;
                    if actual[pixel] != expected {
                        animation_errors += 1;
                        if animation_first.is_none() {
                            animation_first = Some((tile_index, pixel, actual[pixel], expected));
                        }
                    }
                }
            }
        }
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        let mut banks = vec![0; 240 * 160];
        scene.draw_raw_with_banks(&mut fb, &mut banks);
        let mut pixels = 0;
        let (mut color_errors, mut bank_errors) = (0, 0);
        let mut first = None;
        for i in 0..240 * 160 {
            pixels += 1;
            let q = &fb.data[i * 4..i * 4 + 4];
            let actual =
                u16::from(q[0] >> 3) | (u16::from(q[1] >> 3) << 5) | (u16::from(q[2] >> 3) << 10);
            let expected = u16::from_le_bytes([rgb[i * 2], rgb[i * 2 + 1]]);
            color_errors += usize::from(actual != expected);
            bank_errors += usize::from(banks[i] != native_banks[i]);
            if first.is_none() && (actual != expected || banks[i] != native_banks[i]) {
                first = Some((
                    i % 240,
                    i / 240,
                    actual,
                    expected,
                    banks[i],
                    native_banks[i],
                ));
            }
        }
        assert_eq!(pixels, 240 * 160, "complete original raw BG frame");
        eprintln!("original map {which} {} pan={pan} compared={pixels} animated={} tiles={animated_tile_count} animation_errors={animation_errors} animation_first={animation_first:?} color_errors={color_errors} bank_errors={bank_errors} first={first:?}",
            MAPS[which].name, animated.iter().filter(|&&p| p != 0).count());
        if color_errors != 0 || bank_errors != 0 || animation_errors != 0 {
            failures.push((
                which,
                MAPS[which].name,
                animation_errors,
                animation_first,
                color_errors,
                bank_errors,
                first,
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "original raw BG full-frame and native animation tile differences: {failures:?}"
    );
}
