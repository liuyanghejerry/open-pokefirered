//! Literal-C callbacks are independent expected values. Full-script tests run
//! the imported Move_CONVERSION_2 through the compiled VM. Pixel comparisons
//! cover its software OBJ leaf, not a claim of GBA whole-scene raster equality.
use super::*;
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};
use serde_json::Value;

const CALLBACKS: &str = include_str!("../../../../assets/recreation-battle-pp/conversion2-animation-native/callbacks/callback-trace.tsv");
const IMAGE: &str = include_str!(
    "../../../../assets/recreation-battle-pp/conversion2-image-affine-native/trace.jsonl"
);
const INDICES: &[u8] = include_bytes!("../../../../assets/recreation-battle-pp/conversion2-animation-native/conversion.imported-indexed.bin");
fn image_rows() -> Vec<Value> {
    IMAGE
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn db(delay: i32) -> MoveAnimsDb {
    serde_json::from_str(&format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[["createsprite","gConversion2SpriteTemplate",0,2,-24,-24,{delay}],["waitforvisualfinish"],["end"]]}}}}"#)).unwrap()
}
fn number(row: &Value, name: &str) -> i16 {
    row[name].as_i64().unwrap() as i16
}
fn check_image(a: &MoveAnim<'_>, row: &Value) {
    assert_eq!(a.sprites.len(), usize::from(row["alive"] == 1), "{row}");
    if row["alive"] == 0 {
        return;
    }
    let sp = &a.sprites[0];
    let SpriteMachine::Conversion2 { image, sprite, .. } = &sp.machine else {
        panic!("native C2 callback")
    };
    assert_eq!(
        (
            image.state.command,
            image.state.image,
            image.state.delay,
            image.state.ended,
            image.state.paused
        ),
        (
            number(row, "image_cmd") as u8,
            number(row, "image_value") as u16,
            number(row, "image_delay") as u8,
            row["image_ended"] == 1,
            row["image_paused"] == 1
        ),
        "{row}"
    );
    assert_eq!(sprite.paused, row["image_paused"] == 1);
    let affine = sp.affine.as_ref().expect("original affine table");
    assert_eq!(
        (
            affine.x_scale,
            affine.y_scale,
            affine.rotation,
            affine.ended
        ),
        (
            i32::from(number(row, "x_scale")),
            i32::from(number(row, "y_scale")),
            i32::from(number(row, "rotation")),
            row["affine_ended"] == 1
        ),
        "{row}"
    );
    assert_eq!(MoveAnim::sprite_matrix(sp), Some((128, 0, 0, 128)));
    assert_eq!(
        MoveAnim::sprite_image_frame(sp),
        Some(number(row, "image_cmd") as usize)
    );
    assert!(firered_data::move_anim_gfx::MoveAnimGfx::shared().template(&sp.template).unwrap().double_size);
    assert!(!sp.default_lifetime);
}

#[test]
fn conversion2_native_callbacks_match_all_8545_original_rows() {
    // These admitted geometry leaves intentionally distinguish X from X2 and
    // main Y from picture Y. The production callback itself receives the
    // initialized position and reads its destination only when wait expires.
    let geometry = [
        [32, 96, 36, 80],
        [200, 48, 196, 32],
        [90, 104, 94, 88],
        [152, 40, 148, 24],
    ];
    let offsets = [-24, -8, 8, 24];
    let mut state = None;
    let mut alpha = conversion2::Alpha::default();
    let mut alpha_word = 16 << 8;
    let mut compared = 0;
    for line in CALLBACKS.lines() {
        let s: Vec<_> = line.split('\t').collect();
        let n = |i: usize| s[i].parse::<i16>().unwrap();
        if s[0] == "alpha" {
            if n(1) > 0 {
                if let Some((eva, evb)) = alpha.step() {
                    alpha_word = u16::from(eva) | (u16::from(evb) << 8);
                }
            }
            assert_eq!(
                (alpha.counter, alpha.eva, alpha_word, !alpha.finished),
                (n(2), n(3), n(4) as u16, n(5) != 0)
            );
        } else {
            let actor = n(1) as usize;
            let column = n(2) as usize;
            if n(3) == 0 {
                compared += 1;
                continue;
            } // prepared allocator leaf, before the initializer
            if n(3) == 1 {
                let g = geometry[actor];
                state = Some(conversion2::Sprite::new(
                    [
                        g[0] + if actor & 1 == 0 {
                            offsets[column % 4]
                        } else {
                            -offsets[column % 4]
                        },
                        g[1] + offsets[column / 4],
                    ],
                    60 + column as i16 * 5,
                ));
            } else {
                let g = geometry[actor];
                state.as_mut().unwrap().step([g[2], g[3]]);
            }
            let p = state.as_ref().unwrap();
            let callback = match p.callback {
                conversion2::Callback::Wait => "wait",
                conversion2::Callback::Start => "start",
                conversion2::Callback::Linear => "linear",
                conversion2::Callback::Destroy => "destroy",
            };
            assert_eq!(callback, s[4], "{line}");
            assert_eq!(
                (p.position, p.offset, p.paused, p.alive),
                ([n(5), n(6)], [n(7), n(8)], n(9) != 0, n(10) != 0),
                "{line}"
            );
            assert_eq!(p.data, std::array::from_fn(|i| n(13 + i)), "{line}");
        }
        compared += 1;
    }
    assert_eq!(compared, 8545);
}

