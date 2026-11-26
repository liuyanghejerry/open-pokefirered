use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn csv(name: &str) -> impl Iterator<Item = Vec<u16>> {
    use std::io::{BufRead, BufReader};
    let file = std::fs::File::open(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-items/oracle/fixtures")
            .join(name),
    )
    .unwrap();
    BufReader::new(file).lines().skip(1).map(|line| {
        line.unwrap()
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect()
    })
}
fn color(word: u16) -> Rgba {
    Rgba::rgb(
        widen((word & 31) as u8),
        widen(((word >> 5) & 31) as u8),
        widen(((word >> 10) & 31) as u8),
    )
}
fn word(c: Rgba) -> u16 {
    u16::from(c.r >> 3) | (u16::from(c.g >> 3) << 5) | (u16::from(c.b >> 3) << 10)
}

#[test]
fn storage_items_palette_all_original_black_fade_channels_and_independent_295936_bg_obj_coeff_pairs(
) {
    let mut fade_table = [[0u8; 17]; 32];
    let mut fade_seen = [[false; 17]; 32];
    let mut software_rows = 0;
    let mut black_rows = 0;
    for row in csv("palette-software-channel.csv") {
        software_rows += 1;
        if row[2] != 0 {
            continue;
        }
        let channel = row[0];
        let source = row[1];
        let coeff = row[3];
        let result = row[4];
        let palette = StorageItemPalette {
            bg: coeff as u8,
            obj: coeff as u8,
        };
        assert_eq!(
            word(palette.fade_bg(color(source << (channel * 5)))),
            result
        );
        assert_eq!(
            word(palette.fade_obj(color(source << (channel * 5)))),
            result
        );
        if channel == 0 {
            fade_table[source as usize][coeff as usize] = result as u8;
            fade_seen[source as usize][coeff as usize] = true;
        }
        black_rows += 1;
    }
    assert_eq!(software_rows, 52224);
    assert_eq!(black_rows, 1632);
    assert!(fade_seen.iter().flatten().all(|v| *v));
    let mut mix_table = [[0u8; 32]; 32];
    let mut mix_seen = [[false; 32]; 32];
    let mut hardware_rows = 0;
    let mut pc_rows = 0;
    for row in csv("palette-channel.csv") {
        hardware_rows += 1;
        if row[2] != 7 || row[3] != 11 {
            continue;
        }
        let (a, b) = (row[0] as usize, row[1] as usize);
        let result = word(blend_faded_obj(color(a as u16), color(b as u16)));
        assert_eq!(result, row[4]);
        mix_table[a][b] = row[4] as u8;
        mix_seen[a][b] = true;
        pc_rows += 1;
    }
    assert_eq!(hardware_rows, 295936);
    assert_eq!(pc_rows, 1024);
    assert!(mix_seen.iter().flatten().all(|v| *v));
    let mut pairs = 0;
    for obj in 0..32usize {
        for bg in 0..32usize {
            for oc in 0..17usize {
                for bc in 0..17usize {
                    let palette = StorageItemPalette {
                        bg: bc as u8,
                        obj: oc as u8,
                    };
                    let lower = palette.fade_bg(color(bg as u16));
                    let actual = palette
                        .object_pixel(color(obj as u16), lower, true)
                        .unwrap();
                    let expected =
                        mix_table[fade_table[obj][oc] as usize][fade_table[bg][bc] as usize];
                    assert_eq!(
                        word(actual),
                        u16::from(expected),
                        "separate banks obj{obj}/bg{bg}/oc{oc}/bc{bc}"
                    );
                    pairs += 1;
                }
            }
        }
    }
    assert_eq!(pairs, 295936);
    // Immutable files include all generic weights/nonblack targets. This PC
    // helper asserts only its actual7/11 and black-target domains.
}

#[test]
fn storage_items_palette_all_2448_original_full_rgb_fade_before_hardware_mix_vectors() {
    let mut count = 0;
    for row in csv("palette-fade-mix.csv") {
        let palette = StorageItemPalette {
            bg: row[2] as u8,
            obj: row[2] as u8,
        };
        let (obj, bg) = (
            palette.fade_obj(color(row[0])),
            palette.fade_bg(color(row[1])),
        );
        assert_eq!((word(obj), word(bg)), (row[3], row[4]));
        assert_eq!(word(blend_faded_obj(obj, bg)), row[5]);
        assert_eq!(
            word(palette.object_pixel(color(row[0]), bg, true).unwrap()),
            row[5]
        );
        count += 1;
    }
    assert_eq!(count, 2448);
}

#[test]
fn storage_items_palette_higher_bg_and_obj_passes_do_not_refade_lower_planes_or_blend_with_an_obj()
{
    let palette = StorageItemPalette { bg: 4, obj: 2 };
    let base = Rgba::rgb(255, 132, 8);
    let upper = Rgba::rgb(41, 255, 156);
    let object = Rgba::rgb(198, 57, 255);
    let mut target = FrameBuffer::new(RenderConfig::new(240, 160), base);
    palette.fade_bg_in_place(&mut target);
    let underlay2 = target.clone();
    let opaque = palette.fade_obj(Rgba::rgb(255, 255, 255));
    target.set_pixel(80, 40, opaque);
    palette.blit_obj(
        &mut target,
        &object.to_array(),
        1,
        1,
        80,
        40,
        false,
        true,
        &underlay2,
    );
    let expected = palette
        .object_pixel(object, palette.fade_bg(base), true)
        .unwrap();
    assert_eq!(target.get_pixel(80, 40), Some(expected));
    assert_ne!(
        expected,
        palette.object_pixel(object, opaque, true).unwrap(),
        "secondOBJ is not target2 lower BG"
    );
    let mut bg1 = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 0));
    bg1.set_pixel(100, 60, upper);
    palette.paint_bg_layer(&mut target, &bg1);
    assert_eq!(target.get_pixel(100, 60), Some(palette.fade_bg(upper)));
    assert_eq!(
        target.get_pixel(1, 1),
        Some(palette.fade_bg(base)),
        "transparent BG1 never fades the already shown BG2"
    );
    let underlay1 = target.clone();
    palette.blit_obj_sampled(
        &mut target,
        (100, 60),
        |dx, dy| (dx == 0 && dy == 0).then_some(object),
        true,
        &underlay1,
    );
    assert_eq!(
        target.get_pixel(100, 60),
        palette.object_pixel(object, palette.fade_bg(upper), true)
    );
    let transparent = Rgba::new(255, 255, 255, 0);
    assert_eq!(palette.object_pixel(transparent, opaque, true), None);
}