#[test]
fn conversion2_compiled_vm_matches_original_image_affine_and_real_destruction() {
    let rows = image_rows();
    let mut compared = 0;
    for actor in 0..4 {
        for wait in [60, 135] {
            let d = db(wait);
            let mut a = MoveAnim::new(&d, "TEST", actor & 1 == 0, actor & 1 == 0, 0).unwrap();
            a.bind_double_participants(actor, actor, std::array::from_fn(|_| String::new()));
            let mut rng = firered_data::EncounterRng::from_native_state(0x12345678);
            a.native_main_callback_shared(&mut rng); // original createsprite callback + AnimateSprite
            for row in rows.iter().filter(|r| {
                r["actor"] == actor && r["wait"] == wait && r["stage"] == "AfterSpriteLoop"
            }) {
                let frame = number(row, "frame");
                if frame == 2 {
                    a.native_main_cb2_shared(&mut rng);
                } else if frame > 2 {
                    a.native_main_callback_shared(&mut rng);
                    a.native_main_cb2_shared(&mut rng);
                }
                check_image(&a, row);
                compared += 1;
            }
            assert!(
                a.sprites.is_empty(),
                "actual Destroy, independent of affineEnded/imageEnded"
            );
            assert_eq!(rng.calls(), 0);
            assert_eq!(rng.state(), 0x12345678);
        }
    }
    assert_eq!(compared, 1052);
}

#[test]
fn conversion2_full_move_uses_real_sprites_alpha_sound_and_waits_for_last_callback() {
    let native_alpha: Vec<Vec<i16>> = CALLBACKS
        .lines()
        .filter(|s| s.starts_with("alpha\t"))
        .map(|s| s.split('\t').skip(1).map(|s| s.parse().unwrap()).collect())
        .collect();
    for actor in 0..4 {
        let mut a = MoveAnim::new(
            MoveAnimsDb::shared(),
            "CONVERSION_2",
            actor & 1 == 0,
            actor & 1 == 0,
            0,
        )
        .unwrap();
        a.bind_double_participants(actor, actor, std::array::from_fn(|_| "PORYGON".into()));
        let mut rng = firered_data::EncounterRng::from_native_state(0x12345678);
        let mut born = None;
        let mut last_death = None;
        let mut seen_images = [false; 4];
        for _ in 0..500 {
            if a.is_done() {
                break;
            }
            a.native_main_callback_shared(&mut rng);
            if born.is_none() && !a.sprites.is_empty() {
                born = Some(a.frame);
                assert_eq!(a.sprites.len(), 16);
                assert_eq!(a.alpha_blend(), Some((0, 16)));
                for (i, sp) in a.sprites.iter().enumerate() {
                    let SpriteMachine::Conversion2 { sprite, image, .. } = &sp.machine else {
                        panic!("native template")
                    };
                    assert_eq!(sprite.data[0], 60 + i as i16 * 5);
                    assert_eq!(image.state.command, 0);
                    assert_eq!(image.state.delay, 4);
                    assert_eq!(sp.anchor_override, Some(ANIM_TARGET));
                    assert_eq!(
                        sp.x,
                        if actor & 1 == 0 {
                            [-24, -8, 8, 24][i % 4]
                        } else {
                            [24, 8, -8, -24][i % 4]
                        }
                    );
                }
            }
            a.native_main_cb2_shared(&mut rng);
            if let Some(start) = born {
                let original_frame = (a.frame - start + 2) as i16; // initializer=1, same-CB2 callback=2
                let expected_alive = (0..16).filter(|i| original_frame < 94 + i * 5).count();
                assert_eq!(
                    a.sprites.len(),
                    expected_alive,
                    "actor{actor} original callback {original_frame}"
                );
                if original_frame <= 64 {
                    let c = &native_alpha[original_frame as usize];
                    assert_eq!(
                        a.alpha_blend(),
                        Some(((c[3] as u16 & 255) as u8, (c[3] as u16 >> 8) as u8))
                    );
                    assert_eq!(
                        a.visual_tasks
                            .iter()
                            .filter(|t| matches!(t.machine, TaskMachine::Conversion2Alpha(_)))
                            .count(),
                        usize::from(original_frame < 64)
                    );
                }
                for sp in &a.sprites {
                    let SpriteMachine::Conversion2 { image, .. } = &sp.machine else {
                        panic!("native")
                    };
                    seen_images[image.state.command as usize] = true;
                }
                if expected_alive == 0 && last_death.is_none() {
                    last_death = Some(a.frame);
                }
            }
        }
        assert!(a.is_done(), "actual imported script must return");
        assert_eq!(a.spawn_log.len(), 17);
        assert!(
            a.spawn_log.iter().all(|s| !s.default_lifetime),
            "no C2 Fixed fallback"
        );
        assert_eq!(seen_images, [true; 4]);
        assert!(
            a.frame > last_death.unwrap(),
            "waitforvisualfinish sees the real last destruction"
        );
        let off = a
            .fx_log
            .iter()
            .find(|e| matches!(e.kind, FxKind::BlendOff))
            .unwrap();
        assert!(off.frame > last_death.unwrap());
        assert_eq!(a.alpha_blend(), None);
        assert_eq!(a.mon_bg_hidden, [false; 4]);
        let sounds: Vec<_> = a.sfx_log.iter().map(|s| s.song).collect();
        assert_eq!(sounds, [vec![201], vec![199; 8]].concat());
        let frames: Vec<_> = a.sfx_log.iter().map(|s| s.frame).collect();
        assert_eq!(frames[1] - frames[0], 62); // original WaitAnimFrameCount changes callback, does not execute Run inline
        assert!(frames[1..].windows(2).all(|f| f[1] - f[0] == 12));
        assert!(a
            .sfx_log
            .iter()
            .all(|s| s.pan == if actor & 1 == 0 { -64 } else { 63 }));
        assert_eq!((rng.state(), rng.calls()), (0x12345678, 0));
    }
}

#[test]
fn conversion2_actual_image_affine_obj_pixels_match_original_indexed_material() {
    let proof: Value = serde_json::from_str(include_str!("../../../../assets/recreation-battle-pp/conversion2-animation-native/pixel-assets-proof.json")).unwrap();
    let palette: Vec<[u8; 3]> = proof["palette"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| std::array::from_fn(|i| c[i].as_u64().unwrap() as u8))
        .collect();
    let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
    let imported: Vec<u8> = (0..4)
        .flat_map(|tile| {
            gfx.tile("ANIM_TAG_CONVERSION", tile)
                .unwrap()
                .iter()
                .copied()
        })
        .collect();
    assert_eq!(imported, INDICES);
    assert_eq!(
        gfx.palette("ANIM_TAG_CONVERSION").unwrap(),
        palette.as_slice()
    );
    let rows = image_rows();
    let d = db(60);
    let mut a = MoveAnim::new(&d, "TEST", true, true, 0).unwrap();
    let mut rng = firered_data::EncounterRng::from_native_state(1);
    a.native_main_callback_shared(&mut rng);
    let mut comparisons = 0;
    for row in rows
        .iter()
        .filter(|r| r["case"] == 0 && r["stage"] == "AfterSpriteLoop")
    {
        let frame = number(row, "frame");
        if frame == 2 {
            a.native_main_cb2_shared(&mut rng);
        } else if frame > 2 {
            a.native_main_callback_shared(&mut rng);
            a.native_main_cb2_shared(&mut rng);
        }
        if ![1, 60, 62, 66, 71, 76, 81, 93].contains(&frame) {
            continue;
        }
        let sp = &a.sprites[0];
        for eva in [0, 4, 8, 16] {
            let background = Rgba::rgb(24, 56, 88);
            let mut actual = FrameBuffer::new(RenderConfig::new(240, 160), background);
            let mut expected = FrameBuffer::new(RenderConfig::new(240, 160), background);
            assert!(crate::battle::draw_anim_sprite_blended(
                &mut actual,
                gfx,
                sp,
                120,
                72,
                Some((eva, 16 - eva))
            ));
            // Independent bounded raster leaf: original C matrix inverse=128
            // maps each pair of output pixels onto one material texel; the
            // doubled OAM box is 16x16, while the source remains exactly 8x8.
            let image = number(row, "image_value") as usize;
            let expand = |v: u8| {
                let q = (u32::from(v) * 31 + 127) / 255;
                ((q << 3) | (q >> 2)) as u32
            };
            let mut outside_old_box = 0;
            for y in 0..16 {
                for x in 0..16 {
                    let index = INDICES[image * 64 + (y / 2) * 8 + x / 2] as usize;
                    if index == 0 {
                        continue;
                    }
                    let src = palette[index];
                    let dst = [background.r, background.g, background.b];
                    let color: [u8; 3] = std::array::from_fn(|i| {
                        ((expand(src[i]) * u32::from(eva) + expand(dst[i]) * u32::from(16 - eva))
                            / 16)
                            .min(255) as u8
                    });
                    expected.set_pixel(
                        (112 + x) as u32,
                        (64 + y) as u32,
                        Rgba::rgb(color[0], color[1], color[2]),
                    );
                    if !(4..12).contains(&x) || !(4..12).contains(&y) {
                        outside_old_box += 1;
                    }
                }
            }
            assert!(
                outside_old_box > 0,
                "this comparison must detect the old cropped canvas"
            );
            assert_eq!(
                actual.data, expected.data,
                "original frame {frame}, image {image}, EVA {eva}"
            );
            comparisons += 1;
        }
    }
    assert_eq!(comparisons, 32);
}
